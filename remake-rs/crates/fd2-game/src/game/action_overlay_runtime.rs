//! Go 來源：`remake/cmd/fd2/action_overlay_runtime.go`（898 行）。
//!
//! 骨架：Go 檔的 28 個函式中產生 11 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。

use super::*;

/// Go：`action_overlay_runtime.go:15`
///
/// 不 derive `Debug`／`Clone`：欄位含 callback（`Box<dyn FnOnce>`）、檔案或亂數產生器等做不到的型別。
#[derive(Default)]
pub(crate) struct NativeSystemEndTurnUIState {
    pub(crate) hd: Option<ModernHDSystemConfirmation>,
    pub(crate) source: Vec<u8>,
    pub(crate) dialogue: Vec<u8>,
    pub(crate) question: Vec<u8>,
    pub(crate) portraits: Vec<dato::Frame>,
    pub(crate) accepted: Vec<Vec<u8>>,
    pub(crate) canceled: Vec<Vec<u8>>,
    pub(crate) choice: i64,
    pub(crate) accepted_outcome: bool,
    pub(crate) exit_program: bool,
    pub(crate) group_march: bool,
    pub(crate) group_march_plan: battle::NativeSystemGroupMarchPlan,
    pub(crate) save_current: bool,
    pub(crate) save_path: String,
    pub(crate) save_stored: Vec<u8>,
    pub(crate) load_current: bool,
    pub(crate) load_candidate: Option<Box<NativeContinueLoadCandidate>>,
    pub(crate) treasure: Option<NativeTreasurePrompt>,
    pub(crate) death_reward: Option<NativeDeathRewardUIState>,
    pub(crate) reward_message: Option<NativeDeathRewardMessageState>,
}

/// 0x17259：delay(0xC8 ms)，60 Hz 約十二幀。
///
/// Go：`action_overlay_runtime.go:12`
pub(crate) const NATIVE_SYSTEM_END_TURN_DELAY_FRAMES: i64 = 12;

pub(crate) const ACTION_OVERLAY_OPENING: &str = "opening";

pub(crate) const ACTION_OVERLAY_OPEN: &str = "open";

pub(crate) const ACTION_OVERLAY_CLOSING: &str = "closing";

impl Game {
    /// beginActionOverlayOpen starts the four presents recovered at 0x1741c.
    /// There is no delay call between native presents, so the remake assigns one
    /// presented Ebiten frame to each step without claiming an original duration.
    ///
    /// Go：`action_overlay_runtime.go:44`，`func (g *Game) beginActionOverlayOpen(selection int)`
    pub(crate) fn begin_action_overlay_open(&mut self, selection: i64) {
        // 0x1741C 在第一張展開幀之前（0x174DF）呼叫 0x1ACF3，五個開環端（含設定面板 0x17324）都評估
        // HUD anchor。等待迴圈 0x17898 每圈的 0x1793F 與收環後的 0x11CAC 用的是同一個可見游標與閘門，
        // 結果相同。
        self.redraw_native_map_hud();
        self.ring = true;
        self.ring_sel = selection;
        self.action_overlay_phase = ACTION_OVERLAY_OPENING.to_string();
        self.action_overlay_frame = 0;
        self.action_overlay_after = None;
        self.action_overlay_drawn = false;
        self.action_overlay_shot_hold = false;
        self.action_overlay_blink = fdother::ActionOverlaySelectionBlink::default();
    }

    /// beginActionOverlayClose starts the independent four-present sequence from
    /// 0x176b4. The selected action is deferred until all four close frames have
    /// been presented; it must not appear beneath an overlay that native code was
    /// still closing.
    ///
    /// Go：`action_overlay_runtime.go:59`，`func (g *Game) beginActionOverlayClose(after func())`
    /// Go 的 func 參數 `after` 會被存起來（工作結構的延續），Rust 收擁有的 `Box`。
    pub(crate) fn begin_action_overlay_close(&mut self, after: Option<Box<dyn FnOnce(&mut Game) + Send>>) {
        if !self.ring {
            if let Some(after) = after {
                after(self);
            }
            return;
        }
        self.action_overlay_phase = ACTION_OVERLAY_CLOSING.to_string();
        self.action_overlay_frame = 0;
        self.action_overlay_after = after;
        self.action_overlay_drawn = false;
        self.action_overlay_shot_hold = false;
    }

    /// Go：`action_overlay_runtime.go:73`，`func (g *Game) actionOverlayBlocksInput() bool`
    pub(crate) fn action_overlay_blocks_input(&self) -> bool {
        self.action_overlay_phase == ACTION_OVERLAY_OPENING || self.action_overlay_phase == ACTION_OVERLAY_CLOSING
    }

    /// Go：`action_overlay_runtime.go:78`，`func (g *Game) actionOverlayRenderState() (frame int, closing bool)`
    pub(crate) fn action_overlay_render_state(&self) -> (i64, bool) {
        match self.action_overlay_phase.as_str() {
            ACTION_OVERLAY_OPENING => (self.action_overlay_frame, false),
            ACTION_OVERLAY_CLOSING => (self.action_overlay_frame, true),
            _ => (3, false),
        }
    }

