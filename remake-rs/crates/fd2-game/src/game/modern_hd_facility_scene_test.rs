//! 對應 Go `modern_hd_facility_scene_test.go`。
//!
//! 已移植：`TestModernHDFacilityRejectsCorruptGroups`（單項與群組的拒收，改用合成純色圖與真正的清冊載入器）、
//! `TestModernHDTownIndependentStylesAndRawCursor` 的原版介面（F2 開、F11 關）部分（遊戲不建立 HD 文字）。
//!
//! 未移植（依賴 HD 文字層 `modernHDText`／`modernHDInterfaceEnabled`，#330 下一片）：同一個測試的 HD 介面部分
//! （城鎮文字 run 的位置與偏移、換美術不改文字）、`facilityHDProbe` 與 `TestModernHDFacilityRuntimeGPU`（要 Ebiten GPU）。
//!
//! Rust 新增：`window_layers` 的圖層數、頻帶與邏輯矩形對照 Go 的 `GeoM`（`Scale(1/3)`＋`Translate`）；
//! `presentModernFacilityFrame` 只保留遮罩內原生像素；商店畫面與成功演出遮罩。

use std::path::PathBuf;

use serde_json::json;

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::{self, temp_dir};

/// Go 的 `GeoM.Scale(1/3)`＋`Translate(dest)` 把 HD 像素範圍換成邏輯範圍：以畫布的 `GeoM` 算兩個角。
fn go_geo_rect(source: Rectangle, dest: (f64, f64)) -> Rectangle {
    let mut geo = GeoM::default();
    geo.scale(1.0 / 3.0, 1.0 / 3.0);
    geo.translate(dest.0, dest.1);
    let apply = |x: i64, y: i64| {
        (
            (geo.element(0, 0) * x as f64 + geo.element(0, 1) * y as f64 + geo.element(0, 2)).round() as i64,
            (geo.element(1, 0) * x as f64 + geo.element(1, 1) * y as f64 + geo.element(1, 2)).round() as i64,
        )
    };
    let (x0, y0) = apply(source.min.x, source.min.y);
    let (x1, y1) = apply(source.max.x, source.max.y);
    rect(x0, y0, x1, y1)
}

#[test]
fn facility_scene_loader_rejects_every_corrupt_asset() {
    let dir = temp_dir("facility-scene-faults");
    let sha = write_file(&dir, "scene.png", &flat_png(1920, 1200, [30, 90, 150]));
    let valid = scene_asset(11, "scene.png", &sha);
    let mut accepted = ModernStoryPortraitSet::default();
    load_modern_facility_scene(&mut accepted, &valid, &dir).unwrap();
    assert!(accepted.has_hd);
    let scene = &accepted.facility_scenes[&11];
    assert_eq!((scene.file.as_str(), scene.sha256.as_str()), ("scene.png", sha.as_str()));
    assert_eq!((scene.image.width, scene.image.height), (1920, 1200));

    for fault in
        ["hash", "geometry", "source", "metadata", "path", "contract", "duplicate", "alpha", "png-size", "status"]
    {
        let mut a = valid.clone();
        let mut root = dir.clone();
        let mut target = ModernStoryPortraitSet::default();
        match fault {
            "hash" => a.sha256 = "bad".into(),
            "geometry" => a.height -= 1,
            // Go 把 `SourceResource` 改成 13，但沿用 11 的原版中繼資料雜湊。
            "source" => a.source_resource = 13,
            "metadata" => a.source_metadata_sha256 = "bad".into(),
            "path" => a.file = format!("../{}", a.file),
            "contract" => a.consumer_contract = "guessed".into(),
            "status" => a.status = "draft".into(),
            "duplicate" => {
                target.facility_scenes.insert(a.source_resource, Arc::new(ModernFacilityScene::default()));
            }
            "alpha" => {
                root = temp_dir("facility-scene-alpha");
                let mut pixels = [30, 90, 150, 255].repeat(1920 * 1200);
                pixels[3] = 254;
                a.sha256 = write_file(&root, &a.file, &encode_png(1920, 1200, &pixels));
            }
            "png-size" => {
                // 清冊宣告 1920×1200，檔案實際是 1920×1199。
                root = temp_dir("facility-scene-size");
                a.sha256 = write_file(&root, &a.file, &flat_png(1920, 1199, [30, 90, 150]));
            }
            _ => unreachable!(),
        }
        let before = target.clone();
        assert!(load_modern_facility_scene(&mut target, &a, &root).is_err(), "accepted {fault}");
        assert_eq!(target, before, "{fault} 改動了集合");
    }
}

