//! Go 沒有 `modern_hd_shop_digits_test.go`；這裡驗證 `modernHDDecimalSprite`、`modernHDDecimalFrames`、
//! `beginModernHDShopDigits` 的契約：佔位字模在原生合成器寫入時記錄「這個位置畫這個數字」，同一個位置只留最新一筆，
//! 沒有遮罩的圖格（封存直讀）維持原樣，收尾換回原本的圖格。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::cjk_font_available;

fn digits_game() -> Option<Game> {
    if !cjk_font_available() {
        return None;
    }
    let mut game = shop_game(1, None, "menu")?;
    game.font = Some(load_font().unwrap());
    game.modern_hd_text = Some(ModernHDTextFrame { font: game.modern_hd_run_font(), ..Default::default() });
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    game.font.as_mut().unwrap().indexed_hd = Some(ModernHDIndexedText::new(palette));
    Some(game)
}

#[test]
fn decimal_sprite_records_its_digit_where_the_native_compositor_writes() {
    let Some(mut game) = digits_game() else { return };
    let source = game.native_class_ui.as_ref().unwrap().digits[3].clone();
    assert!(!source.indexed.is_empty() && source.mask.len() == source.indexed.len(), "分離素材應有遮罩");
    let sprite = game.modern_hd_decimal_sprite(&source, 3);
    assert!(sprite.has_blit_callback());
    assert!(sprite.mask.iter().all(|&m| m == 0), "佔位字模不寫原生像素");
    let capture = game.font.as_ref().unwrap().indexed_hd.clone().unwrap();
    let mut dst = vec![0u8; 320 * 200];
    // 原生合成器把字模寫在 (x, y)：回呼收到的是寫入點（字模自己的偏移加目的端位置）。
    sprite.blit_at(&mut dst, 320, 40 * 320 + 100, -1).unwrap();
    assert!(dst.iter().all(|&b| b == 0), "原生像素被寫了");
    let runs = capture.lock().runs.clone();
    assert_eq!(runs.len(), 1);
    let run = &runs[0];
    assert_eq!(run.text, "3");
    assert!(run.ink_top && run.font.is_some());
    assert_eq!(run.pixels, 20.0);
    assert_eq!((run.x, run.y), (run.clip.min.x as f64, run.clip.min.y as f64));
    assert_eq!((rect_dx(&run.clip), rect_dy(&run.clip)), (source.width * 2, source.height * 2));
    // 前景取遮罩內最亮的墨色。
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    let brightest = source
        .indexed
        .iter()
        .zip(&source.mask)
        .filter(|(_, m)| **m == 255)
        .map(|(&i, _)| i)
        .max_by_key(|&i| {
            let c = palette[usize::from(i)];
            (i64::from(c.r) + i64::from(c.g) + i64::from(c.b), std::cmp::Reverse(i))
        })
        .unwrap();
    assert_eq!(run.color, modern_hd_native_text_color(&palette, brightest));
    // 同一個位置再畫一次：舊的被換掉，不累積。
    sprite.blit_at(&mut dst, 320, 40 * 320 + 100, -1).unwrap();
    assert_eq!(capture.lock().runs.len(), 1);
    // 別的位置是另一筆。
    sprite.blit_at(&mut dst, 320, 60 * 320 + 100, -1).unwrap();
    assert_eq!(capture.lock().runs.len(), 2);
    // 其他不是 ink_top 的文字列不被當成同位置的舊數字刪掉。
    capture.lock().runs.push(ModernHDTextRun { clip: runs[0].clip, ink_top: false, ..Default::default() });
    sprite.blit_at(&mut dst, 320, 40 * 320 + 100, -1).unwrap();
    assert_eq!(capture.lock().runs.len(), 3);
}

#[test]
fn frames_without_a_mask_keep_their_ordinary_renderer() {
    let Some(mut game) = digits_game() else { return };
    let mut raw = game.native_class_ui.as_ref().unwrap().digits[0].clone();
    raw.mask.clear();
    let same = game.modern_hd_decimal_sprite(&raw, 0);
    assert!(!same.has_blit_callback());
    // 遮罩全 0（沒有墨色）：同樣原樣。
    let mut blank = game.native_class_ui.as_ref().unwrap().digits[0].clone();
    blank.mask.iter_mut().for_each(|m| *m = 0);
    assert!(!game.modern_hd_decimal_sprite(&blank, 0).has_blit_callback());
}

#[test]
fn decimal_frames_replace_only_the_three_verified_banks() {
    let Some(mut game) = digits_game() else { return };
    let digit = game.native_class_ui.as_ref().unwrap().digits[0].clone();
    let source: BTreeMap<i64, fdother::Frame> =
        [30, 31, 40, 41, 42, 51, 52, 118, 119, 128, 129].iter().map(|&i| (i, digit.clone())).collect();
    let out = game.modern_hd_decimal_frames(&source);
    for (&id, frame) in &out {
        assert_eq!(frame.has_blit_callback(), matches!(id, 31..=40 | 42..=51 | 119..=128), "frame {id}");
    }
    assert_eq!(out.len(), source.len());
}

#[test]
fn begin_shop_digits_swaps_for_one_draw_and_restores() {
    let Some(mut game) = digits_game() else { return };
    let before: Vec<bool> =
        game.native_class_ui.as_ref().unwrap().digits.iter().map(|d| d.has_blit_callback()).collect();
    assert!(before.iter().all(|&b| !b));
    let mut restore = game.begin_modern_hd_shop_digits().unwrap();
    assert!(game.native_class_ui.as_ref().unwrap().digits.iter().all(|d| d.has_blit_callback()));
    restore(&mut game);
    assert!(game.native_class_ui.as_ref().unwrap().digits.iter().all(|d| !d.has_blit_callback()));
    // 沒有擷取時什麼都不換。
    game.font.as_mut().unwrap().indexed_hd = None;
    let mut noop = game.begin_modern_hd_shop_digits().unwrap();
    assert!(game.native_class_ui.as_ref().unwrap().digits.iter().all(|d| !d.has_blit_callback()));
    noop(&mut game);
}

#[test]
fn shop_draw_in_hd_text_mode_publishes_runs_and_restores_everything() {
    let Some(mut game) = digits_game() else { return };
    game.font.as_mut().unwrap().indexed_hd = None;
    game.native_battle_glyphs = load_native_battle_name_assets().expect("glyphs").1;
    game.native_shop_mode = "menu".into();
    // 商店文字走本地化路徑，問候語來自語系目錄。
    game.locale_catalog = load_official_locale("zh-Hant").expect("locale");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let digits_before: Vec<bool> =
        game.native_class_ui.as_ref().unwrap().digits.iter().map(|d| d.has_blit_callback()).collect();
    assert!(game.draw_native_shop(&mut screen));
    // 商店選單的文字（問候語等）走本地化路徑，以 HD 文字列記錄；畫完字型的擷取與十進位字模都換回。
    assert!(game.font.as_ref().unwrap().indexed_hd.is_none());
    let digits_after: Vec<bool> =
        game.native_class_ui.as_ref().unwrap().digits.iter().map(|d| d.has_blit_callback()).collect();
    assert_eq!(digits_before, digits_after);
    assert!(!game.modern_hd_text.as_ref().unwrap().runs.is_empty(), "商店文字沒有進 HD 文字層");
}
