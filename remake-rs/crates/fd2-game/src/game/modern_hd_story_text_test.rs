//! #331 第二片：故事對白的 HD 文字層、外框與準備流程測試。
//!
//! Go 沒有直接測 `modernHDStoryTextFrame` 的單元測試（只有 GPU 收據 `TestModernHDGoldStoryGameGPU`）；這裡新增：
//! 逐字文字列與原生視窗還原、未知字模的原生退路、非繁中語系的前綴文字、HD 介面的外框準備、`presentNativeStoryDialogueFrame` 的外框面板、舊式對白框的實體像素外框與圖層對齊。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::cjk_font_available;

fn layout(control: &str, rows: &[&str]) -> campaign::NativeDialogueLayout {
    campaign::NativeDialogueLayout {
        source_dat: String::from("FDTXT_001"),
        string_index: 1,
        control: control.into(),
        pages: vec![rows.iter().map(|row| row.to_string()).collect()],
        ..Default::default()
    }
}

/// 有原版介面素材、頭像、字型與一句原生對白版面的遊戲，HD 文字層開著。
fn story_game(control: &str, locale: &str, rows: &[&str]) -> Option<Game> {
    if !cjk_font_available() {
        return None;
    }
    crate::test_support::input("FD2_ASSET_PACK", "portraits")?;
    let ui = load_native_class_ui_assets().expect("教會素材")?;
    let mut g = Game {
        native_class_ui: Some(ui),
        native_dialogue_layout: Some(layout(control, rows)),
        native_dialogue_portraits: load_native_separated_portrait(0).ok()?,
        native_battle_glyphs: load_native_battle_name_assets().expect("glyphs").1,
        font: Some(load_font()?),
        locale_id: locale.into(),
        native_map_vga: (0..64000usize).map(|i| (i * 7 / 320) as u8).collect(),
        ..Default::default()
    };
    enable_hd_text(&mut g);
    Some(g)
}

fn native_frame(seed: u8) -> Vec<u8> {
    (0..64000usize).map(|i| ((i * 13 + 5) % 251) as u8 ^ seed).collect()
}

/// 繁中：逐字可見的字模各出一對文字列（陰影與本色），視窗內的原生字模被底圖取代，視窗外的像素不動。
#[test]
fn traditional_glyphs_become_runs_and_the_native_window_is_restored() {
    let Some(mut g) = story_game("FFEC", "zh-Hant", &["我們走吧"]) else { return };
    let (x, y, width, _, _) = campaign::native_story_dialogue_text_geometry("FFEC").unwrap();
    let window = rect(x - 1, y, x + width, y + 72);
    let base = campaign::compose_native_story_dialogue_base_frame(
        &g.native_map_vga,
        &g.native_class_ui.as_ref().unwrap().dialogue,
        &g.native_dialogue_portraits[0],
        g.native_dialogue_layout.as_ref().unwrap(),
    )
    .unwrap();
    let frame = native_frame(0);
    // 還沒有任何字：沒有文字列，視窗整個換成底圖。
    let (result, runs) = g.modern_hd_story_text_frame(frame.clone(), 0);
    assert!(runs.is_empty());
    for py in 0..200i64 {
        for px in 0..320i64 {
            let inside = px >= window.min.x && px < window.max.x && py >= window.min.y && py < window.max.y;
            let at = (py * 320 + px) as usize;
            assert_eq!(result[at], if inside { base[at] } else { frame[at] }, "進度 0 的像素 {px},{py}");
        }
    }
    // 兩個字：兩對文字列，位置依原版字距與列距，裁在視窗的兩倍範圍內。
    let (result, runs) = g.modern_hd_story_text_frame(frame.clone(), 2);
    assert_eq!(runs.len(), 4, "兩個字應有兩對（陰影、本色）文字列");
    let clip = rect(window.min.x * 2, window.min.y * 2, window.max.x * 2, window.max.y * 2);
    let glyphs =
        campaign::native_story_dialogue_visible_glyphs(g.native_dialogue_layout.as_ref().unwrap(), 0, 2).unwrap();
    assert_eq!(glyphs.len(), 2);
    for (i, run) in runs.iter().enumerate() {
        let glyph = &glyphs[i / 2];
        assert_eq!(run.clip, clip);
        assert_eq!(run.pixels, 28.0);
        assert_eq!(run.text, glyph.token);
        let offset = if i % 2 == 0 { 1.0 / 3.0 } else { 0.0 };
        assert_eq!((run.x, run.y), ((glyph.x * 2) as f64 + offset, (glyph.y * 2) as f64 + offset), "座標 {i}");
        let ink = if i % 2 == 0 { 0x4c } else { 0xcd };
        assert_eq!(run.color, modern_hd_native_text_color(&g.native_class_ui.as_ref().unwrap().palette, ink));
    }
    assert!(runs[0].text == runs[1].text && runs[2].text == runs[3].text && runs[0].text != runs[2].text);
    assert_eq!(
        result[(window.min.y * 320 + window.min.x) as usize],
        base[(window.min.y * 320 + window.min.x) as usize]
    );
    // 沒有 HD 文字層：原樣回傳。
    g.modern_hd_text = None;
    let (unchanged, none) = g.modern_hd_story_text_frame(frame.clone(), 2);
    assert!(none.is_empty() && unchanged == frame);
}