#[test]
fn facility_catalog_group_is_all_or_nothing() {
    let dir = temp_dir("facility-scene-group");
    let sha = write_file(&dir, "scene.png", &flat_png(1920, 1200, [30, 90, 150]));
    let entry = |resource| scene_entry(resource, "scene.png", &sha);
    let six: Vec<_> = [11, 61, 62, 12, 29, 63].into_iter().map(entry).collect();
    let load = |assets: &[serde_json::Value], set: &mut ModernStoryPortraitSet| {
        let catalog = write_catalog(&dir, assets);
        set.load_facility_art(&catalog, &dir)
    };

    // 沒有設施項目的舊清冊照常載入，不宣稱 HD。
    let mut set = ModernStoryPortraitSet::default();
    load(&[json!({"role": "battle_hud_panel"})], &mut set).unwrap();
    assert!(set.facility_scenes.is_empty() && set.facility_success.is_empty() && !set.has_hd);

    // 完整的六個場景，無關的角色項目被略過。
    let mut with_other = six.clone();
    with_other.insert(2, json!({"role": "battle_hud_panel", "width": "not even a number"}));
    load(&with_other, &mut set).unwrap();
    assert!(set.has_hd);
    assert_eq!(set.facility_scenes.keys().copied().collect::<Vec<_>>(), vec![11, 12, 29, 61, 62, 63]);
    assert!(!has_paired_scene(&set));

    // 缺一個、重複一個、單項損壞：整組拒收，集合不變。
    let mut missing = six.clone();
    missing.pop();
    let mut duplicate = six.clone();
    duplicate.push(entry(11));
    let mut corrupt = six.clone();
    corrupt[3]["sha256"] = json!("bad");
    for (label, assets) in [("partial", missing), ("duplicate", duplicate), ("corrupt", corrupt)] {
        let mut fresh = ModernStoryPortraitSet::default();
        let before = fresh.clone();
        assert!(load(&assets, &mut fresh).is_err(), "{label} group published");
        assert_eq!(fresh, before, "{label} group left partial state");
    }
}

fn has_paired_scene(set: &ModernStoryPortraitSet) -> bool {
    set.facility_scenes.values().any(|scene| scene.paired_portrait.is_some())
}

/// 酒店（13）與教會（14）的場景要有同一張圖的頭像裁切才成對：頭像是場景左上 `offset` 起的 480×480。
#[test]
fn paired_facility_scenes_load_only_with_exact_portrait_crops() {
    let dir = temp_dir("facility-scene-pairs");
    let sha = write_file(&dir, "scene.png", &flat_png(1920, 1200, [30, 90, 150]));
    let mut entries: Vec<_> =
        [11, 61, 62, 12, 29, 63, 13, 14].into_iter().map(|r| scene_entry(r, "scene.png", &sha)).collect();
    let catalog = write_catalog(&dir, &entries);
    let portrait = |color: [u8; 3]| ModernStoryPortraitFrame {
        image: Some(flat_picture(80, 80, color)),
        hd_image: Some(flat_picture(480, 480, color)),
    };
    let mut set = ModernStoryPortraitSet {
        portraits: BTreeMap::from([(129, portrait([30, 90, 150])), (131, portrait([30, 90, 150]))]),
        ..Default::default()
    };
    set.load_facility_art(&catalog, &dir).unwrap();
    assert_eq!(set.facility_scenes.len(), 8);
    for (resource, speaker) in [(13, 129), (14, 131)] {
        let scene = &set.facility_scenes[&resource];
        assert_eq!(scene.paired_portrait, Some(speaker));
        assert!(Arc::ptr_eq(scene.paired_scene_image.as_ref().unwrap(), &scene.image));
        assert!(Arc::ptr_eq(
            scene.paired_head_image.as_ref().unwrap(),
            set.portraits[&speaker].hd_image.as_ref().unwrap()
        ));
    }

    // 頭像與場景裁切差一個顏色：整組拒收。
    let mut bad = set.clone();
    bad.facility_scenes.clear();
    bad.portraits.insert(129, portrait([31, 90, 150]));
    let before = bad.clone();
    assert!(bad.load_facility_art(&catalog, &dir).is_err());
    assert_eq!(bad, before);
    // 場景在、頭像不在，或反過來。
    let mut lonely = ModernStoryPortraitSet::default();
    assert!(lonely.load_facility_art(&catalog, &dir).is_err());
    entries.truncate(6);
    let legacy = write_catalog(&dir, &entries);
    let mut with_portraits = ModernStoryPortraitSet { portraits: set.portraits.clone(), ..Default::default() };
    assert!(with_portraits.load_facility_art(&legacy, &dir).is_err(), "頭像在但場景不在");
}

#[test]
fn present_modern_facility_frame_keeps_only_masked_native_pixels() {
    let mut palette: ColorPalette =
        (0..256).map(|i| ColorRgba { r: i as u8, g: 255 - i as u8, b: 7, a: 255 }).collect();
    palette[3] = ColorRgba { r: 1, g: 2, b: 3, a: 255 };
    let frame: Vec<u8> = (0..64000).map(|i| (i % 251) as u8).collect();
    let mask: Vec<u8> = (0..64000).map(|i| if (i % 320 + i / 320) % 3 == 0 { 255 } else { 0 }).collect();
    let overlay = ModernFacilitySceneOverlay {
        scene: Some(facility_scene([5, 5, 5])),
        source: rect(0, 0, 1920, 1200),
        ..Default::default()
    };
    let mut game = Game::default();
    let mut screen = Picture::new_image(640, 400);
    screen.fill(ColorRgba { r: 9, g: 9, b: 9, a: 255 });
    assert!(game.present_modern_facility_frame(&mut screen, &frame, &mask, &palette, Some(overlay.clone())));
    assert!(game.modern_hd_scene.as_ref().is_some_and(|o| o.scene.is_some()));
    for y in 0..400 {
        for x in 0..640 {
            let index = (y / 2 * 320 + x / 2) as usize;
            let at = ((y * 640 + x) * 4) as usize;
            let want = if mask[index] == 0 {
                [0, 0, 0, 0]
            } else {
                let c = palette[usize::from(frame[index])];
                [c.r, c.g, c.b, 255]
            };
            assert_eq!(screen.pix[at..at + 4], want, "({x},{y})");
        }
    }

    // 輸入不合格時回 false，畫面與 `modern_hd_scene` 都不動。
    for fault in ["no-overlay", "frame", "mask", "palette"] {
        let mut game = Game::default();
        let mut screen = Picture::new_image(640, 400);
        screen.fill(ColorRgba { r: 9, g: 9, b: 9, a: 255 });
        let before = screen.clone();
        let (frame, mask, palette, overlay) = match fault {
            "no-overlay" => (&frame[..], &mask[..], &palette, None),
            "frame" => (&frame[..63999], &mask[..], &palette, Some(overlay.clone())),
            "mask" => (&frame[..], &mask[..63999], &palette, Some(overlay.clone())),
            _ => (&frame[..], &mask[..], &Vec::new(), Some(overlay.clone())),
        };
        assert!(!game.present_modern_facility_frame(&mut screen, frame, mask, palette, overlay), "{fault}");
        assert_eq!(screen, before, "{fault}");
        assert!(game.modern_hd_scene.is_none(), "{fault}");
    }
}

