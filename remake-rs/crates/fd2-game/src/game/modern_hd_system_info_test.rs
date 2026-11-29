//! #331 第二片：戰場資訊的 HD 介面測試。
//!
//! 已移植的 Go 測試：`TestModernHDSystemInfoOriginalInkAndNumbers`（數字欄位的位置、順序與墨色逐像素同獨立繪製）、
//! `TestModernHDSystemInfoChapter16UsesNativePartyBranch`、`TestModernHDSystemInfoAllChapterSourcesAndFrozenData`（30
//! 章的來源、合成與凍結資料）、`TestModernHDSystemInfoRejectsSourcesAndPublishesAtomically`（`stage` 的發布部分以
//! `stage_modern_hd_system_info` 回傳值取代 Go 的閉包）。
//! 未移植：`*GPU*` 測試。
//! Rust 新增：語系文字（`localizeSystemInfo`）、開收動畫逐格的清除區域與圖層、忠實模式與只開 F2 不走 HD 分支。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::cjk_font_available;

fn info_source() -> Option<(Game, campaign::NativeSystemInfoInput)> {
    if !cjk_font_available() {
        return None;
    }
    crate::test_support::input("FD2_ASSET_PACK", "ui")?;
    let assets = load_native_system_info_assets().expect("system info assets")?;
    let glyphs = load_native_battle_name_assets().expect("glyphs").1;
    let strings = assets.numbers.strings.clone().expect("FDTXT");
    let mut input = campaign::NativeSystemInfoInput {
        raw_chapter: 0,
        raw_round: 255,
        currency: 99_999_999,
        raw_camp_counts: [12, 34, 56],
        ..Default::default()
    };
    for i in 0..2 {
        input.lines[i] = strings.words(597 + i as i64).expect("words");
    }
    let g = Game {
        native_system_info_assets: Some(assets),
        native_battle_glyphs: glyphs,
        font: Some(load_font().expect("real Noto font required")),
        ..Default::default()
    };
    Some((g, input))
}

fn info_palette() -> ColorPalette {
    (0..256).map(|i| ColorRgba { r: i as u8, g: i as u8, b: i as u8, a: 255 }).collect()
}

/// Go `TestModernHDSystemInfoOriginalInkAndNumbers`。
#[test]
fn original_ink_and_numbers() {
    let Some((mut g, input)) = info_source() else { return };
    let mut p = freeze_modern_hd_system_info(g.native_system_info_assets.as_ref(), &input, &g.native_battle_glyphs)
        .expect("freeze");
    let palette = info_palette();
    p.compose(g.font.as_mut(), &palette).expect("compose");
    let picture = p.picture.clone().unwrap();
    // Literal native values and camp order, independently drawn at the original starts.
    // This catches swapped counts, lost zeroes and inks.
    for (text, x, y, w, ink) in [
        ("01", 143, 24, 12, 16),
        ("255", 188, 24, 18, 16),
        ("99999999", 140, 176, 48, 169),
        ("12", 120, 159, 12, 16),
        ("56", 182, 159, 12, 16),
        ("34", 228, 159, 12, 16),
    ] {
        let r = rect(x * 6, y * 6, (x + w) * 6, (y + 8) * 6);
        let (width, height) = (r.max.x - r.min.x, r.max.y - r.min.y);
        let mut expected = Picture::new_image(width, height);
        expected.fill(palette[74]);
        let mut font = g.font.clone().unwrap();
        paint_modern_battle_panel_ink(&mut expected, &mut font, text, rect(0, 0, width, height), 48, palette[ink])
            .expect("independent ink");
        for row in 0..height {
            for col in 0..width {
                assert_eq!(
                    screen_px(&expected, col, row),
                    screen_px(&picture, r.min.x + col, r.min.y + row),
                    "numeric field {text} differs at {col},{row}"
                );
            }
        }
    }
    // The actual source face is bright. Shadow index76 must not be used as the foreground.
    assert!(p.colours[4] == 169 && p.colours[4] != 76, "caption used native shadow");
    let assets = g.native_system_info_assets.as_ref().unwrap();
    let mut bad = assets.clone();
    bad.panels[0].indexed[0] ^= 1;
    assert!(
        freeze_modern_hd_system_info(Some(&bad), &input, &g.native_battle_glyphs).is_err(),
        "wrong source pixels admitted"
    );
}