    /// stepActionOverlayLifecycle runs once near the start of Update. A sequence is
    /// initialized later in an input Update, so frame zero is drawn before the next
    /// call advances it. The callback similarly runs only after close frame three
    /// was available to Draw for a complete update interval.
    ///
    /// Go：`action_overlay_runtime.go:93`，`func (g *Game) stepActionOverlayLifecycle()`
    pub(crate) fn step_action_overlay_lifecycle(&mut self) {
        if self.action_overlay_shot_hold {
            return;
        }
        if self.action_overlay_blocks_input() && !self.action_overlay_drawn {
            return;
        }
        match self.action_overlay_phase.as_str() {
            ACTION_OVERLAY_OPENING => {
                if self.action_overlay_frame < 3 {
                    self.action_overlay_frame += 1;
                    self.action_overlay_drawn = false;
                    return;
                }
                self.action_overlay_phase = ACTION_OVERLAY_OPEN.to_string();
                self.action_overlay_drawn = false;
            }
            ACTION_OVERLAY_OPEN => {
                // sub_17898 的等待迴圈每次都重新取樣 0x46C 再決定要不要翻相位；
                // 開合動畫(sub_1741C／sub_176B4)不含這個加法，故只在此推進。
                if let (tick, true) = self.native_map_clock.current() {
                    self.action_overlay_blink.advance(tick);
                }
            }
            ACTION_OVERLAY_CLOSING => {
                if self.action_overlay_frame < 3 {
                    self.action_overlay_frame += 1;
                    self.action_overlay_drawn = false;
                    return;
                }
                let after = self.action_overlay_after.take();
                self.action_overlay_phase = String::new();
                self.action_overlay_frame = 0;
                self.action_overlay_drawn = false;
                self.ring = false;
                // 0x176B4 收完四幀後，指令環 0x18F0E、外層系統環 0x16FCB、巢狀系統環 0x19EE6 都先
                // 0x11CAC(0) 才分派選項；設定面板 0x1728C 在 0x1734A 收環後直接分派，不重繪。
                if !self.native_system_options_open {
                    self.redraw_native_map_hud();
                }
                if let Some(after) = after {
                    after(self);
                }
            }
            _ => {}
        }
    }

    /// Go：`action_overlay_runtime.go:133`，`func (g *Game) markActionOverlayDrawn()`
    pub(crate) fn mark_action_overlay_drawn(&mut self) {
        // Go 由 Draw 呼叫（`main.go:10159` 與 `drawRing`）；Rust 由呈現回報呼叫，見 PORTING.md「C 組：指令環的呈現回報」。
        if self.action_overlay_blocks_input() {
            self.action_overlay_drawn = true;
        }
    }

    /// Go：`action_overlay_runtime.go:139`，`func (g *Game) resetActionOverlayLifecycle()`
    pub(crate) fn reset_action_overlay_lifecycle(&mut self) {
        self.cancel_native_ai_command_modifier_presentation();
        self.cancel_native_command32_presentation();
        self.cancel_native_command33_presentation();
        self.cancel_native_command34_presentation();
        self.cancel_native_command35_presentation();
        self.cancel_native_ai_item_presentation();
        self.ring = false;
        self.native_system_cursor_overlay = false;
        self.native_system_nested_open = false;
        self.native_system_options_open = false;
        self.native_system_info_ui = None;
        self.native_system_end_turn_confirm = false;
        self.native_system_end_turn_delay = 0;
        self.native_system_exit_requested = false;
        self.native_system_group_march = None;
        self.native_system_group_march_step = 0;
        self.pending_native_death_rewards = Vec::new();
        self.pending_native_reward_msgs = Vec::new();
        self.native_death_reward_ui = None;
        self.native_death_reward_then = None;
        if self.native_system_end_turn_ui.is_some() {
            self.native_class_ui_job = None;
        }
        self.native_system_end_turn_ui = None;
        self.action_overlay_phase = String::new();
        self.action_overlay_frame = 0;
        self.action_overlay_after = None;
        self.action_overlay_drawn = false;
        self.action_overlay_shot_hold = false;
    }

