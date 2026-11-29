//! 對應 Go `modern_hd_facility_portrait_test.go` 的 `TestModernHDFacilityScenePairAndMarkerMask`，加上酒店的
//! HD 場景呈現（`drawModernHDFacilityFrame` → `drawModernHDStableFacilityScene`）。
//!
//! 教會：Rust 還沒有 `composeNativeChurchMenuFrame`（教會主選單畫格），標記通道改用同為教會場景底圖的
//! `compose_native_church_source_frame`；來源核對（`modern_stable_facility_source`）照 Go。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support;

/// Go 測試的合成配對：每個場景是純色，頭像是場景在 `offset` 的 480×480 裁切。
fn pair_set() -> ModernStoryPortraitSet {
    let mut set = ModernStoryPortraitSet::default();
    for (resource, speaker, offset) in [(13, 129, 0x6ab), (14, 131, 0x576)] {
        let scene = flat_picture(1920, 1200, [resource as u8, 79, 143]);
        let (x, y) = (offset % 320 * 6, offset / 320 * 6);
        let head = Arc::new(crop_picture(&scene, x, y, 480, 480));
        set.facility_scenes.insert(resource, Arc::new(ModernFacilityScene { image: scene, ..Default::default() }));
        set.portraits.insert(
            speaker,
            ModernStoryPortraitFrame { image: Some(Arc::new(Picture::new_image(80, 80))), hd_image: Some(head) },
        );
    }
    set
}