fn town_art_set() -> ModernStoryPortraitSet {
    let mut set = facility_set([20, 60, 100]);
    set.map_sprites_hd.insert(50, (0..4).map(|_| Some(cursor_sprite())).collect());
    set
}

/// Go `TestModernHDTownIndependentStylesAndRawCursor` 的原版介面部分：場景跟美術（F2）走，原生畫格與隊伍不被動到。
#[test]
fn town_scene_follows_art_and_keeps_native_assets() {
    let Some(mut game) = town_game(2, None, 50) else { return };
    let set = town_art_set();
    let (legacy, ok) = game.compose_native_town_frame();
    assert!(ok, "native town unavailable");
    let before = format!("{:?}", game.party_roster);
    for art in [false, true] {
        game.modern_story_portraits = art.then(|| set.clone());
        game.modern_hd_scene = None;
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_town(&mut screen), "town draw failed art={art}");
        assert_eq!(game.modern_hd_scene.is_some(), art, "town scenery followed the interface");
        assert!(game.modern_hd_text.is_none(), "原版介面不建立 HD 文字");
        let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
        if art {
            let cursor = game.modern_hd_scene.as_ref().unwrap().cursor.expect("cursor");
            assert_eq!(
                (cursor.group, cursor.frame, cursor.rect.min),
                (50, 1, Point { x: 84, y: 888 }),
                "cursor ignored raw first-party key or viewport: {cursor:?}"
            );
            // 畫面只剩原生前景像素，其餘透明；前景像素就是原生畫格的調色盤色。
            let (frame, ok) = game.compose_native_town_frame_layers(None, false);
            assert!(ok);
            let mut opaque = 0;
            for y in 0..400 {
                for x in 0..640 {
                    let at = ((y * 640 + x) * 4) as usize;
                    let px = &screen.pix[at..at + 4];
                    if px[3] == 0 {
                        assert_eq!(px, [0, 0, 0, 0]);
                        continue;
                    }
                    let c = palette[usize::from(frame[(y / 2 * 320 + x / 2) as usize])];
                    assert_eq!(px, [c.r, c.g, c.b, 255], "({x},{y})");
                    opaque += 1;
                }
            }
            assert!(opaque > 0 && opaque < 640 * 400, "遮罩不是前景：{opaque}");
            // 視埠內的背景要透明，HD 場景才透得出來；視埠外的邊框是原生前景。
            let transparent = screen.pix.as_chunks::<4>().0.iter().filter(|px| px[3] == 0).count();
            assert!(transparent > 640 * 400 / 2, "背景沒有透明：{transparent}");

            // 圖層：場景在 (8,8) 起的 624×384（來源 1872×1152），游標在第 (14,148) 原生像素。
            let layers = game.window_layers();
            assert_eq!(layers.len(), 2);
            assert!(layers.iter().all(|l| l.band == WindowLayerBand::BelowGame && l.brightness == 1.0));
            let source = rect(0, 0, 312 * 6, 192 * 6);
            assert_eq!(layers[0].rect, go_geo_rect(source, (8.0, 8.0)));
            assert_eq!(layers[0].rect, rect(8, 8, 632, 392));
            assert_eq!(layers[0].source, Some(source));
            assert!(Arc::ptr_eq(&layers[0].image, &set.facility_scenes[&62].image));
            assert!(Arc::ptr_eq(&layers[1].image, set.map_sprites_hd[&50][1].as_ref().unwrap()));
            assert_eq!(layers[1].source, None);
            assert_eq!(layers[1].rect, go_geo_rect(rect(0, 0, 144, 144), (28.0, 296.0)));
        } else {
            let (frame, ok) = game.compose_native_town_frame();
            assert!(ok);
            let mut want = Picture::new_image(640, 400);
            game.present_native_class_frame(&mut want, &frame);
            assert_eq!(screen, want, "沒有 HD 美術時是原版畫面");
            assert!(game.window_layers().is_empty());
        }
        let (after, ok) = game.compose_native_town_frame();
        assert!(ok && after == legacy, "display changed native assets/frame");
    }
    assert_eq!(format!("{:?}", game.party_roster), before, "display changed persistent party");
}