    /// Go：`action_overlay_runtime.go:171`，`func (g *Game) currentNativeSystemOptions() fdother.NativeSystemOptions`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn current_native_system_options(&self) -> fdother::NativeSystemOptions {
        if let Some(options) = self.native_system_options {
            return options;
        }
        fdother::default_native_system_options()
    }

    /// Go：`action_overlay_runtime.go:181`，`func (g *Game) nativeSystemOptionsReady() bool`
    pub(crate) fn native_system_options_ready(&self) -> bool {
        if self.current_native_system_options().action_overlay_state().is_err() {
            return false;
        }
        [54usize, 57, 60, 63, 66, 69, 72, 75]
            .iter()
            .all(|&index| self.native_action_cells.get(index).is_some_and(Option::is_some))
    }

    /// 系統選項（0x1728C）切換一格；音樂與 HUD 顯示閘門 A 有立即效果。
    ///
    /// Go：`action_overlay_runtime.go:193`，`func (g *Game) toggleNativeSystemOption(selector int) bool`
    pub(crate) fn toggle_native_system_option(&mut self, selector: i64) -> bool {
        let Ok(next) = self.current_native_system_options().toggle(selector) else {
            return false;
        };
        self.native_system_options = Some(next);
        match selector {
            0 => {
                if next.music_enabled() {
                    if !self.native_system_bgm_track.is_empty() {
                        let track = std::mem::take(&mut self.native_system_bgm_track);
                        self.play_bgm(&track);
                    }
                } else {
                    self.mute_native_system_bgm();
                }
            }
            3 => {
                self.restore_native_map_hud_gate_a(next.raw_51aab);
                if let Some(st) = self.st.as_mut().filter(|st| st.has_native_map_hud_state) {
                    st.native_map_hud_state.display_gate_a = next.raw_51aab;
                }
            }
            _ => {}
        }
        true
    }

    /// 系統確認框共用的建立程序（Go 各個 `beginNative…` 逐一重複同一段）：先在目前地圖畫面上建好對話框、
    /// 問句、接受與取消兩組回覆和 10 格開場，全部成功才收起命令框並交給 `after_close`。任何素材缺失回
    /// false，命令框保持原狀。
    ///
    /// HD 確認框（`freezeModernHDSystemConfirmation`，#331 第二片）在收起命令框前凍結，失敗時命令框保持原狀。
    #[allow(clippy::too_many_arguments)]
    fn begin_native_system_confirmation<QE, RE>(
        &mut self,
        portrait: dato::Frame,
        portraits: Vec<dato::Frame>,
        question: impl Fn(&[u8], &dato::Frame, &fdtxt::Strings, &fdtxt::Font) -> std::result::Result<Vec<u8>, QE>,
        response: impl Fn(
            &[u8],
            Option<&fdtxt::Strings>,
            Option<&fdtxt::Font>,
            bool,
        ) -> std::result::Result<Vec<Vec<u8>>, RE>,
        mut state: NativeSystemEndTurnUIState,
        after_close: impl FnOnce(&mut Game) + Send + 'static,
    ) -> bool {
        let Some(ui) = self.native_preparation_ui.as_ref() else {
            return false;
        };
        let (Some(strings), Some(font)) = (ui.status.strings.as_ref(), ui.status.font.as_ref()) else {
            return false;
        };
        let source = self.native_map_vga.clone();
        let Ok(dialogue) = campaign::compose_native_preparation_confirmation_dialogue(&source, &ui.dialogue, &portrait)
        else {
            return false;
        };
        let Ok(question) = question(&dialogue, &portrait, strings, font) else {
            return false;
        };
        let (Ok(accepted), Ok(canceled)) = (
            response(&question, Some(strings), Some(font), true),
            response(&question, Some(strings), Some(font), false),
        ) else {
            return false;
        };
        let frames = match campaign::native_preparation_confirmation_opening_frames(
            &source,
            &dialogue,
            &question,
            &ui.choices,
        ) {
            Ok(frames) if frames.len() == 10 => frames,
            _ => return false,
        };
        (state.portraits, state.source, state.dialogue, state.question) = (portraits, source, dialogue, question);
        (state.accepted, state.canceled) = (accepted, canceled);
        if !self.freeze_modern_hd_system_confirmation(&mut state) {
            return false;
        }
        // 狀態含不能跨執行緒的欄位，先暫存在 Game，收框延續再取出（Go 由閉包捕捉指標）。
        self.native_system_confirmation_pending = Some(Box::new(state));
        self.begin_action_overlay_close(Some(Box::new(move |g: &mut Game| {
            after_close(g);
            g.native_system_end_turn_confirm = true;
            g.native_system_end_turn_ui = g.native_system_confirmation_pending.take();
            g.reset_native_class_ui_pulse();
            g.native_class_ui_job = Some(NativeClassUIJob { frames, ..Default::default() });
            g.bind_modern_hd_system_confirmation(FULL_REWARD_OPENING);
        })));
        true
    }

    /// 共用 0x117E7→0x16F55 的 Down→END：在收起命令框前建好 0x1956B→0x19953 的整份確認畫面。
    ///
    /// Go：`action_overlay_runtime.go:241`，`func (g *Game) beginNativeSystemEndTurn() bool`
    pub(crate) fn begin_native_system_end_turn(&mut self) -> bool {
        if !self.native_system_cursor_overlay || !self.native_system_confirmation_context(3) {
            return false;
        }
        let ui = self.native_preparation_ui.as_ref().unwrap();
        let (portrait, portraits) = (ui.portrait.clone(), ui.portraits.clone());
        self.begin_native_system_confirmation(
            portrait,
            portraits,
            campaign::compose_native_battle_end_turn_question,
            campaign::native_battle_end_turn_response_frames,
            NativeSystemEndTurnUIState::default(),
            |g| g.native_system_cursor_overlay = false,
        )
    }

    /// 巢狀選單 selector3：YES 回覆、停音樂、延遲與收框都結束後才發布離開要求。
    ///
    /// Go：`action_overlay_runtime.go:296`，`func (g *Game) beginNativeNestedSystemExit() bool`
    pub(crate) fn begin_native_nested_system_exit(&mut self) -> bool {
        if !self.native_system_cursor_overlay
            || !self.native_system_nested_open
            || !self.native_system_confirmation_context(3)
        {
            return false;
        }
        let ui = self.native_preparation_ui.as_ref().unwrap();
        let (portrait, portraits) = (ui.portrait.clone(), ui.portraits.clone());
        self.begin_native_system_confirmation(
            portrait,
            portraits,
            campaign::compose_native_battle_exit_question,
            campaign::native_battle_exit_response_frames,
            NativeSystemEndTurnUIState { exit_program: true, ..Default::default() },
            |g| (g.native_system_nested_open, g.native_system_cursor_overlay) = (false, false),
        )
    }

    /// beginNativeNestedCurrentSave owns sub_19DF7 selector1. It prebuilds both
    /// the exact encoded replacement and every indexed confirmation frame before
    /// closing the nested overlay. Only the later YES publication touches disk.
    ///
    /// Go：`action_overlay_runtime.go:352`，`func (g *Game) beginNativeNestedCurrentSave() bool`
    pub(crate) fn begin_native_nested_current_save(&mut self) -> bool {
        if !self.native_system_cursor_overlay
            || !self.native_system_nested_open
            || !self.native_system_confirmation_context(1)
        {
            return false;
        }
        let (path, stored) = match self.build_native_current_save_stored() {
            Ok(built) => built,
            Err(err) => {
                self.load_err = err.to_string();
                return false;
            }
        };
        let ui = self.native_preparation_ui.as_ref().unwrap();
        let (portrait, portraits) = (ui.portrait.clone(), ui.portraits.clone());
        self.begin_native_system_confirmation(
            portrait,
            portraits,
            campaign::compose_native_battle_current_save_question,
            campaign::native_battle_current_save_response_frames,
            NativeSystemEndTurnUIState {
                save_current: true,
                save_path: path,
                save_stored: stored,
                ..Default::default()
            },
            |g| (g.native_system_nested_open, g.native_system_cursor_overlay) = (false, false),
        )
    }

    /// beginNativeNestedCurrentLoad owns sub_19DF7 selector2. It builds the whole
    /// restore candidate before closing the nested overlay. The live battle is not
    /// replaced until the later YES response and dialogue lifecycle complete.
    ///
    /// Go：`action_overlay_runtime.go:418`，`func (g *Game) beginNativeNestedCurrentLoad() bool`
    ///
    /// 所有權：Go 的候選是整份 `Game`；Rust 是 `NativeContinueLoadCandidate`（新地圖欄位與發布值），差異見
    /// `publish_native_continue_load`。
    pub(crate) fn begin_native_nested_current_load(&mut self) -> bool {
        if !self.native_system_cursor_overlay
            || !self.native_system_nested_open
            || !self.native_system_confirmation_context(2)
        {
            return false;
        }
        let (timer, true) = self.native_map_clock.current() else {
            self.load_err = String::from("原版目前戰況讀檔：目前戰場時鐘尚未物化");
            return false;
        };
        let candidate = match self.prepare_native_continue_load(&native_current_save_path(), timer) {
            Ok(candidate) => candidate,
            Err(err) => {
                self.load_err = err.to_string();
                return false;
            }
        };
        let ui = self.native_preparation_ui.as_ref().unwrap();
        let (portrait, portraits) = (ui.portrait.clone(), ui.portraits.clone());
        self.begin_native_system_confirmation(
            portrait,
            portraits,
            campaign::compose_native_battle_current_load_question,
            campaign::native_battle_current_load_response_frames,
            NativeSystemEndTurnUIState {
                load_current: true,
                load_candidate: Some(Box::new(candidate)),
                ..Default::default()
            },
            |g| (g.native_system_nested_open, g.native_system_cursor_overlay) = (false, false),
        )
    }

    /// 外層 selector1 全軍移動：收命令框前預演逐單位尋路與事件，任一未知事件整批不動。
    ///
    /// Go：`action_overlay_runtime.go:487`，`func (g *Game) beginNativeSystemGroupMarch() bool`
    pub(crate) fn begin_native_system_group_march(&mut self) -> bool {
        if !self.native_system_cursor_overlay || self.m.is_none() || !self.native_system_confirmation_context(1) {
            return false;
        }
        let cell = battle::Cell { x: self.cur_x, y: self.cur_y };
        let st = self.st.as_mut().unwrap();
        let Some(leader_fig) = st.units.first().filter(|unit| unit.has_battle_fig).map(|unit| unit.battle_fig) else {
            return false;
        };
        let Ok(plan) = st.plan_native_system_group_march(cell) else {
            return false;
        };
        if !self.preflight_native_system_group_march_events(&plan) {
            return false;
        }
        let portraits = match load_native_separated_portrait(leader_fig) {
            Ok(portraits) if portraits.len() > 3 => portraits,
            _ => return false,
        };
        self.begin_native_system_confirmation(
            portraits[0].clone(),
            portraits,
            campaign::compose_native_battle_group_march_question,
            campaign::native_battle_group_march_response_frames,
            NativeSystemEndTurnUIState { group_march: true, group_march_plan: plan, ..Default::default() },
            |g| g.native_system_cursor_overlay = false,
        )
    }

    /// Go 各確認入口共同的前置條件（環開著、方向正確、不在 AI 回合、戰場未結束、介面與地圖畫面都在）。
    fn native_system_confirmation_context(&self, direction: i64) -> bool {
        self.ring
            && self.ring_sel == direction
            && self.st.is_some()
            && !self.ai_busy
            && self.result.is_empty()
            && self.native_class_ui.is_some()
            && self.native_map_vga.len() == 320 * 200
            && self.native_preparation_ui.as_ref().is_some_and(|ui| ui.portraits.len() > 3)
    }

    /// 0x16F55 回傳 0（設定面板與巢狀系統環的 ESC）時，0x117E7 在 0x118CA／0x118CC 跳回 0x118C1 再呼叫
    /// 0x16F55：0x16F83 把選擇寫成 0，0x16F97 開環。外層系統環素材不完整時回到地圖。
    pub(crate) fn reopen_native_system_cursor_overlay(&mut self) {
        if self.native_system_overlay_ready() {
            self.native_system_cursor_overlay = true;
            self.begin_action_overlay_open(0);
        } else {
            self.native_system_cursor_overlay = false;
        }
    }

    /// 同一方向兩層不同 owner：外層 0x16F55 selector1 是全軍移動；巢狀 0x19DF7 selector1 是存檔。
    ///
    /// Go：`action_overlay_runtime.go:552`，`func (g *Game) activateNativeSystemDirectionOne() bool`
    ///
    /// 巢狀存檔在有原版目前戰況基底（只有 CONTINUE 進戰才有）時走 `beginNativeNestedCurrentSave`；一般劇情進戰
    /// 沒有基底，改存重製端戰場快照到第一槽（56「#303 戰場JSON快照」）。
    pub(crate) fn activate_native_system_direction_one(&mut self) -> bool {
        if !self.native_system_cursor_overlay || !self.ring || self.ring_sel != 1 {
            return false;
        }
        if self.native_system_nested_open {
            if native_current_save_path().is_empty() || self.native_current_save_plain.is_empty() {
                self.msg.clear();
                if let Err(err) = self.save_game_to_slot_from(0, true)
                    && self.msg.is_empty()
                {
                    self.msg = format!("戰場存檔失敗：{err}");
                }
                return true;
            }
            if !self.begin_native_nested_current_save() {
                self.msg = String::from("原版目前戰況存檔來源或資產不完整，未寫入檔案");
            }
            return true;
        }
        if !self.begin_native_system_group_march() {
            self.msg = String::from("原版全軍移動來源或事件不完整，未執行");
        }
        true
    }

    /// 全軍移動的事件預檢：只有 Game 層取得的演出素材在這裡補驗，避免先移動才發現缺素材。
    ///
    /// Go：`action_overlay_runtime.go:578`，`func (g *Game) preflightNativeSystemGroupMarchEvents(plan battle.NativeSystemGroupMarchPlan) bool`
    pub(crate) fn preflight_native_system_group_march_events(
        &mut self,
        plan: &battle::NativeSystemGroupMarchPlan,
    ) -> bool {
        for step in &plan.steps {
            for event in &step.events {
                match event.event_id {
                    61 => {
                        if event61_dialogue_actions(self, 0, 10, 2).is_none() {
                            return false;
                        }
                        if event.presentation {
                            if event61_dialogue_actions(self, 1, 0, 10).is_none() {
                                return false;
                            }
                            let frames = fdother::load_separated_event61_frames(separated_asset_path(
                                "animations/fdother_045_event61",
                            ));
                            if !frames.is_ok_and(|frames| frames.len() == 59) {
                                return false;
                            }
                        }
                    }
                    75 => {
                        if !event75_dialogue_preflight(self, event.text_index) {
                            return false;
                        }
                    }
                    _ => return false,
                }
            }
        }
        true
    }

    /// Go：`action_overlay_runtime.go:613`，`func (g *Game) confirmNativeSystemEndTurn()`
    pub(crate) fn confirm_native_system_end_turn(&mut self) {
        if self.native_system_end_turn_confirm {
            self.finish_native_system_end_turn_choice(true);
        }
    }

    /// Go：`action_overlay_runtime.go:620`，`func (g *Game) cancelNativeSystemEndTurn()`
    pub(crate) fn cancel_native_system_end_turn(&mut self) {
        if self.native_system_end_turn_confirm {
            self.finish_native_system_end_turn_choice(false);
        }
    }

    /// 確認框收合 4 格 → 回覆畫格 → 停留延遲（`step_native_system_end_turn` 收框後執行結果）。
    ///
    /// Go：`action_overlay_runtime.go:627`，`func (g *Game) finishNativeSystemEndTurnChoice(accepted bool)`
    ///
    /// 寶箱問句走 `finish_native_treasure_choice`。
    fn finish_native_system_end_turn_choice(&mut self, accepted: bool) {
        let (Some(state), Some(ui)) = (self.native_system_end_turn_ui.as_ref(), self.native_preparation_ui.as_ref())
        else {
            self.native_system_end_turn_confirm = false;
            return;
        };
        let frames = match campaign::native_class_confirmation_closing_frames(&state.question, &ui.choices) {
            Ok(frames) if frames.len() == 4 => frames,
            _ => return,
        };
        self.native_system_end_turn_confirm = false;
        self.native_class_ui_job = Some(NativeClassUIJob {
            frames,
            after: Some(Box::new(move |g: &mut Game| {
                let Some(state) = g.native_system_end_turn_ui.as_mut() else {
                    return;
                };
                // 死亡獎勵問句選「是」：收起對話框，開殺手的八格物品面板讓玩家挑要丟的那一格。
                if accepted && let Some(prompt) = state.death_reward.as_ref() {
                    let killer = prompt.killer;
                    let closing = match campaign::native_class_list_closing_frames(&state.source, &state.dialogue) {
                        Ok(closing) if closing.len() == 5 => closing,
                        _ => {
                            g.load_err = String::from("native death reward: dialogue close frames unavailable");
                            return;
                        }
                    };
                    let restore = state.source.clone();
                    g.native_class_ui_job = Some(NativeClassUIJob {
                        frames: closing,
                        restore,
                        redraw_native_map_after_restore: true,
                        after: Some(Box::new(move |g: &mut Game| {
                            g.native_system_end_turn_ui = None;
                            g.native_system_end_turn_delay = 0;
                            g.sel = killer;
                            g.item_sel = 0;
                            g.item_anim_step = 0;
                            g.item_closing = false;
                            g.item_open = true;
                        })),
                        ..Default::default()
                    });
                    g.bind_native_system_end_turn_hd(FULL_REWARD_BLANK_CLOSING);
                    return;
                }
                let mut accepted = accepted;
                if accepted && state.save_current {
                    // 答「是」才寫檔；寫入或寫入後解碼失敗都改走「否」的回覆，基底維持原狀。
                    let (path, stored) = (state.save_path.clone(), state.save_stored.clone());
                    if let Err(err) = g.replace_native_save_with_balance(&path, &stored, -1) {
                        g.load_err = err.to_string();
                        accepted = false;
                    } else {
                        match fdsave::decode(&stored) {
                            Ok(plain) => g.native_current_save_plain = plain,
                            Err(err) => {
                                g.load_err = format!("原版目前戰況存檔：寫入後 baseline 解碼失敗：{err}");
                                accepted = false;
                            }
                        }
                    }
                }
                let state = g.native_system_end_turn_ui.as_mut().unwrap();
                state.accepted_outcome = accepted;
                let response = if accepted { state.accepted.clone() } else { state.canceled.clone() };
                g.native_class_ui_job = Some(NativeClassUIJob {
                    frames: response,
                    after: Some(Box::new(move |g: &mut Game| {
                        if accepted && g.native_system_end_turn_ui.as_ref().is_some_and(|state| state.exit_program) {
                            g.stop_bgm();
                        }
                        g.native_system_end_turn_delay = NATIVE_SYSTEM_END_TURN_DELAY_FRAMES;
                    })),
                    ..Default::default()
                });
                g.bind_native_system_end_turn_hd(FULL_REWARD_RESPONSE);
            })),
            ..Default::default()
        });
        self.bind_native_system_end_turn_hd(FULL_REWARD_CHOICE_CLOSING);
    }

    /// 全軍移動走到 selector1 事件格時暫停，交給既有的事件 61／75 擁有者；事件結束才續走。
    ///
    /// Go：`action_overlay_runtime.go:790`，`func (g *Game) beginNativeSystemGroupMarchFieldEvent( walk *walkAnim, event battle.NativeSystemGroupMarchEvent, ) bool`
    /// Go 收 `walk` 指標並要求它就是 `g.walk`；Rust 一律對 `self.walk` 操作。
    pub(crate) fn begin_native_system_group_march_field_event(
        &mut self,
        event: &battle::NativeSystemGroupMarchEvent,
    ) -> bool {
        let Some(unit) = self.walk.as_ref().and_then(|w| w.u) else {
            return false;
        };
        let before_err = self.load_err.clone();
        let resume = move |g: &mut Game| {
            // Go 比對 `g.walk == walk` 的指標。Rust 的走行沒有身分，以「同一個單位、仍停在全軍移動事件」代替：
            // 事件期間只有這個續行會解除暫停，別的走行不會帶著暫停旗標開始。
            if !g.walk.as_ref().is_some_and(|w| w.u == Some(unit) && w.native_group_march_paused) {
                return;
            }
            if g.load_err != before_err {
                g.walk = None;
                g.native_system_group_march = None;
                return;
            }
            let w = g.walk.as_mut().unwrap();
            w.native_group_march_event += 1;
            w.native_group_march_paused = false;
        };
        match event.event_id {
            61 => self.begin_native_field_event61(Some(unit), Some(Box::new(resume))),
            75 => self.begin_native_field_event75(Some(unit), Some(Box::new(resume))),
            _ => false,
        }
    }

    /// 全軍移動逐單位走路；每段走完提交該單位，最後結束回合。
    ///
    /// Go：`action_overlay_runtime.go:752`，`func (g *Game) startNextNativeSystemGroupMarchStep()`
    pub(crate) fn start_next_native_system_group_march_step(&mut self) {
        while self.walk.is_none() {
            let Some(plan) = self.native_system_group_march.as_ref() else {
                return;
            };
            if self.native_system_group_march_step as usize >= plan.steps.len() {
                self.native_system_group_march = None;
                self.native_system_group_march_step = 0;
                self.end_turn();
                return;
            }
            let step = plan.steps[self.native_system_group_march_step as usize].clone();
            let units = self.st.as_ref().map_or(0, |st| st.units.len());
            if step.unit_index < 0 || step.unit_index as usize >= units {
                self.load_err = String::from("native system group-march runtime unit disappeared");
                self.native_system_group_march = None;
                return;
            }
            if step.path.len() < 2 {
                if !self.commit_native_system_group_march_step(&step) {
                    return;
                }
                continue;
            }
            let (unit, path, events) = (step.unit_index as UnitIdx, step.path.clone(), step.events.clone());
            self.walk = Some(WalkAnim {
                u: Some(unit),
                path,
                then: Some(Box::new(move |g: &mut Game| {
                    if g.commit_native_system_group_march_step(&step) {
                        g.start_next_native_system_group_march_step();
                    }
                })),
                native_event_selector: Some(1),
                native_group_march_events: events,
                ..Default::default()
            });
        }
    }

    fn commit_native_system_group_march_step(&mut self, step: &battle::NativeSystemGroupMarchStep) -> bool {
        if let Err(err) = self.st.as_mut().unwrap().commit_native_system_group_march_step(step) {
            self.load_err = format!("native system group-march commit: {err}");
            self.native_system_group_march = None;
            return false;
        }
        self.native_system_group_march_step += 1;
        true
    }

    /// Go：`action_overlay_runtime.go:701`，`func (g *Game) stepNativeSystemEndTurn()`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn step_native_system_end_turn(&mut self) {
        if self.native_system_end_turn_delay <= 0 {
            return;
        }
        self.native_system_end_turn_delay -= 1;
        if self.native_system_end_turn_delay == 0 {
            let Some(state) = self.native_system_end_turn_ui.as_ref() else {
                return;
            };
            let frames = match campaign::native_class_list_closing_frames(&state.source, &state.dialogue) {
                Ok(frames) if frames.len() == 5 => frames,
                _ => return,
            };
            let restore = state.source.clone();
            let kind = if state
                .death_reward
                .as_ref()
                .and_then(|reward| reward.hd.as_ref())
                .is_some_and(|hd| hd.kind == FULL_REWARD_CANCEL_OPENING)
            {
                FULL_REWARD_CANCEL_CLOSING
            } else {
                FULL_REWARD_BLANK_CLOSING
            };
            // Go 的延續捕捉 `state` 指標，並在延續開頭把 `g.nativeSystemEndTurnUI` 設成 nil；收合期間沒有
            // 別的寫入端替換這個欄位，Rust 在延續執行時才從 `Game` 取出同一份狀態。
            self.native_class_ui_job = Some(NativeClassUIJob {
                frames,
                restore,
                redraw_native_map_after_restore: true,
                after: Some(Box::new(|g: &mut Game| {
                    let Some(mut state) = g.native_system_end_turn_ui.take() else {
                        return;
                    };
                    let accepted = state.accepted_outcome;
                    if let Some(prompt) = state.treasure.take() {
                        g.finish_native_treasure_prompt(prompt);
                        return;
                    }
                    if state.death_reward.is_some() {
                        g.finish_native_death_reward_ui();
                        return;
                    }
                    if accepted {
                        if state.load_current {
                            let Some(candidate) = state.load_candidate.take() else {
                                g.load_err = String::from("原版目前戰況讀檔：私有候選狀態遺失");
                                return;
                            };
                            g.publish_native_continue_load(*candidate);
                        } else if state.exit_program {
                            g.native_system_exit_requested = true;
                        } else if state.group_march {
                            g.native_system_group_march = Some(std::mem::take(&mut state.group_march_plan));
                            g.native_system_group_march_step = 0;
                            g.start_next_native_system_group_march_step();
                        } else if !state.save_current {
                            g.end_turn();
                        }
                    }
                })),
                ..Default::default()
            });
            self.bind_native_system_end_turn_hd(kind);
        }
    }

    /// applyNativeOverlayDirectionInput 重現 sub_177FC 於 `0x17835..0x17897` 的四個
    /// 方向分支：掃描碼只有在目前 caller 的 availability 為零時才寫入 `[0x53c57]`；
    /// 不可用的方向按下去原版完全沒有反應，等待迴圈繼續。0x16F55、0x1728C、
    /// 0x18D8C、0x19DF7 與 0x1BBDC 五個 chooser 共用這個閘門，各自帶自己的表。
    ///
    /// Go：`action_overlay_runtime.go:879`，`func (g *Game) applyNativeOverlayDirectionInput()`
    pub(crate) fn apply_native_overlay_direction_input(&mut self) {
        let state = self.native_action_overlay_state();
        for (direction, key) in [Key::ArrowUp, Key::ArrowLeft, Key::ArrowRight, Key::ArrowDown].into_iter().enumerate()
        {
            if !self.tick_input.is_just_pressed(key) {
                continue;
            }
            if fdother::action_overlay_accepts_direction(state.availability, direction as i64) {
                self.ring_sel = direction as i64;
            }
        }
        self.apply_pointer_to_overlay(state.availability); // Go `action_overlay_runtime.go:890`（r5i）
    }

    /// beginBattleActionOverlay 依 sub_173E7（0x18E53／0x18ED6 各呼叫一次）挑起始
    /// 方向：第一個 availability 為零的方向。硬寫 1 會讓起始選擇落在原版根本不會
    /// 停留的不可用格上，方向鍵閘門一旦成立就再也移不開。
    ///
    /// Go：`action_overlay_runtime.go:896`，`func (g *Game) beginBattleActionOverlay()`
    pub(crate) fn begin_battle_action_overlay(&mut self) {
        let availability = self.action_overlay_availability();
        self.begin_action_overlay_open(fdother::action_overlay_initial_direction(availability));
    }

    /// Go `bindModernHDFullReward(kind)` 與 `bindModernHDSystemConfirmation(kind)`（`modern_hd_full_reward.go:62`、
    /// `modern_hd_system_confirmation.go:329`）：把 HD 外框接到同一個 `nativeClassUIJob`。兩者只在 HD 狀態存在時動作，
    /// 忠實模式下 `hd` 是 nil、沒有效果。完整獎勵（#331 第一片）與系統確認框（#331 第二片）都以工作序號綁定。
    pub(crate) fn bind_native_system_end_turn_hd(&mut self, kind: FullRewardPhase) {
        self.bind_modern_hd_full_reward(kind);
        self.bind_modern_hd_system_confirmation(kind);
    }

    /// Go：`action_overlay_runtime.go:225`，`func (g *Game) nativeSystemOverlayReady() bool`（`r8`，隨 `confirm`
    /// 補移植）。
    pub(crate) fn native_system_overlay_ready(&self) -> bool {
        if self.st.is_none() || self.m.is_none() || self.ai_busy || !self.result.is_empty() {
            return false;
        }
        let state = fdother::native_continue_action_overlay_state();
        for direction in 0..4 {
            match state.cell_index(direction) {
                Ok(index)
                    if index >= 0
                        && (index as usize) < self.native_action_cells.len()
                        && self.native_action_cells[index as usize].is_some() => {}
                _ => return false,
            }
        }
        true
    }
}