fn owner_runner(owner: &str) -> campaign::Runner {
    campaign::new_runner(&campaign::Campaign {
        start: owner.into(),
        nodes: BTreeMap::from([(owner.to_string(), campaign::Node { r#type: owner.into(), ..Default::default() })]),
        ..Default::default()
    })
}

fn facility_game(owner: &str, set: ModernStoryPortraitSet) -> Option<Game> {
    test_support::input("FD2_ASSET_PACK", "ui/fdother_010_town_label/resource.json")?;
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let hotel = load_native_hotel_ui_assets(Some(&shared)).expect("loadNativeHotelUIAssets").unwrap();
    Some(Game {
        native_class_ui: Some(shared),
        native_hotel_ui: Some(hotel),
        modern_story_portraits: Some(set),
        native_hotel_mode: "menu".into(),
        church_mode: "menu".into(),
        native_church_text_index: 586,
        camp: Some(owner_runner(owner)),
        ..Default::default()
    })
}

fn pair_set_validated() -> ModernStoryPortraitSet {
    let mut set = pair_set();
    validate_modern_facility_portrait_scene_pairs(&mut set).unwrap();
    set
}

#[test]
fn scene_pair_validation_records_identities_and_rejects_bad_crops() {
    let mut set = pair_set();
    validate_modern_facility_portrait_scene_pairs(&mut set).unwrap();
    for (resource, speaker) in [(13, 129), (14, 131)] {
        let scene = &set.facility_scenes[&resource];
        assert_eq!(scene.paired_portrait, Some(speaker));
        assert!(Arc::ptr_eq(scene.paired_scene_image.as_ref().unwrap(), &scene.image));
        assert!(Arc::ptr_eq(
            scene.paired_head_image.as_ref().unwrap(),
            set.portraits[&speaker].hd_image.as_ref().unwrap()
        ));
    }
    // 舊清冊：沒有場景也沒有頭像，不需要新美術。
    validate_modern_facility_portrait_scene_pairs(&mut ModernStoryPortraitSet::default()).unwrap();
    for fault in ["missing-scene", "missing-head", "shape", "crop", "scene-shape", "translucent"] {
        let mut bad = ModernStoryPortraitSet {
            facility_scenes: BTreeMap::from([(13, pair_set().facility_scenes[&13].clone())]),
            portraits: BTreeMap::from([(129, pair_set().portraits[&129].clone())]),
            ..Default::default()
        };
        match fault {
            "missing-scene" => {
                bad.facility_scenes.clear();
            }
            "missing-head" => {
                bad.portraits.clear();
            }
            "shape" => bad.portraits.get_mut(&129).unwrap().hd_image = Some(Arc::new(Picture::new_image(80, 80))),
            "scene-shape" => {
                Arc::make_mut(bad.facility_scenes.get_mut(&13).unwrap()).image = flat_picture(1920, 1199, [13, 79, 143])
            }
            "crop" => {
                let mut head = (**bad.portraits[&129].hd_image.as_ref().unwrap()).clone();
                let last = head.pix.len() - 4;
                head.pix[last..].copy_from_slice(&[255, 0, 0, 255]);
                bad.portraits.get_mut(&129).unwrap().hd_image = Some(Arc::new(head));
            }
            _ => {
                // 場景與頭像一致但不是完全不透明。
                let mut scene = (*bad.facility_scenes[&13].image).clone();
                let (x, y) = (0x6ab % 320 * 6, 0x6ab / 320 * 6);
                let at = ((y * 1920 + x) * 4) as usize;
                scene.pix[at..at + 4].copy_from_slice(&[1, 1, 1, 254]);
                let head = crop_picture(&scene, x, y, 480, 480);
                Arc::make_mut(bad.facility_scenes.get_mut(&13).unwrap()).image = Arc::new(scene);
                bad.portraits.get_mut(&129).unwrap().hd_image = Some(Arc::new(head));
            }
        }
        assert!(validate_modern_facility_portrait_scene_pairs(&mut bad).is_err(), "invalid pair published: {fault}");
        assert!(bad.facility_scenes.values().all(|scene| scene.paired_portrait.is_none()), "{fault}");
    }
}

#[test]
fn stable_facility_source_and_marker_masks() {
    let set = pair_set_validated();
    for owner in ["hotel", "church"] {
        let Some(mut game) = facility_game(owner, set.clone()) else { return };
        let speaker = if owner == "hotel" { 129 } else { 131 };
        let mut compose: Box<dyn FnMut(&mut Game) -> (Vec<u8>, bool)> = if owner == "hotel" {
            Box::new(|g: &mut Game| g.compose_native_hotel_frame(0))
        } else {
            Box::new(|g: &mut Game| g.compose_native_church_source_frame())
        };
        let (before, ok) = compose(&mut game);
        assert!(ok, "native source missing {owner}");
        let source = game.modern_stable_facility_source().unwrap_or_else(|| panic!("proved pair unavailable {owner}"));
        assert_eq!((source.speaker, source.resource), (speaker, if owner == "hotel" { 13 } else { 14 }));
        game.native_shop_ui_job = Some(NativeClassUIJob::default());
        assert!(game.modern_stable_facility_source().is_none(), "foreign active job admitted {owner}");
        game.native_shop_ui_job = None;
        let (class_background, hotel_background) = (
            game.native_class_ui.as_ref().unwrap().background.clone(),
            game.native_hotel_ui.as_ref().unwrap().assets.as_ref().unwrap().background.clone(),
        );
        let (a, ok_a) = game.compose_modern_facility_marker(&source, 0, &mut *compose);
        let (b, ok_b) = game.compose_modern_facility_marker(&source, 255, &mut *compose);
        assert!(ok_a && ok_b, "{owner}");
        assert!(
            game.native_class_ui.as_ref().unwrap().background == class_background
                && game.native_hotel_ui.as_ref().unwrap().assets.as_ref().unwrap().background == hotel_background,
            "marker source leaked {owner}"
        );
        let offset = campaign::native_facility_portrait_offset(speaker) as usize;
        for y in 0..80 {
            for x in 0..80 {
                let i = offset + y * 320 + x;
                assert_ne!(a[i], b[i], "native face masked HD full scene {owner} {x} {y}");
            }
        }
        for y in 112..198 {
            for x in 5..315 {
                assert_eq!(a[y * 320 + x], b[y * 320 + x], "native dialogue writer lost {owner} {x} {y}");
            }
        }
        assert_ne!(a[0], b[0], "untouched background became foreground {owner}");
        // A later UI write remains opaque even if it equals the zero marker.
        let mut covered = |g: &mut Game| {
            let (mut f, ok) = compose(g);
            if ok {
                f[offset + 10 * 320 + 10] = 0;
            }
            (f, ok)
        };
        let (c, _) = game.compose_modern_facility_marker(&source, 0, &mut covered);
        let (d, _) = game.compose_modern_facility_marker(&source, 255, &mut covered);
        assert!(
            c[offset + 10 * 320 + 10] == 0 && d[offset + 10 * 320 + 10] == 0,
            "later foreground write was removed {owner}"
        );
        let (after, ok) = compose(&mut game);
        assert!(ok && before == after, "marker passes changed original frame {owner}");
        if owner == "hotel" {
            game.native_hotel_ui.as_mut().unwrap().assets.as_mut().unwrap().background[0] ^= 1;
        } else {
            game.native_class_ui.as_mut().unwrap().background[0] ^= 1;
        }
        assert!(game.modern_stable_facility_source().is_none(), "changed original source reused HD scene {owner}");
    }
}

/// 來源核對的其他拒收條件：模式、擁有者、頭像、場景配對記錄。
#[test]
fn stable_facility_source_rejects_unproved_states() {
    let set = pair_set_validated();
    for owner in ["hotel", "church"] {
        let Some(game) = facility_game(owner, set.clone()) else { return };
        assert!(game.modern_stable_facility_source().is_some(), "{owner}");
        for fault in [
            "no-theme",
            "no-ui",
            "no-camp",
            "class-job",
            "church-job",
            "mode",
            "owner",
            "portrait",
            "no-scene",
            "unpaired",
            "swapped-scene",
            "swapped-head",
            "missing-portrait",
        ] {
            let mut broken = facility_game(owner, set.clone()).unwrap();
            let theme = |g: &mut Game| {
                g.modern_story_portraits
                    .as_mut()
                    .unwrap()
                    .facility_scenes
                    .get_mut(&if owner == "hotel" { 13 } else { 14 })
                    .unwrap()
                    .clone()
            };
            match fault {
                "no-theme" => broken.modern_story_portraits = None,
                "no-ui" => broken.native_class_ui = None,
                "no-camp" => broken.camp = None,
                "class-job" => broken.native_class_ui_job = Some(NativeClassUIJob::default()),
                "church-job" => broken.native_church_ui_job = Some(NativeChurchUIJob::default()),
                "mode" => {
                    broken.native_hotel_mode.clear();
                    broken.church_mode.clear();
                }
                "owner" => broken.camp = Some(owner_runner("shop")),
                "portrait" => {
                    // 教會：目前頭像不是四幀之一。旅館：旅館的四幀被換掉。
                    if owner == "church" {
                        broken.native_class_ui.as_mut().unwrap().portrait.pixels[0] ^= 1;
                    } else {
                        broken.native_hotel_ui.as_mut().unwrap().portraits[3].pixels[0] ^= 1;
                    }
                }
                "no-scene" => {
                    broken.modern_story_portraits.as_mut().unwrap().facility_scenes.clear();
                }
                "unpaired" => {
                    let scene = theme(&mut broken);
                    let mut scene = (*scene).clone();
                    scene.paired_portrait = None;
                    broken
                        .modern_story_portraits
                        .as_mut()
                        .unwrap()
                        .facility_scenes
                        .insert(if owner == "hotel" { 13 } else { 14 }, Arc::new(scene));
                }
                "swapped-scene" => {
                    // 場景影像被換成另一個 `Arc`（內容相同）：配對記錄指向舊的。
                    let resource = if owner == "hotel" { 13 } else { 14 };
                    let scene = Arc::make_mut(
                        broken.modern_story_portraits.as_mut().unwrap().facility_scenes.get_mut(&resource).unwrap(),
                    );
                    scene.image = Arc::new((*scene.image).clone());
                }
                "swapped-head" => {
                    let speaker = if owner == "hotel" { 129 } else { 131 };
                    let portrait = broken.modern_story_portraits.as_mut().unwrap().portraits.get_mut(&speaker).unwrap();
                    portrait.hd_image = Some(Arc::new((**portrait.hd_image.as_ref().unwrap()).clone()));
                }
                _ => {
                    broken.modern_story_portraits.as_mut().unwrap().portraits.clear();
                }
            }
            assert!(broken.modern_stable_facility_source().is_none(), "{owner}: admitted {fault}");
        }
    }
}

/// 酒店畫面：配對場景在時 HD 場景當底、原生前景留在上面，頭像用靜態 HD 頭像；沒有配對場景時整張原版。
#[test]
fn hotel_draws_paired_scene_with_native_foreground_and_hd_portrait() {
    let set = pair_set_validated();
    let Some(mut game) = facility_game("hotel", set.clone()) else { return };
    let mut screen = Picture::new_image(640, 400);
    assert!(game.draw_native_hotel(&mut screen));
    let (frame, ok) = game.compose_native_hotel_frame(0);
    assert!(ok);
    let overlay = game.modern_hd_scene.as_ref().expect("HD scene");
    assert_eq!(overlay.source, rect(0, 0, 1920, 1200));
    assert!(overlay.cursor.is_none() && overlay.success.is_none() && overlay.departure.is_none());
    assert!(Arc::ptr_eq(overlay.scene.as_ref().unwrap(), &set.facility_scenes[&13]));
    // 頭像區沒有原生寫入，HD 場景透出；下方對話框區是原生前景。
    let offset = campaign::native_facility_portrait_offset(129);
    let (px, py) = (offset % 320 * 2, offset / 320 * 2);
    let alpha = |x: i64, y: i64| screen.pix[((y * 640 + x) * 4 + 3) as usize];
    assert_eq!(alpha(px + 20, py + 20), 0);
    assert_eq!(alpha(100, 2 * 150), 255);
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    let c = palette[usize::from(frame[150 * 320 + 50])];
    assert_eq!(screen.pix[(((2 * 150) * 640 + 100) * 4) as usize..][..4], [c.r, c.g, c.b, 255]);
    // 完整可見的原生頭像換成靜態 HD 頭像。
    assert_eq!(game.modern_hd_panel_portraits.len(), 1);
    let overlay = &game.modern_hd_panel_portraits[0];
    assert_eq!((overlay.rect, overlay.clip), (rect(px, py, px + 160, py + 160), rect(px, py, px + 160, py + 160)));
    let layers = game.window_layers();
    assert_eq!(layers.len(), 2);
    assert_eq!((layers[0].band, layers[0].rect), (WindowLayerBand::BelowGame, rect(0, 0, 640, 400)));
    assert_eq!(
        (layers[1].band, layers[1].rect, layers[1].source),
        (WindowLayerBand::AboveGame, rect(px, py, px + 160, py + 160), None)
    );
    assert!(Arc::ptr_eq(&layers[1].image, set.portraits[&129].hd_image.as_ref().unwrap()));

    // 沒有 13 號場景（舊圖包）：整張原版畫面，沒有 HD 疊層。
    let mut legacy = set.clone();
    legacy.facility_scenes.remove(&13);
    legacy.portraits.remove(&129);
    game.modern_story_portraits = Some(legacy);
    game.modern_hd_scene = None;
    game.modern_hd_panel_portraits.clear();
    let mut native = Picture::new_image(640, 400);
    assert!(game.draw_native_hotel(&mut native));
    let mut want = Picture::new_image(640, 400);
    game.present_native_class_frame(&mut want, &frame);
    assert_eq!(native, want);
    assert!(
        game.modern_hd_scene.is_none() && game.modern_hd_panel_portraits.is_empty() && game.window_layers().is_empty()
    );

    // 沒有 HD 美術：同上。
    game.modern_story_portraits = None;
    let mut native = Picture::new_image(640, 400);
    assert!(game.draw_native_hotel(&mut native));
    assert_eq!(native, want);
    assert!(!game.has_facility_scene_layers());
}
