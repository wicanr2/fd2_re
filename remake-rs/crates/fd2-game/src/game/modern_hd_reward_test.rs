//! #331 第一片：狀態到期框、獎勵訊息與完整獎勵的 HD 呈現測試。
//!
//! 已移植的 Go 測試：`TestModernHDTransientExpiryNativeCoverage`、`TestModernHDTransientExpiryRejectsBeforeCountdown`、
//! `TestModernHDTransientExpiryNativeChain`（`modern_hd_transient_expiry_test.go`）、`TestModernHDRewardPanelCoverage`、
//! `TestModernHDRewardTextAndNativeAssets` 的繪製部分（`modern_hd_reward_message_test.go`）、
//! `TestModernHDFullRewardGlyphClears`、`TestModernHDFullRewardQuestion`、`TestModernHDFullRewardChromeRejectsBeforeQueue`
//! （`modern_hd_full_reward_test.go`）。
//! `TestModernHDRewardTextAndNativeAssets` 結尾與 `TestModernHDFullRewardSource` 的 `applyTheme` 逐項比對：R6 開關前由
//! `Game::stage_modern_hd_reward_message`、`stage_modern_hd_full_reward`、`stage_modern_hd_transient_expiry` 重新準備
//! （`real_art_*_restage*` 測試）；未移植 `*GPU*` 與截圖收據。
//! Rust 新增：凍結世界取自穩定畫格、主題序號作廢、`modernHDMapFrameAdmission` 的新分支、`real_art_*` 實際圖包測試。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）、`FD2_FLAME2_DIR`、`FD2_REMAKE_ASSETS` 與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
use crate::test_support::cjk_font_available;

fn hd_runs(g: &Game) -> Vec<ModernHDTextRun> {
    g.modern_hd_text.as_ref().map(|text| text.runs.to_vec()).unwrap_or_default()
}

/// 整條 `Game::draw`。夾具為了固定時鐘設了 `shot_path`（截圖模式，`captureShot` 在 `shot_mode.rs`），畫的時候暫時拿掉。
fn draw_whole_game(g: &mut Game, screen: &mut Picture) {
    let shot = std::mem::take(&mut g.shot_path);
    g.frame += 1;
    g.draw(screen);
    g.shot_path = shot;
}

/// Go `rewardHDTestGame`：第一章 map0 的指令夾具，加上獎勵訊息要的對話框素材、字型與字模對照。
fn reward_game() -> Option<(Game, UnitIdx)> {
    if !cjk_font_available() {
        return None;
    }
    let (mut g, actor, _) = ordinary_command_test_game()?;
    g.native_preparation_ui = Some(load_native_preparation_ui_assets().expect("整備素材")?);
    g.native_class_ui = Some(load_native_class_ui_assets().expect("教會素材")?);
    g.font = Some(load_font()?);
    g.native_battle_glyphs = load_native_battle_name_assets().expect("glyphs").1;
    g.sel = None;
    (g.ring, g.native_command0_targeting) = (false, false);
    // resetBattle's opening dialogue is unrelated to an action-completion
    // reward. This controlled fixture starts after that intro has finished.
    g.dialog.clear();
    g.dlg_shown = DLG_NONE;
    (g.banner_t, g.banner) = (0, String::new());
    g.gold = 123;
    Some((g, actor))
}

/// Go `expiryHDTestGame`（不含 `applyTheme`，主題由呼叫端設）。
fn expiry_game(locale: &str) -> Option<(Game, UnitIdx)> {
    let (mut g, actor) = reward_game()?;
    let st = g.st.as_mut().unwrap();
    // Explicit typed constructor, not a normally acquired status or save.
    st.has_native_runtime_unit_projection = false;
    let unit = &mut st.units[actor];
    (unit.has_native_record_byte6, unit.native_record_byte6) = (true, 2);
    unit.native_transient = [1; 6];
    (unit.hp, unit.max_hp) = (100, 100);
    (unit.equipment_base_set, unit.base_ap, unit.base_dp, unit.dx) = (true, 100, 60, 20);
    g.locale_id = locale.into();
    g.locale_catalog = load_official_locale(locale).expect("locale");
    g.locale_content = load_official_locale_content(locale).expect("content");
    g.locale_entities = load_official_locale_entities(locale).expect("entities");
    g.compose_native_map_frame().expect("compose");
    Some((g, actor))
}

