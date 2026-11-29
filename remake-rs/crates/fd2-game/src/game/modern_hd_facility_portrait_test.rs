//! 對應 Go `modern_hd_facility_portrait_test.go`。
//!
//! 已移植：`TestModernHDFacilityPortraitSourceAdapter`、`TestModernHDFacilityPortraitVisibilityAndIndependentUI`
//! （含獨立於介面的檢查）、`TestModernHDFacilityScenePairAndMarkerMask`（在 `modern_hd_facility_scene_pair_test.rs`）。
//!
//! 未移植：`TestModernHDFacilityPortraitRuntimeGPU`、`TestModernHDFacilityFullSourceExport`（Ebiten GPU 與解碼匯出，
//! 要 `FD2_HD_FACILITY_PORTRAITS_GPU`、`FD2_FACILITY_FULL_SOURCE_OUT`）、`TestModernHDFacilitySceneCatalogPublication`
//! （正式圖包，Rust 版是 `modern_hd_facility_scene_test.rs` 的 `real_facility_art_loads_and_matches_catalog`）。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support;

fn pack_ready() -> bool {
    test_support::input("FD2_ASSET_PACK", "portraits").is_some()
}

#[test]
fn facility_portrait_source_adapter_matches_original_frames() {
    if !pack_ready() {
        return;
    }
    for speaker in [129, 131] {
        let frames = load_native_separated_portrait(speaker).expect("original typed source");
        assert!(native_facility_portrait_frames_match(speaker, &frames), "original typed source differs {speaker}");
        let offset = campaign::native_facility_portrait_offset(speaker);
        assert_eq!(offset, if speaker == 129 { 0x6ab } else { 0x576 }, "original facility position differs {speaker}");
    }
    // 不認得的講者與幀數不是四的來源一律不符。
    let frames = load_native_separated_portrait(129).unwrap();
    assert!(!native_facility_portrait_frames_match(128, &frames));
    assert!(!native_facility_portrait_frames_match(131, &frames));
    assert!(!native_facility_portrait_frames_match(129, &frames[..3]));
}

fn portrait_set(speaker: i64) -> ModernStoryPortraitSet {
    ModernStoryPortraitSet {
        portraits: BTreeMap::from([(
            speaker,
            ModernStoryPortraitFrame {
                image: Some(Arc::new(Picture::new_image(80, 80))),
                hd_image: Some(Arc::new(Picture::new_image(480, 480))),
            },
        )]),
        ..Default::default()
    }
}