#[cfg(test)]
#[path = "action_overlay_runtime/action_overlay_runtime_test.rs"]
mod action_overlay_runtime_test;

#[cfg(test)]
#[path = "action_overlay_runtime/main_c_test.rs"]
mod main_c_test;

// ---- R5 階段 1 骨架（tools/rust_r5_skeleton.sh 產生；本體由 R5 階段 2 移植）----

impl Game {
    /// drawNativeSystemEndTurn 在 END 對話展開、等待輸入、顯示回覆與收合期間，
    /// 完整擁有320×200索引畫面，避免底下的重製指令層穿透。
    ///
    /// Go：`action_overlay_runtime.go:823`，`func (g *Game) drawNativeSystemEndTurn(screen *ebiten.Image) bool`
    ///
    /// R5 階段 2 r5h 逐行移植。第一章走到守門、`drawNativeClassUIJob`（開合幀 36 次）與死亡獎勵訊息的最後一幀
    /// （3 次）；確認框（`nativeSystemEndTurnConfirm`）與回覆延遲／寶箱等鍵兩支沒有走到，照 Go 移植，只由單元測試驗。
    /// HD 的三個 `drawModernHD*` 在忠實模式（`hdPresentationEnabled` 為 false，或對應的 HD 描述是 nil）都回 false；
    /// 獎勵訊息與完整獎勵在 #331 第一片移植，系統確認框（`state.hd`）在 #331 第二片移植。
    pub(crate) fn draw_native_system_end_turn(&mut self, screen: &mut Picture) -> bool {
        if self.native_system_end_turn_ui.is_none()
            || self.native_class_ui.is_none()
            || self.native_preparation_ui.is_none()
        {
            return false;
        }
        // Go `drawModernHDSystemConfirmation`、`drawModernHDRewardMessage`、`drawModernHDFullReward`：
        // 忠實模式（`hdPresentationEnabled` 為 false，或對應的 HD 描述是 nil）都回 false、沒有副作用。
        if self.hd_presentation_enabled() {
            if self.draw_modern_hd_system_confirmation(screen) {
                return true;
            }
            if self.draw_modern_hd_reward_message(screen) {
                return true;
            }
            if self.draw_modern_hd_full_reward(screen) {
                return true;
            }
        }
        if self.draw_native_class_ui_job(screen) {
            return true;
        }
        let state = self.native_system_end_turn_ui.as_ref().unwrap();
        let frame = if self.native_system_end_turn_confirm {
            let (question, ok) = self.compose_native_confirmation_mouth(&state.question, &state.portraits);
            if !ok {
                return false;
            }
            match campaign::compose_native_confirmation_choices(
                &question,
                &self.native_preparation_ui.as_ref().unwrap().choices,
                state.choice,
                self.native_class_ui_pulse / 2,
            ) {
                Ok(frame) => frame,
                Err(_) => return false,
            }
        } else if let Some(message) = state.reward_message.as_ref() {
            if !message.await_ack {
                return false;
            }
            message.r#final.clone()
        } else if self.native_system_end_turn_delay > 0 || state.treasure.as_ref().is_some_and(|t| t.await_ack) {
            let frames = if state.accepted_outcome { &state.accepted } else { &state.canceled };
            let Some(last) = frames.last() else {
                return false;
            };
            last.clone()
        } else {
            return false;
        };
        self.present_native_class_frame(screen, &frame);
        true
    }
}
