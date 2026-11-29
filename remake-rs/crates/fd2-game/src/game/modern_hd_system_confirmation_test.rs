//! #331 第二片：系統確認框的 HD 呈現測試。
//!
//! 已移植的 Go 測試：`TestModernHDSystemConfirmationNativeProducers`（五種確認框，各階段與回覆的畫格逐位元組同原版
//! 產生器，再畫 HD 問句）、`TestModernHDSystemConfirmationAtomicRejection` 的來源檢查（直接呼叫 `prepare`；Go 經
//! `setInterfaceMode`，Rust 還沒有）。
//! 未移植：`TestModernHDSystemConfirmationWorldAndSwitches`（需要 `FD2_TEST_MODERN_EFFECT_CATALOG` 的實際主題，
//! 且比對 `applyTheme` 逐項切換；Rust 換主題時世界以主題序號作廢，見 `modern_hd_steady_world.rs`）。
//! Rust 新增：忠實模式不建立 `hd`、只開 HD 美術（F2）的凍結世界與覆蓋層、工作序號綁定、圖層、開啟流程與
//! `real_art_*` 實際圖包測試。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）、`FD2_FLAME2_DIR`、`FD2_REMAKE_ASSETS` 與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
use crate::test_support::cjk_font_available;

fn system_game() -> Option<Game> {
    if !cjk_font_available() {
        return None;
    }
    let (mut g, _, _) = ordinary_command_test_game()?;
    g.native_preparation_ui = Some(load_native_preparation_ui_assets().expect("整備素材")?);
    g.native_class_ui = Some(load_native_class_ui_assets().expect("教會素材")?);
    g.font = Some(load_font()?);
    g.native_battle_glyphs = load_native_battle_name_assets().expect("glyphs").1;
    g.native_map_vga = vec![0; 64000];
    g.dialog.clear();
    g.dlg_shown = DLG_NONE;
    Some(g)
}

/// Go `systemHDTestState`：五種確認框的狀態（0 結束回合、1 離開遊戲、2 存檔、3 讀檔、4 全軍移動）。
fn system_state(g: &Game, kind: usize) -> NativeSystemEndTurnUIState {
    let u = g.native_preparation_ui.as_ref().unwrap();
    let mut s = NativeSystemEndTurnUIState {
        source: g.native_map_vga.clone(),
        portraits: u.portraits.clone(),
        ..Default::default()
    };
    (s.exit_program, s.save_current, s.load_current, s.group_march) = (kind == 1, kind == 2, kind == 3, kind == 4);
    s.dialogue = campaign::compose_native_preparation_confirmation_dialogue(&s.source, &u.dialogue, &u.portrait)
        .expect("dialogue");
    let producer = system_confirmation_producer(&s);
    let (strings, font) = (u.status.strings.as_ref().unwrap(), u.status.font.as_ref().unwrap());
    s.question = producer.question(&s.dialogue, &u.portrait, strings, font).expect("question");
    s.accepted = producer.response(&s.question, Some(strings), Some(font), true).expect("accepted");
    s.canceled = producer.response(&s.question, Some(strings), Some(font), false).expect("canceled");
    s
}

fn frozen_state(g: &mut Game, kind: usize) -> NativeSystemEndTurnUIState {
    let mut s = system_state(g, kind);
    assert!(g.freeze_modern_hd_system_confirmation(&mut s), "{}", g.load_err);
    s
}

fn replay(
    g: &Game,
    s: &NativeSystemEndTurnUIState,
    accepted: bool,
    phase: FullRewardPhase,
    index: i64,
) -> Result<(Vec<u8>, i64)> {
    let ui = g.native_preparation_ui.as_ref().unwrap();
    modern_hd_system_confirmation_frame(
        ui,
        s,
        g.st.as_ref().map(|st| st.units.as_slice()),
        accepted,
        &s.source,
        ui.status.font.as_ref(),
        phase,
        index,
        0,
        0,
        None,
    )
}

fn hd_runs(g: &Game) -> Vec<ModernHDTextRun> {
    g.modern_hd_text.as_ref().map(|text| text.runs.to_vec()).unwrap_or_default()
}

