//! 對應 Go `modern_hd_text_test.go` 與 `font_test.go` 的 HD 案例，加上 Rust 新增的文字面、快取與圖層。
//!
//! 已移植：`TestModernHDTextRequiresCompleteHDAndKeepsLogicalMetrics`（含四個語系的區域字型）。
//! Rust 新增：`modernHDTextFace` 的字級與基線、`freezeLayout`、文字面繪製（裁切、顏色）、快取（內容沒變回同一個 `Arc`）、
//! `window_layers` 的順序與隱藏條件。
//!
//! 未移植：Go 以 Ebiten GPU 畫文字面（`drawModernHDText` 的 `DrawImage`、線性濾鏡縮 1/3、`ColorScale`），Rust 的文字面是
//! CPU 畫的 1920×1200 `Picture`，縮放與亮度在外殼；像素與 Go 的 GPU 結果不逐位元組比（KNOWN_DIFFERENCES `ttf-raster-coverage`）。

use super::*;
use crate::test_support::cjk_font_available;

fn real_font() -> Option<Font> {
    if !cjk_font_available() {
        return None;
    }
    Some(load_font().expect("系統 Noto CJK 已在，load_font 應成功"))
}

const WHITE: ColorRgba = ColorRgba { r: 255, g: 255, b: 255, a: 255 };

fn hd_game(font: Font) -> Game {
    Game {
        font: Some(font),
        modern_story_portraits: Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() }),
        ..Default::default()
    }
}

fn run_of(game: &Game, text: &str, x: f64, y: f64, pixels: f64) -> ModernHDTextRun {
    ModernHDTextRun {
        font: game.modern_hd_run_font(),
        text: text.into(),
        x,
        y,
        pixels,
        color: WHITE,
        ..Default::default()
    }
}

/// Go `TestModernHDTextRequiresCompleteHDAndKeepsLogicalMetrics`。
#[test]
fn hd_text_requires_complete_hd_and_keeps_logical_metrics() {
    let Some(f) = real_font() else { return };
    for locale in ["zh-Hant", "zh-Hans", "ja", "en"] {
        assert!(f.hd_fonts.contains_key(locale), "maintained Noto TTC lacks verified regional face for {locale}");
    }
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut g = Game { font: Some(f), ..Default::default() };
    let done = g.begin_modern_hd_text(&screen);
    assert!(g.font.as_ref().unwrap().hd.is_none(), "faithful mode enabled HD text");
    assert!(g.modern_hd_text.is_none());
    drop(done);
    g.modern_story_portraits = Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() });
    let before = g.font.as_mut().unwrap().width("索爾 Thor 日本語", 1.0);
    let mut done = g.begin_modern_hd_text(&screen).expect("收尾");
    g.font.as_mut().unwrap().draw(&mut screen, "索爾 Thor 日本語", 40.0, 50.0, 1.0, WHITE);
    let frame = g.modern_hd_text.as_ref().unwrap();
    let runs = frame.runs.to_vec();
    assert!(runs.len() == 1 && runs[0].pixels == 18.0, "HD run lost logical font size");
    assert!(runs[0].user_scaled, "HD 面不再套字級倍率");
    assert_eq!(g.font.as_mut().unwrap().width("索爾 Thor 日本語", 1.0), before, "HD changed wrapping metrics");
    // 螢幕上沒有畫任何像素：HD 文字不畫進邏輯畫面。
    assert!(screen.pix.iter().all(|&b| b == 0), "HD 記錄時仍畫進了邏輯畫面");
    g.clear_modern_hd_text();
    assert!(g.modern_hd_text.as_ref().unwrap().runs.is_empty(), "opaque native panel left previous text");
    done(&mut g);
    assert!(g.font.as_ref().unwrap().hd.is_none(), "HD recording leaked outside Draw");
}