/// Go `TestModernHDTransientExpiryNativeCoverage`。
#[test]
fn expiry_native_coverage() {
    let final_frame = vec![77u8; 64000];
    let mut all: [Vec<Vec<u8>>; 2] = Default::default();
    for (i, fill) in [0u8, 255].into_iter().enumerate() {
        let source = vec![fill; 64000];
        let mut frames = campaign::native_class_list_opening_frames(&source, &final_frame).unwrap();
        frames.extend(campaign::native_class_list_closing_frames(&source, &final_frame).unwrap());
        frames.push(source);
        all[i] = frames;
    }
    let mut job = NativeClassUIJob {
        frames: all[0][..11].to_vec(),
        restore: all[0][11].clone(),
        expiry_text: Some(NativeTransientExpiryPresentation::default()),
        ..Default::default()
    };
    for (i, (frame, other)) in all[0].iter().zip(&all[1]).enumerate() {
        job.frame = i as i64;
        let (_, region) = Game::modern_hd_transient_expiry_region(&job).expect("known expiry phase rejected");
        for (p, (a, b)) in frame.iter().zip(other).enumerate() {
            let written = a == b;
            let (x, y) = ((p % 320) as i64, (p / 320) as i64);
            let inside = x >= region.min.x && x < region.max.x && y >= region.min.y && y < region.max.y;
            assert_eq!(written, inside, "native coverage differs at phase{i} pixel{p}");
        }
    }
    job.frame = 12;
    assert!(Game::modern_hd_transient_expiry_region(&job).is_none(), "unknown phase accepted");
    (job.frame, job.expiry_text) = (0, None);
    assert!(Game::modern_hd_transient_expiry_region(&job).is_none(), "unrelated class UI accepted");
    let g = Game {
        transient_ui: true,
        native_class_ui_job: Some(job),
        modern_story_portraits: Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() }),
        ..Default::default()
    };
    assert!(!g.modern_hd_transient_expiry_portrait_allowed(), "unrelated transient portrait guard removed");
}

/// 到期框自己的頭像（主題相符）不被暫時介面隱藏；沒有到期呈現或主題換掉就隱藏（Go `modernHDTransientExpiryPortraitAllowed`
/// 與 `DrawFinalScreen` 的 `overlay` 條件）。
#[test]
fn expiry_portrait_survives_transient_ui_only_for_the_current_theme() {
    let head = Arc::new(Picture::from_nrgba(480, 480, &[1, 2, 3, 255].repeat(480 * 480)));
    let mut g = Game {
        transient_ui: true,
        modern_theme_epoch: 3,
        modern_story_portraits: Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() }),
        modern_hd_overlay: Some(ModernHDOverlay {
            portrait: Some(ModernStoryPortraitFrame { image: None, hd_image: Some(head) }),
            rect: rect(16, 230, 176, 390),
            ..Default::default()
        }),
        ..Default::default()
    };
    assert!(g.window_portrait().is_none(), "沒有到期呈現時暫時介面隱藏頭像");
    let presentation = NativeTransientExpiryPresentation { theme: g.modern_theme_token(), ..Default::default() };
    g.native_class_ui_job = Some(NativeClassUIJob { expiry_text: Some(presentation), ..Default::default() });
    assert!(g.window_portrait().is_some(), "主題相符的到期框頭像被隱藏");
    g.modern_theme_epoch += 1;
    assert!(g.window_portrait().is_none(), "主題換掉後舊到期呈現仍保留頭像");
}

/// Go `TestModernHDRewardPanelCoverage`。
#[test]
fn reward_panel_coverage() {
    let (source0, source255) = (vec![0u8; 64000], vec![255u8; 64000]);
    let final_frame = vec![77u8; 64000];
    for closing in [false, true] {
        let (a, b) = if closing {
            (
                campaign::native_class_list_closing_frames(&source0, &final_frame).unwrap(),
                campaign::native_class_list_closing_frames(&source255, &final_frame).unwrap(),
            )
        } else {
            (
                campaign::native_class_list_opening_frames(&source0, &final_frame).unwrap(),
                campaign::native_class_list_opening_frames(&source255, &final_frame).unwrap(),
            )
        };
        let mut job = NativeClassUIJob { frames: a.clone(), serial: 1, ..Default::default() };
        let message = if closing {
            NativeDeathRewardMessageState { closing_job: 1, ..Default::default() }
        } else {
            NativeDeathRewardMessageState { opening_job: 1, ..Default::default() }
        };
        for i in 0..a.len() {
            job.frame = i as i64;
            let (shift, r) = Game::modern_hd_reward_region(&message, Some(&job)).expect("native panel rejected");
            let want_shift = if closing { (i as i64 + 1) * 13 } else { (5 - i as i64) * 13 };
            assert_eq!(shift, want_shift, "panel displacement changed");
            for p in 0..a[i].len() {
                let written = a[i][p] == b[i][p];
                let (x, y) = ((p % 320) as i64, (p / 320) as i64);
                let inside = x >= r.min.x && x < r.max.x && y >= r.min.y && y < r.max.y;
                assert_eq!(written, inside, "coverage closing{closing} frame{i} pixel{p}");
            }
        }
    }
    let m = NativeDeathRewardMessageState::default();
    assert!(Game::modern_hd_reward_region(&m, None).is_none(), "unacknowledged empty owner admitted");
    let unrelated = NativeClassUIJob { frames: vec![Vec::new(); 6], serial: 9, ..Default::default() };
    assert!(Game::modern_hd_reward_region(&m, Some(&unrelated)).is_none(), "unrelated job admitted");
    let job =
        NativeClassUIJob { frame: 5, frames: vec![Vec::new(); 5], restore: source0, serial: 4, ..Default::default() };
    let m = NativeDeathRewardMessageState { closing_job: 4, ..Default::default() };
    let (_, r) = Game::modern_hd_reward_region(&m, Some(&job)).expect("restore rejected");
    assert!(rect_empty(&r), "restore retained panel");
}