/// 沒有對應字體的字模（原版自製字、Unicode 沒有的字）不畫 HD 文字，那一格的原生像素保留。
#[test]
fn unknown_glyph_keeps_its_native_pixels() {
    // U+E000 是私用區，字型沒有這個字。
    let Some(g) = story_game("FFEC", "zh-Hant", &["我\u{e000}們"]) else { return };
    let (x, y, width, _, _) = campaign::native_story_dialogue_text_geometry("FFEC").unwrap();
    let window = rect(x - 1, y, x + width, y + 72);
    let base = campaign::compose_native_story_dialogue_base_frame(
        &g.native_map_vga,
        &g.native_class_ui.as_ref().unwrap().dialogue,
        &g.native_dialogue_portraits[0],
        g.native_dialogue_layout.as_ref().unwrap(),
    )
    .unwrap();
    let frame = native_frame(9);
    let (result, runs) = g.modern_hd_story_text_frame(frame.clone(), 3);
    assert_eq!(runs.len(), 4, "三個字中只有兩個有字體：{:?}", runs.iter().map(|r| &r.text).collect::<Vec<_>>());
    // 第二個字的格（x + 16 起算）留下原生像素，其餘視窗內是底圖。
    let kept = rect_intersect(rect(x + 16 - 1, y, x + 16 + 16, y + 17), window);
    let mut kept_count = 0;
    for py in kept.min.y..kept.max.y {
        for px in kept.min.x..kept.max.x {
            let at = (py * 320 + px) as usize;
            assert_eq!(result[at], frame[at], "未知字模的格 {px},{py} 沒有保留原生像素");
            kept_count += 1;
        }
    }
    assert!(kept_count > 100);
    let first = (y * 320 + x - 1) as usize;
    assert_eq!(result[first], base[first], "有字體的格沒有換成底圖");
}

/// 非繁中語系：以 TTF 排版的列取前 `progress` 個字，視窗高度是三列，文字列的 x 從版面起點開始。
#[test]
fn other_locales_show_a_prefix_of_each_row() {
    let Some(g) = story_game("FFEC", "en", &["ABCDEF", "GHIJ"]) else { return };
    let (x, y, _, step, rows) = campaign::native_story_dialogue_text_geometry("FFEC").unwrap();
    let frame = native_frame(3);
    let (_, runs) = g.modern_hd_story_text_frame(frame.clone(), 8);
    // 第一列六個字都顯示，第二列只顯示前兩個「GH」：整行一個文字列組（兩層）。
    let texts: Vec<_> = runs.iter().map(|run| run.text.as_str()).collect();
    assert_eq!(texts, ["ABCDEF", "ABCDEF", "GH", "GH"]);
    assert_eq!(runs[2].y, ((y + step) * 2) as f64 + 1.0 / 3.0);
    assert!(runs.iter().all(|run| run.x.floor() as i64 == x * 2));
    let window_bottom = (y + step * rows) * 2;
    assert!(runs.iter().all(|run| run.clip.max.y == window_bottom), "視窗高度不是三列");
    // 頁碼越界：失敗即關閉，原樣回傳。
    let mut broken = story_game("FFEC", "en", &["AB"]).unwrap();
    broken.dlg_page = 5;
    let (unchanged, none) = broken.modern_hd_story_text_frame(frame.clone(), 2);
    assert!(none.is_empty() && unchanged == frame);
}

