//! #330 第三片：商店 HD 場景（F2，`modernStoryPortraits`）的接線。
//!
//! Go 的對應：`drawNativeShop`／`drawNativeShopUIJob`（`native_shop_ui.go:1494`、`:1542`）呼叫
//! `drawModernHDShopFrame`，成功演出的每一步帶 `shopEffectMask`（`nativeShopSuccessTimeline`，
//! `native_shop_transaction_ui.go:205`）。Go 沒有直接對應的單元測試（它們走 Ebiten GPU），這裡以 CPU 驗證：
//!
//! - 原版模式（沒有 HD 主題）：每一步與原版畫格逐像素相同、不留 HD 場景；成功演出的畫格、時長與步進時序不受 HD 主題影響。
//! - F2：成功演出每一步只在特效遮罩與金幣價牌處保留原生像素，其餘透出 HD 場景；金幣扣款沿用最後一格遮罩，販賣入帳不帶。
//! - 獨立裝備面板的遮罩與面板合成的差異完全一致。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`），缺檔時略過。

use super::native_shop_equip_ui::{composite_equip_panel, equip_panel_mask};
use super::*;
use crate::game::modern_hd_facility_test_support::*;

const TICK: i64 = 16_666_667;

/// 640×400 畫面上每個 320×200 原生格是否不透明（取左上角像素的 alpha）。
fn opaque_cells(screen: &Picture) -> Vec<bool> {
    (0..64000).map(|i| screen.pix[(((i / 320 * 2) * 640 + (i % 320) * 2) * 4 + 3) as usize] == 255).collect()
}

fn in_price_plate(i: usize) -> bool {
    let (x, y) = (i % 320, i / 320);
    (5..68).contains(&x) && (95..110).contains(&y)
}

fn in_dialogue(i: usize) -> bool {
    let (x, y) = (i % 320, i / 320);
    (5..315).contains(&x) && (112..200).contains(&y)
}

fn shop_job(timeline: Vec<NativeClassUITimelineStep>, frame: i64) -> NativeClassUIJob {
    NativeClassUIJob { timeline, frame, ..Default::default() }
}

#[test]
fn success_timeline_steps_carry_the_native_write_masks() {
    for variant in [1, 3, 5] {
        let Some(mut game) = shop_game(variant, None, "success") else { return };
        let timeline = game.native_secret_shop_success_effect().expect("成功演出時間軸");
        let plan = campaign::plan_native_shop_purchase_success(variant).unwrap();
        let (masks, last) = modern_shop_effect_masks(game.native_shop_state().0, variant).expect("遮罩");
        let pre = usize::from(plan.pre_delay_bios_ticks > 0);
        assert_eq!(timeline.len(), pre + masks.len() + 1, "variant {variant}");
        let palette = &game.native_class_ui.as_ref().unwrap().palette;
        if pre == 1 {
            assert!(timeline[0].shop_effect_mask.is_empty(), "停留步驟沒有特效");
            assert_eq!(timeline[0].duration, GoDuration(plan.pre_delay_bios_ticks * NATIVE_BIOS_TICK_PERIOD.0));
        }
        for (i, mask) in masks.iter().enumerate() {
            let step = &timeline[pre + i];
            assert_eq!(&step.shop_effect_mask, mask, "variant {variant} step {i}");
            let tail = if i + 1 == masks.len() { plan.post_delay_bios_ticks } else { 0 };
            assert_eq!(
                step.duration,
                GoDuration((plan.per_frame_delay_bios_ticks + tail) * NATIVE_BIOS_TICK_PERIOD.0),
                "variant {variant} step {i}"
            );
            assert_eq!(&step.palette, palette);
        }
        let final_step = timeline.last().unwrap();
        assert_eq!(final_step.shop_effect_mask, last);
        assert_eq!(final_step.duration, GoDuration(0));
        assert_eq!(final_step.shop_effect_mask.len(), 64000);
        assert!(timeline.iter().all(|step| step.frame.len() == 64000));
    }
}