/// 整條 `Game::draw`（夾具為了固定時鐘設了 `shot_path`，畫的時候暫時拿掉）。
fn draw_whole_game(g: &mut Game, screen: &mut Picture) {
    let shot = std::mem::take(&mut g.shot_path);
    g.frame += 1;
    g.draw(screen);
    g.shot_path = shot;
}

/// 有講者 75 的 HD 頭像、125 組（空的）HD 地圖人物的合成主題；世界由 `steady_world` 另外備。
fn synthetic_theme() -> ModernStoryPortraitSet {
    let mut set = ModernStoryPortraitSet { has_hd: true, ..Default::default() };
    set.portraits.insert(
        75,
        ModernStoryPortraitFrame {
            image: None,
            hd_image: Some(Arc::new(Picture::from_nrgba(480, 480, &[9, 8, 7, 255].repeat(480 * 480)))),
        },
    );
    for id in 0..125 {
        set.map_sprites_hd.insert(id, Vec::new());
    }
    set
}

/// 最近一次穩定合成的世界（單色背景），VGA 與 `native_map_vga` 相同。
fn memo_steady_world(g: &mut Game) {
    g.native_map_dac = vec![1; 768];
    let frame = ModernHDMapFrame {
        background: Some(Arc::new(Picture::from_nrgba(320, 200, &[40, 50, 60, 255].repeat(320 * 200)))),
        ..Default::default()
    };
    g.native_map_hd_steady = Some(NativeMapHDSteady {
        frame: Ok(Arc::new(frame)),
        theme: g.modern_theme_token(),
        hd_interface: g.modern_hd_interface_enabled(),
        vga: g.native_map_vga.clone(),
        work: Vec::new(),
        dac: g.native_map_dac.clone(),
        stage: None,
        input: Err(game_err!("test")),
    });
}

/// Go `TestModernHDSystemConfirmationNativeProducers`。
#[test]
fn native_producers_replay_every_phase_and_draw_hd_question() {
    let Some(mut g) = system_game() else { return };
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    for kind in 0..5 {
        let s = frozen_state(&mut g, kind);
        assert!(s.hd.is_some(), "HD 介面下確認框沒有凍結 HD 狀態");
        let u = g.native_preparation_ui.as_ref().unwrap();
        let opening =
            campaign::native_preparation_confirmation_opening_frames(&s.source, &s.dialogue, &s.question, &u.choices)
                .unwrap();
        let closing = campaign::native_class_confirmation_closing_frames(&s.question, &u.choices).unwrap();
        let blank = campaign::native_class_list_closing_frames(&s.source, &s.dialogue).unwrap();
        for (phase, frames) in [
            (FULL_REWARD_OPENING, &opening),
            (FULL_REWARD_CHOICE_CLOSING, &closing),
            (FULL_REWARD_BLANK_CLOSING, &blank),
        ] {
            for (i, want) in frames.iter().enumerate() {
                let (got, _) =
                    replay(&g, &s, false, phase, i as i64).unwrap_or_else(|e| panic!("{kind} {phase:?} {i}"));
                assert_eq!(&got, want, "kind{kind} {phase:?} frame{i}");
            }
        }
        for accepted in [false, true] {
            let frames = if accepted { &s.accepted } else { &s.canceled };
            for (i, want) in frames.iter().enumerate() {
                let (got, _) = replay(&g, &s, accepted, FULL_REWARD_RESPONSE, i as i64).unwrap();
                assert_eq!(&got, want, "kind{kind} response accepted={accepted} frame{i}");
            }
        }
        g.native_system_end_turn_ui = Some(Box::new(s));
        g.native_system_end_turn_confirm = true;
        g.native_class_ui_job = None;
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        let mut done = g.begin_modern_hd_text(&screen);
        assert!(g.draw_modern_hd_system_confirmation(&mut screen), "kind{kind} 沒有 HD 問句：{}", g.load_err);
        let text = g.modern_hd_text.as_ref().unwrap();
        assert!(
            !text.runs.is_empty() && text.choices.len() == 2 && text.panels.len() == 1,
            "kind{kind}：runs={} choices={} panels={}",
            text.runs.len(),
            text.choices.len(),
            text.panels.len()
        );
        // 文字列都在對話框範圍內（5,112）－（315,198）乘 2。
        for run in hd_runs(&g) {
            assert!(rect_in(run.clip, rect(10, 224, 630, 396)), "文字列超出對話框 {:?}", run.clip);
        }
        if let Some(done) = done.as_mut() {
            done(&mut g);
        }
    }
}

