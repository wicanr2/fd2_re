//! Go 來源：`remake/cmd/fd2/native_class_ui_lifecycle.go`（286 行）。
//!
//! 骨架：Go 檔的 11 個函式中產生 5 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。

use super::*;

/// Go：`native_class_ui_lifecycle.go:11`
///
/// 不 derive `Debug`／`Clone`：欄位含 callback（`Box<dyn FnOnce>`）、檔案或亂數產生器等做不到的型別。
#[derive(Default)]
pub(crate) struct NativeClassUIJob {
    /// Rust 新增：Go 以 `*nativeClassUIJob` 指標辨認「哪個擁有者的工作」（獎勵訊息的開框與關框、完整獎勵），Rust 的工作
    /// 不共用，擁有者記下建立時取的序號（[`Game::next_native_class_job_serial`]）；0 是沒有擁有者。
    pub(crate) serial: u64,
    pub(crate) service_menu: Option<Box<NativeServiceMenuPresentation>>,
    pub(crate) frames: Vec<Vec<u8>>,
    pub(crate) restore: Vec<u8>,
    pub(crate) frame: i64,
    pub(crate) drawn: bool,
    pub(crate) after: Option<Box<dyn FnOnce(&mut Game) + Send>>,
    pub(crate) timeline: Vec<NativeClassUITimelineStep>,
    pub(crate) started: GameInstant,
    pub(crate) elapsed: GoDuration,
    pub(crate) preparation_text: Option<NativePreparationTransitionText>,
    pub(crate) gold_text: Option<NativeGoldRollText>,
    pub(crate) facility_list: Option<Box<NativeFacilityListPresentation>>,
    pub(crate) church_confirmation: Option<Box<NativeChurchConfirmationPresentation>>,
    pub(crate) status_text: Option<NativeStatusTransitionText>,
    pub(crate) expiry_text: Option<NativeTransientExpiryPresentation>,
    /// 0x196CB 的戰場關框 owner 才宣告 0x19742；城鎮共用 job 不推定重繪。
    pub(crate) redraw_native_map_after_restore: bool,
}

/// Go：`native_class_ui_lifecycle.go:31`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct NativeClassUITimelineStep {
    pub(crate) facility_success: Option<NativeFacilitySuccessStep>,
    pub(crate) frame: Vec<u8>,
    pub(crate) palette: ColorPalette,
    pub(crate) duration: GoDuration,
    pub(crate) shop_effect_mask: Vec<u8>,
}

impl Game {
    /// 見 [`NativeClassUIJob::serial`]：序號從 1 起遞增，不重複。
    pub(crate) fn next_native_class_job_serial(&mut self) -> u64 {
        self.native_class_job_serial += 1;
        self.native_class_job_serial
    }

    /// stepNativeClassUILifecycle advances only a frame that Draw acknowledged.
    /// The continuation runs after the final closing frame has been presented.
    ///
    /// Go：`native_class_ui_lifecycle.go:117`，`func (g *Game) stepNativeClassUILifecycle(now time.Time)`
    pub(crate) fn step_native_class_ui_lifecycle(&mut self, now: GameInstant) {
        if self.native_class_ui_job.is_some() {
            self.native_confirmation_mouth_owner = None;
        }
        if let Some(job) = self.native_class_ui_job.as_mut()
            && !job.timeline.is_empty()
        {
            if job.started.is_zero() {
                job.started = now;
            }
            job.elapsed = now - job.started;
            if job.frame == 1 && job.drawn {
                let mut job = self.native_class_ui_job.take().unwrap();
                if let Some(after) = job.after.take() {
                    after(self);
                }
            }
            return;
        }
        if let Some(job) = self.native_class_ui_job.as_mut()
            && job.drawn
        {
            job.drawn = false;
            let frames = job.frames.len() as i64;
            if job.frame < frames {
                job.frame += 1;
                if job.frame < frames || !job.restore.is_empty() {
                    return;
                }
            }
            if job.frame >= frames {
                let mut job = self.native_class_ui_job.take().unwrap();
                if job.redraw_native_map_after_restore && !job.restore.is_empty() {
                    self.redraw_native_map_hud();
                }
                if let Some(after) = job.after.take() {
                    after(self);
                }
            }
        }
        let mut preparation_confirm = false;
        let mut preparation_prompt = false;
        if let Some(node) = self.camp.as_ref().and_then(|c| c.node())
            && node.r#type == "preparation"
        {
            preparation_confirm = self.prep_confirm;
            preparation_prompt = !self.prep_selecting && !self.prep_confirm && !self.prep_record_slots;
        }
        if self.native_class_ui_job.is_none()
            && (self.church_mode == "class_confirm"
                || self.church_mode == "revive_confirm"
                || preparation_confirm
                || preparation_prompt
                || self.native_system_end_turn_confirm)
        {
            let owner = self.native_confirmation_mouth_waiting_owner();
            self.step_native_confirmation_mouth(owner, false);
            let tick = self.native_class_ui_clock.sample(now);
            let advanced = self.step_native_class_ui_pulse_tick(tick);
            self.step_native_confirmation_mouth(owner, advanced);
        } else {
            self.step_native_confirmation_mouth(None, false);
        }
    }