/// 游標素材不全時，城鎮 HD 場景失敗即關閉：照原版畫面，不留 HD 疊層。
#[test]
fn town_cursor_faults_fail_closed() {
    let Some(mut game) = town_game(2, Some(town_art_set()), 50) else { return };
    let variant = 2;
    assert!(game.prepare_modern_town_cursor(variant).unwrap().is_some());
    for fault in ["raw-key", "missing-record", "missing-hd", "geometry", "no-theme", "no-units"] {
        let mut broken = town_game(2, Some(town_art_set()), 50).unwrap();
        match fault {
            "raw-key" => broken.party_roster.get_mut(&7).unwrap().map_selector_key = 999,
            "missing-record" => {
                broken.party_roster.remove(&7);
            }
            "missing-hd" => {
                broken.modern_story_portraits.as_mut().unwrap().map_sprites_hd.remove(&50);
            }
            "geometry" => {
                broken
                    .modern_story_portraits
                    .as_mut()
                    .unwrap()
                    .map_sprites_hd
                    .insert(50, vec![None, Some(flat_picture(72, 72, [1, 2, 3]))]);
            }
            "no-theme" => broken.modern_story_portraits = None,
            _ => broken.native_class_ui.as_mut().unwrap().units = None,
        }
        assert!(broken.prepare_modern_town_cursor(variant).is_err(), "accepted {fault}");
        if fault == "no-theme" || fault == "no-units" {
            continue;
        }
        let mut screen = Picture::new_image(640, 400);
        let drawn = broken.draw_native_town(&mut screen);
        assert!(broken.modern_hd_scene.is_none(), "{fault}: 留下 HD 疊層");
        if matches!(fault, "raw-key" | "missing-record") {
            // 隊伍資料本身就讓原生城鎮畫格失敗（`snapshotNativeTownSource`），原版畫面也畫不出來。
            assert!(!drawn && !broken.compose_native_town_frame().1, "{fault}");
            continue;
        }
        assert!(drawn, "{fault}: 原版畫面也畫不出來");
        let (frame, _) = broken.compose_native_town_frame();
        let mut want = Picture::new_image(640, 400);
        broken.present_native_class_frame(&mut want, &frame);
        assert_eq!(screen, want, "{fault}");
    }
    // 沒有像素的來源群組：沒有游標、也不是錯誤。
    game.party_roster.get_mut(&7).unwrap().map_selector_key = 0;
    let none = (0..fdicon::NATIVE_SOURCE_GROUP_COUNT).find(|&g| !fdicon::native_source_group_has_pixels(g));
    if let Some(group) = none {
        game.party_roster.get_mut(&7).unwrap().map_selector_key = group;
        assert_eq!(game.prepare_modern_town_cursor(variant).unwrap(), None);
    }
}

#[test]
fn town_without_theme_scene_or_with_legacy_pack_draws_native() {
    let Some(mut game) = town_game(0, None, 50) else { return };
    let mut screen = Picture::new_image(640, 400);
    // 沒有主題：Go `drawModernHDTown` 回 false。
    assert!(!game.draw_modern_hd_town(&mut screen));
    // 主題沒有場景（舊圖包）：同樣回 false。
    game.modern_story_portraits = Some(ModernStoryPortraitSet::default());
    assert!(!game.draw_modern_hd_town(&mut screen));
    assert!(game.draw_native_town(&mut screen));
    assert!(game.modern_hd_scene.is_none());
    // 變體越界、節點不是城鎮：回 false。
    game.modern_story_portraits = Some(town_art_set());
    game.camp.as_mut().unwrap().c.as_mut().unwrap().nodes.get_mut("town").unwrap().native_town_variant = Some(3);
    assert!(!game.draw_modern_hd_town(&mut screen));
    game.camp.as_mut().unwrap().c.as_mut().unwrap().nodes.get_mut("town").unwrap().native_town_variant = None;
    assert!(!game.draw_modern_hd_town(&mut screen));
}

fn overlay_game(overlay: ModernFacilitySceneOverlay, set: ModernStoryPortraitSet) -> Game {
    Game { modern_story_portraits: Some(set), modern_hd_scene: Some(overlay), ..Default::default() }
}

