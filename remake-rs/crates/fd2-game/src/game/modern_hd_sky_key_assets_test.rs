use super::*;
use crate::test_support::temp_dir;

fn bank(root: &Path, source: Source, frames: &[([u8; 4], bool)]) -> SkyKeyBank {
    let offset = source.offset();
    let mut rows = Vec::new();
    let row = |index, blank| SourceRow {
        index,
        blank,
        rect: Descriptor::default(),
        canvas: String::new(),
        canvas_ff: String::new(),
        pixel_sha256: String::new(),
        dac_sha256: String::new(),
        source_colours: vec![0],
    };
    if offset == 1 {
        rows.push(row(0, false));
    }
    let mut files = Vec::new();
    for (i, (rgba, blank)) in frames.iter().enumerate() {
        let raw = {
            let mut raw = Vec::new();
            let mut encoder = png::Encoder::new(&mut raw, 2, 1);
            encoder.set_color(png::ColorType::Rgba);
            let mut data = rgba.to_vec();
            data.extend_from_slice(&[0, 0, 0, if source == Source::Fd34 { 0 } else { 255 }]);
            encoder.write_header().unwrap().write_image_data(&data).unwrap();
            raw
        };
        let path = root.join(format!("{i}.png"));
        std::fs::write(&path, &raw).unwrap();
        let sha = format!("{:x}", Sha256::digest(&raw));
        files.push(FrameFile { file: CheckedFile { path, sha }, size: (2, 1) });
        rows.push(row(i + offset, *blank));
    }
    SkyKeyBank {
        source,
        rows,
        files,
        plan_file: CheckedFile { path: root.join("plan.json"), sha: String::new() },
        recent: VecDeque::new(),
        decoded_sha: BTreeMap::new(),
        rejected: false,
        notice: None,
    }
}

