//! #334 B 片：地圖覆蓋層 HD 圖格組載入器的測試。
//!
//! Go 對應：`modern_hd_death_test.go` 的 `TestModernHDDeathAssetLoader`（死亡圖格組的合法載入與八種壞項目）。其餘（十組圖格編號、
//! 重複圖格、玩家指令 9 的群組檢查）是 Rust 補的；正式 HD 圖包的載入量測在 `real_art_map_overlays_load_from_the_private_pack`。

use super::*;
use crate::test_support::temp_dir;

fn png(width: u32, height: u32, ink: Option<(u32, u32)>) -> Vec<u8> {
    let mut raw = Vec::new();
    let mut encoder = png::Encoder::new(&mut raw, width, height);
    encoder.set_color(png::ColorType::Rgba);
    let mut data = vec![0u8; (width * height * 4) as usize];
    if let Some((x, y)) = ink {
        data[((y * width + x) * 4) as usize..][..4].copy_from_slice(&[255; 4]);
    }
    encoder.write_header().unwrap().write_image_data(&data).unwrap();
    raw
}

/// 死亡圖格組（#5 的 68..79，每格原生 2×2、HD 12×12，一個不透明像素加透明背景）。
fn death_asset(root: &std::path::Path) -> (ModernMapOverlayAsset, Vec<fdother::LMI1Entry>) {
    let mut native = vec![fdother::LMI1Entry::default(); 80];
    let mut asset = ModernMapOverlayAsset {
        role: "map_overlay_hd_set".into(),
        status: "runtime_candidate".into(),
        width: 1920,
        height: 1200,
        source_archive: "FDOTHER.DAT".into(),
        source_resource: 5,
        consumer_contract: "native_lmi1_rgba_hd6_v1".into(),
        alpha_contract: "coverage".into(),
        cycle_policy: "native_lmi1_entries".into(),
        layout_policy: "native_lmi1_rect_hd6".into(),
        frame_count: 12,
        ..Default::default()
    };
    for (index, slot) in native.iter_mut().enumerate().skip(68) {
        *slot = fdother::LMI1Entry { width: 2, height: 2, pixels: vec![0, 5, 0, 0] };
        let name = format!("{index}.png");
        let raw = png(12, 12, Some((7, 1)));
        std::fs::write(root.join(&name), &raw).unwrap();
        asset.files.push(name);
        asset.frame_sha256.push(format!("{:x}", Sha256::digest(&raw)));
        asset.native_lmi_frames.push(modern_lmi_hd_description(index as i64, slot));
    }
    (asset, native)
}

/// Go `TestModernHDDeathAssetLoader`：合法的組載入十二格，八種壞項目一格都不發布。
#[test]
fn death_bank_loads_and_bad_banks_are_rejected() {
    let root = temp_dir("overlay-death");
    let (asset, native) = death_asset(&root);
    let bank = load_modern_map_overlay_hd_with_native(&asset, &root, &native, None).expect("valid bank");
    assert_eq!(bank.frames.len(), 12);
    assert_eq!(bank.native.len(), 12);
    let frame = &bank.frames[&68];
    assert_eq!(frame.rect, rect(0, 0, 12, 12));
    assert_eq!(picture_from_go_rgba(frame).read_pixels()[(12 + 7) * 4..][..4], [255; 4]);
    let mut set = ModernStoryPortraitSet::default();
    assert!(!has_modern_hd_death_bank(Some(&set)));
    set.map_overlays = Some(bank);
    assert!(has_modern_hd_death_bank(Some(&set)));
    for kind in ["order", "geometry", "pixels", "path", "hash", "missing", "identity", "contract", "duplicate", "ink"] {
        let mut bad = asset.clone();
        let mut previous = None;
        match kind {
            "order" => bad.native_lmi_frames[11].index = 68,
            "geometry" => bad.native_lmi_frames[11].width += 1,
            "pixels" => bad.native_lmi_frames[11].pixels_sha256 = "wrong".into(),
            "path" => bad.files[11] = "../79.png".into(),
            "hash" => bad.frame_sha256[11] = "wrong".into(),
            "missing" => bad.files[11] = "missing.png".into(),
            "identity" => bad.source_resource = 6,
            "contract" => bad.consumer_contract = "native_figani_rgba_hd6_v1".into(),
            "duplicate" => {
                let mut earlier = ModernMapOverlayHDResource::default();
                earlier.frames.insert(79, Rgba::default());
                previous = Some(earlier);
            }
            _ => {
                // 全透明的圖沒有墨跡。
                let raw = png(12, 12, None);
                std::fs::write(root.join("79.png"), &raw).unwrap();
                bad.frame_sha256[11] = format!("{:x}", Sha256::digest(&raw));
            }
        }
        let result = load_modern_map_overlay_hd_with_native(&bad, &root, &native, previous.as_ref());
        assert!(result.is_err(), "{kind} 的壞組被收下");
        std::fs::write(root.join("79.png"), png(12, 12, Some((7, 1)))).unwrap();
    }
    std::fs::remove_dir_all(root).unwrap();
}