#[test]
fn window_layers_scene_and_cursor_follow_go_geometry() {
    let mut set = town_art_set();
    let scene = set.facility_scenes[&11].clone();
    let sprite = set.map_sprites_hd[&50][1].clone().unwrap();
    set.has_hd = true;
    let town = |cursor: ModernTownCursor| ModernFacilitySceneOverlay {
        scene: Some(scene.clone()),
        source: rect(0, 0, 1872, 1152),
        dest: Point { x: 8, y: 8 },
        cursor: Some(cursor),
        ..Default::default()
    };
    let clip = rect(24, 24, 1896, 1176);
    // 完整可見的游標。
    let game =
        overlay_game(town(ModernTownCursor { group: 50, frame: 1, rect: rect(84, 888, 228, 1032), clip }), set.clone());
    let layers = game.window_layers();
    assert_eq!(layers.len(), 2);
    assert_eq!(layers[0].rect, rect(8, 8, 632, 392));
    assert_eq!(layers[0].source, Some(rect(0, 0, 1872, 1152)));
    assert!(Arc::ptr_eq(&layers[0].image, &scene.image));
    assert_eq!(layers[1].rect, rect(28, 296, 76, 344));
    assert_eq!(layers[1].source, None);
    assert!(Arc::ptr_eq(&layers[1].image, &sprite));
    // 游標被視埠右緣裁掉一半：取圖內的子範圍，位置不動（Go `visible.Min/3`）。
    let game = overlay_game(
        town(ModernTownCursor { group: 50, frame: 1, rect: rect(1800, 96, 1944, 240), clip }),
        set.clone(),
    );
    let layers = game.window_layers();
    assert_eq!(layers.len(), 2);
    assert_eq!(layers[1].source, Some(rect(0, 0, 96, 144)));
    assert_eq!(layers[1].rect, rect(600, 32, 632, 80));
    // 完全在視埠外，或群組、幀不存在：沒有游標圖層。
    for cursor in [
        ModernTownCursor { group: 50, frame: 1, rect: rect(1920, 96, 2064, 240), clip },
        ModernTownCursor { group: 51, frame: 1, rect: rect(84, 888, 228, 1032), clip },
        ModernTownCursor { group: 50, frame: 9, rect: rect(84, 888, 228, 1032), clip },
    ] {
        assert_eq!(overlay_game(town(cursor), set.clone()).window_layers().len(), 1);
    }
    // 商店、酒店、教會：整張 1920×1200 貼滿整個邏輯畫格。
    let whole =
        ModernFacilitySceneOverlay { scene: Some(scene.clone()), source: rect(0, 0, 1920, 1200), ..Default::default() };
    let layers = overlay_game(whole.clone(), set.clone()).window_layers();
    assert_eq!(layers.len(), 1);
    assert_eq!((layers[0].rect, layers[0].source), (rect(0, 0, 640, 400), None));
    assert_eq!(layers[0].band, WindowLayerBand::BelowGame);
    // 沒有疊層、沒有場景或沒有主題：沒有圖層，也不要求分層繪製。
    assert!(Game { modern_story_portraits: Some(set.clone()), ..Default::default() }.window_layers().is_empty());
    assert!(overlay_game(ModernFacilitySceneOverlay::default(), set.clone()).window_layers().is_empty());
    assert!(Game { modern_hd_scene: Some(whole), ..Default::default() }.window_layers().is_empty());
    assert!(Game { modern_story_portraits: Some(set.clone()), ..Default::default() }.has_facility_scene_layers());
    assert!(
        !Game { modern_story_portraits: Some(ModernStoryPortraitSet::default()), ..Default::default() }
            .has_facility_scene_layers()
    );
    assert!(!Game::default().has_facility_scene_layers());
}

#[test]
fn window_layers_success_patch_and_white_delta_are_precomposited_and_cached() {
    let set = facility_set([100, 150, 200]);
    let scene = set.facility_scenes[&12].clone();
    let patch_image = flat_picture(480, 480, [10, 20, 250]);
    let success = ModernHDOverlay {
        portrait: Some(ModernStoryPortraitFrame { image: None, hd_image: Some(patch_image.clone()) }),
        rect: rect(320, 240, 480, 400),
        ..Default::default()
    };
    let overlay = |white_delta| ModernFacilitySceneOverlay {
        scene: Some(scene.clone()),
        source: rect(0, 0, 1920, 1200),
        success: Some(success.clone()),
        white_delta,
        ..Default::default()
    };
    // 沒有加白：場景與補丁都直接用原圖。
    let layers = overlay_game(overlay(0), set.clone()).window_layers();
    assert_eq!(layers.len(), 2);
    assert!(Arc::ptr_eq(&layers[0].image, &scene.image) && Arc::ptr_eq(&layers[1].image, &patch_image));
    assert_eq!((layers[1].rect, layers[1].source), (rect(320, 240, 480, 400), None));
    // 加白 21/63：每個色版加 85 再夾到 255（Go `ColorM.Translate(d, d, d, 0)`，`d = 21/63`）。
    let game = overlay_game(overlay(21), set.clone());
    let layers = game.window_layers();
    assert_eq!(layers.len(), 2);
    assert_eq!(layers[0].image.pix[..4], [185, 235, 255, 255]);
    assert_eq!((layers[0].image.width, layers[0].image.height, layers[0].source), (1920, 1200, None));
    assert_eq!(layers[0].rect, rect(0, 0, 640, 400));
    assert_eq!(layers[1].image.pix[..4], [95, 105, 255, 255]);
    assert_eq!(layers[1].rect, rect(320, 240, 480, 400));
    // 同一狀態再取一次：沿用快取，不重算。
    let again = game.window_layers();
    assert!(Arc::ptr_eq(&layers[0].image, &again[0].image) && Arc::ptr_eq(&layers[1].image, &again[1].image));
    // 全白。
    let layers = overlay_game(overlay(63), set.clone()).window_layers();
    assert_eq!(layers[0].image.pix[..4], [255, 255, 255, 255]);
    assert_eq!(layers[1].image.pix[..4], [255, 255, 255, 255]);
    // 補丁沒有 HD 影像：只畫場景。
    let mut bare = overlay(0);
    bare.success.as_mut().unwrap().portrait = None;
    assert_eq!(overlay_game(bare, set).window_layers().len(), 1);
}