#[test]
fn font_draw_records_only_on_the_bound_screen_and_in_call_order() {
    let Some(f) = real_font() else { return };
    let mut g = hd_game(f);
    g.font_nm = load_font_sized(28.0);
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut other = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let _ = g.begin_modern_hd_text(&screen);
    g.font.as_mut().unwrap().draw(&mut screen, "甲", 1.0, 2.0, 1.0, WHITE);
    g.font_nm.as_mut().unwrap().draw(&mut screen, "乙", 3.0, 4.0, 1.0, WHITE);
    // 別的畫面（Go 的 `f.hd.scene != dst`）照常畫進去，不記錄。
    g.font.as_mut().unwrap().draw(&mut other, "丙", 5.0, 6.0, 1.0, WHITE);
    assert!(other.pix.iter().any(|&b| b != 0));
    // 文字列直接追加（Go `g.modernHDText.runs = append(...)`）與字型記錄共用同一份清單，順序即呼叫順序。
    let direct = run_of(&g, "丁", 7.0, 8.0, 18.0);
    g.modern_hd_text.as_ref().unwrap().runs.push(direct);
    g.font.as_mut().unwrap().draw(&mut screen, "戊", 9.0, 10.0, 1.5, WHITE);
    let texts: Vec<String> = g.modern_hd_text.as_ref().unwrap().runs.to_vec().into_iter().map(|r| r.text).collect();
    assert_eq!(texts, ["甲", "乙", "丁", "戊"]);
    let runs = g.modern_hd_text.as_ref().unwrap().runs.to_vec();
    assert_eq!(runs[1].pixels, 28.0, "font_nm 的基準尺寸");
    assert_eq!(runs[3].pixels, 27.0, "scale 1.5 → round(18×1.5)");
    // 沒有畫面的一幀（呈現回報）：框存在，字型的 draw 不記錄。
    let mut g2 = hd_game(real_font().unwrap());
    g2.begin_present_frame();
    assert!(g2.modern_hd_text.is_some());
    let mut screen2 = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g2.font.as_mut().unwrap().draw(&mut screen2, "甲", 1.0, 2.0, 1.0, WHITE);
    assert!(g2.modern_hd_text.as_ref().unwrap().runs.is_empty());
}

#[test]
fn present_frame_binds_and_unbinds_the_fonts() {
    let Some(f) = real_font() else { return };
    let mut g = hd_game(f);
    // 啟動被擋的畫面只畫一行字（`font.Draw(screen, loadErr, ...)`），夠走完 `Draw` 的開頭與收尾。
    g.startup_blocked = true;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw(&mut screen);
    // `draw` 結束時字型已解綁，框留給 `window_layers`。
    assert!(g.font.as_ref().unwrap().hd.is_none());
    assert_eq!(g.modern_hd_text.as_ref().unwrap().runs.len(), 1, "啟動被擋的訊息應進 HD 文字層");
    // 忠實模式：每幀開頭清掉。
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    g.draw(&mut screen);
    assert!(g.modern_hd_text.is_none());
}

#[test]
fn freeze_layout_records_clip_size_and_offset_once() {
    let run = ModernHDTextRun { x: 10.4, y: 20.6, clip: rect(8, 18, 40, 30), ..Default::default() }.freeze_layout();
    assert_eq!(run.layout_size, Point { x: 32, y: 12 });
    assert_eq!(run.layout_offset, Point { x: 8 - 10, y: 18 - 21 });
    // 已凍結的不再改；沒有裁切框的不凍結。
    let moved = ModernHDTextRun { x: 50.0, y: 50.0, ..run.clone() }.freeze_layout();
    assert_eq!((moved.layout_size, moved.layout_offset), (run.layout_size, run.layout_offset));
    assert_eq!(ModernHDTextRun::default().freeze_layout().layout_size, Point::default());
}

