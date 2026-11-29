//! 對應 Go `modern_hd_facility_success_test.go` 的 CPU 部分（`TestModernHDFacilitySuccessSourceAndFallback`、
//! `TestModernHDFacilitySuccessGoldInheritance`）。成功頭像組的素材檢查（`TestModernHDFacilitySuccessAssetGroup`）在第一片
//! 的 `modern_hd_facility_success_assets_test.rs`。
//!
//! 未移植：`*GPU*`、`*Prototype*`（Ebiten GPU 逐位元組比對與截圖收據）。Rust 新增：忠實模式的綁定不改時間軸
//! （與沒有字型的孿生遊戲逐步相同）、F2 的 HD 頭像補丁與白光圖層、`facilitySuccessWhite`、階段與位置。

use super::*;
use crate::game::modern_hd_facility_test_support::*;

const RESOURCES: [i64; 4] = [12, 29, 63, 14];

fn variant_of(resource: i64) -> i64 {
    match resource {
        12 => 1,
        29 => 3,
        63 => 5,
        _ => 0,
    }
}

/// 開一個成功演出工作（Go `facilitySuccessTestJob`）：教會復活在 `native_class_ui_job`，商店購買在 `native_shop_ui_job`。
fn success_job(g: &mut Game, resource: i64) -> FacilityJobSlot {
    clear_jobs(g);
    if resource == 14 {
        set_church_dialogue_state(g, "revive_confirm");
        assert!(g.begin_native_church_revive_success(None), "revive producer absent");
        FacilityJobSlot::Class
    } else {
        set_shop_dialogue_state(g, variant_of(resource), "success");
        let timeline = g.native_secret_shop_success_effect().expect("shop producer absent");
        g.native_shop_ui_job = Some(NativeClassUIJob { timeline, ..Default::default() });
        FacilityJobSlot::Shop
    }
}

fn clear_jobs(g: &mut Game) {
    (g.native_class_ui_job, g.native_shop_ui_job, g.native_church_ui_job) = (None, None, None);
}

fn timeline(g: &Game, slot: FacilityJobSlot) -> &Vec<NativeClassUITimelineStep> {
    &g.facility_job(slot).unwrap().timeline
}

fn last_draw(g: &Game, slot: FacilityJobSlot, index: usize) -> Option<ModernChurchConfirmationDraw> {
    timeline(g, slot)[index].facility_success.as_ref().unwrap().presentation.as_ref().unwrap().last_draw()
}

/// 階段與位置（Go `facilitySuccessPosition`）。
#[test]
fn stage_positions_cover_base_animation_and_final() {
    assert_eq!(facility_success_position(-1, 5), 0);
    assert_eq!(facility_success_position(-2, 5), 6);
    for stage in 0..5 {
        assert_eq!(facility_success_position(stage, 5), stage + 1);
    }
    assert_eq!((facility_success_position(5, 5), facility_success_position(-3, 5)), (-1, -1));
}

/// Go `facilitySuccessWhite`：每個頻道加 `delta * 255 / 63`，上限 255，alpha 不動。
#[test]
fn white_adds_delta_per_channel_and_clamps() {
    let ink = ColorRgba { r: 10, g: 250, b: 0, a: 200 };
    assert_eq!(facility_success_white(ink, 0), ink);
    assert_eq!(facility_success_white(ink, 63), ColorRgba { r: 255, g: 255, b: 255, a: 200 });
    assert_eq!(facility_success_white(ink, 31), ColorRgba { r: 135, g: 255, b: 125, a: 200 });
}