/// 死亡素材組需要原生 FDOTHER #5 的 0x44..0x4F 完整：缺一格就不載入。
#[test]
fn death_bank_requires_the_native_ch28_entries() {
    let root = temp_dir("overlay-death-native");
    let (asset, mut native) = death_asset(&root);
    native[75] = fdother::LMI1Entry::default();
    assert!(load_modern_map_overlay_hd_with_native(&asset, &root, &native, None).is_err());
    std::fs::remove_dir_all(root).unwrap();
}

/// 十組已證實的圖格編號：資源與張數對得上才有編號，其他組合是空的。
#[test]
fn overlay_indices_follow_the_proved_groups() {
    let sizes: Vec<_> = [(5, 12), (5, 13), (5, 10), (6, 27), (6, 8), (6, 7), (6, 12), (6, 65), (6, 39), (6, 11)]
        .into_iter()
        .map(|(resource, count)| (resource, count, modern_map_overlay_hd_indices(resource, count)))
        .collect();
    for (resource, count, indices) in &sizes {
        assert_eq!(indices.len() as i64, *count, "資源 {resource} 的 {count} 格");
    }
    assert_eq!(modern_map_overlay_hd_indices(5, 13), [94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 116, 117, 118]);
    assert_eq!(modern_map_overlay_hd_indices(6, 7).first(), Some(&57));
    assert_eq!(modern_map_overlay_hd_indices(5, 10).last(), Some(&114));
    for (resource, count) in [(4, 12), (5, 11), (6, 12 + 1), (6, 0)] {
        assert!(modern_map_overlay_hd_indices(resource, count).is_empty(), "{resource}/{count}");
    }
}

/// 玩家指令 9 的結果圖格（#5 的 94）與效果圖格組（`map_effects`）同時存在或同時缺席。
#[test]
fn player9_results_and_effects_come_together() {
    let with = |index: i64| {
        let mut bank = ModernMapOverlayHDResource::default();
        bank.frames.insert(index, Rgba::default());
        bank
    };
    assert!(validate_map_overlay_groups(None, None).is_ok());
    assert!(validate_map_overlay_groups(Some(&with(68)), None).is_ok(), "死亡組不帶結果圖格");
    assert!(validate_map_overlay_groups(Some(&with(94)), Some(&with(87))).is_ok());
    assert!(validate_map_overlay_groups(Some(&with(94)), None).is_err());
    assert!(validate_map_overlay_groups(Some(&with(68)), Some(&with(87))).is_err());
    assert!(validate_map_overlay_groups(None, Some(&with(87))).is_err());
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh`）與原版分離素材包：十組圖格全部載入，逐格核對原生來源與尺寸；量測載入時間與記憶體。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_map_overlays_load_from_the_private_pack() {
    let env = |name: &str| std::path::PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("缺少 {name}")));
    let (catalog, pack) = (env("FD2_TEST_OPENING_CATALOG"), env("FD2_TEST_OPENING_PACK"));
    let rss = || {
        std::fs::read_to_string("/proc/self/status")
            .ok()
            .and_then(|s| {
                s.lines()
                    .find(|l| l.starts_with("VmRSS:"))
                    .and_then(|l| l.split_whitespace().nth(1)?.parse::<u64>().ok())
            })
            .unwrap_or(0)
            / 1024
    };
    let (before, started) = (rss(), std::time::Instant::now());
    let mut set = ModernStoryPortraitSet::default();
    set.load_map_overlay_art(&catalog, &pack).expect("載入十組覆蓋層圖格");
    eprintln!("覆蓋層圖格載入：{:?}，RSS +{} MiB", started.elapsed(), rss().saturating_sub(before));
    let (overlays, effects) = (set.map_overlays.as_ref().expect("#5"), set.map_effects.as_ref().expect("#6"));
    // 資源 5：死亡 12、玩家指令 9 結果 13、治療數字 10；資源 6：35 + 7 + 12 + 65 + 39 + 11 = 169 格。
    assert_eq!((overlays.frames.len(), effects.frames.len()), (35, 169));
    let bytes: usize =
        [overlays, effects].iter().flat_map(|bank| bank.frames.values()).map(|frame| frame.pix.len()).sum();
    eprintln!("覆蓋層圖格 {} 張，像素共 {} KiB", overlays.frames.len() + effects.frames.len(), bytes >> 10);
    assert!(has_modern_hd_death_bank(Some(&set)));
    assert!(
        has_heal_hd_bank(set.map_effects.as_ref(), 57, 63) && has_heal_hd_bank(set.map_overlays.as_ref(), 105, 114)
    );
    assert!(overlays.frames.contains_key(&94) && effects.frames.contains_key(&87));
    for bank in [overlays, effects] {
        assert_eq!(bank.frames.keys().collect::<Vec<_>>(), bank.native.keys().collect::<Vec<_>>());
        for (index, frame) in &bank.frames {
            let native = &bank.native[index];
            assert_eq!(frame.rect, rect(0, 0, native.width * 6, native.height * 6), "圖格 {index}");
        }
    }
    // 載入器的群組檢查：拿掉結果圖格就不成對。
    let mut broken = set.map_overlays.clone().unwrap();
    broken.frames.remove(&94);
    assert!(validate_map_overlay_groups(Some(&broken), set.map_effects.as_ref()).is_err());
}
