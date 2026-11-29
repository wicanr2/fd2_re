//! Rust 補充（R4 E 組）：`draw_modern_battle_panel_ink` 的字級搜尋（Go `modern_hd_battle_panel.go:224`）。
//! Go 的對應測試都以真 TTF 繪字並斷言畫面（列在 R5 清單），這裡以假量測器驗證搜尋與兩個錯誤。

use super::*;

/// 每個字寬 `size / 2`、高 `size`，原點在基線左上。
struct FixedMeasure;

impl TextMeasure for FixedMeasure {
    fn ascent(&self, face: &FontFace) -> Option<f64> {
        Some(face.size)
    }
    fn bound_string(&self, face: &FontFace, s: &str) -> Rectangle {
        let w = s.chars().count() as i64 * face.size as i64 / 2;
        rgba_rect(0, -(face.size as i64), w, 0)
    }
    fn has_glyph(&self, _: &SfntFont, _: char) -> bool {
        true
    }
}

fn measured_font() -> Font {
    Font {
        sf: Some(Arc::new(SfntFont::default())),
        base: 18.0,
        measure: TextMeasurer(Some(Arc::new(FixedMeasure))),
        ..Default::default()
    }
}

#[test]
fn panel_ink_picks_largest_fitting_size_without_drawing() {
    let mut f = measured_font();
    let mut canvas = new_rgba_canvas(894, 252);
    let before = canvas.pix.clone();
    // 30×6 寬 180、高 54 的框：字級 52 時兩字寬 52、高 52，加 2 恰好不超框。
    let rect = rgba_rect(0, 0, 180, 54);
    draw_modern_battle_panel_ink(&mut canvas, &mut f, "HP", rect, 96, ColorRgba::default()).unwrap();
    assert!(f.faces.contains_key(&52) && !f.faces.contains_key(&51), "應停在第一個不超框的字級 52");
    assert_eq!(canvas.pix, before, "R4 不畫字");
}

#[test]
fn panel_ink_reports_go_errors() {
    let mut canvas = new_rgba_canvas(894, 252);
    let mut f = measured_font();
    let err = draw_modern_battle_panel_ink(
        &mut canvas,
        &mut f,
        "很長的名字",
        rgba_rect(0, 0, 30, 20),
        48,
        ColorRgba::default(),
    )
    .unwrap_err();
    assert_eq!(err.message(), "modern HD panel: text exceeds safe rectangle: \"很長的名字\"");
    let mut no_ttf = Font { base: 18.0, ..Default::default() };
    let err = draw_modern_battle_panel_ink(
        &mut canvas,
        &mut no_ttf,
        "HP",
        rgba_rect(0, 0, 180, 54),
        48,
        ColorRgba::default(),
    )
    .unwrap_err();
    assert_eq!(err.message(), "modern HD panel: font unavailable");
}

/// `paint_modern_battle_panel_ink`（#330 第六片）：真 TTF 的字形先以 `RGBA{12,22,38,A}` 在 `pen + (2,2)` 畫陰影，再以墨色畫
/// 前景，只寫入 `rect` 內；字級搜尋與錯誤同預檢版。
#[test]
fn painted_ink_draws_the_shadow_then_the_ink_inside_the_rectangle() {
    if !crate::test_support::cjk_font_available() {
        return;
    }
    let mut font = load_font().unwrap();
    let ink = ColorRgba { r: 240, g: 200, b: 20, a: 255 };
    let background = ColorRgba { r: 30, g: 40, b: 50, a: 255 };
    let mut picture = Picture::new_image(126, 60);
    picture.fill(background);
    let before = picture.clone();
    // 只有左半（寬 63）可寫：右半必須原封不動。
    let area = rgba_rect(0, 6, 63, 54);
    paint_modern_battle_panel_ink(&mut picture, &mut font, "+AP", area, 48, ink).unwrap();
    let pixel = |p: &Picture, x: i64, y: i64| {
        let at = ((y * p.width + x) * 4) as usize;
        [p.read_pixels()[at], p.read_pixels()[at + 1], p.read_pixels()[at + 2], p.read_pixels()[at + 3]]
    };
    let (mut inked, mut shadowed, mut outside_changed) = (0, 0, 0);
    for y in 0..60 {
        for x in 0..126 {
            let now = pixel(&picture, x, y);
            let inside = x < 63 && (6..54).contains(&y);
            if !inside && now != pixel(&before, x, y) {
                outside_changed += 1;
            }
            inked += usize::from(now == [240, 200, 20, 255]);
            shadowed += usize::from(now == [12, 22, 38, 255]);
        }
    }
    assert_eq!(outside_changed, 0, "字形寫到 rect 之外");
    assert!(inked > 20 && shadowed > 10, "應有完整覆蓋的墨色與陰影像素（{inked}、{shadowed}）");
    // 與預檢版選同一個字級（最大且放得進 rect 的）。
    let mut probe = load_font().unwrap();
    let mut canvas = new_rgba_canvas(126, 60);
    draw_modern_battle_panel_ink(&mut canvas, &mut probe, "+AP", area, 48, ink).unwrap();
    assert_eq!(font.faces.keys().collect::<Vec<_>>(), probe.faces.keys().collect::<Vec<_>>());
    // 放不下與沒有字型的錯誤同預檢版。
    let err = paint_modern_battle_panel_ink(
        &mut picture,
        &mut font,
        "很長的名字很長的名字",
        rgba_rect(0, 0, 30, 20),
        48,
        ink,
    )
    .unwrap_err();
    assert!(err.message().starts_with("modern HD panel: text exceeds safe rectangle"));
    let mut no_ttf = Font { base: 18.0, ..Default::default() };
    let err =
        paint_modern_battle_panel_ink(&mut picture, &mut no_ttf, "HP", rgba_rect(0, 0, 126, 60), 48, ink).unwrap_err();
    assert_eq!(err.message(), "modern HD panel: font unavailable");
}