/// 畫面測試用的遊戲：戰場資訊的原生來源（Go `nativeSystemInfoRuntimeTestGame`）加字型、字模與語系。
fn info_game(interface: &str, locale: &str) -> Option<Game> {
    let (mut g, _) = info_source()?;
    let mut unit = battle::Unit::default();
    (unit.native_record_byte5, unit.has_native_record_byte5) = (0x80, true);
    (unit.native_record_byte6, unit.has_native_record_byte6) = (0, true);
    (unit.battle_fig, unit.has_battle_fig) = (1, true);
    (unit.native_record_race, unit.has_native_record_race) = (1, true);
    let mut st = battle::State::default();
    (st.units, st.native_round_counter) = (vec![unit], 3);
    g.st = Some(st);
    g.handler_chapter = 0;
    g.gold = 123;
    g.native_map_vga = vec![0; fdother::NATIVE_SYSTEM_INFO_BYTES];
    g.native_map_dac = vec![30; 256 * 3];
    g.interface_mode = interface.into();
    if !locale.is_empty() {
        g.locale_id = locale.into();
        g.locale_catalog = load_official_locale(locale).expect("locale");
    }
    Some(g)
}

/// Go `TestModernHDSystemInfoChapter16UsesNativePartyBranch`：HD 介面下第 16 章的目標文字依 18 號隊員在不在而不同。
#[test]
fn chapter16_uses_the_native_party_branch() {
    for present in [false, true] {
        let Some(mut g) = info_game(PLAYER_INTERFACE_HD, "") else { return };
        g.handler_chapter = 16;
        g.party_members.insert(18, present);
        let s = g.prepare_native_system_info_ui().expect("prepare");
        let index = if present { 630 } else { 628 };
        let want =
            g.native_system_info_assets.as_ref().unwrap().numbers.strings.as_ref().unwrap().words(index).unwrap();
        assert_eq!(s.input.lines[1], want, "chapter16 branch {present}");
        assert!(s.input.raw_chapter == 16 && s.input.raw_round == 3 && s.input.currency == 123);
        assert!(s.hd.as_ref().is_some_and(|hd| hd.picture.is_some()), "HD 介面沒有預備 HD 圖");
    }
}

/// Go `TestModernHDSystemInfoAllChapterSourcesAndFrozenData`。
#[test]
fn all_chapter_sources_and_frozen_data() {
    let Some((mut g, mut input)) = info_source() else { return };
    let screen = [(109, 19, 211, 36), (75, 37, 245, 154), (75, 155, 245, 171), (129, 172, 192, 187)];
    let strings = g.native_system_info_assets.as_ref().unwrap().numbers.strings.clone().unwrap();
    for chapter in 0..30i64 {
        input.raw_chapter = chapter as u8;
        for i in 0..2 {
            input.lines[i] = strings.words(597 + chapter * 2 + i as i64).unwrap();
        }
        let mut p = freeze_modern_hd_system_info(g.native_system_info_assets.as_ref(), &input, &g.native_battle_glyphs)
            .unwrap_or_else(|e| panic!("{chapter} {e}"));
        p.compose(g.font.as_mut(), &info_palette()).unwrap_or_else(|e| panic!("{chapter} {e}"));
        assert!(p.lines[0].len() <= 2 && p.lines[1].len() <= 2, "unbounded rows");
        let picture = p.picture.clone().unwrap();
        for y in 0..1200i64 {
            for x in 0..1920i64 {
                let inside =
                    screen.iter().any(|&(x0, y0, x1, y1)| x >= x0 * 6 && x < x1 * 6 && y >= y0 * 6 && y < y1 * 6);
                assert_eq!(
                    screen_px(&picture, x, y)[3] == 255,
                    inside,
                    "source escaped original panels {chapter} {x} {y}"
                );
            }
        }
        let (before, art) = (p.digest, p.picture.clone().unwrap());
        let mut palette = info_palette();
        palette[224] = ColorRgba { a: 255, ..Default::default() }; // Original DAC pulse, outside used colours.
        p.compose(g.font.as_mut(), &palette).expect("recompose");
        assert!(Arc::ptr_eq(p.picture.as_ref().unwrap(), &art), "unused cycle rebuilt art");
        input.lines[0][0] += 1;
        assert!(p.input.lines[0][0] != input.lines[0][0] && p.digest == before, "frozen data changed");
    }
}