#[test]
fn window_layers_departure_zoom_is_composited_on_a_surface() {
    let mut set = town_art_set();
    let scene = set.facility_scenes[&11].clone();
    let (variant, selection, step) = (0, 2, 3);
    let geometry = campaign::native_town_departure_geometry_for(variant, selection, step).unwrap();
    let departure = ModernTownDepartureTransform { geometry_source: geometry, delta: 4 * step };
    let overlay = ModernFacilitySceneOverlay {
        scene: Some(scene.clone()),
        source: rect(0, 0, 1872, 1152),
        dest: Point { x: 8, y: 8 },
        departure: Some(departure),
        ..Default::default()
    };
    set.has_hd = true;
    let game = overlay_game(overlay, set);
    let layers = game.window_layers();
    assert_eq!(layers.len(), 1);
    let layer = &layers[0];
    assert_eq!((layer.rect, layer.source, layer.band), (rect(0, 0, 640, 400), None, WindowLayerBand::BelowGame));
    assert_eq!((layer.image.width, layer.image.height), (1920, 1200));
    // 場景的邏輯矩形 (8,8)-(632,392) 經 `zoom.Scale(3,3)` 落在離屏面上；裡面是變暗後的場景色，外面透明。
    let mut zoom = departure.geometry();
    zoom.scale(3.0, 3.0);
    let to_surface =
        |x: f64, y: f64| (zoom.element(0, 0) * x + zoom.element(0, 2), zoom.element(1, 1) * y + zoom.element(1, 2));
    let (x0, y0) = to_surface(8.0, 8.0);
    let (x1, y1) = to_surface(632.0, 392.0);
    let at = |x: i64, y: i64| {
        let i = ((y * 1920 + x) * 4) as usize;
        [layer.image.pix[i], layer.image.pix[i + 1], layer.image.pix[i + 2], layer.image.pix[i + 3]]
    };
    let (cx, cy) = (((x0 + x1) / 2.0) as i64, ((y0 + y1) / 2.0) as i64);
    // 變暗量：`-255 * delta / 63`，取整到最近的色階。
    let dark = |c: u8| (f32::from(c) - 255.0 * departure.delta as f32 / 63.0).round() as u8;
    assert_eq!(at(cx.clamp(0, 1919), cy.clamp(0, 1199)), [dark(20), dark(60), dark(100), 255]);
    let mut outside = 0;
    for (x, y) in [(x0 as i64 - 4, cy), (x1 as i64 + 4, cy), (cx, y0 as i64 - 4), (cx, y1 as i64 + 4)] {
        if (0..1920).contains(&x) && (0..1200).contains(&y) {
            assert_eq!(at(x, y), [0, 0, 0, 0], "({x},{y}) 在縮放後的場景之外");
            outside += 1;
        }
    }
    assert!(outside > 0 || (x0 <= 0.0 && y0 <= 0.0 && x1 >= 1920.0 && y1 >= 1200.0), "測試沒有取到場景之外的點");
    // 同一狀態沿用快取。
    assert!(Arc::ptr_eq(&layer.image, &game.window_layers()[0].image));
}

#[test]
fn panel_portraits_become_above_game_layers_with_clip_and_fade() {
    let head = flat_picture(480, 480, [1, 2, 3]);
    let overlay = |clip| ModernHDOverlay {
        portrait: Some(ModernStoryPortraitFrame { image: None, hd_image: Some(head.clone()) }),
        rect: rect(100, 200, 260, 360),
        clip,
        mirror_x: false,
    };
    let mut game = Game { modern_hd_panel_portraits: vec![overlay(rect(100, 200, 260, 360))], ..Default::default() };
    let layers = game.window_layers();
    assert_eq!(layers.len(), 1);
    assert_eq!(
        (layers[0].rect, layers[0].source, layers[0].band, layers[0].brightness),
        (rect(100, 200, 260, 360), None, WindowLayerBand::AboveGame, 1.0)
    );
    // 被面板裁掉右半：取圖內左半，邏輯矩形縮成左半（Go `drawModernHDOverlay` 的 clip 分支）。
    game.modern_hd_panel_portraits = vec![overlay(rect(100, 200, 180, 360))];
    let layers = game.window_layers();
    assert_eq!((layers[0].rect, layers[0].source), (rect(100, 200, 180, 360), Some(rect(0, 0, 240, 480))));
    // 與裁切範圍沒有交集、鏡像：不畫。
    game.modern_hd_panel_portraits = vec![overlay(rect(300, 200, 400, 360))];
    assert!(game.window_layers().is_empty());
    game.modern_hd_panel_portraits = vec![ModernHDOverlay { mirror_x: true, ..overlay(rect(100, 200, 260, 360)) }];
    assert!(game.window_layers().is_empty());
    // 淡入淡出與隱藏條件同其他頭像疊層。
    game.modern_hd_panel_portraits = vec![overlay(rect(100, 200, 260, 360))];
    game.fade = Some(StoryFade { out: true, t: 3, total: 4, ..Default::default() });
    assert_eq!(game.window_layers()[0].brightness, 0.25);
    game.fade = None;
    for hide in ["help", "transient", "white", "black", "dac"] {
        let mut hidden =
            Game { modern_hd_panel_portraits: game.modern_hd_panel_portraits.clone(), ..Default::default() };
        match hide {
            "help" => hidden.help_visible = true,
            "transient" => hidden.transient_ui = true,
            "white" => hidden.native_full_dac_white = true,
            "black" => hidden.native_full_dac_black = true,
            _ => hidden.native_map_dac = vec![0; 256 * 3],
        }
        assert!(hidden.window_layers().is_empty(), "{hide}");
    }
    // 對話頭像在玩家狀態窗開著時隱藏，面板頭像不受影響（Go 只對 `overlay` 設 nil）。
    game.native_player_status = Some(Default::default());
    assert_eq!(game.window_layers().len(), 1);
}

