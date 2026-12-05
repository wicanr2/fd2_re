//! 對應 Go `modern_hd_facility_text_test.go`。
//!
//! 已移植：`TestModernHDFacilityUnknownAndAmbiguousGlyphsKeepNativeInk`、
//! `TestModernHDHotelSlotsCoverPromptAndRestoreSharedAssets`（酒店各模式的 HD 文字、被蓋住的問候語不留、共用素材與字型不外洩）。
//! Rust 新增：商店與教會經 `draw_modern_hd_facility_frame` 的文字擷取與十進位佔位字模、`modern_hd_church_item_assets`、
//! 城鎮無場景分支與 `modernTownTextRuns`。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::cjk_font_available;

fn hd_frame(game: &mut Game) {
    game.modern_hd_text = Some(ModernHDTextFrame { font: game.modern_hd_run_font(), ..Default::default() });
}

/// Go `TestModernHDFacilityUnknownAndAmbiguousGlyphsKeepNativeInk`。
#[test]
fn unknown_and_ambiguous_glyphs_keep_native_ink() {
    if !cjk_font_available() {
        return;
    }
    let source = fdtxt::parse_font(&[255u8; 4 * fdtxt::GLYPH_BYTES]).unwrap();
    let mut game = Game {
        font: Some(load_font().expect("load_font")),
        native_battle_glyphs: BTreeMap::from([
            ("索".to_string(), 0),
            ("甲".to_string(), 1),
            ("乙".to_string(), 1),
            ("[special]".to_string(), 2),
        ]),
        ..Default::default()
    };
    hd_frame(&mut game);
    let capture = ModernHDIndexedText::new(Vec::new());
    let adapter = game.modern_hd_facility_font(Some(&source), Some(&capture)).unwrap();
    let style = fdtxt::NativeGlyphStyle { foreground: 205, shadow: 76, background: 0 };
    for index in 0..4 {
        let (mut a, mut b) = (vec![0u8; 320 * 200], vec![0u8; 320 * 200]);
        source.blit_native_glyph(&mut a, 320, 119 * 320 + 12, index, style).unwrap();
        adapter.blit_native_glyph(&mut b, 320, 119 * 320 + 12, index, style).unwrap();
        if index == 0 {
            assert!(a != b && capture.lock().runs.len() == 2, "known glyph was not replaced");
        } else {
            assert_eq!(a, b, "unknown/ambiguous glyph {index} changed");
        }
    }
    // 已知字：影子與前景兩層，位置、字級、裁切與顏色照 Go。
    let runs = capture.lock().runs.clone();
    assert_eq!(runs.len(), 2);
    assert_eq!((runs[0].x, runs[0].y), (24.0 + 1.0 / 3.0, 238.0 + 1.0 / 3.0), "影子偏 1/3 邏輯像素");
    assert_eq!((runs[1].x, runs[1].y), (24.0, 238.0));
    assert_eq!(runs[1].text, "索");
    assert_eq!((runs[1].pixels, runs[1].clip), (28.0, rect(22, 238, 56, 272)));
    assert_eq!(runs[0].color, ColorRgba { r: 20, g: 30, b: 60, a: 255 });
    assert_eq!(runs[1].color, ColorRgba { r: 240, g: 244, b: 255, a: 255 });
    assert!(runs[1].font.is_some() && !runs[1].ink_top);
    // 沒有 HD 文字層：不包裝（呈現器不裝），原生墨色照寫、擷取不增加。
    game.modern_hd_text = None;
    let plain = game.modern_hd_facility_font(Some(&source), Some(&capture)).unwrap();
    let (mut a, mut b) = (vec![0u8; 320 * 200], vec![0u8; 320 * 200]);
    source.blit_native_glyph(&mut a, 320, 119 * 320 + 12, 0, style).unwrap();
    plain.blit_native_glyph(&mut b, 320, 119 * 320 + 12, 0, style).unwrap();
    assert!(a == b && capture.lock().runs.len() == 2, "faithful font was wrapped");
}