/// Go `TestModernHDRewardTextAndNativeAssets`（繪製部分）。
#[test]
fn reward_text_and_native_assets() {
    let Some((mut g, actor)) = reward_game() else { return };
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.modern_story_portraits = Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() });
    for spec in [(0, 0), (0, 192), (1, 0), (1, 123456789)] {
        let calls = Arc::new(std::sync::atomic::AtomicI64::new(0));
        let counter = calls.clone();
        g.begin_native_death_reward_message(
            PendingNativeDeathRewardMessage { killer: Some(actor), kind: spec.0, value: spec.1 },
            actor,
            Some(Box::new(move |_: &mut Game| {
                counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            })),
        )
        .expect("begin");
        let before = g.native_system_end_turn_ui.as_ref().unwrap().reward_message.as_ref().unwrap().r#final.clone();
        let hp = g.st.as_ref().unwrap().units[actor].hp;
        for frame in 0..13 {
            let mut done = g.begin_modern_hd_text(&screen);
            assert!(g.draw_native_system_end_turn(&mut screen), "message not drawn {frame}");
            if frame == 6 {
                let runs = hd_runs(&g);
                assert!(runs.len() >= 2, "no high resolution text {spec:?}");
                if spec.0 == 1 {
                    for digit in spec.1.to_string().chars() {
                        assert!(
                            runs.iter().any(|run| run.text == digit.to_string()),
                            "dynamic gold digit {digit} remained native"
                        );
                    }
                }
            }
            for r in hd_runs(&g) {
                assert!(
                    !rect_empty(&r.clip) && rect_in(r.clip, rect(10, 224, 630, 400)),
                    "text outside moving panel {:?}",
                    r.clip
                );
            }
            if let Some(done) = done.as_mut() {
                done(&mut g);
            }
            let message = g.native_system_end_turn_ui.as_ref().and_then(|state| state.reward_message.as_ref());
            assert!(
                message.is_none_or(|m| m.r#final == before) && g.st.as_ref().unwrap().units[actor].hp == hp,
                "Draw mutated frozen state or native assets"
            );
            if frame == 6 {
                g.acknowledge_native_death_reward_message();
            } else {
                g.step_native_class_ui_lifecycle(GameInstant::default());
            }
        }
        assert!(
            g.native_system_end_turn_ui.is_none() && calls.load(std::sync::atomic::Ordering::SeqCst) == 1,
            "message did not continue exactly once"
        );
    }
}

/// 只開 HD 美術（F2）、主題沒有 HD 地圖人物：獎勵訊息沒有 HD 世界，原生對話框全畫面照舊；有主題但世界不完整的失敗即關閉。
#[test]
fn reward_message_without_a_complete_hd_world_keeps_the_native_frame() {
    let Some((mut g, actor)) = reward_game() else { return };
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.modern_story_portraits = Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() });
    art_only(&mut g);
    g.begin_native_death_reward_message(
        PendingNativeDeathRewardMessage { killer: Some(actor), kind: 0, value: 192 },
        actor,
        None,
    )
    .expect("begin");
    let message = g.native_system_end_turn_ui.as_ref().unwrap().reward_message.as_ref().unwrap();
    assert!(message.hd_world.is_none(), "沒有 125 組 HD 地圖人物時不凍結世界");
    assert!(message.opening_job != 0 && g.native_class_ui_job.as_ref().unwrap().serial == message.opening_job);
    assert!(g.draw_native_system_end_turn(&mut screen), "HD 美術下獎勵訊息沒有畫出");
    assert!(g.modern_hd_text.is_none() && !g.modern_hd_world_visible);
    // 沒有 HD 文字層時對話框、頭像與外框都不進文字層；HD 頭像在 `modern_hd_overlay`（本主題沒有該講者的頭像，所以沒有）。
    assert!(g.modern_hd_overlay.is_none());
    // 有 HD 地圖人物但不是 125 組：世界準備失敗，訊息開不起來（Go `beginNativeDeathRewardMessage` 回錯）。
    let mut broken = ModernStoryPortraitSet { has_hd: true, ..Default::default() };
    broken.map_sprites_hd.insert(0, Vec::new());
    g.native_system_end_turn_ui = None;
    g.native_class_ui_job = None;
    g.modern_story_portraits = Some(broken);
    // 不是 125 組：`prepareModernHDRewardWorld` 視為「沒有完整 HD 世界」回 nil，原生世界維持。
    g.begin_native_death_reward_message(
        PendingNativeDeathRewardMessage { killer: Some(actor), kind: 0, value: 192 },
        actor,
        None,
    )
    .expect("legacy world retained");
    assert!(g.native_system_end_turn_ui.as_ref().unwrap().reward_message.as_ref().unwrap().hd_world.is_none());
}