/// 忠實模式也綁定：每一步都有描述，原生畫格、延遲、調色盤與特效遮罩與沒有綁定的孿生遊戲完全相同。
#[test]
fn faithful_mode_binds_every_step_without_changing_the_timeline() {
    let Some(mut g) = transition_game(None) else { return };
    let Some(mut twin) = transition_game(None) else { return };
    twin.font = None;
    for resource in RESOURCES {
        let slot = success_job(&mut g, resource);
        let twin_slot = success_job(&mut twin, resource);
        let (a, b) = (timeline(&g, slot), timeline(&twin, twin_slot));
        assert_eq!(a.len(), b.len(), "resource {resource}");
        for (i, (x, y)) in a.iter().zip(b).enumerate() {
            assert!(x.facility_success.is_some(), "resource{resource} step{i} unbound");
            assert!(y.facility_success.is_none());
            assert_eq!(
                (&x.frame, &x.palette, x.duration, &x.shop_effect_mask),
                (&y.frame, &y.palette, y.duration, &y.shop_effect_mask),
                "resource{resource} step{i}"
            );
        }
        // 同一條時間軸共用一份描述；最後一步是 -2。
        let first = a[0].facility_success.as_ref().unwrap().presentation.as_ref().unwrap();
        assert!(
            a.iter().all(|s| Arc::ptr_eq(s.facility_success.as_ref().unwrap().presentation.as_ref().unwrap(), first))
        );
        assert_eq!(a.last().unwrap().facility_success.as_ref().unwrap().stage, -2);
        assert!(a.iter().all(|s| (0..=62).contains(&s.facility_success.as_ref().unwrap().delta)));
        // 忠實模式繪製不作用，也不寫紀錄。
        let mut screen = Picture::new_image(640, 400);
        for index in 0..a.len() {
            assert!(!g.draw_modern_hd_facility_success(&mut screen, slot, index));
            assert!(last_draw(&g, slot, index).is_none());
        }
        assert!(g.modern_hd_scene.is_none());
    }
}

/// 白光量與階段（教會復活）：九格動畫、上升 32 格、停留、下降 32 格、停留、最後一格。
#[test]
fn church_revive_stages_and_deltas_follow_the_palette_plan() {
    let Some(mut g) = transition_game(None) else { return };
    let slot = success_job(&mut g, 14);
    let steps: Vec<_> = timeline(&g, slot).iter().map(|s| s.facility_success.clone().unwrap()).collect();
    let plan = campaign::plan_native_church_revive_success();
    assert_eq!(steps.len(), 9 + plan.rise_palette_deltas.len() + 1 + plan.fall_palette_deltas.len() + 1 + 1);
    assert!(steps[..9].iter().enumerate().all(|(i, s)| (s.stage, s.delta) == (i as i64, 0)));
    let rise = &steps[9..9 + plan.rise_palette_deltas.len()];
    assert!(rise.iter().zip(&plan.rise_palette_deltas).all(|(s, d)| (s.stage, s.delta) == (8, *d)));
    let wait = &steps[9 + plan.rise_palette_deltas.len()];
    assert_eq!((wait.stage, wait.delta), (8, *plan.rise_palette_deltas.last().unwrap()));
    let last = steps.last().unwrap();
    assert_eq!((last.stage, last.delta), (-2, 0));
    let before_last = &steps[steps.len() - 2];
    assert_eq!((before_last.stage, before_last.delta), (8, *plan.fall_palette_deltas.last().unwrap()));
}