/// HD 介面下準備每一句對白：外框凍結存在 `nativeDialogueChrome`；沒有原生對白的舊式句子也準備外框；
/// 原版介面每一句都清掉外框。
#[test]
fn preparing_a_dialogue_freezes_the_story_chrome() {
    let Some(mut g) = story_game("FFEC", "zh-Hant", &["我們"]) else { return };
    g.native_class_ui = None;
    g.dialog = vec![battle::DialogLine { speaker: 0, text: String::from("測試"), ..Default::default() }];
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    g.native_dialogue_chrome = None;
    g.prepare_native_dialogue_frames().expect("legacy line");
    assert!(g.native_dialogue_chrome.is_some() && g.native_class_ui.is_some(), "舊式對白沒有準備外框");
    // 沒有對白時不準備。
    g.dialog.clear();
    g.native_dialogue_chrome = None;
    g.prepare_native_dialogue_frames().expect("empty");
    assert!(g.native_dialogue_chrome.is_none());
    // 原版介面：每一句都先清掉外框（Go `prepareNativeStoryDialogue` 無條件把 `nativeDialogueChrome` 設成 nil），不準備新的。
    g.dialog = vec![battle::DialogLine { speaker: 0, text: String::from("測試"), ..Default::default() }];
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let ui = g.native_class_ui.clone().unwrap();
    g.native_dialogue_chrome = freeze_modern_hd_dialogue_chrome(&ui.dialogue, &ui.palette).unwrap();
    g.prepare_native_dialogue_frames().expect("original");
    assert!(g.native_dialogue_chrome.is_none(), "原版介面沒有清掉上一句的外框");
    // 準備失敗不留下半個外框。
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    g.native_dialogue_chrome = None;
    g.native_class_ui = Some(NativeClassUIAssets::default());
    assert!(g.prepare_native_dialogue_frames().is_err() && g.native_dialogue_chrome.is_none());
}