#[test]
fn glyph_writes_are_recorded_with_their_run_start_and_clear_rectangle() {
    if !cjk_font_available() {
        return;
    }
    let source = fdtxt::parse_font(&[255u8; 2 * fdtxt::GLYPH_BYTES]).unwrap();
    let mut game = Game {
        font: Some(load_font().unwrap()),
        native_battle_glyphs: BTreeMap::from([("索".to_string(), 0)]),
        ..Default::default()
    };
    hd_frame(&mut game);
    let capture = ModernHDIndexedText::new(Vec::new());
    capture.lock().writes = Some(Vec::new());
    let adapter = game.modern_hd_facility_font(Some(&source), Some(&capture)).unwrap();
    let mut dst = vec![0u8; 320 * 200];
    let style = fdtxt::NativeGlyphStyle { foreground: 205, shadow: 76, background: 3 };
    adapter.blit_native_glyph(&mut dst, 320, 119 * 320 + 12, 0, style).unwrap();
    adapter.blit_native_glyph(&mut dst, 320, 119 * 320 + 40, 1, style).unwrap();
    let writes = capture.lock().writes.clone().unwrap();
    assert_eq!(
        writes,
        [
            ModernHDGlyphWrite { start: 0, clear: rect(24, 238, 56, 270), background: true },
            ModernHDGlyphWrite { start: 2, clear: rect(80, 238, 112, 270), background: true },
        ]
    );
    // 越界的字模位置不替換（x + 16 > 320）。
    let before = capture.lock().runs.len();
    let mut wide = vec![0u8; 320 * 200];
    adapter.blit_native_glyph(&mut wide, 320, 119 * 320 + 310, 0, style).unwrap();
    assert_eq!(capture.lock().runs.len(), before);
}

#[test]
fn begin_facility_text_swaps_only_the_font_and_restores_it() {
    let Some(mut game) = church_menu_game(None) else { return };
    if !cjk_font_available() {
        return;
    }
    game.font = Some(load_font().unwrap());
    // 沒有 HD 文字層：不擷取，收尾是空的。
    let (capture, restore) = game.begin_modern_hd_facility_text();
    assert!(capture.is_none());
    restore.unwrap()(&mut game);
    hd_frame(&mut game);
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    let before = format!("{:?}", game.native_class_ui.as_ref().unwrap().font);
    let (capture, restore) = game.begin_modern_hd_facility_text();
    let capture = capture.expect("擷取");
    assert_eq!(capture.lock().palette, palette);
    assert_ne!(format!("{:?}", game.native_class_ui.as_ref().unwrap().font), before, "字型沒有換成呈現器");
    restore.unwrap()(&mut game);
    assert_eq!(format!("{:?}", game.native_class_ui.as_ref().unwrap().font), before, "共用字型沒有換回");
}

/// Go `TestModernHDHotelSlotsCoverPromptAndRestoreSharedAssets`。
#[test]
fn hotel_slots_cover_prompt_and_restore_shared_assets() {
    if !cjk_font_available()
        || crate::test_support::input("FD2_ASSET_PACK", "ui/fdother_010_town_label/resource.json").is_none()
    {
        return;
    }
    let shared = load_native_class_ui_assets().expect("loadNativeClassUIAssets").unwrap();
    let hotel = load_native_hotel_ui_assets(Some(&shared)).expect("loadNativeHotelUIAssets").unwrap();
    let (_, glyphs) = load_native_battle_name_assets().expect("loadNativeBattleNameAssets");
    let mut game = Game {
        font: Some(load_font().unwrap()),
        native_class_ui: Some(shared),
        native_hotel_ui: Some(hotel),
        native_battle_glyphs: glyphs,
        native_hotel_mode: "menu".into(),
        camp: Some(single_node_runner("hotel")),
        modern_story_portraits: Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() }),
        ..Default::default()
    };
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let (legacy, ok) = game.compose_native_hotel_frame(0);
    assert!(ok, "legacy hotel failed");
    let font_before = format!("{:?}", game.native_class_ui.as_ref().unwrap().font);
    let digits_before = game.native_class_ui.as_ref().unwrap().digits.len();
    game.begin_present_frame_on(&screen);
    assert!(game.draw_native_hotel(&mut screen), "hotel draw failed");
    assert!(!game.modern_hd_text.as_ref().unwrap().runs.is_empty(), "hotel text missing");
    assert!(
        format!("{:?}", game.native_class_ui.as_ref().unwrap().font) == font_before
            && game.font.as_ref().unwrap().indexed_hd.is_none(),
        "draw adapter leaked into state"
    );
    assert_eq!(game.native_class_ui.as_ref().unwrap().digits.len(), digits_before);
    let (after, ok) = game.compose_native_hotel_frame(0);
    assert!(ok && legacy == after, "HD changed faithful frame");
    for mode in ["slots", "loadslots", "saved", "loaded", "load_blocked"] {
        game.native_hotel_mode = mode.into();
        game.modern_hd_text.as_ref().unwrap().runs.clear();
        assert!(game.draw_native_hotel(&mut screen), "{mode}");
        let runs = game.modern_hd_text.as_ref().unwrap().runs.to_vec();
        assert!(!runs.is_empty(), "{mode} has no text");
        // 每個字模兩層（影子、前景），同一個位置不重複：被蓋住的問候語沒有留下。
        let mut positions = BTreeSet::new();
        for run in runs.iter().skip(1).step_by(2) {
            assert!(
                positions.insert(((run.x * 3.0) as i64, (run.y * 3.0) as i64)),
                "{mode} retained covered text at {} {}",
                run.x,
                run.y
            );
        }
        if mode == "slots" || mode == "loadslots" {
            assert!(runs.iter().all(|run| run.x != 24.0), "slot overlay retained greeting");
        }
    }
}