/// Go `TestModernHDTransientExpiryRejectsBeforeCountdown`。
#[test]
fn expiry_rejects_before_countdown() {
    let Some((mut g, actor)) = expiry_game("zh-Hant") else { return };
    // An incomplete nonempty HD world must fail before the HP/status transaction.
    let mut set = ModernStoryPortraitSet { has_hd: true, ..Default::default() };
    set.map_sprites_hd.insert(0, Vec::new());
    g.modern_story_portraits = Some(set);
    let before = g.st.as_ref().unwrap().units[actor].clone();
    let rng = g.native_rng_state;
    let err =
        g.begin_native_transient_phases(&mut [2], None).expect_err("incomplete HD source did not reach its guard");
    assert!(err.message().contains("modern HD expiry"), "{}", err.message());
    let unit = &g.st.as_ref().unwrap().units[actor];
    assert!(
        unit.hp == before.hp
            && unit.native_transient == before.native_transient
            && g.native_rng_state == rng
            && g.native_class_ui_job.is_none()
            && g.native_level_up_dialogue.is_none()
            && !g.transient_ui,
        "failed HD preflight published countdown, HP, RNG or owner"
    );
    g.modern_story_portraits = None;
    (g.locale_id, g.locale_catalog) = ("en".into(), None);
    assert!(
        g.begin_native_transient_phases(&mut [2], None).is_err(),
        "missing translation published a status transaction"
    );
    let unit = &g.st.as_ref().unwrap().units[actor];
    assert!(unit.hp == before.hp && unit.native_transient == before.native_transient);
}

/// Go `TestModernHDTransientExpiryNativeChain`：原版模式的完整傷害、到期鏈，六個計數器各出現一次。
#[test]
fn expiry_native_chain() {
    let Some((mut g, actor)) = expiry_game("zh-Hant") else { return };
    let calls = Arc::new(std::sync::atomic::AtomicI64::new(0));
    let counter = calls.clone();
    g.begin_native_transient_phases(
        &mut [2],
        Some(Box::new(move |_: &mut Game| {
            counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        })),
    )
    .expect("begin");
    let before_hp = g.st.as_ref().unwrap().units[actor].hp;
    let mut rng = 0;
    let mut seen = BTreeSet::new();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for _ in 0..1500 {
        if calls.load(std::sync::atomic::Ordering::SeqCst) != 0 {
            break;
        }
        draw_whole_game(&mut g, &mut screen);
        if let Some(p) = g.native_class_ui_job.as_ref().and_then(|job| job.expiry_text.as_ref()) {
            if seen.is_empty() {
                rng = g.native_rng_state;
            }
            seen.insert(p.counter);
        }
        g.step_native_story_dialogue_progress();
        g.step_native_level_up_dialogue(false);
        g.step_native_class_ui_lifecycle(GameInstant::default());
        assert!(g.load_err.is_empty(), "{}", g.load_err);
    }
    assert!(
        calls.load(std::sync::atomic::Ordering::SeqCst) == 1
            && seen.len() == 6
            && !g.transient_ui
            && g.native_class_ui_job.is_none()
            && g.st.as_ref().unwrap().units[actor].hp == before_hp
            && g.native_rng_state == rng,
        "native damage/expiry chain calls{} counters{}",
        calls.load(std::sync::atomic::Ordering::SeqCst),
        seen.len()
    );
}

/// Go `TestModernHDFullRewardGlyphClears`。
#[test]
fn full_reward_glyph_clears() {
    let writes = vec![
        ModernHDGlyphWrite { start: 0, ..Default::default() },
        ModernHDGlyphWrite { start: 1, clear: rect(20, 20, 52, 52), background: true },
    ];
    let capture = ModernHDIndexedText::new(Vec::new());
    {
        let mut inner = capture.lock();
        inner.writes = Some(writes.clone());
        inner.runs = vec![
            ModernHDTextRun { text: "old".into(), clip: rect(18, 20, 52, 54), ..Default::default() },
            ModernHDTextRun { text: "new".into(), clip: rect(18, 20, 52, 54), ..Default::default() },
        ];
    }
    let runs = modern_hd_written_runs(Some(&capture));
    for r in &runs {
        assert!(
            !(r.text == "old" && !rect_empty(&rect_intersect(r.clip, writes[1].clear))),
            "old glyph survived native background clear"
        );
    }
    assert!(
        runs.len() == 3
            && runs[0].clip == rect(18, 52, 52, 54)
            && runs[1].clip == rect(18, 20, 20, 52)
            && runs[2].text == "new",
        "shadow or new ink clipped incorrectly {:?}",
        runs.iter().map(|r| (&r.text, r.clip)).collect::<Vec<_>>()
    );
    capture.lock().writes.as_mut().unwrap()[1].background = false;
    assert_eq!(modern_hd_written_runs(Some(&capture)).len(), 2, "transparent glyph erased older ink");
    assert!(modern_hd_written_runs(None).is_empty());
}

/// 帶 8 格滿道具欄的殺手（Go `makeNativeDeathRewardKiller`）。
fn make_full_inventory_killer(g: &mut Game, actor: UnitIdx) {
    let unit = &mut g.st.as_mut().unwrap().units[actor];
    unit.inventory = vec![0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17].into();
    unit.equipped = vec![true, false, true, false, false, true, false, true].into();
    unit.inventory_slots = unit.inventory.clone();
    unit.native_inventory_flags = vec![0x40, 0, 0x40, 0, 0, 0x40, 0, 0x40].into();
    unit.camp = battle::OWN;
    battle::validate_native_inventory_projection(Some(unit)).expect("完整原生道具欄 fixture 無效");
}