/// 遮罩有無（原版或 HD 主題）不改畫格、時長與調色盤：同一份演出在兩種模式完全相同。
#[test]
fn theme_does_not_change_the_native_timeline() {
    for variant in [1, 3, 5] {
        let (Some(mut original), Some(mut art)) =
            (shop_game(variant, None, "success"), shop_game(variant, Some(facility_set([20, 60, 100])), "success"))
        else {
            return;
        };
        let (a, b) =
            (original.native_secret_shop_success_effect().unwrap(), art.native_secret_shop_success_effect().unwrap());
        assert_eq!(a, b, "variant {variant}");
    }
}

/// 原版模式：時間軸、清單與還原畫格都與 `present_native_class_frame` 逐像素相同，沒有 HD 場景。
#[test]
fn original_mode_draws_exactly_the_native_frames() {
    for variant in [1, 3, 5] {
        let Some(mut game) = shop_game(variant, None, "success") else { return };
        let timeline = game.native_secret_shop_success_effect().unwrap();
        let reference = |game: &mut Game, frame: &[u8]| {
            let mut want = Picture::new_image(640, 400);
            game.present_native_class_frame(&mut want, frame);
            want
        };
        for index in 0..timeline.len() {
            game.native_shop_ui_job = Some(shop_job(timeline.clone(), index as i64));
            let mut screen = Picture::new_image(640, 400);
            assert!(game.draw_native_shop_ui_job(&mut screen));
            assert_eq!(screen, reference(&mut game, &timeline[index].frame), "variant {variant} step {index}");
            assert!(game.native_shop_ui_job.as_ref().unwrap().drawn && game.modern_hd_scene.is_none());
        }
        let frames: Vec<_> = timeline.iter().map(|step| step.frame.clone()).collect();
        game.native_shop_ui_job = Some(NativeClassUIJob {
            frames: frames.clone(),
            restore: frames[0].clone(),
            frame: 2,
            ..Default::default()
        });
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_shop_ui_job(&mut screen));
        assert_eq!(screen, reference(&mut game, &frames[2]));
        game.native_shop_ui_job.as_mut().unwrap().frame = frames.len() as i64;
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_shop_ui_job(&mut screen));
        assert_eq!(screen, reference(&mut game, &frames[0]));
        assert!(game.modern_hd_scene.is_none());
    }
}

/// 原版模式的商店穩定畫面（主選單）：與原版畫格相同，沒有 HD 場景。
#[test]
fn original_mode_steady_menu_is_native() {
    let Some(mut game) = shop_game(1, None, "menu") else { return };
    let frame = game.compose_native_shop_service_frame().expect("主選單畫格");
    let mut screen = Picture::new_image(640, 400);
    assert!(game.draw_native_shop(&mut screen));
    let mut want = Picture::new_image(640, 400);
    game.present_native_class_frame(&mut want, &frame);
    assert_eq!(screen, want);
    assert!(game.modern_hd_scene.is_none() && game.window_layers().is_empty());
}

/// F2：成功演出每一步只保留價牌與特效遮罩內的原生像素，其餘透出 HD 場景。
#[test]
fn success_steps_keep_only_price_plate_and_effect_pixels_over_the_scene() {
    for variant in [1, 3, 5] {
        let Some(mut game) = shop_game(variant, Some(facility_set([20, 60, 100])), "success") else { return };
        let timeline = game.native_secret_shop_success_effect().unwrap();
        let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
        for (index, step) in timeline.iter().enumerate() {
            game.native_shop_ui_job = Some(shop_job(timeline.clone(), index as i64));
            let mut screen = Picture::new_image(640, 400);
            assert!(game.draw_native_shop_ui_job(&mut screen));
            assert!(game.native_shop_ui_job.as_ref().unwrap().drawn);
            let overlay =
                game.modern_hd_scene.as_ref().unwrap_or_else(|| panic!("variant {variant} step {index} 沒有場景"));
            assert_eq!(overlay.source, rect(0, 0, 1920, 1200));
            let cells = opaque_cells(&screen);
            for (i, &opaque) in cells.iter().enumerate() {
                let effect = step.shop_effect_mask.get(i).is_some_and(|&m| m != 0);
                assert_eq!(opaque, in_price_plate(i) || effect, "variant {variant} step {index} cell {i}");
                if opaque {
                    let c = palette[usize::from(step.frame[i])];
                    let at = ((i / 320 * 2) * 640 + (i % 320) * 2) * 4;
                    assert_eq!(screen.pix[at..at + 4], [c.r, c.g, c.b, 255]);
                }
            }
            // 停留步驟沒有特效，只剩價牌；其他步驟的特效遮罩不為空。
            if step.shop_effect_mask.is_empty() {
                assert_eq!(cells.iter().filter(|&&c| c).count(), 63 * 15);
            }
            game.modern_hd_scene = None;
        }
    }
}