/// 商店畫面：HD 場景只在原生前景處留原生像素（價錢與成功演出遮罩、非成功模式的下框對話區）。
#[test]
fn shop_frame_masks_native_foreground_over_the_scene() {
    if test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json").is_none() {
        return;
    }
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let shop = load_native_shop_ui_assets(Some(&shared)).expect("loadNativeShopUIAssets").unwrap();
    let palette = shared.palette.clone();
    let mut game = Game {
        native_class_ui: Some(shared),
        native_shop_ui: Some(shop),
        native_shop_variant: 1,
        modern_story_portraits: Some(facility_set([20, 60, 100])),
        ..Default::default()
    };
    let frame: Vec<u8> = (0..64000).map(|i| (i % 200 + 1) as u8).collect();
    let opaque_cells = |screen: &Picture| -> Vec<(i64, i64)> {
        let mut cells = Vec::new();
        for y in 0..200 {
            for x in 0..320 {
                if screen.pix[((y * 2 * 640 + x * 2) * 4 + 3) as usize] == 255 {
                    cells.push((x, y));
                }
            }
        }
        cells
    };
    let mut screen = Picture::new_image(640, 400);
    // 沒有商店模式：回 false。
    assert!(!game.draw_modern_hd_shop_frame(&mut screen, &frame, &palette, &[]));
    for (mode, success) in [("menu", false), ("success", true), ("sell_success", true)] {
        game.native_shop_mode = mode.into();
        game.modern_hd_scene = None;
        assert!(game.draw_modern_hd_shop_frame(&mut screen, &frame, &palette, &[]), "{mode}");
        let overlay = game.modern_hd_scene.as_ref().unwrap();
        assert_eq!((overlay.source, overlay.dest, overlay.white_delta), (rect(0, 0, 1920, 1200), Point::default(), 0));
        assert!(overlay.scene.is_some() && overlay.cursor.is_none() && overlay.success.is_none());
        let cells = opaque_cells(&screen);
        let price = 63 * 15;
        let dialogue = (310 * 88) as usize;
        assert_eq!(cells.len(), if success { price } else { price + dialogue }, "{mode}");
        assert!(cells.iter().all(|&(x, y)| (5..68).contains(&x) && (95..110).contains(&y)
            || !success && (5..315).contains(&x) && (112..200).contains(&y)));
        let c = palette[usize::from(frame[95 * 320 + 5])];
        assert_eq!(screen.pix[((95 * 2 * 640 + 5 * 2) * 4) as usize..][..4], [c.r, c.g, c.b, 255]);
    }
    // 成功演出的遮罩（長度對才採用）併進前景。
    game.native_shop_mode = "success".into();
    let mut effects = vec![0u8; 64000];
    effects[40 * 320 + 200] = 255;
    assert!(game.draw_modern_hd_shop_frame(&mut screen, &frame, &palette, &effects));
    assert!(opaque_cells(&screen).contains(&(200, 40)));
    assert!(game.draw_modern_hd_shop_frame(&mut screen, &frame, &palette, &effects[..10]));
    assert!(!opaque_cells(&screen).contains(&(200, 40)), "長度不對的遮罩不採用");
    // 場景不在（舊圖包）：回 false，畫面由原版路徑畫。
    game.modern_story_portraits.as_mut().unwrap().facility_scenes.remove(&12);
    assert!(!game.draw_modern_hd_shop_frame(&mut screen, &frame, &palette, &[]));
    game.modern_story_portraits = None;
    assert!(!game.draw_modern_hd_shop_frame(&mut screen, &frame, &palette, &[]));
}

/// 成功演出每一格的遮罩：兩個不同背景上重播同一個透明貼圖，值不同的像素才是動畫寫入的。
#[test]
fn shop_effect_masks_record_cumulative_native_writes() {
    if test_support::input("FD2_ASSET_PACK", "shop/FDOTHER_012/resource.json").is_none() {
        return;
    }
    let pack = separated_asset_path("");
    for (variant, resource, portrait) in [(1, 12, 128), (3, 29, 130), (5, 63, 132)] {
        let shop = campaign::load_separated_native_shop_assets(&pack, resource).unwrap();
        let plan = campaign::plan_native_shop_purchase_success(variant).unwrap();
        let (masks, last) = modern_shop_effect_masks(Some(&shop), variant).expect("masks");
        assert_eq!(masks.len() as i64, plan.frame_count);
        assert!(masks.iter().all(|m| m.len() == 64000 && m.iter().all(|&v| v == 0 || v == 255)));
        let count = |m: &[u8]| m.iter().filter(|&&v| v != 0).count();
        assert!(count(&masks[0]) > 0, "variant {variant}");
        // 每格都包含前一格寫過的像素（背景不被還原）。
        for pair in masks.windows(2) {
            assert!(pair[0].iter().zip(&pair[1]).all(|(a, b)| a == &0 || b != &0));
        }
        // 最後一格的遮罩：只在第一變體與第二變體（`restorePortraitMode0`）清掉 80×80 的頭像區。
        let offset = campaign::native_facility_portrait_offset(portrait) as usize;
        let expected = masks.last().unwrap();
        if plan.restore_portrait_mode0 {
            let cleared = (0..80).all(|y| last[offset + y * 320..offset + y * 320 + 80].iter().all(|&v| v == 0));
            assert!(cleared, "variant {variant}");
            let mut want = expected.clone();
            (0..80).for_each(|y| want[offset + y * 320..offset + y * 320 + 80].fill(0));
            assert_eq!(&last, &want);
        } else {
            assert_eq!(&last, expected);
        }
        // 失敗即關閉：資源或格數對不上、沒有素材、不認得的變體。
        let mut short = shop.clone();
        short.success_frames.pop();
        assert!(modern_shop_effect_masks(Some(&short), variant).is_none());
        assert!(modern_shop_effect_masks(None, variant).is_none());
        assert!(modern_shop_effect_masks(Some(&shop), 2).is_none());
        let other = if resource == 12 { 29 } else { 12 };
        let wrong = campaign::load_separated_native_shop_assets(&pack, other).unwrap();
        assert!(modern_shop_effect_masks(Some(&wrong), variant).is_none());
    }
}