/// Go `TestModernHDSystemInfoRejectsSourcesAndPublishesAtomically`。
#[test]
fn rejects_sources_and_stages_atomically() {
    let Some((mut g, input)) = info_source() else { return };
    for mut bad in [
        campaign::NativeSystemInfoInput { raw_chapter: 30, ..Default::default() },
        campaign::NativeSystemInfoInput { currency: 100_000_000, ..Default::default() },
        campaign::NativeSystemInfoInput { raw_camp_counts: [-1, 0, 0], ..Default::default() },
        campaign::NativeSystemInfoInput { raw_camp_counts: [100, 0, 0], ..Default::default() },
    ] {
        bad.lines = input.lines.clone();
        assert!(
            freeze_modern_hd_system_info(g.native_system_info_assets.as_ref(), &bad, &g.native_battle_glyphs).is_err(),
            "bad scalar admitted"
        );
    }
    assert!(modern_system_info_lines(&[0xfffe, 0xfffe], &g.native_battle_glyphs).is_err(), "empty rows admitted");
    assert!(modern_system_info_lines(&[0xfffd], &g.native_battle_glyphs).is_err(), "unknown glyph admitted");
    let mut good = freeze_modern_hd_system_info(g.native_system_info_assets.as_ref(), &input, &g.native_battle_glyphs)
        .expect("freeze");
    let mut palette = info_palette();
    good.compose(g.font.as_mut(), &palette).expect("compose");
    let before = good.picture.clone().unwrap().read_pixels().to_vec();
    // 單色不透明檢查：背景色半透明就拒收，且不動已發布的圖。
    palette[good.colours[0] as usize].a = 100;
    assert!(good.compose(g.font.as_mut(), &palette).is_err());
    assert_eq!(good.picture.as_ref().unwrap().read_pixels(), before.as_slice(), "bad palette published");
    // 主題準備失敗：狀態不改。
    g.native_system_info_ui = Some(NativeSystemInfoUIState { input, palette: info_palette(), ..Default::default() });
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    g.native_battle_glyphs = BTreeMap::new();
    assert!(g.stage_modern_hd_system_info(true).is_err());
    assert!(g.native_system_info_ui.as_ref().unwrap().hd.is_none(), "bad theme source published");
    assert!(g.stage_modern_hd_system_info(false).unwrap().is_none(), "沒有 HD 美術也備了圖");
}

/// 語系文字：官方語系目錄提供八個標題與兩行條件文字；來源字詞與目錄的出處不符就拒收。
#[test]
fn locale_catalog_replaces_captions_and_conditions() {
    for locale in ["zh-Hant", "en"] {
        let Some(mut g) = info_game(PLAYER_INTERFACE_HD, locale) else { return };
        let state = g.prepare_native_system_info_ui().unwrap_or_else(|e| panic!("{locale} {e}"));
        let hd = state.hd.as_ref().expect("HD 圖");
        assert!(hd.captions.iter().all(|caption| !caption.is_empty()), "{locale} 標題沒有換成目錄文字");
        assert!(hd.lines.iter().all(|rows| !rows.is_empty() && rows.len() <= 2));
        if locale == "en" {
            assert_eq!(
                hd.captions[0].trim_end_matches('·'),
                g.locale_catalog.as_ref().unwrap().format("battle.info.map", &[]).unwrap().trim_end_matches('·')
            );
        }
        // 目錄的出處被改掉：拒收。
        let mut catalog = g.locale_catalog.clone().unwrap();
        catalog.entries.get_mut("battle.info.map").unwrap().source_string_id.push('x');
        let mut p = hd.clone();
        assert!(g.localize_system_info(&mut p, state.text_index, Some(&catalog)).is_err());
        // 目錄缺席、索引不合法：拒收。
        assert!(g.localize_system_info(&mut p, state.text_index, None).is_err());
        assert!(g.localize_system_info(&mut p, 596, g.locale_catalog.as_ref()).is_err());
    }
}