/// 原生對白：HD 介面下整句準備完，每一格（開框、穩定、收框）的外框面板都加進文字層；缺外框或缺範圍就失敗。
#[test]
fn present_adds_one_gold_panel_per_frame_and_fails_closed() {
    let Some(mut g) = story_game("FFEC", "zh-Hant", &["我們走吧"]) else { return };
    g.dialog = vec![battle::DialogLine {
        speaker: 0,
        upper: Some(false),
        native_dialogue: Some(battle::NativeDialogueLayout {
            source_dat: String::from("FDTXT_001"),
            string_index: 1,
            control: String::from("FFEC"),
            pages: vec![vec![String::from("我們走吧")]],
            motion_target_y: 0,
            has_motion_target_y: true,
            ..Default::default()
        }),
        ..Default::default()
    }];
    g.native_dialogue_layout = None;
    g.prepare_native_dialogue_frames().expect("prepare");
    assert!(g.native_dialogue_chrome.is_some(), "HD 介面沒有凍結外框");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let opening = g.native_dialogue_opening.len() as i64;
    for (phase, count) in [
        (campaign::NATIVE_DIALOGUE_OPENING, opening),
        (campaign::NATIVE_DIALOGUE_STEADY, 1),
        (campaign::NATIVE_DIALOGUE_CLOSING, g.native_dialogue_closing.len() as i64),
    ] {
        for index in 0..count {
            let frame = match phase {
                campaign::NATIVE_DIALOGUE_OPENING => g.native_dialogue_opening[index as usize].clone(),
                campaign::NATIVE_DIALOGUE_CLOSING => g.native_dialogue_closing[index as usize].clone(),
                _ => g.native_dialogue_frames[0].clone(),
            };
            let mut done = g.begin_modern_hd_text(&screen);
            g.present_native_story_dialogue_frame(&mut screen, &frame, phase, index, None, Rectangle::default())
                .unwrap_or_else(|e| panic!("{phase:?} {index}：{e}"));
            let bounds = g.native_dialogue_chrome_bounds[&phase][index as usize];
            let panels = &g.modern_hd_text.as_ref().unwrap().panels;
            if rect_empty(&bounds) {
                assert!(panels.is_empty(), "{phase:?} {index}：空範圍仍加了面板");
            } else {
                assert_eq!(panels.len(), 1);
                assert!(panels[0].gold && panels[0].rect == bounds && rect_empty(&panels[0].physical_rect));
            }
            if let Some(done) = done.as_mut() {
                done(&mut g);
            }
        }
    }
    // 缺外框、索引越界：失敗即關閉。
    let frame = g.native_dialogue_frames[0].clone();
    let _done = g.begin_modern_hd_text(&screen);
    let chrome = g.native_dialogue_chrome.take();
    let err = g
        .present_native_story_dialogue_frame(
            &mut screen,
            &frame,
            campaign::NATIVE_DIALOGUE_STEADY,
            0,
            None,
            Rectangle::default(),
        )
        .unwrap_err();
    assert_eq!(err.message(), "modern HD dialogue: story border preflight unavailable");
    g.native_dialogue_chrome = chrome;
    assert!(
        g.present_native_story_dialogue_frame(
            &mut screen,
            &frame,
            campaign::NATIVE_DIALOGUE_STEADY,
            7,
            None,
            Rectangle::default()
        )
        .is_err()
    );
    // 沒有 HD 文字層：不加面板、不失敗（忠實模式與只開 F2）。
    g.modern_hd_text = None;
    g.native_dialogue_chrome = None;
    g.present_native_story_dialogue_frame(
        &mut screen,
        &frame,
        campaign::NATIVE_DIALOGUE_STEADY,
        0,
        None,
        Rectangle::default(),
    )
    .expect("沒有 HD 文字層不該失敗");
}

/// 整句 `draw_native_story_dialogue`：穩定頁在 HD 介面下文字列進文字層、原生視窗換成底圖；
/// 對白頭像與外框面板一起出現，圖層順序是外框之後才是文字面。
#[test]
fn steady_page_draws_hd_text_over_the_restored_window() {
    let Some(mut g) = story_game("FFEC", "zh-Hant", &["我們走吧"]) else { return };
    g.dialog = vec![battle::DialogLine {
        speaker: 0,
        upper: Some(false),
        native_dialogue: Some(battle::NativeDialogueLayout {
            source_dat: String::from("FDTXT_001"),
            string_index: 1,
            control: String::from("FFEC"),
            pages: vec![vec![String::from("我們走吧")]],
            motion_target_y: 0,
            has_motion_target_y: true,
            ..Default::default()
        }),
        ..Default::default()
    }];
    g.native_dialogue_layout = None;
    g.prepare_native_dialogue_frames().expect("prepare");
    g.native_map_dac = vec![1; 768];
    g.dlg_phase = 0;
    g.dlg_page = 0;
    let count = g.native_dialogue_progressive[0].len() as i64;
    g.native_dialogue_progress = count - 1;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut done = g.begin_modern_hd_text(&screen);
    assert!(g.draw_native_story_dialogue(&mut screen), "{}", g.load_err);
    let text = g.modern_hd_text.as_ref().unwrap();
    assert_eq!(text.runs.len(), 8, "四個字應有四對文字列");
    assert_eq!(text.panels.len(), 1);
    let layers = g.window_layers();
    let (chrome_at, text_at) = (
        layers
            .iter()
            .position(|layer| layer.image.width < 1920 && layer.source.is_none() && layer.rect.max.y < LOGICAL_H),
        layers.iter().position(|layer| layer.image.width == 1920 && layer.rect == rect(0, 0, LOGICAL_W, LOGICAL_H)),
    );
    assert!(chrome_at.is_some() && text_at.is_some() && chrome_at < text_at, "外框 {chrome_at:?} 文字面 {text_at:?}");
    // Go `DrawFinalScreen`（`modern_hd_presentation.go:182`）：面板群（外框）先畫、對話頭像（`WindowPortrait`，z 0.5）
    // 其次、HD 文字最後；外殼依 `window_layer_depths` 擺放，外框在頭像之下，文字在頭像之上。
    let (chrome_at, text_at) = (chrome_at.unwrap(), text_at.unwrap());
    let depths = window_layer_depths(&layers);
    assert_eq!(
        (layers[chrome_at].band, layers[text_at].band),
        (WindowLayerBand::BelowPortrait, WindowLayerBand::AboveGame)
    );
    assert!(
        WINDOW_GAME_DEPTH < depths[chrome_at] && depths[chrome_at] < WINDOW_PORTRAIT_DEPTH,
        "外框要在原版畫格之上、頭像之下：{}",
        depths[chrome_at]
    );
    assert!(
        WINDOW_PORTRAIT_DEPTH < depths[text_at] && depths[text_at] < WINDOW_PANEL_DEPTH,
        "文字要在頭像之上、設定面板之下：{}",
        depths[text_at]
    );
    if let Some(done) = done.as_mut() {
        done(&mut g);
    }
    // 原版（沒有 HD 文字層）：畫面與狀態不變，不產生文字列與面板。
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    let _ = g.begin_modern_hd_text(&screen);
    assert!(g.modern_hd_text.is_none());
    let mut native = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_story_dialogue(&mut native));
    assert!(g.modern_hd_text.is_none());
}