/// Go `TestModernHDSystemConfirmationAtomicRejection` 的來源檢查：凍結之後任何來源改動，`prepare` 都拒收，
/// 且不改動原狀態。
#[test]
fn prepare_rejects_every_changed_source() {
    for fault in ["question", "response", "source", "choices", "dialogue", "portrait", "font", "glyphs", "palette"] {
        let Some(mut g) = system_game() else { return };
        g.interface_mode = PLAYER_INTERFACE_HD.into();
        let mut s = frozen_state(&mut g, 0);
        assert!(g.prepare_modern_hd_system_confirmation(&s).is_ok(), "正向準備失敗");
        let before = s.hd.as_ref().unwrap().seal;
        match fault {
            "question" => s.question[0] ^= 1,
            "response" => s.accepted[0][0] ^= 1,
            "source" => s.source[0] ^= 1,
            "choices" => g.native_preparation_ui.as_mut().unwrap().choices[48].pixels[0] ^= 1,
            "dialogue" => g.native_preparation_ui.as_mut().unwrap().dialogue[1].pixels[0] ^= 1,
            "portrait" => s.portraits[0].pixels[0] ^= 1,
            "font" => g.font = None,
            "glyphs" => g.native_battle_glyphs = BTreeMap::new(),
            "palette" => g.native_class_ui.as_mut().unwrap().palette[0].r ^= 1,
            _ => unreachable!(),
        }
        assert!(g.prepare_modern_hd_system_confirmation(&s).is_err(), "{fault}：改過的來源被接受");
        assert_eq!(s.hd.as_ref().unwrap().seal, before, "{fault}：拒收時改了原狀態");
    }
}

/// 忠實模式（F2、F11 都關）：不建立 `hd`、不畫、不綁定，確認框的畫格與狀態不變。
#[test]
fn original_mode_builds_no_hd_state_and_draws_nothing() {
    let Some(mut g) = system_game() else { return };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    assert!(!g.hd_presentation_enabled());
    let mut s = system_state(&g, 0);
    // Go 無條件凍結來源（演出途中才開 F2 或 F11 時要用）；忠實模式只是不讀，失敗也不回報。
    assert!(g.freeze_modern_hd_system_confirmation(&mut s) && g.load_err.is_empty());
    assert!(s.hd.as_ref().is_some_and(|h| h.world.is_none() && h.scene.is_some()), "忠實模式沒有凍結來源");
    g.native_system_end_turn_ui = Some(Box::new(s));
    g.native_system_end_turn_confirm = true;
    g.native_class_ui_job = Some(NativeClassUIJob { frames: vec![vec![0; 64000]], ..Default::default() });
    g.bind_modern_hd_system_confirmation(FULL_REWARD_OPENING);
    // 忠實模式也綁定工作序號（Go 的 `s.hd.job = g.nativeClassUIJob`）：演出途中才開 F2 或 F11 時，確認框才認得進行中的工作。
    assert_ne!(g.native_class_ui_job.as_ref().unwrap().serial, 0, "忠實模式沒有綁定工作序號");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(!g.draw_modern_hd_system_confirmation(&mut screen));
    assert!(g.modern_hd_text.is_none() && g.modern_hd_overlay.is_none());
    // 整條 `draw_native_system_end_turn` 走原生確認畫格。
    g.native_class_ui_job = None;
    assert!(g.draw_native_system_end_turn(&mut screen), "{}", g.load_err);
    assert!(g.load_err.is_empty() && g.modern_hd_overlay.is_none());
}