    /// Go：`native_class_ui_lifecycle.go:242`，`func (g *Game) nativeClassUIBlocksInput() bool`
    pub(crate) fn native_class_ui_blocks_input(&self) -> bool {
        self.native_class_ui_job.is_some()
    }

    /// Go：`native_class_ui_lifecycle.go:246`，`func (g *Game) resetNativeClassUIPulse()`
    pub(crate) fn reset_native_class_ui_pulse(&mut self) {
        self.native_class_ui_clock.reset();
        self.native_class_ui_pulse = 0;
        self.native_class_ui_last_tick = 0;
        self.native_class_ui_has_tick = false;
    }

    /// 0x19B1E sign-extends the BIOS word before a 32-bit subtraction. A negative
    /// delta also advances once; only deltas zero and one wait. See #35 evidence
    /// docs/data/ida/fd2_confirmation_pulse_20261005.json.
    ///
    /// Go：`native_class_ui_lifecycle.go:256`，`func (g *Game) stepNativeClassUIPulseTick(rawTick int) bool`
    pub(crate) fn step_native_class_ui_pulse_tick(&mut self, raw_tick: i64) -> bool {
        self.step_native_class_ui_pulse_ticks(raw_tick, raw_tick)
    }

    /// The DOS loop reads again at 0x19B4E before storing the latch at 0x19B51.
    /// The host-time adapter approximates that short gap with the same sample.
    ///
    /// Go：`native_class_ui_lifecycle.go:262`，`func (g *Game) stepNativeClassUIPulseTicks(rawTick, latchTick int) bool`
    pub(crate) fn step_native_class_ui_pulse_ticks(&mut self, raw_tick: i64, latch_tick: i64) -> bool {
        let raw_tick = raw_tick as u16 as i16 as i64;
        let latch_tick = latch_tick as u16 as i16 as i64;
        if !self.native_class_ui_has_tick {
            self.native_class_ui_last_tick = raw_tick;
            self.native_class_ui_has_tick = true;
            return false;
        }
        let delta = raw_tick.wrapping_sub(self.native_class_ui_last_tick);
        if (0..2).contains(&delta) {
            return false;
        }
        self.native_class_ui_last_tick = latch_tick;
        self.native_class_ui_pulse = (self.native_class_ui_pulse + 1) & 3;
        true
    }
}

#[cfg(test)]
mod native_class_ui_lifecycle_test;

// ---- R5 階段 1 骨架（tools/rust_r5_skeleton.sh 產生；本體由 R5 階段 2 移植）----