fn legacy_game() -> Option<Game> {
    if !cjk_font_available() {
        return None;
    }
    let ui = load_native_class_ui_assets().expect("教會素材")?;
    let mut g = Game {
        dialog: vec![battle::DialogLine { speaker: 0, text: String::from("測試對白"), ..Default::default() }],
        native_class_ui: Some(ui),
        font: Some(load_font()?),
        dlg_shown: 0,
        ..Default::default()
    };
    enable_hd_text(&mut g);
    Some(g)
}

/// 舊式對白框：HD 介面下疊古金外框，範圍是 `round(×3)` 的實體像素；展開與收合中不是 3 的倍數，圖層以離屏面對齊實體像素。
#[test]
fn legacy_box_chrome_uses_physical_pixels() {
    let Some(mut g) = legacy_game() else { return };
    g.native_map_dac = vec![1; 768];
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    // 常態：範圍 (30,594)–(1890,1188)，每邊都是 3 的倍數，圖層取子範圍、貼在邏輯座標。
    (g.dlg_phase, g.dlg_t) = (0, 0);
    let _done = g.begin_modern_hd_text(&screen);
    g.draw_legacy_story_dialogue(&mut screen);
    let panel = g.modern_hd_text.as_ref().unwrap().panels[0].clone();
    assert!(panel.gold && panel.physical_rect == rect(30, 594, 1890, 1188), "{:?}", panel.physical_rect);
    let mut layers = Vec::new();
    g.append_modern_hd_dialogue_chrome_layers(&mut layers, 1.0);
    assert_eq!(layers.len(), 1);
    assert_eq!(layers[0].rect, rect(10, 198, 630, 396));
    // 外框貼圖整張都在範圍內：不另取子範圍。
    assert_eq!((layers[0].source, layers[0].image.width, layers[0].image.height), (None, 1860, 594));
    // 收合中：`y = 198 + (1 - sc) × 99`，範圍的上緣不是 3 的倍數。
    (g.dlg_phase, g.dlg_t) = (1, 3);
    let _done = g.begin_modern_hd_text(&screen);
    g.draw_legacy_story_dialogue(&mut screen);
    let panel = g.modern_hd_text.as_ref().unwrap().panels[0].clone();
    let area = panel.physical_rect;
    assert!(area.min.y % 3 != 0 || area.max.y % 3 != 0, "測試的位移剛好對齊：{area:?}");
    let mut layers = Vec::new();
    g.append_modern_hd_dialogue_chrome_layers(&mut layers, 1.0);
    assert_eq!(layers.len(), 1);
    let layer = &layers[0];
    assert!(layer.source.is_none() && layer.rect == rect(0, 0, LOGICAL_W, LOGICAL_H));
    assert_eq!((layer.image.width, layer.image.height), (1920, 1200));
    // 外框的左上角在實體像素 (area.min) 上，不是取整後的邏輯像素。
    let at = |x: i64, y: i64| {
        let i = ((y * 1920 + x) * 4 + 3) as usize;
        layer.image.read_pixels()[i]
    };
    assert_eq!(at(area.min.x, area.min.y), 255, "外框左上角不在實體像素上");
    assert_eq!(at(area.min.x - 1, area.min.y), 0);
    assert_eq!(at(area.min.x, area.min.y - 1), 0);
    assert_eq!(at(area.max.x - 1, area.max.y - 1), 255);
    assert_eq!(at(area.max.x, area.max.y - 1), 0);
    // 內部（外框帶以內）透明。
    assert_eq!(at((area.min.x + area.max.x) / 2, (area.min.y + area.max.y) / 2), 0);
    // 沒有 HD 文字層：不加面板。
    g.modern_hd_text = None;
    g.draw_legacy_story_dialogue(&mut screen);
    assert!(g.modern_hd_text.is_none());
}