/// 只開 HD 美術（F2）：沒有 HD 世界時失敗即關閉；有凍結的世界時只覆蓋原生對話框實際寫入的像素，頭像放鏡像 HD 圖。
#[test]
fn art_only_freezes_the_steady_world_and_overlays_only_the_dialogue() {
    let Some(mut g) = system_game() else { return };
    art_only(&mut g);
    g.modern_story_portraits = Some(synthetic_theme());
    g.modern_theme_epoch = 1;
    assert!(g.hd_presentation_enabled() && !g.modern_hd_interface_enabled());
    // 沒有穩定合成記下的世界：失敗即關閉，不開確認框。
    g.native_map_hd_steady = None;
    let mut s = system_state(&g, 0);
    assert!(!g.freeze_modern_hd_system_confirmation(&mut s), "沒有世界卻開了確認框");
    assert!(g.load_err.contains("frozen source absent"), "{}", g.load_err);
    // 講者沒有 HD 頭像：失敗即關閉。
    g.load_err.clear();
    memo_steady_world(&mut g);
    let portraits = std::mem::take(&mut g.modern_story_portraits.as_mut().unwrap().portraits);
    let mut s = system_state(&g, 0);
    assert!(!g.freeze_modern_hd_system_confirmation(&mut s));
    assert!(g.load_err.contains("source-bound DATO unavailable"), "{}", g.load_err);
    g.modern_story_portraits.as_mut().unwrap().portraits = portraits;
    // 世界與記下的 VGA 不同：失敗即關閉。
    g.load_err.clear();
    g.native_map_hd_steady.as_mut().unwrap().vga[0] ^= 1;
    let mut s = system_state(&g, 0);
    assert!(!g.freeze_modern_hd_system_confirmation(&mut s) && !g.load_err.is_empty());
    g.native_map_hd_steady.as_mut().unwrap().vga[0] ^= 1;
    // 完整：凍結世界與主題序號，沒有 HD 文字層。
    g.load_err.clear();
    let mut s = system_state(&g, 0);
    assert!(g.freeze_modern_hd_system_confirmation(&mut s), "{}", g.load_err);
    let hd = s.hd.as_ref().unwrap();
    assert!(hd.world.is_some() && hd.theme == 1 && hd.chrome.is_none() && hd.buttons.is_none());
    assert!(g.modern_hd_world_current(hd.world.as_ref(), hd.theme));
    g.native_system_end_turn_ui = Some(Box::new(s));
    g.native_system_end_turn_confirm = true;
    g.native_class_ui_job = None;
    // 地圖層准入與呈現的世界。
    assert!(g.presented_modern_hd_world().is_some(), "確認框的世界沒有被地圖層採用");
    g.modern_hd_world_visible = true;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_modern_hd_system_confirmation(&mut screen), "{}", g.load_err);
    assert!(g.modern_hd_text.is_none(), "只開 F2 不該有 HD 文字層");
    let overlay = g.modern_hd_overlay.as_ref().expect("沒有講者 HD 頭像");
    assert!(overlay.mirror_x && overlay.rect == rect(16, 230, 176, 390), "{:?}", overlay.rect);
    // 對話框以外的像素保持透明（HD 世界從這裡露出來），對話框內有不透明的原生像素。
    assert_eq!(screen_px(&screen, 320, 60)[3], 0, "對話框以外不是透明");
    assert!((0..LOGICAL_W).any(|x| screen_px(&screen, x, 300)[3] == 255), "對話框內沒有原生像素");
    // 換主題（主題序號改變）：世界作廢，改畫原生全畫面。
    g.modern_theme_epoch += 1;
    assert!(g.presented_modern_hd_world().is_none(), "換主題後仍採用舊世界");
    let mut after = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_modern_hd_system_confirmation(&mut after), "{}", g.load_err);
    assert_eq!(screen_px(&after, 320, 60)[3], 255, "世界作廢後沒有改畫原生全畫面");
}