/// 商店與教會經擷取畫出的文字列：位置在原生字模的格子內、字型是快照、之後擷取與字型都換回。
#[test]
fn church_frame_publishes_native_text_as_hd_runs_and_restores() {
    if !cjk_font_available() {
        return;
    }
    let Some(mut game) = church_menu_game(None) else { return };
    game.font = Some(load_font().unwrap());
    game.native_battle_glyphs = load_native_battle_name_assets().expect("glyphs").1;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    game.begin_present_frame_on(&screen);
    // `begin_present_frame` 在 HD 介面關閉時不建框；測試直接給框。
    hd_frame(&mut game);
    let before = format!("{:?}", game.native_class_ui.as_ref().unwrap().font);
    let digits = game.native_class_ui.as_ref().unwrap().digits.clone();
    let ok = game.draw_modern_hd_facility_frame(
        &mut screen,
        |g: &mut Game| g.compose_church_panel().map_or((Vec::new(), false), |f| (f, true)),
        true,
    );
    assert!(ok);
    let runs = game.modern_hd_text.as_ref().unwrap().runs.to_vec();
    assert!(runs.len() >= 2 && runs.len() % 2 == 0, "字模兩層一組");
    for run in &runs {
        assert!(run.font.is_some() && !rect_empty(&run.clip));
        assert!((0..640).contains(&run.clip.min.x) && run.clip.max.x <= 640 && run.clip.max.y <= 400);
    }
    // 原生畫格仍是完整畫面（文字面之外的原生像素照畫）。
    assert!(screen.pix.iter().any(|&b| b != 0));
    // 擷取與共用資產全部換回。
    assert!(game.font.as_ref().unwrap().indexed_hd.is_none());
    assert_eq!(format!("{:?}", game.native_class_ui.as_ref().unwrap().font), before);
    assert_eq!(game.native_class_ui.as_ref().unwrap().digits.len(), digits.len());
    for (a, b) in game.native_class_ui.as_ref().unwrap().digits.iter().zip(&digits) {
        assert_eq!(a.has_blit_callback(), b.has_blit_callback(), "十進位字模沒有換回");
        assert!(!a.has_blit_callback());
    }
}

#[test]
fn town_text_runs_move_into_the_framed_town_and_drop_outside_runs() {
    let inside = ModernHDTextRun { x: 10.0, y: 20.0, clip: rect(0, 0, 100, 50), ..Default::default() };
    let outside = ModernHDTextRun { clip: rect(-20, -20, -10, -10), ..Default::default() };
    let empty = ModernHDTextRun::default();
    let runs = modern_town_text_runs(vec![inside, outside, empty]);
    assert_eq!(runs.len(), 1);
    assert_eq!((runs[0].x, runs[0].y), (18.0, 28.0));
    assert!(runs[0].ink_top);
    assert_eq!(runs[0].clip, rect(8, 8, 108, 58), "clip 平移 (8,8) 後限制在 (8,8)–(632,392)");
    let far = ModernHDTextRun { clip: rect(600, 360, 700, 450), ..Default::default() };
    assert_eq!(modern_town_text_runs(vec![far])[0].clip, rect(608, 368, 632, 392));
}

#[test]
fn departure_text_follows_the_departure_geometry() {
    let transform = ModernTownDepartureTransform {
        geometry_source: campaign::NativeTownDepartureGeometry { spacing: 64, ..Default::default() },
        delta: 21,
    };
    let run = ModernHDTextRun {
        x: 100.0,
        y: 60.0,
        pixels: 28.0,
        color: ColorRgba { r: 255, g: 100, b: 10, a: 255 },
        clip: rect(80, 40, 160, 100),
        ..Default::default()
    };
    let m = transform.geometry();
    let moved = transform.text(run.clone());
    assert_eq!(moved.x, m.element(0, 0) * 100.0 + m.element(0, 2));
    assert_eq!(moved.y, m.element(1, 1) * 60.0 + m.element(1, 2));
    assert_eq!(moved.pixels, 28.0 * 128.0 / 64.0);
    // 顏色減 round(255×delta/63)=85，下限 0。
    assert_eq!((moved.color.r, moved.color.g, moved.color.b), (170, 15, 0));
    assert!(rect_in_bounds(moved.clip));
}

