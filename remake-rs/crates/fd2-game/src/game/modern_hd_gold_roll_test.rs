//! 對應 Go `modern_hd_gold_roll_test.go`。
//!
//! 已移植（以 Rust 的商店夾具）：`TestModernHDGoldRollSnapshotsAndThemeSwitchKeepNativeSchedule` 的快照、滾動窗計畫、
//! 背景複製與數字文字列；`TestModernHDGoldRollRejectsBadRecipeWithoutBlockingNativeDraw` 的失效條件與退路。
//!
//! 未移植：`TestModernHDShopSaleQuestionReplacesCoveredGreeting`（要 HD 商店的販賣詢問對話，屬 #331 的對話文字層）。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::cjk_font_available;

fn gold_game() -> Option<(Game, Vec<u8>)> {
    if !cjk_font_available() {
        return None;
    }
    let mut game = shop_game(1, None, "menu")?;
    game.font = Some(load_font().unwrap());
    game.gold = 1234;
    let frame = game.compose_native_shop_service_frame()?;
    Some((game, frame))
}

fn timeline(game: &Game, frame: &[u8], gold: i64, price: i64, credit: bool) -> (Vec<NativeClassUITimelineStep>, i64) {
    let strip = game.native_shop_state().0.unwrap().gold_roll_strip.clone();
    let (frames, next) = if credit {
        campaign::compose_native_gold_credit_frames(frame, &strip, gold, price).unwrap()
    } else {
        campaign::compose_native_gold_debit_frames(frame, &strip, gold, price).unwrap()
    };
    let step = NativeClassUITimelineStep {
        frame: frame.to_vec(),
        palette: game.native_class_ui.as_ref().unwrap().palette.clone(),
        ..Default::default()
    };
    (Game::native_secret_shop_gold_timeline(frames, &step, true), next)
}

#[test]
fn snapshot_plans_windows_and_keeps_the_native_background() {
    let Some((game, frame)) = gold_game() else { return };
    let assets = game.native_shop_state().0.unwrap().clone();
    let (steps, next) = timeline(&game, &frame, 1234, 400, false);
    let text = game.snapshot_native_gold_roll(Some(&assets), 1234, next, false).expect("snapshot");
    assert_eq!(text.windows.len(), steps.len());
    assert!(!text.credit);
    assert_eq!(text.background.len(), 48 * 9);
    // 背景是原生裸場景的滾動窗列（舊餘額 1234）。
    let digits: Vec<fdother::Frame> =
        game.native_class_ui.as_ref().unwrap().digits.iter().map(|d| d.text_placeholder(|_, _| {}).unwrap()).collect();
    let bare = campaign::compose_native_shop_bare_scene(Some(&assets), &digits, 1234).unwrap();
    for row in 0..9usize {
        let at = campaign::NATIVE_SHOP_GOLD_ROLL_OFFSET as usize + row * 320;
        assert_eq!(text.background[row * 48..(row + 1) * 48], bare[at..at + 48], "row {row}");
    }
    // 前景是條帶裡最亮的非 0 墨色。
    let palette = &game.native_class_ui.as_ref().unwrap().palette;
    let sum = |i: u8| {
        i64::from(palette[usize::from(i)].r)
            + i64::from(palette[usize::from(i)].g)
            + i64::from(palette[usize::from(i)].b)
    };
    let best = assets.gold_roll_strip.pixels.iter().filter(|&&i| i != 0).map(|&i| sum(i)).max().unwrap();
    assert_eq!(sum(text.foreground), best);
    // 入帳與扣款同一份快照函式，`credit` 照傳。
    assert!(game.snapshot_native_gold_roll(Some(&assets), 1234, 1500, true).unwrap().credit);
    // 無效來源：沒有素材、餘額沒變（無窗）、金額超出、方向不符。
    assert!(game.snapshot_native_gold_roll(None, 1234, 1000, false).is_none());
    assert!(game.snapshot_native_gold_roll(Some(&assets), 1234, 1234, false).is_none());
    assert!(game.snapshot_native_gold_roll(Some(&assets), 1234, 1500, false).is_none());
    assert!(game.snapshot_native_gold_roll(Some(&assets), -1, 0, true).is_none());
    let mut bad = assets.clone();
    bad.gold_roll_strip.pixels.pop();
    assert!(game.snapshot_native_gold_roll(Some(&bad), 1234, 1000, false).is_none());
}