/// 正式 HD 圖包：八個場景與四組成功頭像載入、成對檢查通過（Go `TestModernHDFacilitySceneCatalogPublication` 的 Rust 版）。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_facility_art_loads_and_matches_catalog() {
    let env = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let (catalog, pack) = (env("FD2_TEST_OPENING_CATALOG"), env("FD2_TEST_OPENING_PACK"));
    let mut set = ModernStoryPortraitSet::default();
    set.load_story_portraits(&catalog, &pack).unwrap();
    set.load_facility_art(&catalog, &pack).unwrap();
    assert_eq!(set.facility_scenes.keys().copied().collect::<Vec<_>>(), vec![11, 12, 13, 14, 29, 61, 62, 63]);
    assert_eq!(set.facility_success.keys().copied().collect::<Vec<_>>(), vec![12, 14, 29, 63]);
    for (resource, count) in [(12, 5), (29, 1), (63, 7), (14, 9)] {
        let bank = &set.facility_success[&resource];
        assert_eq!((bank.frames.len(), bank.pictures.len(), bank.digests.len()), (count, count, count));
        assert!(Arc::ptr_eq(bank.scene.as_ref().unwrap(), &set.facility_scenes[&resource]));
    }
    for (resource, speaker) in [(13, 129), (14, 131)] {
        assert_eq!(set.facility_scenes[&resource].paired_portrait, Some(speaker));
    }
    for (&resource, scene) in &set.facility_scenes {
        println!("{resource} {} {}", scene.file, scene.sha256);
    }
    println!("8 個設施場景與 4 組成功頭像載入，13、14 與頭像成對");
}

/// 正式 HD 圖包：商店三款的成功演出每一步與穩定畫面、教會主選單與訊息，以真實場景畫出（Go 由 GPU 測試涵蓋）。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_shop_and_church_draw_over_the_scenes() {
    let set = real_theme_set();
    let opaque = |screen: &Picture| -> Vec<bool> {
        (0..64000).map(|i| screen.pix[(((i / 320 * 2) * 640 + (i % 320) * 2) * 4 + 3) as usize] == 255).collect()
    };
    for (variant, resource) in [(1, 12), (3, 29), (5, 63)] {
        let mut game = shop_game(variant, Some(set.clone()), "success").expect("原版商店素材（FD2_ASSET_PACK）");
        let timeline = game.native_secret_shop_success_effect().unwrap();
        let scene = &set.facility_scenes[&resource];
        let mut with_effect = 0;
        for index in 0..timeline.len() {
            game.native_shop_ui_job =
                Some(NativeClassUIJob { timeline: timeline.clone(), frame: index as i64, ..Default::default() });
            game.modern_hd_scene = None;
            let mut screen = Picture::new_image(640, 400);
            assert!(game.draw_native_shop_ui_job(&mut screen));
            assert!(Arc::ptr_eq(&game.modern_hd_scene.as_ref().unwrap().scene.as_ref().unwrap().image, &scene.image));
            let cells = opaque(&screen);
            let mask = &timeline[index].shop_effect_mask;
            let plate = |i: usize| (5..68).contains(&(i % 320)) && (95..110).contains(&(i / 320));
            assert!(cells.iter().enumerate().all(|(i, &o)| o == (plate(i) || mask.get(i).is_some_and(|&m| m != 0))));
            with_effect += usize::from(mask.iter().any(|&m| m != 0));
            let layers = game.window_layers();
            assert!(Arc::ptr_eq(&layers[0].image, &scene.image) && layers[0].band == WindowLayerBand::BelowGame);
        }
        // 穩定畫面。
        game.native_shop_ui_job = None;
        game.native_shop_mode = "menu".into();
        game.modern_hd_scene = None;
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_shop(&mut screen));
        let transparent = opaque(&screen).iter().filter(|&&o| !o).count();
        assert!(transparent > 64000 / 2, "variant {variant}：HD 場景沒有透出來（透明 {transparent}）");
        println!(
            "商店 {variant}：成功演出 {} 步（{with_effect} 步有特效），穩定畫面透明 {transparent} 格",
            timeline.len()
        );
    }
    for mode in ["menu", "revive_empty"] {
        let mut game = church_menu_game(Some(set.clone())).expect("原版教會素材（FD2_ASSET_PACK）");
        game.church_mode = mode.into();
        let mut screen = Picture::new_image(640, 400);
        game.draw_native_church_service(&mut screen);
        assert!(game.modern_hd_scene.is_some() && game.modern_hd_panel_portraits.len() == 1, "教會 {mode}");
        let transparent = opaque(&screen).iter().filter(|&&o| !o).count();
        assert!(transparent > 64000 / 4, "教會 {mode}：HD 場景沒有透出來（透明 {transparent}）");
        println!("教會 {mode}：場景與神官頭像，透明 {transparent} 格");
    }
}