/// 頭像隨 HD 美術（F2），不隨 HD 介面（F11）：兩種介面模式結果相同，沒有美術就不補。
#[test]
fn facility_portrait_follows_art_and_only_complete_visible_sources() {
    if !pack_ready() {
        return;
    }
    for speaker in [129, 131] {
        let sources = load_native_separated_portrait(speaker).unwrap();
        let offset = if speaker == 129 { 0x6ab } else { 0x576 };
        let set = portrait_set(speaker);
        for (mouth, source) in sources.iter().enumerate() {
            let mut frame = vec![73u8; 64000];
            source.blit_at_offset(&mut frame, 320, offset).unwrap();
            let before = frame.clone();
            for mode in ["original", "hd"] {
                let mut game = Game {
                    modern_story_portraits: Some(set.clone()),
                    interface_mode: mode.into(),
                    ..Default::default()
                };
                assert!(
                    game.append_modern_hd_facility_portrait_for(&frame, speaker, &sources)
                        && game.modern_hd_panel_portraits.len() == 1,
                    "visible source missing {speaker} {mouth} {mode}"
                );
                let (x, y) = (offset % 320, offset / 320);
                let overlay = &game.modern_hd_panel_portraits[0];
                assert_eq!(overlay.portrait.as_ref(), Some(&set.portraits[&speaker]), "source changed");
                assert_eq!(overlay.rect, rect(x * 2, y * 2, (x + 80) * 2, (y + 80) * 2));
                assert_eq!(overlay.clip, overlay.rect);
                assert!(!overlay.mirror_x);
                game.modern_story_portraits = None;
                game.modern_hd_panel_portraits.clear();
                assert!(
                    !game.append_modern_hd_facility_portrait_for(&frame, speaker, &sources)
                        && game.modern_hd_panel_portraits.is_empty(),
                    "portrait followed UI instead of art"
                );
            }
            assert_eq!(frame, before, "overlay changed indexed source");
        }
        let mut frame = vec![0u8; 64000];
        sources[0].blit_at_offset(&mut frame, 320, offset).unwrap();
        for fault in [
            "covered",
            "partial-frame",
            "source-pixels",
            "source-size",
            "source-count",
            "missing-portrait",
            "missing-hd",
            "hd-size",
            "job",
            "unknown",
        ] {
            let mut pixels = frame.clone();
            let mut originals = sources.clone();
            let mut portraits = set.portraits.clone();
            let mut id = speaker;
            let mut job = None;
            match fault {
                "covered" => pixels[offset as usize + 10 * 320 + 10] ^= 1,
                "partial-frame" => pixels.truncate(1),
                "source-pixels" => originals[3].pixels[0] ^= 1,
                "source-size" => originals[0].width -= 1,
                "source-count" => originals.truncate(1),
                "missing-portrait" => {
                    portraits.remove(&speaker);
                }
                "missing-hd" => portraits.get_mut(&speaker).unwrap().hd_image = None,
                "hd-size" => portraits.get_mut(&speaker).unwrap().hd_image = Some(Arc::new(Picture::new_image(80, 80))),
                "job" => job = Some(NativeClassUIJob::default()),
                _ => id = 128,
            }
            let mut game = Game {
                modern_story_portraits: Some(ModernStoryPortraitSet { portraits, ..Default::default() }),
                native_class_ui_job: job,
                ..Default::default()
            };
            assert!(
                !game.append_modern_hd_facility_portrait_for(&pixels, id, &originals)
                    && game.modern_hd_panel_portraits.is_empty(),
                "unsafe source published {speaker} {fault}"
            );
        }
    }
}

/// `appendModernHDFacilityPortrait` 依擁有者與模式選來源：旅館用旅館的頭像、教會用共用素材；不是設施或沒進模式就不補。
#[test]
fn facility_portrait_append_selects_owner_source() {
    if !pack_ready() {
        return;
    }
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let hotel = load_native_hotel_ui_assets(Some(&shared)).expect("loadNativeHotelUIAssets").unwrap();
    let draw = |owner: &str, mode: bool| {
        let (speaker, source) = if owner == "hotel" { (129, &hotel.portraits) } else { (131, &shared.portraits) };
        let offset = campaign::native_facility_portrait_offset(speaker) as usize;
        let mut frame = vec![73u8; 64000];
        source[0].blit_at_offset(&mut frame, 320, offset as i64).unwrap();
        let mut portraits = portrait_set(129).portraits;
        portraits.extend(portrait_set(131).portraits);
        let mut game = Game {
            modern_story_portraits: Some(ModernStoryPortraitSet { portraits, ..Default::default() }),
            native_class_ui: Some(shared.clone()),
            native_hotel_ui: Some(hotel.clone()),
            native_hotel_mode: if mode { "menu".into() } else { String::new() },
            church_mode: if mode { "menu".into() } else { String::new() },
            camp: Some(campaign::new_runner(&campaign::Campaign {
                start: owner.into(),
                nodes: BTreeMap::from([(
                    owner.to_string(),
                    campaign::Node { r#type: owner.into(), ..Default::default() },
                )]),
                ..Default::default()
            })),
            ..Default::default()
        };
        game.append_modern_hd_facility_portrait(&frame);
        game.modern_hd_panel_portraits.len()
    };
    assert_eq!((draw("hotel", true), draw("church", true)), (1, 1));
    assert_eq!((draw("hotel", false), draw("church", false)), (0, 0));
    assert_eq!(draw("shop", true), 0);
    // 沒有 `camp` 的遊戲什麼都不補。
    let mut idle = Game::default();
    idle.append_modern_hd_facility_portrait(&[0; 64000]);
    assert!(idle.modern_hd_panel_portraits.is_empty());
}