/// Go `TestModernHDFullRewardChromeRejectsBeforeQueue`。
#[test]
fn full_reward_chrome_rejects_before_queue() {
    for hd in [false, true] {
        let Some((mut g, actor)) = reward_game() else { return };
        make_full_inventory_killer(&mut g, actor);
        let ui = g.native_preparation_ui.as_mut().unwrap();
        // Native compositor accepts this nonuniform fill.
        ui.dialogue[13].pixels[0] ^= 1;
        g.pending_native_death_rewards = vec![PendingNativeDeathReward { killer: Some(actor), item: 211 }];
        let before = g.st.as_ref().unwrap().units[actor].inventory.clone();
        let seed = g.native_rng_state;
        if hd {
            g.modern_story_portraits = Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() });
        }
        g.run_pending_native_death_rewards(None);
        assert!(
            g.st.as_ref().unwrap().units[actor].inventory == before && g.native_rng_state == seed,
            "chrome preflight changed inventory or RNG"
        );
        if hd {
            assert!(
                g.load_err.contains("background is not uniform")
                    && g.pending_native_death_rewards.len() == 1
                    && g.native_death_reward_ui.is_none()
                    && g.native_system_end_turn_ui.is_none()
                    && g.native_class_ui_job.is_none()
                    && g.native_item_panel.is_none(),
                "bad HD chrome published modal or consumed queue {}",
                g.load_err
            );
        } else {
            assert!(
                g.load_err.is_empty()
                    && g.pending_native_death_rewards.is_empty()
                    && g.native_death_reward_ui.is_some(),
                "HD-only source check blocked native mode {}",
                g.load_err
            );
            // Go 無條件凍結 `prompt.hd`（演出途中才開 F2 或 F11 時要用）；忠實模式只是不讀它，也沒有世界。
            let hd = g.native_death_reward_ui.as_ref().unwrap().hd.as_ref().expect("忠實模式也凍結 HD 狀態");
            assert!(hd.world.is_none() && hd.theme == 0, "忠實模式準備了世界");
        }
    }
}

/// HD 呈現開著、沒有 HD 世界（只有 HD 文字層）：完整獎勵的每一格重播原生產生器，問句文字改成 HD 文字，
/// 放棄回覆不會提早露出之後的字（Go `TestModernHDFullRewardQuestion` 的前半與後半）。
#[test]
fn full_reward_question_text_and_response_glyph_order() {
    let Some((mut g, actor)) = reward_game() else { return };
    make_full_inventory_killer(&mut g, actor);
    g.modern_story_portraits = Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() });
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.pending_native_death_rewards = vec![PendingNativeDeathReward { killer: Some(actor), item: 211 }];
    assert!(
        g.run_pending_native_death_rewards(None) && g.load_err.is_empty(),
        "full inventory prompt unavailable {}",
        g.load_err
    );
    let hd = g.native_death_reward_ui.as_ref().unwrap().hd.as_ref().expect("HD 狀態");
    assert!(hd.world.is_none() && hd.seal != [0; 32] && hd.chrome.is_some() && hd.confirmation.is_some());
    assert!(hd.job != 0 && hd.job == g.native_class_ui_job.as_ref().unwrap().serial, "開框工作沒有綁定");
    for i in 0..10 {
        let mut done = g.begin_modern_hd_text(&screen);
        assert!(g.draw_native_system_end_turn(&mut screen), "prompt not drawn {i}");
        if i == 9 {
            assert!(
                !hd_runs(&g).is_empty() && g.modern_hd_overlay.is_none(),
                "沒有 HD 頭像時不該有頭像（主題沒有這個講者）"
            );
        }
        if let Some(done) = done.as_mut() {
            done(&mut g);
        }
        g.step_native_class_ui_lifecycle(GameInstant::default());
    }
    let p = g.native_death_reward_ui.clone().unwrap();
    let ui = g.native_preparation_ui.clone().unwrap();
    let strings = ui.status.strings.as_ref().unwrap();
    let question_writes = {
        let count = Arc::new(std::sync::atomic::AtomicI64::new(0));
        let counter = count.clone();
        let present: fdtxt::NativePresenter = Arc::new(move |_, _, _, _| {
            counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            false
        });
        let counting = ui.status.font.as_ref().unwrap().with_native_presenter(Some(present));
        campaign::compose_native_death_reward_discard_question(&p.dialogue, &p.portrait, strings, &counting).unwrap();
        count.load(std::sync::atomic::Ordering::SeqCst) as usize
    };
    for i in 0..p.hd.as_ref().unwrap().canceled.len() {
        let mut done = g.begin_modern_hd_text(&screen);
        let capture = ModernHDIndexedText::new(g.native_class_ui.as_ref().unwrap().palette.clone());
        capture.lock().writes = Some(Vec::new());
        let font = g.modern_hd_facility_font(ui.status.font.as_ref(), Some(&capture));
        let result = modern_hd_full_reward_frame(
            &ui,
            &p,
            &p.source,
            font.as_ref(),
            FULL_REWARD_RESPONSE,
            i as i64,
            0,
            0,
            Some(&capture),
        );
        let writes = capture.lock().writes.as_ref().unwrap().len();
        assert!(
            result.is_ok() && writes == question_writes + i + 1,
            "response revealed future glyphs {i} {writes} {question_writes}"
        );
        if let Some(done) = done.as_mut() {
            done(&mut g);
        }
    }
}