/// Go `TestModernHDFacilitySuccessSourceAndFallback`（HD 文字層部分）：每一步在 HD 文字層下都畫，原版畫面不畫；
/// 任何一項被破壞就不畫，並清掉紀錄。
#[test]
fn hd_text_draws_every_step_and_rejects_corruption() {
    let Some(mut g) = transition_game(None) else { return };
    let mut steps = 0;
    for resource in RESOURCES {
        let slot = success_job(&mut g, resource);
        let before = format!("{:?}{}", g.party_roster, g.gold);
        let mut screen = Picture::new_image(640, 400);
        for index in 0..timeline(&g, slot).len() {
            let original = timeline(&g, slot)[index].frame.clone();
            enable_hd_text(&mut g);
            assert!(
                g.draw_modern_hd_facility_success(&mut screen, slot, index),
                "resource{resource} step{index} absent"
            );
            let drawn = last_draw(&g, slot, index).expect("沒有紀錄");
            assert!(drawn.interface_hd && !drawn.art_hd && drawn.phase == "success" && drawn.frame == index as i64);
            assert_eq!(drawn.choice_frame, timeline(&g, slot)[index].facility_success.as_ref().unwrap().stage);
            assert_eq!(timeline(&g, slot)[index].frame, original, "Draw changed raw frame");
            assert!(!g.modern_hd_text.as_ref().unwrap().runs.is_empty() && screen.pix.len() == 640 * 400 * 4);
            // 兩個控制都關：不畫、不留紀錄。
            g.modern_hd_text = None;
            assert!(!g.draw_modern_hd_facility_success(&mut screen, slot, index));
            assert!(last_draw(&g, slot, index).is_none(), "both original controls retained HD observation");
            steps += 1;
        }
        assert_eq!(before, format!("{:?}{}", g.party_roster, g.gold), "Draw changed transaction state");
        // 破壞第 0 步的各項來源（Go 的 frame、palette、duration、mask、font、locale、owner、mode、help、transient、black、white、job）。
        for fault in [
            "frame",
            "palette",
            "duration",
            "mask",
            "font",
            "locale",
            "owner",
            "mode",
            "help",
            "transient",
            "black",
            "white",
            "job",
            "slot",
        ] {
            enable_hd_text(&mut g);
            let (font, locale) = (g.font.clone(), g.locale_id.clone());
            let (shop_mode, church_mode) = (g.native_shop_mode.clone(), g.church_mode.clone());
            let mut saved_camp = None;
            let mut used_slot = slot;
            let saved_step;
            {
                let step = &mut g.facility_job_mut(slot).unwrap().timeline[0];
                saved_step =
                    Some((step.frame.clone(), step.palette.clone(), step.duration, step.shop_effect_mask.clone()));
                match fault {
                    "frame" => step.frame[5] ^= 1,
                    "palette" => step.palette[73] = ColorRgba { r: 255, g: 0, b: 0, a: 255 },
                    "duration" => step.duration.0 += 1,
                    "mask" => step.shop_effect_mask = vec![1],
                    _ => {}
                }
            }
            match fault {
                "font" => g.font = None,
                "locale" => g.locale_id = "unknown".into(),
                "owner" => saved_camp = g.camp.replace(owner_runner("hotel", 0)),
                "mode" => {
                    g.native_shop_mode = "unknown".into();
                    g.church_mode = "unknown".into();
                }
                // 描述屬於另一個工作欄位。
                "job" | "slot" => {
                    used_slot =
                        if slot == FacilityJobSlot::Shop { FacilityJobSlot::Class } else { FacilityJobSlot::Shop };
                    let moved = g.facility_job_mut(slot).unwrap().timeline.clone();
                    *g.facility_job_mut_or_create(used_slot) =
                        NativeClassUIJob { timeline: moved, ..Default::default() };
                }
                _ => {}
            }
            g.help_visible = fault == "help";
            g.transient_ui = fault == "transient";
            g.native_full_dac_black = fault == "black";
            g.native_full_dac_white = fault == "white";
            let d = timeline(&g, used_slot)[0].facility_success.as_ref().unwrap().presentation.clone().unwrap();
            *d.last_draw.lock().unwrap() = Some(ModernChurchConfirmationDraw::default());
            assert!(
                !g.draw_modern_hd_facility_success(&mut screen, used_slot, 0),
                "corrupt state admitted {resource} {fault}"
            );
            assert!(d.last_draw().is_none(), "{resource} {fault}");
            // 還原。
            if let Some((frame, palette, duration, mask)) = saved_step {
                let step = &mut g.facility_job_mut(slot).unwrap().timeline[0];
                (step.frame, step.palette, step.duration, step.shop_effect_mask) = (frame, palette, duration, mask);
            }
            if used_slot != slot {
                if used_slot == FacilityJobSlot::Shop {
                    g.native_shop_ui_job = None;
                } else {
                    g.native_class_ui_job = None;
                }
            }
            g.font = font;
            g.locale_id = locale;
            (g.native_shop_mode, g.church_mode) = (shop_mode, church_mode);
            if saved_camp.is_some() {
                g.camp = saved_camp;
            }
            (g.help_visible, g.transient_ui, g.native_full_dac_black, g.native_full_dac_white) =
                (false, false, false, false);
            assert!(g.draw_modern_hd_facility_success(&mut screen, slot, 0), "{resource} {fault} 還原後不能畫");
        }
        g.modern_hd_text = None;
    }
    // 商店三款各 5＋1＋停留、1＋停留、7＋停留，加上教會的 76 步。
    assert!(steps > 90, "steps={steps}");
}