/// `window_layer_depths`：頻帶決定上下（HD 世界 < `BelowGame` < 原版畫格 < `BelowPortrait` < 頭像 < `AboveGame` < 設定面板），
/// 同一頻帶依清單順序往上疊，清單順序與頻帶的穿插不影響各頻帶的相對位置。
#[test]
fn window_layer_depths_follow_the_go_draw_order() {
    let layer = |band| WindowLayer {
        image: Arc::new(Picture::new_image(1, 1)),
        source: None,
        rect: rect(0, 0, 1, 1),
        band,
        brightness: 1.0,
    };
    use WindowLayerBand::{AboveGame, BelowGame, BelowPortrait};
    let layers = [AboveGame, BelowPortrait, BelowGame, BelowPortrait, AboveGame, BelowGame].map(layer);
    let d = window_layer_depths(&layers);
    assert_eq!(d.len(), layers.len());
    // 同一頻帶依清單順序遞增。
    assert!(d[2] < d[5] && d[1] < d[3] && d[0] < d[4]);
    // 所有 BelowGame 在原版畫格（0）之下、HD 世界（-1）之上。
    assert!([d[2], d[5]].iter().all(|&z| -1.0 < z && z < WINDOW_GAME_DEPTH));
    // BelowPortrait 在原版畫格之上、頭像之下；AboveGame 在頭像之上、設定面板之下。
    assert!([d[1], d[3]].iter().all(|&z| WINDOW_GAME_DEPTH < z && z < WINDOW_PORTRAIT_DEPTH));
    assert!([d[0], d[4]].iter().all(|&z| WINDOW_PORTRAIT_DEPTH < z && z < WINDOW_PANEL_DEPTH));
    // 外殼的精靈池是 48 張（`fd2-app` 的 `WINDOW_LAYER_SPRITES`）：同一頻帶疊滿 48 張也不會越過相鄰的頻帶。
    let many = vec![layer(BelowPortrait); 48];
    assert!(window_layer_depths(&many).iter().all(|&z| WINDOW_GAME_DEPTH < z && z < WINDOW_PORTRAIT_DEPTH));
    let many = vec![layer(AboveGame); 48];
    assert!(window_layer_depths(&many).iter().all(|&z| WINDOW_PORTRAIT_DEPTH < z && z < WINDOW_PANEL_DEPTH));
    let many = vec![layer(BelowGame); 48];
    assert!(window_layer_depths(&many).iter().all(|&z| -1.0 < z && z < WINDOW_GAME_DEPTH));
}