/// F2：清單展開與還原畫格（沒有時間軸）以 HD 場景加下框對話區的原生像素呈現。
#[test]
fn list_frames_and_restore_use_the_scene_with_the_dialogue_region() {
    let Some(mut game) = shop_game(1, Some(facility_set([20, 60, 100])), "purchase") else { return };
    let frame: Vec<u8> = (0..64000).map(|i| (i % 200 + 1) as u8).collect();
    let want = |i: usize| in_price_plate(i) || in_dialogue(i);
    for (job, label) in [
        (NativeClassUIJob { frames: vec![frame.clone(); 3], frame: 1, ..Default::default() }, "frame"),
        (
            NativeClassUIJob { frames: vec![frame.clone(); 2], restore: frame.clone(), frame: 2, ..Default::default() },
            "restore",
        ),
    ] {
        game.native_shop_ui_job = Some(job);
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_shop_ui_job(&mut screen), "{label}");
        assert!(game.modern_hd_scene.is_some(), "{label}");
        assert!(opaque_cells(&screen).iter().enumerate().all(|(i, &o)| o == want(i)), "{label}");
        game.modern_hd_scene = None;
    }
    // 沒有可用畫格（還原也不是整張）：不畫。
    game.native_shop_ui_job = Some(NativeClassUIJob { frames: vec![], restore: vec![0; 5], ..Default::default() });
    assert!(!game.draw_native_shop_ui_job(&mut Picture::new_image(640, 400)));
}

/// F2：穩定畫面（主選單）。
#[test]
fn steady_menu_uses_the_scene() {
    let Some(mut game) = shop_game(1, Some(facility_set([20, 60, 100])), "menu") else { return };
    let mut screen = Picture::new_image(640, 400);
    assert!(game.draw_native_shop(&mut screen));
    assert!(game.modern_hd_scene.is_some());
    assert!(opaque_cells(&screen).iter().enumerate().all(|(i, &o)| o == (in_price_plate(i) || in_dialogue(i))));
    // 缺這個商店的場景（舊圖包）：畫原版畫格。
    game.modern_story_portraits.as_mut().unwrap().facility_scenes.remove(&12);
    game.modern_hd_scene = None;
    let mut screen = Picture::new_image(640, 400);
    assert!(game.draw_native_shop(&mut screen));
    assert!(game.modern_hd_scene.is_none());
    assert!(opaque_cells(&screen).iter().all(|&o| o));
}