impl Game {
    /// Go：`native_class_ui_lifecycle.go:179`，`func (g *Game) drawNativeClassUIJob(screen *ebiten.Image) bool`
    ///
    /// #330 第五片：`drawModernHDChurchConfirmation`、`drawModernHDFacilityList`（描述由綁定建立，忠實模式也建立，
    /// 只有 HD 美術或 HD 文字層開著時才畫）與設施成功演出（`drawModernHDFacilitySuccess`）照 Go 的順序。
    /// `drawModernHDTransientExpiryMessage`（`modern_hd_transient_expiry.rs`）與 `drawModernHDStatusTransition`
    /// （`modern_hd_panel_transition.rs`）在 #331 第一片移植，`drawModernHDPreparationTransition` 見
    /// `modern_hd_preparation_transition.rs`。
    /// `drawModernHDFacilityList` 開頭清掉 `facilityListRosterHD`、`appendModernHDPreparationDialogue` 開頭清掉
    /// `modernHDOverlay`，這裡照做。
    pub(crate) fn draw_native_class_ui_job(&mut self, screen: &mut Picture) -> bool {
        let Some(job) = self.native_class_ui_job.as_ref() else {
            return false;
        };
        if job.frame < 0 {
            return false;
        }
        if self.draw_modern_hd_church_confirmation(screen, FacilityJobSlot::Class) {
            self.native_class_ui_job.as_mut().unwrap().drawn = true;
            return true;
        }
        if self.draw_modern_hd_facility_list(screen, FacilityJobSlot::Class) {
            self.native_class_ui_job.as_mut().unwrap().drawn = true;
            return true;
        }
        if self.draw_modern_hd_transient_expiry_message(screen) {
            return true;
        }
        let job = self.native_class_ui_job.as_ref().unwrap();
        if !job.timeline.is_empty() {
            let mut elapsed = job.elapsed;
            let active = job.timeline.iter().find(|step| {
                if elapsed < step.duration {
                    return true;
                }
                elapsed.0 -= step.duration.0;
                false
            });
            let finished = active.is_none();
            let step = active.unwrap_or_else(|| job.timeline.last().unwrap());
            let (frame, palette) = (step.frame.clone(), step.palette.clone());
            let (index, _) = job.timeline_position();
            self.native_class_ui_job.as_mut().unwrap().frame = i64::from(finished);
            if !self.draw_modern_hd_facility_success(screen, FacilityJobSlot::Class, index) {
                self.present_native_class_frame_with_palette(screen, &frame, &palette);
            }
            self.native_class_ui_job.as_mut().unwrap().drawn = true;
            return true;
        }
        let (pix, has_preparation_text, in_frames) = if (job.frame as usize) < job.frames.len() {
            (job.frames[job.frame as usize].clone(), job.preparation_text.is_some(), true)
        } else if job.restore.len() == 320 * 200 {
            (job.restore.clone(), job.preparation_text.is_some(), false)
        } else {
            return false;
        };
        // 單位狀態面板的開收與換頁轉場（`drawModernHDStatusTransition`，#331 第一片）：沒有教會素材（沒有調色盤）時略過。
        let status_drawn = in_frames && self.draw_native_class_job_status_transition(screen);
        // F2：整備轉場疊在城鎮 HD 場景上（`drawModernHDPreparationTransition`）；沒有就畫原版畫格。
        if !status_drawn && !(has_preparation_text && self.draw_modern_hd_preparation_transition(screen)) {
            self.present_native_class_frame(screen, &pix);
        }
        if has_preparation_text {
            // appendModernHDPreparationDialogue：HD 頭像（F2）、HD 文字層下的對話框外框與按鈕（#330 第六片）。
            self.append_modern_hd_preparation_dialogue_for_job();
        }
        self.native_class_ui_job.as_mut().unwrap().drawn = true;
        true
    }

    /// Go `drawNativeClassUIJob` 的 `drawModernHDStatusTransition(screen, job.statusText, job.frame, g.nativeClassUI.palette)`
    /// （`nativeClassUI == nil` 時略過）。快照暫時從工作取出（HD 繪製要寫它的凍結快取），畫完放回。
    fn draw_native_class_job_status_transition(&mut self, screen: &mut Picture) -> bool {
        let Some(palette) = self.native_class_ui.as_ref().map(|ui| ui.palette.clone()) else {
            return false;
        };
        let Some(job) = self.native_class_ui_job.as_mut() else {
            return false;
        };
        let (mut text, frame) = (job.status_text.take(), job.frame);
        let drawn = self.draw_modern_hd_status_transition(screen, text.as_mut(), frame, &palette);
        if let Some(job) = self.native_class_ui_job.as_mut() {
            job.status_text = text;
        }
        drawn
    }

    /// R5 階段 2 r5c（Rust 新增）：設施繪圖裡 HD 呈現的守門。Go 的 `drawModernHD*`（R6）在
    /// `modernStoryPortraits`、`modernHDText` 都是 nil 且介面不是 HD 時（忠實模式）都回 false，`appendModernHD*`
    /// 不做事；三者任一成立時才進 HD 繪製。尚未移植的 HD 分支仍是 `todo!("r6:…")`，不輸出近似畫面。
    pub(crate) fn facility_hd_draw_active(&self) -> bool {
        self.modern_story_portraits.is_some() || self.modern_hd_text.is_some() || self.modern_hd_interface_enabled()
    }
}