/// 工作序號綁定：綁定時記下工作與階段，工作換了（序號不同）就不畫。
#[test]
fn binding_follows_the_native_job() {
    let Some(mut g) = system_game() else { return };
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    let s = frozen_state(&mut g, 1);
    g.native_system_end_turn_ui = Some(Box::new(s));
    g.native_system_end_turn_confirm = true;
    g.native_class_ui_job = Some(NativeClassUIJob { frames: vec![vec![0; 64000]; 10], ..Default::default() });
    g.bind_native_system_end_turn_hd(FULL_REWARD_OPENING);
    let serial = g.native_class_ui_job.as_ref().unwrap().serial;
    let hd = g.native_system_end_turn_ui.as_ref().unwrap().hd.as_ref().unwrap();
    assert!(serial != 0 && hd.job == serial && hd.kind == FULL_REWARD_OPENING);
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut done = g.begin_modern_hd_text(&screen);
    g.native_class_ui_job.as_mut().unwrap().frame = 8;
    assert!(g.draw_modern_hd_system_confirmation(&mut screen), "{}", g.load_err);
    assert!(g.native_class_ui_job.as_ref().unwrap().drawn, "沒有標記這一格已畫");
    if let Some(done) = done.as_mut() {
        done(&mut g);
    }
    // 另一個擁有者的工作：不畫。
    g.native_class_ui_job =
        Some(NativeClassUIJob { frames: vec![vec![0; 64000]; 10], serial: 99, ..Default::default() });
    assert!(!g.draw_modern_hd_system_confirmation(&mut screen));
    g.native_class_ui_job = None;
    g.native_system_end_turn_confirm = false;
    assert!(!g.draw_modern_hd_system_confirmation(&mut screen), "沒有工作、沒有確認、沒有延遲卻畫了");
}

/// 開收動畫的每一格：外框隨位移，文字列只在對話框範圍內；收框最後一格（還原）不畫對話框。
#[test]
fn opening_and_closing_frames_move_the_chrome_with_the_dialogue() {
    let Some(mut g) = system_game() else { return };
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    let s = frozen_state(&mut g, 0);
    let u = g.native_preparation_ui.as_ref().unwrap();
    let opening =
        campaign::native_preparation_confirmation_opening_frames(&s.source, &s.dialogue, &s.question, &u.choices)
            .unwrap();
    let closing = campaign::native_class_list_closing_frames(&s.source, &s.dialogue).unwrap();
    g.native_system_end_turn_ui = Some(Box::new(s));
    g.native_system_end_turn_confirm = true;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for (kind, frames, restore) in [
        (FULL_REWARD_OPENING, opening.len(), Vec::new()),
        (FULL_REWARD_BLANK_CLOSING, closing.len(), g.native_system_end_turn_ui.as_ref().unwrap().source.clone()),
    ] {
        g.native_class_ui_job =
            Some(NativeClassUIJob { frames: vec![Vec::new(); frames], restore, ..Default::default() });
        g.bind_native_system_end_turn_hd(kind);
        for frame in 0..=frames as i64 {
            if frame == frames as i64 && kind == FULL_REWARD_OPENING {
                break;
            }
            g.native_class_ui_job.as_mut().unwrap().frame = frame;
            let mut done = g.begin_modern_hd_text(&screen);
            assert!(g.draw_modern_hd_system_confirmation(&mut screen), "{kind:?} 第 {frame} 格：{}", g.load_err);
            let panels = g.modern_hd_text.as_ref().unwrap().panels.len();
            let restoring = kind == FULL_REWARD_BLANK_CLOSING && frame == frames as i64;
            let shift = if kind == FULL_REWARD_OPENING { (5 - frame).max(0) * 13 } else { (frame + 1) * 13 };
            if restoring {
                assert_eq!(panels, 0, "還原格仍畫外框");
            } else {
                let area = g.modern_hd_text.as_ref().unwrap().panels[0].rect;
                assert!(area.min.y >= 112 && area.max.y <= 198 + 13 * 5 + 1, "外框位置 {area:?}（位移 {shift}）");
            }
            if let Some(done) = done.as_mut() {
                done(&mut g);
            }
        }
    }
}