#[test]
fn text_face_scales_with_font_scale_and_shrinks_into_the_frozen_layout() {
    let Some(f) = real_font() else { return };
    let g = hd_game(f);
    let mut font = (*g.modern_hd_run_font().unwrap()).clone();
    // 沒有 clip：size = round(base × normalize(scale))，不縮。
    let run = run_of(&g, "索爾 Thor", 10.0, 20.0, 18.0);
    let (face, baseline) = modern_hd_text_face(&mut font, &run, 1.0).unwrap();
    assert_eq!(face.size, 54.0);
    let (_, asc) = font.face_for(54);
    assert_eq!(baseline, 60.0 + asc);
    let (face, _) = modern_hd_text_face(&mut font, &run, 1.25).unwrap();
    assert_eq!(face.size, (54.0 * normalize_font_scale(1.25)).round());
    // userScaled：不套 `fontScale`，也不縮。
    let scaled = ModernHDTextRun { user_scaled: true, ..run.clone() };
    assert_eq!(modern_hd_text_face(&mut font, &scaled, 1.6).unwrap().0.size, 54.0);
    // 大字級＋很窄的 clip：縮到文字裝進凍結的版面或回到基準字級。
    let narrow = ModernHDTextRun { clip: rect(10, 20, 40, 40), ..run.clone() };
    let big = modern_hd_text_face(&mut font, &narrow, 1.6).unwrap().0.size;
    assert!((54.0..=(54.0 * normalize_font_scale(1.6)).round()).contains(&big));
    let roomy = ModernHDTextRun { clip: rect(10, 20, 400, 80), ..run.clone() };
    assert_eq!(
        modern_hd_text_face(&mut font, &roomy, 1.6).unwrap().0.size,
        (54.0 * normalize_font_scale(1.6)).round(),
        "放得下就不縮"
    );
    // inkTop：基線取字形上緣。
    let ink = ModernHDTextRun { ink_top: true, ..run.clone() };
    let (face, baseline) = modern_hd_text_face(&mut font, &ink, 1.0).unwrap();
    let measure = font.measure.0.clone().unwrap();
    assert_eq!(baseline, 60.0 - measure.bound_string(&face, &ink.text).min.y as f64);
}

fn lit(surface: &Picture, r: Rectangle) -> usize {
    let mut n = 0;
    for y in r.min.y..r.max.y {
        for x in r.min.x..r.max.x {
            if surface.pix[((y * surface.width + x) * 4 + 3) as usize] != 0 {
                n += 1;
            }
        }
    }
    n
}

#[test]
fn text_surface_draws_inside_clip_with_the_run_color() {
    let Some(f) = real_font() else { return };
    let g = hd_game(f);
    let free = run_of(&g, "索爾", 100.0, 100.0, 18.0);
    let clipped = ModernHDTextRun {
        clip: rect(100, 100, 108, 120),
        color: ColorRgba { r: 200, g: 100, b: 50, a: 255 },
        ..free.clone()
    };
    let surface = render_modern_hd_text(std::slice::from_ref(&free), "zh-Hant", 1.0);
    assert_eq!((surface.width, surface.height), (1920, 1200));
    assert!(lit(&surface, rect(300, 300, 400, 360)) > 0, "字畫在 round(x×3) 起、基線以上");
    assert_eq!(lit(&surface, rect(0, 0, 1920, 290)), 0);
    // clip（邏輯座標）乘 3 後裁切：只剩 (300,300)–(324,360) 之內。
    let surface = render_modern_hd_text(&[clipped], "zh-Hant", 1.0);
    assert!(lit(&surface, rect(300, 300, 324, 360)) > 0);
    assert_eq!(lit(&surface, rect(324, 0, 1920, 1200)), 0, "clip 右側不該有字");
    // 顏色：被填滿的像素取文字列的顏色（預乘，alpha 255 時直接相等）。
    let solid = (300..324)
        .flat_map(|x| (300..360).map(move |y| (x, y)))
        .find(|&(x, y)| surface.pix[((y * 1920 + x) * 4 + 3) as usize] == 255);
    if let Some((x, y)) = solid {
        let at = ((y * 1920 + x) * 4) as usize;
        assert_eq!(&surface.pix[at..at + 4], &[200, 100, 50, 255]);
    }
    // clip 與文字面不相交的文字列直接略過。
    let off = ModernHDTextRun { clip: rect(700, 500, 710, 510), ..free };
    assert_eq!(lit(&render_modern_hd_text(&[off], "zh-Hant", 1.0), rect(0, 0, 1920, 1200)), 0);
}

#[test]
fn text_surface_uses_the_regional_font_of_the_locale() {
    let Some(f) = real_font() else { return };
    let g = hd_game(f);
    // 「直」在 TC 與 JP 的字形不同（Noto 的區域字形差異）；至少要用到各自的字型資料。
    let run = run_of(&g, "直骨令刃海", 100.0, 100.0, 18.0);
    let tc = render_modern_hd_text(std::slice::from_ref(&run), "zh-Hant", 1.0);
    let jp = render_modern_hd_text(std::slice::from_ref(&run), "ja", 1.0);
    let fallback = render_modern_hd_text(&[run], "xx", 1.0);
    assert!(lit(&tc, rect(0, 0, 1920, 1200)) > 0 && lit(&jp, rect(0, 0, 1920, 1200)) > 0);
    // 沒有該語系時用原字型（索引 0 即日文版），所以等於 ja。
    assert_eq!(fallback, jp);
    assert_ne!(tc, jp, "TC 與 JP 區域字形相同，沒有用到區域字型");
}