/// 扣款時間軸沿用最後一格的遮罩（Go `native_shop_transaction_ui.go:171`），入帳時間軸不帶（`native_shop_sell_ui.go:436`）。
#[test]
fn debit_inherits_the_final_mask_and_credit_does_not() {
    let Some(mut game) = shop_game(1, None, "success") else { return };
    let timeline = game.native_secret_shop_success_effect().unwrap();
    let final_step = timeline.last().unwrap();
    let frames = vec![final_step.frame.clone(), final_step.frame.clone()];
    let debit = Game::native_secret_shop_gold_timeline(frames.clone(), final_step, true);
    let credit = Game::native_secret_shop_gold_timeline(frames, final_step, false);
    assert_eq!(debit.len(), 2);
    assert!(
        debit
            .iter()
            .all(|step| step.shop_effect_mask == final_step.shop_effect_mask && !step.shop_effect_mask.is_empty())
    );
    assert!(credit.iter().all(|step| step.shop_effect_mask.is_empty()));
    assert!(debit.iter().chain(&credit).all(|step| step.palette == final_step.palette
        && step.duration == GoDuration(campaign::NATIVE_GOLD_ROLL_DELAY_MILLISECONDS * 1_000_000)));
}

/// 遮罩無效（缺、或格數與動畫不符）：沒有設施場景（原版）時成功演出照常、不帶遮罩；有場景時照 Go 整條失敗。
#[test]
fn invalid_effect_masks_fail_only_when_a_scene_needs_them() {
    let valid = || Some((vec![vec![255u8; 3], vec![0u8; 3]], vec![1u8; 3]));
    assert_eq!(resolve_shop_effect_masks(valid(), 2, true).unwrap().1, vec![1u8; 3]);
    assert_eq!(resolve_shop_effect_masks(valid(), 2, false).unwrap().0.len(), 2);
    for scene in [false, true] {
        for (label, masks, frames) in [("missing", None, 2), ("count", valid(), 3)] {
            let got = resolve_shop_effect_masks(masks, frames, scene);
            if scene {
                assert!(got.is_err(), "{label}：有場景卻沒有有效遮罩");
            } else {
                assert_eq!(got.unwrap(), (Vec::new(), Vec::new()), "{label}：原版模式不因 HD 遮罩失敗");
            }
        }
    }
}

/// 道具面板遮罩：與面板合成的差異完全一致，展開、收合與穩定畫面各取對應的步數。
#[test]
fn equip_panel_mask_matches_the_panel_composite() {
    let stable = vec![0u8; 64000];
    let panel = vec![77u8; 64000];
    for frame in 0..=11 {
        let composed = composite_equip_panel(&stable, &panel, frame).unwrap();
        let mask = equip_panel_mask(frame);
        assert_eq!(mask.len(), 64000);
        assert!(composed.iter().zip(&mask).all(|(&pixel, &m)| (pixel != 0) == (m != 0)), "panel frame {frame}");
    }
    assert!(equip_panel_mask(0).iter().any(|&m| m != 0) && equip_panel_mask(99).iter().all(|&m| m == 0));

    let Some(mut game) = shop_game(1, Some(facility_set([20, 60, 100])), "menu") else { return };
    assert!(game.native_shop_panel_effects().is_empty(), "非面板模式不加前景");
    game.native_shop_mode = "equip_panel".into();
    assert_eq!(game.native_shop_panel_effects(), equip_panel_mask(0), "穩定畫面是第 0 步");
    // 展開：`frames[k]` 是第 `11 - k` 步；收合：`frames[k]` 是第 `k` 步並以 `restore` 收尾。
    let opening = |frame| NativeClassUIJob { frames: vec![vec![]; 12], frame, ..Default::default() };
    let closing =
        |frame| NativeClassUIJob { frames: vec![vec![]; 12], restore: vec![0; 64000], frame, ..Default::default() };
    game.native_shop_ui_job = Some(opening(0));
    assert_eq!(game.native_shop_panel_effects(), equip_panel_mask(11));
    game.native_shop_ui_job = Some(opening(11));
    assert_eq!(game.native_shop_panel_effects(), equip_panel_mask(0));
    game.native_shop_ui_job = Some(closing(3));
    assert_eq!(game.native_shop_panel_effects(), equip_panel_mask(3));
    game.native_shop_ui_job = Some(closing(12));
    assert!(game.native_shop_panel_effects().is_empty(), "還原的穩定畫面沒有面板");
    game.modern_story_portraits = None;
    game.native_shop_ui_job = None;
    assert!(game.native_shop_panel_effects().is_empty(), "原版模式不配置遮罩");
}