/// 完整獎勵的綁定：開框、選項收合、放棄回覆、收合各自把 `kind` 與工作序號接到目前的工作，
/// 兩份提示（`native_death_reward_ui` 與結束回合狀態）一起更新（Go `bindModernHDFullReward`）。
#[test]
fn full_reward_binds_each_phase_to_its_job() {
    let Some((mut g, actor)) = reward_game() else { return };
    make_full_inventory_killer(&mut g, actor);
    g.modern_story_portraits = Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() });
    g.pending_native_death_rewards = vec![PendingNativeDeathReward { killer: Some(actor), item: 211 }];
    assert!(g.run_pending_native_death_rewards(None) && g.load_err.is_empty(), "{}", g.load_err);
    let bound = |g: &Game| {
        let live = g.native_death_reward_ui.as_ref().unwrap().hd.as_ref().unwrap();
        let state = g.native_system_end_turn_ui.as_ref().unwrap().death_reward.as_ref().unwrap().hd.as_ref().unwrap();
        assert_eq!((live.job, live.kind), (state.job, state.kind), "兩份提示的綁定不同");
        (live.job, live.kind)
    };
    let (job, kind) = bound(&g);
    assert_eq!((job, kind), (g.native_class_ui_job.as_ref().unwrap().serial, FULL_REWARD_OPENING));
    // 開框畫完回到選項：下一個工作換序號。
    for _ in 0..10 {
        g.native_class_ui_job.as_mut().unwrap().drawn = true;
        g.step_native_class_ui_lifecycle(GameInstant::default());
    }
    assert!(g.native_class_ui_job.is_none() && g.native_system_end_turn_confirm);
    g.cancel_native_system_end_turn();
    let (closing, kind) = bound(&g);
    assert_eq!(kind, FULL_REWARD_CHOICE_CLOSING);
    assert!(closing != job && closing == g.native_class_ui_job.as_ref().unwrap().serial);
    for _ in 0..4 {
        g.native_class_ui_job.as_mut().unwrap().drawn = true;
        g.step_native_class_ui_lifecycle(GameInstant::default());
    }
    let (response, kind) = bound(&g);
    assert_eq!(kind, FULL_REWARD_RESPONSE);
    assert!(response != closing && response == g.native_class_ui_job.as_ref().unwrap().serial);
}

// ---- 實際 HD 圖包（`tools/rust_r6_facility.sh`）----

/// 實際圖包的完整 HD 主題（125 組地圖人物）：獎勵訊息凍結穩定畫格的 HD 世界，整條 `Game::draw` 把世界畫出來；
/// 主題換掉（序號改變）後世界作廢、畫面回原生對話框。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_reward_message_draws_over_the_frozen_hd_world() {
    let Some((mut g, actor)) = reward_game() else { return };
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    art_only(&mut g);
    g.compose_native_map_frame().expect("compose");
    // 這種合成不在 HD 繪圖路徑上，快照只記來源；HD 世界在凍結（建立演出）時才由快照準備。
    let steady = g.native_map_hd_steady.clone().expect("穩定合成沒有留下快照");
    assert!(steady.frame.is_err() && steady.theme == 0, "非 HD 繪圖路徑的合成準備了 HD 世界");
    let vga = g.native_map_vga.clone();
    g.steady_world_from(&steady, &vga).expect("凍結時沒能用快照準備 HD 世界");
    g.begin_native_death_reward_message(
        PendingNativeDeathRewardMessage { killer: Some(actor), kind: 1, value: 123 },
        actor,
        None,
    )
    .expect("begin");
    let message = g.native_system_end_turn_ui.as_ref().unwrap().reward_message.as_ref().unwrap();
    let world = message.hd_world.clone().expect("沒有凍結世界");
    assert!(world.overlays_above_ui, "凍結世界的覆蓋層要在介面之上");
    assert_eq!(message.hd_theme, 1);
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for frame in 0..13 {
        draw_whole_game(&mut g, &mut screen);
        assert!(g.load_err.is_empty(), "{}", g.load_err);
        assert!(g.modern_hd_world_visible, "第 {frame} 幀沒有畫 HD 世界");
        assert_eq!(g.modern_hd_map_presented.as_ref(), Some(&*world), "第 {frame} 幀畫的不是凍結世界");
        if frame == 6 {
            g.acknowledge_native_death_reward_message();
        } else {
            g.step_native_class_ui_lifecycle(GameInstant::default());
        }
        if frame <= 5 || (7..12).contains(&frame) {
            assert!(g.modern_hd_overlay.is_some(), "第 {frame} 幀沒有講者頭像");
        }
    }
    // 換主題：序號改變，世界作廢。
    g.begin_native_death_reward_message(
        PendingNativeDeathRewardMessage { killer: Some(actor), kind: 0, value: 1 },
        actor,
        None,
    )
    .expect("begin 2");
    g.modern_theme_epoch += 1;
    draw_whole_game(&mut g, &mut screen);
    assert!(g.load_err.is_empty(), "{}", g.load_err);
    assert!(g.presented_world_is_none_for_test(), "主題序號不符的世界還在畫");
}