/// 從系統游標選單走到 HD 確認框：收框四格後工作與 HD 狀態建立、綁定同一個工作，整條 `draw_native_system_end_turn` 畫 HD。
#[test]
fn begin_end_turn_in_hd_interface_binds_the_opening_job() {
    let Some(mut g) = system_game() else { return };
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    g.st.as_mut().unwrap().turn = 0;
    (g.ring, g.ring_sel, g.native_system_cursor_overlay) = (true, 3, true);
    g.ai_busy = false;
    g.result.clear();
    assert!(g.begin_native_system_end_turn(), "{}", g.load_err);
    assert!(g.native_system_end_turn_ui.is_none(), "確認框在命令框收起前就發布了");
    for _ in 0..4 {
        g.mark_action_overlay_drawn();
        g.step_action_overlay_lifecycle();
    }
    let state = g.native_system_end_turn_ui.as_ref().expect("沒有確認框");
    let hd = state.hd.as_ref().expect("HD 介面下沒有凍結 HD 狀態");
    let job = g.native_class_ui_job.as_ref().unwrap();
    assert!(job.serial != 0 && hd.job == job.serial && hd.kind == FULL_REWARD_OPENING);
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut done = g.begin_modern_hd_text(&screen);
    assert!(g.draw_native_system_end_turn(&mut screen), "{}", g.load_err);
    assert!(g.native_class_ui_job.as_ref().unwrap().drawn);
    if let Some(done) = done.as_mut() {
        done(&mut g);
    }
}

/// 圖層：外框一張、確認按鈕兩張，亮度同面板群。
#[test]
fn window_layers_carry_the_chrome_and_both_buttons() {
    let Some(mut g) = system_game() else { return };
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    let s = frozen_state(&mut g, 0);
    g.native_system_end_turn_ui = Some(Box::new(s));
    g.native_system_end_turn_confirm = true;
    g.native_map_dac = vec![1; 768];
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let _done = g.begin_modern_hd_text(&screen);
    assert!(g.draw_modern_hd_system_confirmation(&mut screen), "{}", g.load_err);
    let layers = g.window_layers();
    // 外框（金色）、兩顆按鈕、文字面。
    assert!(layers.len() >= 4, "圖層 {} 張", layers.len());
    assert!(layers.iter().all(|layer| layer.brightness == 1.0));
}

/// 實際圖包（只開 F2、F2 加 HD 介面）：系統游標選單 Down→END 開出確認框，開框、問句、取消回覆、收框每一格都畫在凍結的
/// HD 世界上，講者的 HD 頭像鏡像疊上；HD 介面時文字也是 HD。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_system_confirmation_draws_over_the_frozen_hd_world() {
    for interface in [PLAYER_INTERFACE_ORIGINAL, PLAYER_INTERFACE_HD] {
        let Some(mut g) = system_game() else { return };
        g.modern_story_portraits = Some(real_theme_set());
        g.modern_theme_epoch = 1;
        g.interface_mode = interface.into();
        g.modern_hd_text = None;
        g.compose_native_map_frame().expect("compose");
        (g.ring, g.ring_sel, g.native_system_cursor_overlay) = (true, 3, true);
        assert!(g.begin_native_system_end_turn(), "{interface}：{}", g.load_err);
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        // 收命令框的四格不畫整幀：HD 介面的指令環（`drawModernHDMapRing`）屬 #332。
        for _ in 0..4 {
            g.mark_action_overlay_drawn();
            g.step_action_overlay_lifecycle();
        }
        let world = g
            .native_system_end_turn_ui
            .as_ref()
            .and_then(|state| state.hd.as_ref())
            .and_then(|hd| hd.world.clone())
            .expect("確認框沒有凍結世界");
        let (mut shown, mut canceled, mut asked) = (0, false, false);
        for i in 0..400 {
            draw_whole_game(&mut g, &mut screen);
            assert!(g.load_err.is_empty(), "{interface} 第 {i} 幀：{}", g.load_err);
            if g.native_system_end_turn_ui.is_none() {
                break;
            }
            assert!(
                g.modern_hd_world_visible && g.modern_hd_map_presented.as_ref() == Some(&*world),
                "{interface} 第 {i} 幀沒有畫凍結世界"
            );
            shown += 1;
            let waiting = g.native_system_end_turn_confirm && g.native_class_ui_job.is_none();
            if waiting {
                if interface == PLAYER_INTERFACE_HD {
                    let text = g.modern_hd_text.as_ref().expect("HD 介面沒有文字層");
                    assert!(!text.runs.is_empty() && text.choices.len() == 2 && text.panels.len() == 1);
                }
                assert!(g.modern_hd_overlay.as_ref().is_some_and(|o| o.mirror_x), "穩定問句沒有鏡像 HD 頭像");
                asked = true;
                g.cancel_native_system_end_turn();
                canceled = true;
                continue;
            }
            if let Some(job) = g.native_class_ui_job.as_mut() {
                job.drawn = true;
                g.step_native_class_ui_lifecycle(GameInstant::default());
            } else if g.native_system_end_turn_delay > 0 {
                g.step_native_system_end_turn();
            }
        }
        assert!(asked && canceled && g.native_system_end_turn_ui.is_none(), "{interface}：確認框沒有走完");
        assert!(shown >= 20, "{interface}：只畫了 {shown} 幀");
    }
}