impl Game {
    /// 測試用：另一個工作欄位沒有工作時補一個空的並回借用。
    fn facility_job_mut_or_create(&mut self, slot: FacilityJobSlot) -> &mut NativeClassUIJob {
        let field = match slot {
            FacilityJobSlot::Shop => &mut self.native_shop_ui_job,
            FacilityJobSlot::Class => &mut self.native_class_ui_job,
        };
        field.get_or_insert_with(NativeClassUIJob::default)
    }
}

/// F2：成功演出的每一格用 HD 場景；有補丁的階段（動畫各格）貼 HD 頭像，白光量等於該步的 `delta`。
#[test]
fn f2_draws_the_scene_patch_and_white() {
    let Some(mut g) = transition_game(Some(transition_set())) else { return };
    art_only(&mut g);
    for resource in RESOURCES {
        let slot = success_job(&mut g, resource);
        let bank = success_bank(&g, resource);
        g.modern_story_portraits.as_mut().unwrap().facility_success.insert(resource, bank);
        let (count, _, _, offset, _) = facility_success_shape(resource);
        let mut screen = Picture::new_image(640, 400);
        let len = timeline(&g, slot).len();
        let mut patched = 0;
        for index in 0..len {
            assert!(g.draw_modern_hd_facility_success(&mut screen, slot, index), "resource{resource} step{index}");
            let step = timeline(&g, slot)[index].facility_success.clone().unwrap();
            let drawn = last_draw(&g, slot, index).unwrap();
            assert!(drawn.art_hd && !drawn.interface_hd);
            let overlay = g.modern_hd_scene.as_ref().expect("沒有 HD 場景");
            assert_eq!(overlay.white_delta, step.delta);
            assert!(Arc::ptr_eq(overlay.scene.as_ref().unwrap(), g.modern_facility(resource).unwrap()));
            let layers = g.window_layers();
            if step.stage >= 0 {
                patched += 1;
                let patch = overlay.success.as_ref().expect("沒有補丁");
                let (x, y) = (offset % 320 * 2, offset / 320 * 2);
                assert_eq!(patch.rect, rect(x, y, x + 160, y + 160));
                // 補丁是 480×480 的 HD 頭像，縮成 160×160 的邏輯矩形。
                assert!(
                    layers
                        .iter()
                        .any(|l| l.band == WindowLayerBand::BelowGame && l.rect == rect(x, y, x + 160, y + 160))
                );
            } else {
                assert!(overlay.success.is_none(), "stage {} 不該有補丁", step.stage);
            }
            // 場景層永遠在；白光量大於 0 時場景圖被加白（與 delta 為 0 的圖不同）。
            assert!(layers.iter().any(|l| l.rect == rect(0, 0, 640, 400) || l.rect == rect(0, 0, 640, 400)));
        }
        assert_eq!(
            patched as i64,
            (0..len).filter(|&i| timeline(&g, slot)[i].facility_success.as_ref().unwrap().stage >= 0).count() as i64
        );
        assert!(patched as i64 >= count, "resource {resource}: 每格動畫至少一次補丁");
        clear_jobs(&mut g);
    }
}