#[test]
fn recent_frames_share_by_content_but_recheck_every_path() {
    let dir = temp_dir("sky-key-recent");
    let white = [255; 4];
    let mut bank = bank(
        &dir,
        Source::Fd34,
        &[(white, false), (white, false), ([12, 0, 0, 255], false), ([13, 0, 0, 255], false), ([14, 0, 0, 255], false)],
    );
    assert!(bank.picture(0).is_err());
    let mut first = bank.picture(1).unwrap().unwrap();
    let original = Arc::downgrade(&first);
    assert!(Arc::ptr_eq(&first, &bank.picture(2).unwrap().unwrap()));
    Arc::make_mut(&mut first).clear();
    assert_ne!(first.read_pixels(), bank.picture(1).unwrap().unwrap().read_pixels());
    std::fs::remove_file(dir.join("1.png")).unwrap();
    assert!(bank.picture(2).is_err());
    assert!(!bank.rejected);
    for i in 3..=5 {
        assert!(bank.picture(i).unwrap().is_some());
    }
    assert_eq!(bank.recent.len(), 3);
    assert!(original.upgrade().is_none());
    assert_eq!(&bank.picture(1).unwrap().unwrap().read_pixels()[..4], &white);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn repeated_asset_checks_each_native_black_frame_and_rejects_once() {
    let dir = temp_dir("sky-key-black");
    let black = [0, 0, 0, 255];
    let mut ani = bank(&dir, Source::Ani0, &[(black, true), (black, false)]);
    assert!(ani.picture(0).unwrap().is_some());
    assert!(ani.picture(1).unwrap().is_none());
    assert!(ani.recent.is_empty());
    assert!(ani.picture(0).unwrap().is_none());
    assert!(ani.take_notice().unwrap().contains("frame 1"));
    assert!(ani.take_notice().is_none());
    let mut fd34 = bank(&dir, Source::Fd34, &[([0, 0, 0, 128], false)]);
    assert!(fd34.picture(1).unwrap().is_none());
    assert!(fd34.take_notice().is_some());
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "正式私人素材與 Go 黃金由 tools/rust_r6_opening.sh 安排"]
fn real_sky_key_matches_go() {
    use crate::game::modern_opening::{ModernOpening, OpeningArchive, OpeningSource};
    use std::fmt::Write as _;

    let env_path = |var| PathBuf::from(std::env::var_os(var).unwrap());
    let original = env_path("FD2_ASSET_PACK");
    let mut opening =
        ModernOpening::load(&env_path("FD2_TEST_OPENING_CATALOG"), &env_path("FD2_TEST_OPENING_PACK"), &original)
            .unwrap()
            .unwrap();
    let mut frames =
        fdother::load_separated_ch20_sky_key_frames(original.join("animations/fdother_034_ch20_sky_key")).unwrap();
    let mut clip = afm::load_separated_resource(original.join("animations"), 0).unwrap();
    assert!(opening.sky_key.preflight(&frames, &clip).unwrap());
    frames[100].width += 1;
    assert!(opening.sky_key.fd34.as_ref().unwrap().rows[100].validate_fdother(&frames[100]).is_err());
    clip.palettes[95][0] ^= 1;
    assert!(
        opening.sky_key.ani0.as_ref().unwrap().rows[95]
            .validate_ani(&clip.indexed_frames[95], &clip.palettes[95])
            .is_err()
    );
    clip.palettes[95][0] ^= 1;
    clip.indexed_frames[95][0] ^= 1;
    assert!(
        opening.sky_key.ani0.as_ref().unwrap().rows[95]
            .validate_ani(&clip.indexed_frames[95], &clip.palettes[95])
            .is_err()
    );
    let ani0 = OpeningSource { source_archive: OpeningArchive::Ani, source_resource: 0 };
    let mut report = String::new();
    for i in 0..96 {
        let picture = opening.frame(ani0, i).unwrap().unwrap();
        if i == 0 {
            assert!(Arc::ptr_eq(&picture, &opening.sky_key.ani0.as_mut().unwrap().picture(i).unwrap().unwrap()));
        }
        writeln!(report, "ANI.DAT 0 {i} {:x}", Sha256::digest(picture.read_pixels())).unwrap();
    }
    let fd34 = opening.sky_key.fd34.as_mut().unwrap();
    for i in 1..=100 {
        let picture = fd34.picture(i).unwrap().unwrap();
        writeln!(report, "FDOTHER.DAT 34 {i} {:x}", Sha256::digest(picture.read_pixels())).unwrap();
    }
    assert!(opening.take_notices().is_empty());
    assert_eq!(report.lines().count(), 196);
    let output = env_path("FD2_R6_OPENING_OUT");
    std::fs::write(output.join("rust-sky-key.txt"), &report).unwrap();
    assert_eq!(report, std::fs::read_to_string(output.join("go-sky-key.txt")).unwrap());
    println!("共用圖庫 196 格與 Go 相同，序列 SHA-256 {:x}", Sha256::digest(report.as_bytes()));
}

/// #334 B 片：以真實的原版畫格合成一組天空之鑰圖庫（每格依原生尺寸的 HD 單色圖），通過 `preflight`，給 HD 幀的測試用。
/// FDOTHER #34 的每格是一個不透明像素加透明背景；ANI #0 的黑幕格是全黑、其餘格是紅色不透明圖。檔案依內容共用。
pub(crate) fn synthetic_sky_key(root: &Path, frames: &[fdother::Frame], clip: &afm::Clip) -> SkyKeyAssets {
    fn encode(width: u32, height: u32, fill: impl Fn(usize) -> [u8; 4]) -> Vec<u8> {
        let mut raw = Vec::new();
        let mut encoder = png::Encoder::new(&mut raw, width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_compression(png::Compression::Fast);
        let data: Vec<u8> = (0..(width * height) as usize).flat_map(&fill).collect();
        encoder.write_header().unwrap().write_image_data(&data).unwrap();
        raw
    }
    let checked = |name: &str, raw: &[u8]| {
        let path = root.join(name);
        std::fs::write(&path, raw).unwrap();
        CheckedFile { path, sha: format!("{:x}", Sha256::digest(raw)) }
    };
    let plan = checked("plan.json", b"{}");
    let sha = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
    // FDOTHER #34：第 0 格是底圖（沒有 HD 圖），第 1..=100 格各一張。
    let mut fd_rows = Vec::new();
    let mut fd_files = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        let (mut zeros, mut ff) = (vec![0; 64000], vec![255; 64000]);
        frame.blit(&mut zeros, 320, -1).unwrap();
        frame.blit(&mut ff, 320, -1).unwrap();
        let used = zeros.iter().copied().zip(&ff).filter_map(|(a, &b)| (a == b).then_some(a));
        fd_rows.push(SourceRow {
            index,
            rect: Descriptor {
                x: frame.x,
                y: frame.y,
                width: frame.width,
                height: frame.height,
                ..Descriptor::default()
            },
            canvas: sha(&zeros),
            canvas_ff: sha(&ff),
            pixel_sha256: String::new(),
            dac_sha256: String::new(),
            source_colours: used_colours(used).collect(),
            blank: false,
        });
        if index > 0 {
            let raw = encode(frame.width as u32 * 6, frame.height as u32 * 6, |at| {
                if at == 0 { [200, 40, 40, 255] } else { [0; 4] }
            });
            let name = format!("fd-{}x{}.png", frame.width, frame.height);
            fd_files.push(FrameFile { file: checked(&name, &raw), size: (frame.width * 6, frame.height * 6) });
        }
    }
    // ANI #0：96 格 320×200 的原生畫面。
    let black = encode(1920, 1200, |_| [0, 0, 0, 255]);
    let red = encode(1920, 1200, |_| [200, 40, 40, 255]);
    let (black, red) = (checked("ani-black.png", &black), checked("ani-red.png", &red));
    let mut ani_rows = Vec::new();
    let mut ani_files = Vec::new();
    for (index, (pixels, dac)) in clip.indexed_frames.iter().zip(&clip.palettes).enumerate() {
        let blank = pixels.iter().all(|&p| p == 0);
        ani_rows.push(SourceRow {
            index,
            rect: ANI_CANVAS,
            canvas: String::new(),
            canvas_ff: String::new(),
            pixel_sha256: sha(pixels),
            dac_sha256: sha(dac),
            source_colours: used_colours(pixels.iter().copied()).collect(),
            blank,
        });
        let file = if blank { &black } else { &red };
        ani_files.push(FrameFile {
            file: CheckedFile { path: file.path.clone(), sha: file.sha.clone() },
            size: (1920, 1200),
        });
    }
    let fd34 = SkyKeyBank {
        source: Source::Fd34,
        plan_file: CheckedFile { path: plan.path.clone(), sha: plan.sha.clone() },
        rows: fd_rows,
        files: fd_files,
        recent: VecDeque::new(),
        decoded_sha: BTreeMap::new(),
        rejected: false,
        notice: None,
    };
    let ani0 = SkyKeyBank {
        source: Source::Ani0,
        plan_file: plan,
        rows: ani_rows,
        files: ani_files,
        recent: VecDeque::new(),
        decoded_sha: BTreeMap::new(),
        rejected: false,
        notice: None,
    };
    SkyKeyAssets { fd34: Some(fd34), ani0: Some(ani0) }
}