#[test]
fn text_layer_caches_by_run_content_and_follows_the_dac_rules() {
    let Some(f) = real_font() else { return };
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut g = hd_game(f);
    g.begin_present_frame_on(&screen);
    g.font.as_mut().unwrap().draw(&mut screen, "索爾", 40.0, 50.0, 1.0, WHITE);
    let first = g.window_layers();
    assert_eq!(first.len(), 1);
    let layer = &first[0];
    assert_eq!(layer.band, WindowLayerBand::AboveGame);
    assert_eq!(layer.rect, rect(0, 0, 640, 400));
    assert_eq!((layer.image.width, layer.image.height), (1920, 1200));
    assert_eq!(layer.brightness, 1.0);
    // 文字列沒變：回同一個 Arc（外殼不重傳貼圖）；每幀快照重拍也一樣。
    g.unbind_modern_hd_text();
    g.begin_present_frame_on(&screen);
    g.font.as_mut().unwrap().draw(&mut screen, "索爾", 40.0, 50.0, 1.0, WHITE);
    let again = g.window_layers();
    assert!(Arc::ptr_eq(&first[0].image, &again[0].image), "內容沒變卻換了貼圖");
    // 內容變了就換。
    g.font.as_mut().unwrap().draw(&mut screen, "雷", 60.0, 50.0, 1.0, WHITE);
    let changed = g.window_layers();
    assert!(!Arc::ptr_eq(&first[0].image, &changed[0].image));
    // 沒有文字列、沒有金幣面板：不出圖層。
    g.clear_modern_hd_text();
    assert!(g.window_layers().is_empty());
    // 淡入淡出的亮度；全白、全黑與 DAC 全黑隱藏；說明畫面與暫時介面不影響（Go `DrawFinalScreen` 最後一組）。
    g.font.as_mut().unwrap().draw(&mut screen, "索爾", 40.0, 50.0, 1.0, WHITE);
    g.fade = Some(StoryFade { out: true, t: 3, total: 4, ..Default::default() });
    assert_eq!(g.window_layers()[0].brightness, 0.25);
    g.fade = None;
    g.transient_ui = true;
    g.help_visible = true;
    assert_eq!(g.window_layers().len(), 1);
    (g.transient_ui, g.help_visible) = (false, false);
    g.native_full_dac_white = true;
    assert!(g.window_layers().is_empty());
    g.native_full_dac_white = false;
    g.native_full_dac_black = true;
    assert!(g.window_layers().is_empty());
    g.native_full_dac_black = false;
    g.native_map_dac = vec![0; 768];
    assert!(g.window_layers().is_empty());
    g.native_map_dac = vec![1; 768];
    assert_eq!(g.window_layers().len(), 1);
}

#[test]
fn help_screen_clears_the_hd_text_then_help_text_is_recorded() {
    let Some(f) = real_font() else { return };
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut g = hd_game(f);
    g.help_visible = true;
    g.begin_present_frame_on(&screen);
    g.font.as_mut().unwrap().draw(&mut screen, "底下的畫面", 40.0, 50.0, 1.0, WHITE);
    g.finish_present_frame();
    assert!(g.modern_hd_text.as_ref().unwrap().runs.is_empty(), "說明畫面沒有清掉 HD 文字");
    // 說明文字在清除之後畫，字型這時仍綁著框（Go 的收尾 `defer` 最後才跑），進 HD 文字層。
    g.font.as_mut().unwrap().draw(&mut screen, "說明", 40.0, 50.0, 1.0, WHITE);
    assert_eq!(g.modern_hd_text.as_ref().unwrap().runs.len(), 1);
    g.unbind_modern_hd_text();
    assert!(g.font.as_ref().unwrap().hd.is_none());
}

#[test]
fn indexed_capture_handle_is_shared_like_a_go_pointer() {
    let capture = ModernHDIndexedText::new(vec![ColorRgba::default(); 256]);
    let alias = capture.clone();
    alias.lock().runs.push(ModernHDTextRun { text: "x".into(), ..Default::default() });
    assert!(capture.same(&alias));
    assert_eq!(capture.lock().runs.len(), 1);
    let other = ModernHDIndexedText::default();
    assert!(!capture.same(&other));
    assert_eq!(
        modern_hd_native_text_color(&capture.lock().palette, 0xcd),
        ColorRgba { r: 240, g: 244, b: 255, a: 255 }
    );
}