fn rect_in_bounds(r: Rectangle) -> bool {
    r.min.x >= 0 && r.min.y >= 0 && r.max.x <= 640 && r.max.y <= 400
}

#[test]
fn church_item_assets_are_wrapped_only_with_a_shop_capture() {
    if !cjk_font_available() {
        return;
    }
    let Some(mut game) = church_menu_game(None) else { return };
    game.font = Some(load_font().unwrap());
    let assets = battle::NativeItemPanelDataAssets {
        font: game.native_class_ui.as_ref().unwrap().font.clone(),
        ..Default::default()
    };
    // 沒有 HD 文字層，或字型沒有擷取：原樣。
    let out = game.modern_hd_church_item_assets(assets.clone());
    assert_eq!(format!("{:?}", out.font), format!("{:?}", assets.font));
    hd_frame(&mut game);
    assert_eq!(format!("{:?}", game.modern_hd_church_item_assets(assets.clone()).font), format!("{:?}", assets.font));
    // 有擷取：字型換成呈現器（`native_presenter: true`）。
    let capture = ModernHDIndexedText::new(game.native_class_ui.as_ref().unwrap().palette.clone());
    game.font.as_mut().unwrap().indexed_hd = Some(capture);
    assert_ne!(format!("{:?}", game.modern_hd_church_item_assets(assets.clone()).font), format!("{:?}", assets.font));
}

/// HD 美術（F2 的配對場景）加 HD 文字層：場景在原版畫格下層，金幣底圖與文字在上層，文字列來自教會的原生字模。
#[test]
fn church_with_scene_and_hd_text_orders_money_and_text_over_the_scene() {
    if !cjk_font_available() {
        return;
    }
    let Some(mut game) = church_menu_game(Some(paired_scene_set())) else { return };
    game.font = Some(load_font().unwrap());
    game.native_battle_glyphs = load_native_battle_name_assets().expect("glyphs").1;
    game.interface_mode = PLAYER_INTERFACE_HD.into();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    game.begin_present_frame_on(&screen);
    assert!(game.modern_hd_text.is_some(), "HD 介面開著且有字型：建立文字框");
    game.draw_native_church_service(&mut screen);
    assert!(game.modern_hd_scene.is_some());
    let runs = game.modern_hd_text.as_ref().unwrap().runs.to_vec();
    assert!(!runs.is_empty(), "教會選單的文字沒有進 HD 文字層");
    assert!(game.modern_hd_text.as_ref().unwrap().money.is_some(), "教會畫面有金幣面板");
    let layers = game.window_layers();
    let bands: Vec<WindowLayerBand> = layers.iter().map(|l| l.band).collect();
    assert_eq!(bands[0], WindowLayerBand::BelowGame, "場景在原版畫格下層");
    // Go `DrawFinalScreen`：原版畫格之上先是面板群（`BelowPortrait`），再是對話頭像，之後才是面板頭像、金幣與文字（`AboveGame`）。
    let first_above = bands.iter().position(|&b| b == WindowLayerBand::AboveGame).expect("上層");
    assert!(bands[1..first_above].iter().all(|&b| b == WindowLayerBand::BelowPortrait));
    assert!(bands[first_above..].iter().all(|&b| b == WindowLayerBand::AboveGame), "頭像之上不再有面板群");
    // 上層的順序：（頭像）…、金幣底圖、文字。金幣底圖是 378×90，文字面是 1920×1200。
    let money = layers.iter().position(|l| (l.image.width, l.image.height) == (378, 90)).expect("金幣底圖");
    let text = layers
        .iter()
        .position(|l| l.band == WindowLayerBand::AboveGame && (l.image.width, l.image.height) == (1920, 1200));
    let text = text.expect("文字面");
    assert!(
        money < text,
        "金幣底圖要在文字之前：{:?}",
        layers.iter().map(|l| (l.band, l.rect, l.image.width, l.image.height)).collect::<Vec<_>>()
    );
    // 文字面第二次取用不重畫。
    game.unbind_modern_hd_text();
    let again = game.window_layers();
    assert!(Arc::ptr_eq(&layers[text].image, &again[text].image));
}