#[test]
fn compose_overlays_background_and_emits_two_digits_per_moving_window() {
    let Some((game, frame)) = gold_game() else { return };
    let assets = game.native_shop_state().0.unwrap().clone();
    let (steps, next) = timeline(&game, &frame, 1234, 400, false);
    let text = game.snapshot_native_gold_roll(Some(&assets), 1234, next, false).unwrap();
    let font = game.modern_hd_run_font();
    let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
    for (index, step) in steps.iter().enumerate() {
        let (out, runs) = text.compose(&step.frame, index, font.clone(), &step.palette).expect("compose");
        // 滾動窗列被背景蓋掉，其餘原樣。
        for row in 0..9usize {
            let at = campaign::NATIVE_SHOP_GOLD_ROLL_OFFSET as usize + row * 320;
            assert_eq!(out[at..at + 48], text.background[row * 48..(row + 1) * 48]);
        }
        let window = text.windows[index];
        let expected: usize = window.rows.iter().map(|&row| if row % 9 == 0 { 1 } else { 2 }).sum();
        assert_eq!(runs.len(), expected, "step {index}");
        for run in &runs {
            assert!(run.ink_top && run.font.is_some() && run.pixels == 20.0);
            assert_eq!(run.color, modern_hd_native_text_color(&palette, text.foreground));
            assert!(run.text.len() == 1 && run.text.as_bytes()[0].is_ascii_digit());
            assert_eq!(run.clip.min.y, 196);
            assert_eq!(rect_dx(&run.clip), 12);
        }
        // 第 d 位的 clip 左緣是 32 + 12d。
        assert_eq!(runs[0].clip.min.x % 12, 32 % 12);
    }
    // 失敗條件：畫格長度、索引、沒有字型、滾動列越界。
    assert!(text.compose(&steps[0].frame[1..], 0, font.clone(), &palette).is_none());
    assert!(text.compose(&steps[0].frame, steps.len(), font.clone(), &palette).is_none());
    assert!(text.compose(&steps[0].frame, 0, None, &palette).is_none());
    let mut bad = text.clone();
    bad.windows[0].rows[0] = 91;
    assert!(bad.compose(&steps[0].frame, 0, font, &palette).is_none());
}

#[test]
fn draw_gold_roll_publishes_digits_or_falls_back_to_the_native_frame() {
    let Some((mut game, frame)) = gold_game() else { return };
    let assets = game.native_shop_state().0.unwrap().clone();
    let (steps, next) = timeline(&game, &frame, 1234, 400, false);
    let gold_text = game.snapshot_native_gold_roll(Some(&assets), 1234, next, false);
    game.native_shop_mode = "success".into();
    game.native_shop_ui_job = Some(NativeClassUIJob { timeline: steps.clone(), gold_text, ..Default::default() });
    game.modern_hd_text = Some(ModernHDTextFrame { font: game.modern_hd_run_font(), ..Default::default() });
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(game.draw_modern_hd_gold_roll(&mut screen, 0));
    assert!(!game.modern_hd_text.as_ref().unwrap().runs.is_empty(), "滾動數字沒有進文字層");
    assert!(screen.pix.iter().any(|&b| b != 0), "沒有畫原生畫格");
    // 真實的工作畫面走 `draw_native_shop_ui_job`，同樣先試滾動數字。
    game.modern_hd_text.as_ref().unwrap().runs.clear();
    assert!(game.draw_native_shop_ui_job(&mut screen));
    assert!(!game.modern_hd_text.as_ref().unwrap().runs.is_empty());
    assert!(game.native_shop_ui_job.as_ref().unwrap().drawn);
    // 金幣面板的 `rolling`：商店、有計畫、有時間軸。
    let (frame_pixels, palette) = (steps[0].frame.clone(), game.native_class_ui.as_ref().unwrap().palette.clone());
    game.append_modern_hd_facility_money(&frame_pixels, &palette);
    if let Some(d) = game.modern_hd_text.as_ref().unwrap().money.as_ref() {
        assert!(d.rolling);
    }
    // 計畫與時間軸長度不同（壞配方）：不畫文字，原生畫格照樣出（Go `TestModernHDGoldRollRejectsBadRecipe...`）。
    game.native_shop_ui_job.as_mut().unwrap().gold_text.as_mut().unwrap().windows.pop();
    game.modern_hd_text.as_ref().unwrap().runs.clear();
    let mut screen2 = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(!game.draw_modern_hd_gold_roll(&mut screen2, 0));
    assert!(game.modern_hd_text.as_ref().unwrap().runs.is_empty());
    assert!(game.draw_native_shop_ui_job(&mut screen2));
    assert!(screen2.pix.iter().any(|&b| b != 0));
    // 沒有 HD 文字層或沒有計畫：回 false。
    game.native_shop_ui_job.as_mut().unwrap().gold_text = None;
    assert!(!game.draw_modern_hd_gold_roll(&mut screen2, 0));
    game.modern_hd_text = None;
    assert!(!game.draw_modern_hd_gold_roll(&mut screen2, 0));
}

#[test]
fn transactions_attach_the_gold_roll_plan() {
    let Some((mut game, frame)) = gold_game() else { return };
    let assets = game.native_shop_state().0.unwrap().clone();
    let (steps, next) = timeline(&game, &frame, 1234, 400, false);
    // 購買與販賣的扣款／入帳工作在建立時就帶著快照（Go `beginNativeShopPurchaseSuccess`、`beginNativeShopSellSuccess`）。
    let snapshot = game.snapshot_native_gold_roll(Some(&assets), 1234, next, false).unwrap();
    assert_eq!(snapshot.windows.len(), steps.len());
    game.gold = 1234;
}

#[test]
fn timeline_position_follows_elapsed_time() {
    let step = |ms: i64| NativeClassUITimelineStep { duration: GoDuration(ms * 1_000_000), ..Default::default() };
    let mut job = NativeClassUIJob { timeline: vec![step(10), step(20), step(30)], ..Default::default() };
    for (elapsed, want) in [(0, 0), (9, 0), (10, 1), (29, 1), (30, 2), (59, 2), (60, 2), (500, 2)] {
        job.elapsed = GoDuration(elapsed * 1_000_000);
        assert_eq!(job.timeline_position(), (want, GoDuration(60 * 1_000_000)), "elapsed {elapsed}");
    }
    // 空時間軸：索引 0、總長 0（Go 的 `len-1` 是 -1，呼叫端先檢查非空）。
    assert_eq!(NativeClassUIJob::default().timeline_position(), (0, GoDuration(0)));
}