impl Game {
    fn presented_world_is_none_for_test(&self) -> bool {
        let message = self.native_system_end_turn_ui.as_ref().and_then(|s| s.reward_message.as_ref());
        !message.is_some_and(|m| self.modern_hd_world_current(m.hd_world.as_ref(), m.hd_theme))
    }
}

/// 實際圖包：完整獎勵提示的世界取穩定畫格，問句、選項與放棄回覆每一格都由整條 `Game::draw` 畫出 HD 世界，頭像鏡像疊上。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_full_reward_prompt_draws_over_the_frozen_hd_world() {
    let Some((mut g, actor)) = reward_game() else { return };
    make_full_inventory_killer(&mut g, actor);
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    art_only(&mut g);
    g.compose_native_map_frame().expect("compose");
    g.pending_native_death_rewards = vec![PendingNativeDeathReward { killer: Some(actor), item: 211 }];
    assert!(g.run_pending_native_death_rewards(None) && g.load_err.is_empty(), "{}", g.load_err);
    let world = g.native_death_reward_ui.as_ref().unwrap().hd.as_ref().unwrap().world.clone().expect("沒有凍結世界");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for i in 0..40 {
        draw_whole_game(&mut g, &mut screen);
        assert!(g.load_err.is_empty(), "第 {i} 幀：{}", g.load_err);
        assert!(
            g.modern_hd_world_visible && g.modern_hd_map_presented.as_ref() == Some(&*world),
            "第 {i} 幀沒有畫凍結世界"
        );
        if g.native_class_ui_job.is_none() {
            break;
        }
        g.step_native_class_ui_lifecycle(GameInstant::default());
    }
    assert!(g.native_system_end_turn_confirm && g.native_class_ui_job.is_none(), "開框沒有收完");
    assert!(g.modern_hd_overlay.is_some(), "穩定問句沒有 HD 頭像");
}

/// 實際圖包：狀態到期框（先扣血對話，再六種到期提示）在凍結的 HD 世界上繪製：世界取自到期呈現建立時的穩定畫格，
/// 面板區域的原生像素蓋在上面，講者頭像鏡像疊上，頭像不被暫時介面隱藏。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_expiry_draws_over_the_frozen_hd_world() {
    let Some((mut g, actor)) = expiry_game("zh-Hant") else { return };
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    art_only(&mut g);
    g.compose_native_map_frame().expect("compose");
    let calls = Arc::new(std::sync::atomic::AtomicI64::new(0));
    let counter = calls.clone();
    g.begin_native_transient_phases(
        &mut [2],
        Some(Box::new(move |_: &mut Game| {
            counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        })),
    )
    .expect("begin");
    let before_hp = g.st.as_ref().unwrap().units[actor].hp;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let (mut worlds, mut overlays, mut counters) = (0, 0, BTreeSet::new());
    for _ in 0..1500 {
        if calls.load(std::sync::atomic::Ordering::SeqCst) != 0 {
            break;
        }
        draw_whole_game(&mut g, &mut screen);
        assert!(g.load_err.is_empty(), "{}", g.load_err);
        if let Some(p) = g.native_class_ui_job.as_ref().and_then(|job| job.expiry_text.as_ref()) {
            let world = p.world.clone().expect("到期呈現沒有凍結世界");
            assert_eq!(p.theme, 1);
            assert!(g.modern_hd_world_visible, "到期框沒有畫 HD 世界");
            assert_eq!(g.modern_hd_map_presented.as_ref(), Some(&*world), "畫的不是凍結世界");
            worlds += 1;
            overlays += usize::from(g.modern_hd_overlay.is_some() && g.window_portrait().is_some());
            counters.insert(p.counter);
        }
        g.step_native_story_dialogue_progress();
        g.step_native_level_up_dialogue(false);
        g.step_native_class_ui_lifecycle(GameInstant::default());
    }
    assert!(calls.load(std::sync::atomic::Ordering::SeqCst) == 1 && counters.len() == 6, "到期鏈沒有跑完 {counters:?}");
    assert!(worlds >= 66 && overlays >= 30, "worlds={worlds} overlays={overlays}");
    assert_eq!(g.st.as_ref().unwrap().units[actor].hp, before_hp);
}