/// 開收動畫逐格：HD 介面清掉該格的複製區域（原生畫格不畫）、標記已畫，圖層貼上同樣區域的 HD 子範圍；
/// 忠實模式與只開 F2 都不走 HD 分支。
#[test]
fn draw_clears_the_native_regions_and_layers_present_the_hd_art() {
    let Some(mut g) = info_game(PLAYER_INTERFACE_HD, "zh-Hant") else { return };
    let state = g.prepare_native_system_info_ui().expect("prepare");
    g.native_system_info_ui = Some(state);
    for phase in ["opening", "steady", "closing"] {
        let count = match phase {
            "steady" => 1,
            _ => 12,
        };
        for frame in 0..count {
            {
                let state = g.native_system_info_ui.as_mut().unwrap();
                (state.phase, state.frame, state.drawn) = (phase.to_string(), frame, false);
            }
            let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
            screen.fill(ColorRgba { r: 200, g: 100, b: 50, a: 255 });
            assert!(g.draw_native_system_info_ui(&mut screen), "{phase} {frame}：{}", g.load_err);
            assert!(g.load_err.is_empty(), "{}", g.load_err);
            let state = g.native_system_info_ui.as_ref().unwrap();
            assert!(state.drawn && state.hd_presented, "{phase} {frame} 沒有標記已畫");
            let regions = fdother::native_system_info_regions(phase, frame).unwrap();
            for region in &regions {
                let (dx, dy) = region.destination;
                let (w, h) = (region.source.dx(), region.source.dy());
                assert_eq!(screen_px(&screen, dx * 2, dy * 2)[3], 0, "{phase} {frame}：複製區域沒有清掉");
                assert_eq!(screen_px(&screen, (dx + w) * 2 - 1, (dy + h) * 2 - 1)[3], 0);
            }
            let mut layers = Vec::new();
            g.append_modern_hd_system_info_layers(&mut layers, 1.0);
            assert_eq!(layers.len(), regions.len(), "{phase} {frame} 圖層數與複製區域不同");
            for (layer, region) in layers.iter().zip(&regions) {
                let r = region.source;
                assert_eq!(layer.source, Some(rect(r.min_x * 6, r.min_y * 6, r.max_x * 6, r.max_y * 6)));
                assert_eq!(
                    layer.rect,
                    rect(
                        region.destination.0 * 2,
                        region.destination.1 * 2,
                        (region.destination.0 + r.dx()) * 2,
                        (region.destination.1 + r.dy()) * 2
                    )
                );
                assert_eq!(layer.image.width, 1920);
            }
        }
    }
    // 準備失敗時不畫：訊息存在 load_err、回報已處理但沒有標記已畫。
    g.native_battle_glyphs = BTreeMap::new();
    g.native_system_info_ui.as_mut().unwrap().hd = None;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    {
        let state = g.native_system_info_ui.as_mut().unwrap();
        (state.phase, state.frame, state.drawn, state.hd_presented) = ("steady".into(), 0, false, false);
    }
    assert!(g.draw_native_system_info_ui(&mut screen));
    assert!(!g.load_err.is_empty());
    assert!(
        !g.native_system_info_ui.as_ref().unwrap().drawn && !g.native_system_info_ui.as_ref().unwrap().hd_presented
    );
    let mut layers = Vec::new();
    g.append_modern_hd_system_info_layers(&mut layers, 1.0);
    assert!(layers.is_empty(), "失敗後仍輸出 HD 圖層");
}

/// 忠實模式與只開 HD 美術（F2）：不預備 HD 圖、不清畫面，畫原版索引畫格。
#[test]
fn original_and_art_only_modes_keep_the_native_frames() {
    for interface in [PLAYER_INTERFACE_ORIGINAL, ""] {
        let Some(mut g) = info_game(interface, "zh-Hant") else { return };
        let state = g.prepare_native_system_info_ui().expect("prepare");
        assert!(state.hd.is_none(), "{interface:?}：原版介面預備了 HD 圖");
        g.native_system_info_ui = Some(state);
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        assert!(g.draw_native_system_info_ui(&mut screen), "{}", g.load_err);
        let state = g.native_system_info_ui.as_ref().unwrap();
        assert!(state.drawn && !state.hd_presented && state.hd.is_none());
        assert_eq!(screen_px(&screen, 400, 300)[3], 255, "原生畫格沒有畫");
        let mut layers = Vec::new();
        g.append_modern_hd_system_info_layers(&mut layers, 1.0);
        assert!(layers.is_empty());
    }
}
