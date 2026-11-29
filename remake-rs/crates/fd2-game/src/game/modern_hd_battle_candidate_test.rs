//! Go `modern_hd_battle_candidate_test.go`（`NativeGeometry`、`HDDetailsAlphaAndFill`、`RejectsInvalidSources`；
//! `GaiaPosePreview` 要明示的原版包與候選圖，只產生離線預覽，不移植）。

use super::*;

fn palette() -> ColorPalette {
    (0..256).map(|i| ColorRgba { r: i as u8, g: (255 - i) as u8, b: (i ^ 0x55) as u8, a: 255 }).collect()
}

fn pixel(picture: &Picture, x: i64, y: i64) -> [u8; 4] {
    let at = ((y * picture.width + x) * 4) as usize;
    picture.read_pixels()[at..at + 4].try_into().unwrap()
}

fn colour(palette: &ColorPalette, index: usize) -> [u8; 4] {
    let c = palette[index];
    [c.r, c.g, c.b, c.a]
}

#[test]
fn candidate_native_geometry_matches_the_native_composer() {
    let palette = palette();
    let base: Vec<u8> = (0..320 * 200).map(|i| (i % 251) as u8).collect();
    let mut attack = figani::Frame {
        width: 4,
        height: 3,
        pixels: vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        mask: vec![1, 0, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1],
        ..Default::default()
    };
    let mut idle = figani::Frame {
        width: 3,
        height: 2,
        pixels: vec![0, 81, 82, 83, 84, 85],
        mask: vec![1, 1, 1, 1, 0, 1],
        ..Default::default()
    };
    for (px, py) in [(-2, -1), (318, 198), (35, 75)] {
        (attack.x, attack.y, idle.x, idle.y) = (px, py, px + 1, py + 1);
        for side in [0u8, 1, 255] {
            for flag in [0u8, 1] {
                attack.raw_byte7 = flag;
                for fill in [-1i64, 33] {
                    for (dx, dy) in [(0, 0), (-3, 2)] {
                        let present = battlepresent::NativePhysicalBodyPresent {
                            dx,
                            dy,
                            opaque_fill: fill,
                            ..Default::default()
                        };
                        let want =
                            battlepresent::compose_native_physical_body_present(&base, &attack, &idle, side, present)
                                .unwrap();
                        let got = compose_modern_hd_battle_body_candidate(
                            &base, &attack, &idle, side, &present, &palette, None, None,
                        )
                        .unwrap();
                        assert_eq!((got.width, got.height), (1920, 1200));
                        for y in 0..200 {
                            for x in 0..320 {
                                let value = colour(&palette, want[(y * 320 + x) as usize] as usize);
                                for (cx, cy) in [(x * 6, y * 6), (x * 6 + 5, y * 6 + 5)] {
                                    assert_eq!(
                                        pixel(&got, cx, cy),
                                        value,
                                        "pos=({px},{py}) side={side} flag={flag} fill={fill} shift=({dx},{dy}) pixel=({cx},{cy})"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn candidate_hd_details_keep_alpha_and_fill() {
    let palette = palette();
    let base = vec![0u8; 64000];
    let frame =
        figani::Frame { x: 10, y: 20, width: 1, height: 1, pixels: vec![55], mask: vec![1], ..Default::default() };
    let blank = figani::Frame { width: 1, height: 1, pixels: vec![0], mask: vec![0], ..Default::default() };
    let mut hd_pixels = vec![0u8; 6 * 6 * 4];
    hd_pixels[(2 * 6 + 1) * 4..(2 * 6 + 1) * 4 + 4].copy_from_slice(&[230, 70, 10, 255]);
    hd_pixels[(2 * 6 + 2) * 4..(2 * 6 + 2) * 4 + 4].copy_from_slice(&[230, 70, 10, 128]);
    let hd = Picture::from_nrgba(6, 6, &hd_pixels);
    for fill in [-1i64, 33] {
        let present =
            battlepresent::NativePhysicalBodyPresent { dx: 2, dy: -1, opaque_fill: fill, ..Default::default() };
        let got =
            compose_modern_hd_battle_body_candidate(&base, &blank, &frame, 0, &present, &palette, None, Some(&hd))
                .unwrap();
        let (x, y) = (12 * 6, 19 * 6);
        let want = if fill == 33 { colour(&palette, 33) } else { [230, 70, 10, 255] };
        assert_eq!(pixel(&got, x + 1, y + 2), want, "HD detail or fill lost");
        let background = colour(&palette, 0);
        assert_eq!(pixel(&got, x, y), background, "transparent HD pixel overwrote the background");
        let mixed = pixel(&got, x + 2, y + 2);
        assert!(mixed != want && mixed != background && mixed[3] == 255, "coverage alpha was discarded: {mixed:?}");
    }
}

#[test]
fn candidate_rejects_invalid_sources() {
    let frame = figani::Frame { width: 1, height: 1, pixels: vec![0], mask: vec![1], ..Default::default() };
    let mut present = battlepresent::NativePhysicalBodyPresent { opaque_fill: -1, ..Default::default() };
    let palette = palette();
    let base = vec![0u8; 64000];
    let compose = |present: &battlepresent::NativePhysicalBodyPresent,
                   base: &[u8],
                   palette: &ColorPalette,
                   attack_hd: Option<&Picture>| {
        compose_modern_hd_battle_body_candidate(base, &frame, &frame, 0, present, palette, attack_hd, None)
    };
    compose(&present, &base, &palette, None).unwrap();
    assert!(
        compose(&present, &base, &palette, Some(&Picture::new_image(5, 6))).is_err(),
        "malformed HD image silently fell back"
    );
    assert!(compose(&present, &base, &palette, Some(&Picture::new_image(6, 7))).is_err());
    present.opaque_fill = 0;
    assert!(compose(&present, &base, &palette, None).is_err(), "unknown fill accepted");
    present.opaque_fill = -1;
    assert!(compose(&present, &base[..63999], &palette, None).is_err(), "short base accepted");
    assert!(compose(&present, &base, &palette[..255].to_vec(), None).is_err(), "short palette accepted");
    present.dx = 40000;
    assert!(compose(&present, &base, &palette, None).is_err(), "displacement overflow accepted");
    present.dx = 0;
    let mut bad = frame.clone();
    bad.x = 32768;
    assert!(
        compose_modern_hd_battle_body_candidate(&base, &bad, &frame, 0, &present, &palette, None, None).is_err(),
        "frame origin overflow accepted"
    );
    bad = frame.clone();
    bad.mask.clear();
    assert!(compose_modern_hd_battle_body_candidate(&base, &frame, &bad, 0, &present, &palette, None, None).is_err());
    bad = frame.clone();
    bad.width = 1025;
    assert!(compose_modern_hd_battle_body_candidate(&base, &bad, &frame, 0, &present, &palette, None, None).is_err());
}