#[test]
fn shop_text_capture_keeps_only_the_upper_rows_when_cleared() {
    let mut g = Game { font: Some(Font::default()), ..Default::default() };
    assert!(!g.modern_hd_shop_text());
    let capture = ModernHDIndexedText::new(Vec::new());
    for y in [10.0, 219.0, 220.0, 300.0] {
        capture.lock().runs.push(ModernHDTextRun { y, ..Default::default() });
    }
    g.font.as_mut().unwrap().indexed_hd = Some(capture.clone());
    assert!(g.modern_hd_shop_text());
    g.clear_modern_hd_shop_text();
    let ys: Vec<f64> = capture.lock().runs.iter().map(|r| r.y).collect();
    assert_eq!(ys, [10.0, 219.0]);
}

// ---- font.go 的區域字型 ----

#[test]
fn regional_sans_fonts_match_their_family_names() {
    if !cjk_font_available() {
        return;
    }
    let f = load_font().unwrap();
    assert_eq!(f.hd_fonts.len(), 4);
    // 每個區域字型都是同一份 TTC 的成員，ja 與 en 同為索引 0，zh-Hant 是 3、zh-Hans 是 2。
    let index = |locale: &str| f.hd_fonts[locale].sf.as_ref().unwrap().index;
    assert_eq!((index("zh-Hant"), index("zh-Hans"), index("ja"), index("en")), (3, 2, 0, 0));
    assert!(f.hd_fonts.values().all(|r| r.base == FONT_SIZE && r.hd_heavy.is_none()));
    // 缺襯線字型時（測試映像只掛 Sans）沿用無襯線區域字型；`load_hd_regional_fonts` 找不到就回空，不是錯誤。
    assert!(load_hd_regional_fonts(18.0, "SemiBold", &["/nonexistent/hd-serif.ttc".to_string()]).is_empty());
    // 拿 Sans 當襯線：家族名對不上，四個語系都不成立，回空。
    assert!(load_hd_regional_fonts(18.0, "SemiBold", &[NOTO_SANS_PATH.to_string()]).is_empty());
    let sized = load_font_sized(28.0).unwrap();
    assert!(sized.hd_fonts.values().all(|r| r.base == 28.0));
    // 區域字型的量測與原字型同一個介面：同一個字在 TC 與 JP 的寬度可以不同，但都量得到。
    let mut tc = f.hd_fonts["zh-Hant"].clone();
    assert!(tc.width("索爾", 1.0) > 0.0);
}

const NOTO_SANS_PATH: &str = crate::test_support::NOTO_SANS_CJK_REGULAR_PATH;

/// 襯線版（需要主機的 `NotoSerifCJK-SemiBold.ttc`、`-Black.ttc`，`tools/rust_r6_hd_text.sh` 唯讀掛載）。
#[test]
#[ignore = "需要 NotoSerifCJK-SemiBold／Black（tools/rust_r6_hd_text.sh）"]
fn real_serif_fonts_replace_the_sans_regional_set_with_heavy_variants() {
    let f = load_font().expect("load_font");
    assert_eq!(f.hd_fonts.len(), 4);
    for (locale, face) in &f.hd_fonts {
        assert!(face.hd_heavy.is_some(), "{locale} 沒有 Black 版 hdHeavy");
        // 區域字型來自襯線檔（資料位元組不是 Sans 那份）。
        assert!(face.sf.as_ref().unwrap().data.len() > 25_000_000, "{locale}");
    }
    assert!(!Arc::ptr_eq(&f.hd_fonts["zh-Hant"].sf.as_ref().unwrap().data, &f.sf.as_ref().unwrap().data));
    // 使用者字級同時套到區域字型與 heavy（`apply_font_scale`）。
    let mut g = Game { font: Some(f), ..Default::default() };
    g.apply_font_scale(1.25);
    let tc = &g.font.as_ref().unwrap().hd_fonts["zh-Hant"];
    assert_eq!(tc.user_scale, normalize_font_scale(1.25));
    assert_eq!(tc.hd_heavy.as_ref().unwrap().user_scale, tc.user_scale);
}