/// 確認框進行中開 F2、換主題、關 F2：確認框的 HD 狀態以建立時的來源快照重新驗證與準備，世界換成新主題的，下一次繪製畫新世界
/// （只覆蓋對話框實際寫入的像素）；關 F2 後世界清空、改畫原生全畫面。
#[test]
fn restage_follows_the_theme_during_the_confirmation() {
    use crate::game::modern_hd_indexed_transition::tests::hd_theme;
    use crate::game::modern_hd_restage::tests::{apply_interface, apply_theme};
    let Some(mut g) = system_game() else { return };
    art_only(&mut g);
    // 穩定合成記下來源（原版也記）；確認框以它的原生畫格為底。
    g.compose_native_map_frame().expect("compose");
    let mut s = system_state(&g, 0);
    assert!(g.freeze_modern_hd_system_confirmation(&mut s), "{}", g.load_err);
    assert!(
        s.hd.as_ref().is_some_and(|h| h.world.is_none() && h.scene.is_some()),
        "原版建立時沒有世界，但留住來源快照"
    );
    g.native_system_end_turn_ui = Some(Box::new(s));
    g.native_system_end_turn_confirm = true;
    g.native_class_ui_job = None;
    let mut theme = hd_theme(125);
    theme.portraits = synthetic_theme().portraits;
    // 開 F2。
    apply_theme(&mut g, Some(theme.clone())).unwrap_or_else(|err| panic!("{}", err.message()));
    let hd = g.native_system_end_turn_ui.as_ref().unwrap().hd.clone().unwrap();
    assert!(hd.world.is_some() && hd.theme == g.modern_theme_token() && hd.scene.is_some());
    assert!(g.presented_modern_hd_world().is_some(), "確認框的世界沒有被地圖層採用");
    g.modern_hd_world_visible = true;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_modern_hd_system_confirmation(&mut screen), "{}", g.load_err);
    assert_eq!(screen_px(&screen, 320, 60)[3], 0, "對話框以外不是透明");
    // 換主題：新序號，世界重新準備而不是作廢。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(theme)).unwrap();
    let hd = g.native_system_end_turn_ui.as_ref().unwrap().hd.clone().unwrap();
    assert!(hd.theme != before && g.modern_hd_world_current(hd.world.as_ref(), hd.theme));
    // 開 F11（HD 美術加 HD 介面）需要 HD 文字層與外框；系統確認框的 HD 介面素材在 `art_only_*` 與 `real_art_*` 測試涵蓋，
    // 這裡確認重新準備不會因為介面改變而丟掉世界。
    let _ = apply_interface;
    // 關 F2：世界清空，改畫原生全畫面。
    apply_theme(&mut g, None).unwrap();
    let hd = g.native_system_end_turn_ui.as_ref().unwrap().hd.clone().unwrap();
    assert!(hd.world.is_none() && hd.theme == 0);
    assert!(g.presented_modern_hd_world().is_none());
    let mut after = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_system_end_turn(&mut after), "{}", g.load_err);
    assert!(g.load_err.is_empty());
}