/// 實際圖包：獎勵訊息在原版建立，演出途中開 F2：世界取建立時的穩定來源快照重新準備，下一幀畫 HD 世界，關 F2 畫原生對話框。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_reward_message_restages_when_the_theme_switches() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let Some((mut g, actor)) = reward_game() else { return };
    art_only(&mut g);
    g.compose_native_map_frame().expect("compose");
    g.begin_native_death_reward_message(
        PendingNativeDeathRewardMessage { killer: Some(actor), kind: 1, value: 123 },
        actor,
        None,
    )
    .expect("begin");
    let message = g.native_system_end_turn_ui.as_ref().unwrap().reward_message.as_ref().unwrap();
    assert!(message.hd_world.is_none() && message.hd_scene.is_some(), "原版建立時沒有世界，但留住來源快照");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    draw_whole_game(&mut g, &mut screen);
    assert!(!g.modern_hd_world_visible, "沒有主題卻畫了 HD 世界");
    let started = std::time::Instant::now();
    apply_theme(&mut g, Some(real_theme_set())).unwrap_or_else(|err| panic!("{}", err.message()));
    eprintln!("獎勵訊息演出途中開 F2 重新準備世界：{:?}", started.elapsed());
    let message = g.native_system_end_turn_ui.as_ref().unwrap().reward_message.as_ref().unwrap();
    let world = message.hd_world.clone().expect("重新準備後沒有世界");
    assert!(world.overlays_above_ui && message.hd_theme == g.modern_theme_token());
    draw_whole_game(&mut g, &mut screen);
    assert!(g.load_err.is_empty(), "{}", g.load_err);
    assert!(g.modern_hd_world_visible, "重新準備後沒有畫 HD 世界");
    assert_eq!(g.modern_hd_map_presented.as_ref(), Some(&*world), "畫的不是重新準備的世界");
    // 換主題：新序號，世界重新準備而不是作廢。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(real_theme_set())).unwrap();
    let message = g.native_system_end_turn_ui.as_ref().unwrap().reward_message.as_ref().unwrap();
    assert_ne!(message.hd_theme, before);
    assert!(g.modern_hd_world_current(message.hd_world.as_ref(), message.hd_theme));
    // 關 F2：沒有世界，畫原生對話框。
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_system_end_turn_ui.as_ref().unwrap().reward_message.as_ref().unwrap().hd_world.is_none());
    g.modern_hd_world_visible = false;
    draw_whole_game(&mut g, &mut screen);
    assert!(g.load_err.is_empty() && !g.modern_hd_world_visible, "關掉 F2 後還在畫 HD 世界");
}

/// 實際圖包：完整獎勵提示在原版建立，提示途中開 F2：世界重新準備，下一幀畫凍結世界；關 F2 回原生。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_full_reward_prompt_restages_when_the_theme_switches() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let Some((mut g, actor)) = reward_game() else { return };
    make_full_inventory_killer(&mut g, actor);
    art_only(&mut g);
    g.compose_native_map_frame().expect("compose");
    g.pending_native_death_rewards = vec![PendingNativeDeathReward { killer: Some(actor), item: 211 }];
    assert!(g.run_pending_native_death_rewards(None) && g.load_err.is_empty(), "{}", g.load_err);
    let hd = g.native_death_reward_ui.as_ref().unwrap().hd.as_ref().expect("原版也凍結 HD 狀態");
    assert!(hd.world.is_none() && hd.scene.is_some());
    apply_theme(&mut g, Some(real_theme_set())).unwrap_or_else(|err| panic!("{}", err.message()));
    let world = g.native_death_reward_ui.as_ref().unwrap().hd.as_ref().unwrap().world.clone().expect("沒有世界");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    draw_whole_game(&mut g, &mut screen);
    assert!(g.load_err.is_empty(), "{}", g.load_err);
    assert!(g.modern_hd_world_visible && g.modern_hd_map_presented.as_ref() == Some(&*world));
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_death_reward_ui.as_ref().unwrap().hd.as_ref().unwrap().world.is_none());
    g.modern_hd_world_visible = false;
    draw_whole_game(&mut g, &mut screen);
    assert!(g.load_err.is_empty() && !g.modern_hd_world_visible);
}

/// 實際圖包：狀態到期框在原版建立，倒數途中開 F2：世界重新準備，下一幀畫凍結世界；關 F2 回原生。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_expiry_restages_when_the_theme_switches() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let Some((mut g, _actor)) = expiry_game("zh-Hant") else { return };
    art_only(&mut g);
    g.compose_native_map_frame().expect("compose");
    let done = Arc::new(std::sync::atomic::AtomicI64::new(0));
    let counter = done.clone();
    g.begin_native_transient_phases(
        &mut [2],
        Some(Box::new(move |_: &mut Game| {
            counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        })),
    )
    .expect("begin");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut switched = false;
    for _ in 0..1500 {
        if done.load(std::sync::atomic::Ordering::SeqCst) != 0 {
            break;
        }
        draw_whole_game(&mut g, &mut screen);
        assert!(g.load_err.is_empty(), "{}", g.load_err);
        if let Some(p) = g.native_class_ui_job.as_ref().and_then(|job| job.expiry_text.as_ref()) {
            if !switched {
                assert!(p.world.is_none() && p.steady.is_some(), "原版建立時沒有世界，但留住來源快照");
                assert!(!g.modern_hd_world_visible);
                apply_theme(&mut g, Some(real_theme_set())).unwrap_or_else(|err| panic!("{}", err.message()));
                switched = true;
                continue;
            }
            let world = p.world.clone().expect("切換之後到期呈現沒有世界");
            assert_eq!(p.theme, g.modern_theme_token());
            assert!(g.modern_hd_world_visible, "切換之後到期框沒有畫 HD 世界");
            assert_eq!(g.modern_hd_map_presented.as_ref(), Some(&*world));
            break;
        }
        g.step_native_story_dialogue_progress();
        g.step_native_level_up_dialogue(false);
        g.step_native_class_ui_lifecycle(GameInstant::default());
    }
    assert!(switched, "沒有走到到期框");
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_class_ui_job.as_ref().and_then(|job| job.expiry_text.as_ref()).is_some_and(|p| p.world.is_none()));
}