/// 成功演出的步進時序只由原生時長決定：原版與 F2 的畫格序列完全相同（`step_native_shop_ui_lifecycle` 未動）。
#[test]
fn success_step_schedule_is_independent_of_the_theme() {
    let run = |game: &mut Game| -> Vec<i64> {
        let timeline = game.native_secret_shop_success_effect().unwrap();
        let durations: Vec<i64> = timeline.iter().map(|step| step.duration.0).collect();
        game.native_shop_ui_job = Some(shop_job(timeline, 0));
        let mut screen = Picture::new_image(640, 400);
        let mut clock = 1_000_000_000i64;
        let mut seen = Vec::new();
        for _ in 0..4000 {
            if game.native_shop_ui_job.is_none() {
                break;
            }
            assert!(game.draw_native_shop_ui_job(&mut screen));
            seen.push(game.native_shop_ui_job.as_ref().unwrap().frame);
            clock += TICK;
            game.step_native_shop_ui_lifecycle(GameInstant(clock));
        }
        assert!(game.native_shop_ui_job.is_none(), "演出沒有結束");
        // 參考模型：每步在畫出後，經過該步時長才換下一步（時鐘由首次步進起算，換步時重設）。
        let (mut frame, mut started, mut model) = (0usize, 0i64, Vec::new());
        let mut clock = 1_000_000_000i64;
        loop {
            model.push(frame as i64);
            clock += TICK;
            if started == 0 {
                started = clock;
            }
            if clock - started >= durations[frame] {
                frame += 1;
                started = clock;
                if frame == durations.len() {
                    break;
                }
            }
        }
        assert_eq!(seen, model, "步進序列與參考模型不同");
        seen
    };
    for variant in [1, 3, 5] {
        let (Some(mut original), Some(mut art)) =
            (shop_game(variant, None, "success"), shop_game(variant, Some(facility_set([20, 60, 100])), "success"))
        else {
            return;
        };
        assert_eq!(run(&mut original), run(&mut art), "variant {variant}");
    }
}

/// F2：獨立裝備面板的穩定畫面與展開畫格，面板蓋住的區域是原生前景，其餘透出 HD 場景。
#[test]
fn equip_panel_frames_keep_the_panel_over_the_scene() {
    let Some(mut game) = shop_game(1, Some(facility_set([20, 60, 100])), "equip_panel") else { return };
    game.native_item_panel_base = vec![77; 64000];
    let panel = equip_panel_mask(0);
    let want = |i: usize, panel: &[u8]| in_price_plate(i) || in_dialogue(i) || panel[i] != 0;
    // 穩定畫面。
    let mut screen = Picture::new_image(640, 400);
    assert!(game.draw_native_shop(&mut screen));
    assert!(opaque_cells(&screen).iter().enumerate().all(|(i, &o)| o == want(i, &panel)), "穩定畫面");
    assert!(
        opaque_cells(&screen)
            .iter()
            .enumerate()
            .any(|(i, &o)| o && panel[i] != 0 && !in_dialogue(i) && !in_price_plate(i))
    );
    // 展開的第一格（面板第 11 步）與最後一格（第 0 步）。
    let stable = game.native_shop_service_background().expect("穩定畫面");
    let frames: Vec<Vec<u8>> = (0..=11)
        .rev()
        .map(|frame| composite_equip_panel(&stable, &game.native_item_panel_base, frame).unwrap())
        .collect();
    for index in [0usize, 11] {
        game.native_shop_ui_job =
            Some(NativeClassUIJob { frames: frames.clone(), frame: index as i64, ..Default::default() });
        game.modern_hd_scene = None;
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_shop_ui_job(&mut screen));
        let step_mask = equip_panel_mask(11 - index as i64);
        assert!(opaque_cells(&screen).iter().enumerate().all(|(i, &o)| o == want(i, &step_mask)), "展開第 {index} 格");
    }
}