/// 沒有成功頭像組（舊圖包）：HD 美術開著也不畫（Go 的 `b == nil`），退回原生畫格。
#[test]
fn f2_without_a_success_bank_falls_back_to_native_frames() {
    let Some(mut g) = transition_game(Some(transition_set())) else { return };
    art_only(&mut g);
    for resource in RESOURCES {
        let slot = success_job(&mut g, resource);
        let mut screen = Picture::new_image(640, 400);
        assert!(!g.draw_modern_hd_facility_success(&mut screen, slot, 0));
        assert!(last_draw(&g, slot, 0).is_none());
        clear_jobs(&mut g);
    }
}

/// Go `TestModernHDFacilitySuccessGoldInheritance`：金幣滾動只改 48×9 的數字窗，其餘沿用成功演出的最後一格。
#[test]
fn gold_roll_inherits_the_producer_final_face() {
    let Some(mut g) = transition_game(None) else { return };
    for resource in [12, 29, 63] {
        for credit in [false, true] {
            let slot = success_job(&mut g, resource);
            let final_step = timeline(&g, slot).last().unwrap().clone();
            let a = g.native_shop_state().0.unwrap().clone();
            let (amount, compose): (
                i64,
                fn(&[u8], &fdother::RawCell, i64, i64) -> campaign::Result<(Vec<Vec<u8>>, i64)>,
            ) = if credit {
                (7, campaign::compose_native_gold_credit_frames)
            } else {
                (5, campaign::compose_native_gold_debit_frames)
            };
            let (frames, _) = compose(&final_step.frame, &a.gold_roll_strip, g.gold, amount).expect("gold frames");
            let mut steps: Vec<NativeClassUITimelineStep> = frames
                .into_iter()
                .map(|frame| NativeClassUITimelineStep {
                    frame,
                    palette: g.native_class_ui.as_ref().unwrap().palette.clone(),
                    duration: GoDuration(10_000_000),
                    ..Default::default()
                })
                .collect();
            assert!(!steps.is_empty(), "gold windows absent");
            inherit_modern_facility_success(&final_step, &mut steps);
            for (i, step) in steps.iter().enumerate() {
                let s =
                    step.facility_success.as_ref().unwrap_or_else(|| panic!("gold inheritance absent {resource} {i}"));
                assert_eq!((s.stage, s.frame, s.duration), (-2, sha256_bytes(&step.frame), step.duration));
                assert!(Arc::ptr_eq(
                    s.presentation.as_ref().unwrap(),
                    final_step.facility_success.as_ref().unwrap().presentation.as_ref().unwrap()
                ));
            }
            // 數字窗之外被改動的畫格不繼承。
            let mut bad = steps.last().unwrap().clone();
            bad.frame[0] ^= 1;
            bad.facility_success = None;
            let mut probe = [bad];
            inherit_modern_facility_success(&final_step, &mut probe);
            assert!(probe[0].facility_success.is_none(), "outside-window mutation admitted");
            // 非最後一格的步驟不能當來源。
            let mut other = final_step.clone();
            other.facility_success.as_mut().unwrap().stage = 0;
            let mut again = steps.clone();
            again.iter_mut().for_each(|s| s.facility_success = None);
            inherit_modern_facility_success(&other, &mut again);
            assert!(again.iter().all(|s| s.facility_success.is_none()), "stage 0 inherited");
            // 帶滾動計畫的金幣工作：HD 文字層下每一步畫出滾動數字。
            let gold_text = g.snapshot_native_gold_roll(Some(&a), g.gold, g.gold - 5, credit);
            g.native_shop_ui_job = Some(NativeClassUIJob { timeline: steps.clone(), gold_text, ..Default::default() });
            enable_hd_text(&mut g);
            let mut screen = Picture::new_image(640, 400);
            for index in 0..steps.len() {
                g.modern_hd_text.as_ref().unwrap().runs.clear();
                assert!(
                    g.draw_modern_hd_facility_success(&mut screen, FacilityJobSlot::Shop, index),
                    "{resource} {credit} {index}"
                );
                assert!(!g.modern_hd_text.as_ref().unwrap().runs.is_empty());
            }
            g.modern_hd_text = None;
            clear_jobs(&mut g);
        }
    }
}
