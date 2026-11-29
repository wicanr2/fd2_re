//! Go 來源：`remake/cmd/fd2/modern_hd_full_reward.go`（376 行）。
//!
//! #331 第一片：背包已滿時的完整獎勵提示（0x1AA56：丟棄哪一件的問句、八格物品面板、放棄回覆）的 HD 呈現。提示建立時
//! 凍結外框、確認按鈕與來源封印（`modernHDFullRewardSeal`），之後每一格都以同一份原生產生器重播
//! （`modernHDFrame`），只開 HD 美術（F2）時以 HD 世界為底，只有原生對話框實際寫入的像素蓋在上面；HD 文字層開著時文字改以
//! 擷取字型畫成 HD。
//!
//! 偏離 Go 的地方：
//! - 世界取最近一次穩定合成的 HD 世界（`modern_hd_steady_world.rs`），不經 `modernHDCompoundMapScene`；所以 `scene` 與
//!   換主題時對進行中提示的一致性檢查（`state`、`job` 與開框畫格的逐格比對，Go 在 `applyTheme` 重做世界時才跑）不移植：
//!   Rust 不在換主題時重做世界，新主題發布後舊世界作廢（主題序號不符），提示改畫原生畫格。
//! - `ui`（Go 指向 `g.nativePreparationUI` 的指標）不保存，重播時直接讀 `self.native_preparation_ui`；封印含確認按鈕的圖格
//!   像素，素材換了封印就不符。
//! - `job` 是工作序號（`NativeClassUIJob::serial`）；`theme` 是主題序號；封印是 Rust 自己的位元組序列。
//! - `NativeDeathRewardUIState` 在 Rust 有兩份（`native_death_reward_ui` 與結束回合狀態的 `death_reward`），綁定同時更新兩份。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_full_reward.go:15`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct FullRewardPhase(pub(crate) u8);

/// Go 原式：`iota`
pub(crate) const FULL_REWARD_OPENING: FullRewardPhase = FullRewardPhase(0);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const FULL_REWARD_CHOICE: FullRewardPhase = FullRewardPhase(1);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const FULL_REWARD_CHOICE_CLOSING: FullRewardPhase = FullRewardPhase(2);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const FULL_REWARD_BLANK_CLOSING: FullRewardPhase = FullRewardPhase(3);

/// Go：`fullRewardResponse`（`iota` 序列第 5 個；#331 第一片補上，放棄回覆的換格）。
pub(crate) const FULL_REWARD_RESPONSE: FullRewardPhase = FullRewardPhase(4);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const FULL_REWARD_CANCEL_OPENING: FullRewardPhase = FullRewardPhase(5);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const FULL_REWARD_CANCEL_CLOSING: FullRewardPhase = FullRewardPhase(6);

/// Go：`modern_hd_full_reward.go:27`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDGlyphWrite {
    pub(crate) start: i64,
    pub(crate) clear: Rectangle,
    pub(crate) background: bool,
}

/// Go：`modern_hd_full_reward.go:33`
///
/// 不 derive `Debug`：外框與確認按鈕沒有全部實作。
#[derive(Clone, Default)]
pub(crate) struct ModernHDFullReward {
    /// 建立時的穩定來源快照（Go `scene`）：換主題或換介面時重新準備世界用，原版模式也留住。
    pub(crate) scene: Option<NativeMapHDSteady>,
    pub(crate) world: Option<Arc<ModernHDMapFrame>>,
    /// Go `theme`：世界準備時的主題身分，見 [`Game::modern_theme_token`]。
    pub(crate) theme: u64,
    pub(crate) question: Vec<u8>,
    pub(crate) canceled: Vec<Vec<u8>>,
    pub(crate) seal: [u8; 32],
    /// Go `job`：綁定的工作序號（0 是沒有綁定）。
    pub(crate) job: u64,
    pub(crate) kind: FullRewardPhase,
    pub(crate) chrome: Option<ModernHDDialogueChrome>,
    pub(crate) chrome_err: Option<GameError>,
    pub(crate) confirmation: Option<Arc<ModernHDConfirmation>>,
    pub(crate) confirmation_err: Option<GameError>,
}

/// Go：`modern_hd_full_reward.go:46`，`func modernHDFullRewardSeal(p *nativeDeathRewardUIState) [32]byte`
///
/// 簽名改寫：`killer_fig` 是殺手的 `BattleFig`、`ui` 是 `g.nativePreparationUI`（Go 由 `p.killer`、`p.hd.ui` 取得）。
pub(crate) fn modern_hd_full_reward_seal(
    p: &NativeDeathRewardUIState,
    killer_fig: Option<i64>,
    ui: Option<&NativePreparationUIAssets>,
) -> [u8; 32] {
    let (Some(hd), Some(fig), Some(ui)) = (p.hd.as_ref(), killer_fig, ui) else {
        return [0; 32];
    };
    if ui.choices.len() <= 52 {
        return [0; 32];
    }
    let mut h = Sha256::new();
    let bytes = |h: &mut Sha256, part: &[u8]| {
        h.update((part.len() as u64).to_le_bytes());
        h.update(part);
    };
    h.update(p.item.to_le_bytes());
    h.update(fig.to_le_bytes());
    h.update(p.portrait.width.to_le_bytes());
    h.update(p.portrait.height.to_le_bytes());
    bytes(&mut h, &p.portrait.pixels);
    bytes(&mut h, &p.source);
    bytes(&mut h, &p.dialogue);
    bytes(&mut h, &hd.question);
    h.update((hd.canceled.len() as u64).to_le_bytes());
    for frame in &hd.canceled {
        bytes(&mut h, frame);
    }
    for &index in MODERN_HD_CONFIRMATION_INDICES.iter() {
        let cell = &ui.choices[index as usize];
        h.update(index.to_le_bytes());
        h.update(cell.width.to_le_bytes());
        h.update(cell.height.to_le_bytes());
        bytes(&mut h, &cell.pixels);
    }
    h.finalize().into()
}

/// Go：`modern_hd_full_reward.go:106`，`func fullRewardFrameAt(frames [][]byte, index, shift int, err error) ([]byte, int, error)`
pub(crate) fn full_reward_frame_at(frames: Result<Vec<Vec<u8>>>, index: i64, shift: i64) -> Result<(Vec<u8>, i64)> {
    let frames = frames?;
    match usize::try_from(index).ok().and_then(|at| frames.into_iter().nth(at)) {
        Some(frame) => Ok((frame, shift)),
        None => Err(game_err!("modern HD full reward: frame outside producer")),
    }
}

/// Replays the existing native producer. It owns no clock, input or transaction.
///
/// Go：`modern_hd_full_reward.go:75`，`func (p *nativeDeathRewardUIState) modernHDFrame(source []byte, font *fdtxt.Font, kind fullRewardPhase, index, choice, pulse int, capture *modernHDIndexedText) ([]byte, int, error)`
///
/// 簽名改寫：`ui` 是 `g.nativePreparationUI`（Go 在 `p.hd.ui`）。回 `(畫格, 位移)`。
#[allow(clippy::too_many_arguments)]
pub(crate) fn modern_hd_full_reward_frame(
    ui: &NativePreparationUIAssets,
    p: &NativeDeathRewardUIState,
    source: &[u8],
    font: Option<&fdtxt::Font>,
    kind: FullRewardPhase,
    index: i64,
    choice: i64,
    pulse: i64,
    capture: Option<&ModernHDIndexedText>,
) -> Result<(Vec<u8>, i64)> {
    let dialogue = campaign::compose_native_preparation_confirmation_dialogue(source, &ui.dialogue, &p.portrait)?;
    // Go 把 nil 的字型與文字交給 campaign 函式，由它們回錯；Rust 的簽名要求已載入。
    let font_ref = || font.ok_or_else(|| game_err!("FDTXT font unavailable"));
    let strings_ref = || ui.status.strings.as_ref().ok_or_else(|| game_err!("FDTXT strings unavailable"));
    if kind == FULL_REWARD_BLANK_CLOSING {
        if index == 5 {
            return Ok((source.to_vec(), 0));
        }
        let frames = campaign::native_class_list_closing_frames(source, &dialogue).map_err(GameError::from);
        return full_reward_frame_at(frames, index, (index + 1) * 13);
    }
    if kind == FULL_REWARD_CANCEL_OPENING || kind == FULL_REWARD_CANCEL_CLOSING {
        let final_frame = campaign::compose_native_death_reward_selector_cancel(
            &dialogue,
            &p.portrait,
            ui.status.strings.as_ref(),
            font_ref()?,
            p.item,
        )?;
        if index < 0 {
            return Ok((final_frame, 0));
        }
        if kind == FULL_REWARD_CANCEL_OPENING {
            let frames = campaign::native_class_list_opening_frames(source, &final_frame).map_err(GameError::from);
            return full_reward_frame_at(frames, index, (5 - index) * 13);
        }
        if index == 5 {
            return Ok((source.to_vec(), 0));
        }
        let frames = campaign::native_class_list_closing_frames(source, &final_frame).map_err(GameError::from);
        return full_reward_frame_at(frames, index, (index + 1) * 13);
    }
    // The first six opening frames contain only the blank dialogue.
    if kind == FULL_REWARD_OPENING && index < 6 {
        let frames = campaign::native_class_list_opening_frames(source, &dialogue).map_err(GameError::from);
        return full_reward_frame_at(frames, index, (5 - index) * 13);
    }
    let question =
        campaign::compose_native_death_reward_discard_question(&dialogue, &p.portrait, strings_ref()?, font_ref()?)?;
    if kind == FULL_REWARD_CHOICE {
        let frame = campaign::compose_native_confirmation_choices(&question, &ui.choices, choice, pulse)?;
        return Ok((frame, 0));
    }
    if kind == FULL_REWARD_OPENING {
        let frames =
            campaign::native_class_confirmation_opening_frames(&question, &ui.choices).map_err(GameError::from);
        return full_reward_frame_at(frames, index - 6, 0);
    }
    if kind == FULL_REWARD_CHOICE_CLOSING {
        let frames =
            campaign::native_class_confirmation_closing_frames(&question, &ui.choices).map_err(GameError::from);
        return full_reward_frame_at(frames, index, 0);
    }
    if kind == FULL_REWARD_RESPONSE {
        let question_writes = capture.map_or(0, |capture| capture.lock().writes.as_ref().map_or(0, Vec::len));
        let frames = campaign::native_death_reward_abandon_response_frames(
            &question,
            ui.status.strings.as_ref(),
            font_ref()?,
            p.item,
        )?;
        let index = if index < 0 { frames.len() as i64 - 1 } else { index };
        if let Some(capture) = capture {
            let mut inner = capture.lock();
            if let Some(writes) = inner.writes.as_mut() {
                let limit = question_writes + index as usize + 1;
                if limit < writes.len() {
                    let start = writes[limit].start as usize;
                    writes.truncate(limit);
                    inner.runs.truncate(start);
                }
            }
        }
        return full_reward_frame_at(Ok(frames), index, 0);
    }
    Err(game_err!("modern HD full reward: unknown producer"))
}

/// Later native glyph clears erase earlier vector ink too. A shadow may extend
/// outside the 16x16 clear; the wider text-safe clip is not an erase rectangle.
///
/// Go：`modern_hd_full_reward.go:240`，`func modernHDWrittenRuns(c *modernHDIndexedText) []modernHDTextRun`
pub(crate) fn modern_hd_written_runs(capture: Option<&ModernHDIndexedText>) -> Vec<ModernHDTextRun> {
    let Some(capture) = capture else {
        return Vec::new();
    };
    let inner = capture.lock();
    let Some(writes) = inner.writes.as_ref() else {
        return inner.runs.clone();
    };
    let mut result = Vec::new();
    for (i, write) in writes.iter().enumerate() {
        let end = writes.get(i + 1).map_or(inner.runs.len(), |next| next.start as usize);
        let start = (write.start as usize).min(inner.runs.len());
        for run in &inner.runs[start..end.max(start).min(inner.runs.len())] {
            let run = run.clone().freeze_layout();
            let mut clips = vec![run.clip];
            for later in &writes[i + 1..] {
                if !later.background {
                    continue;
                }
                clips = clips.into_iter().flat_map(|clip| modern_hd_subtract_rect(clip, later.clear)).collect();
            }
            for clip in clips {
                let mut part = run.clone();
                part.clip = clip;
                result.push(part);
            }
        }
    }
    result
}

impl Game {
    /// Go：`modern_hd_full_reward.go:62`，`func (g *Game) bindModernHDFullReward(kind fullRewardPhase)`
    ///
    /// 把完整獎勵的 HD 狀態接到目前的 `nativeClassUIJob`（Go 存指標，Rust 存序號）與階段。兩份提示一起更新。
    pub(crate) fn bind_modern_hd_full_reward(&mut self, kind: FullRewardPhase) {
        if !self.native_death_reward_ui.as_ref().is_some_and(|p| p.hd.is_some()) {
            return;
        }
        let serial = match self.native_class_ui_job.as_ref() {
            Some(job) if job.serial != 0 => job.serial,
            Some(_) => {
                let serial = self.next_native_class_job_serial();
                self.native_class_ui_job.as_mut().unwrap().serial = serial;
                serial
            }
            None => 0,
        };
        let copies = [
            self.native_death_reward_ui.as_mut().and_then(|p| p.hd.as_mut()),
            self.native_system_end_turn_ui.as_mut().and_then(|s| s.death_reward.as_mut()).and_then(|p| p.hd.as_mut()),
        ];
        for hd in copies.into_iter().flatten() {
            (hd.job, hd.kind) = (serial, kind);
        }
    }

    /// Go：`modern_hd_full_reward.go:154`，`func (g *Game) prepareModernHDFullRewardWorld(p *nativeDeathRewardUIState, set *modernStoryPortraitSet) (*modernHDMapFrame, error)`
    ///
    /// 簽名改寫：只為目前的主題準備；換主題或換介面時由 `stage_modern_hd_full_reward` 以提示建立時留住的來源快照重新準備。
    pub(crate) fn prepare_modern_hd_full_reward_world(
        &self,
        p: &NativeDeathRewardUIState,
    ) -> Result<Option<Arc<ModernHDMapFrame>>> {
        let set = self.modern_story_portraits.as_ref();
        let killer_fig = p.killer.and_then(|killer| self.st.as_ref().map(|st| st.units[killer].battle_fig));
        let seal_ok = || {
            p.hd.as_ref().is_some_and(|hd| {
                modern_hd_full_reward_seal(p, killer_fig, self.native_preparation_ui.as_ref()) == hd.seal
            })
        };
        if set.is_some_and(|set| set.has_hd) {
            let Some(hd) = p.hd.as_ref() else {
                return Err(game_err!("modern HD full reward: dialogue chrome unavailable"));
            };
            if let Some(err) = &hd.chrome_err {
                return Err(err.clone());
            }
            if hd.chrome.is_none() {
                return Err(game_err!("modern HD full reward: dialogue chrome unavailable"));
            }
            if let Some(err) = &hd.confirmation_err {
                return Err(err.clone());
            }
            if hd.confirmation.is_none() {
                return Err(game_err!("modern HD full reward: confirmation unavailable"));
            }
            if !seal_ok() {
                return Err(game_err!("modern HD full reward: changed prompt source"));
            }
        }
        let Some(set) = set.filter(|set| set.map_sprites_hd.len() == 125) else {
            return Ok(None);
        };
        if p.hd.is_none() || !seal_ok() {
            return Err(game_err!("modern HD full reward: changed prompt source"));
        }
        if !killer_fig.and_then(|fig| set.portraits.get(&fig)).is_some_and(|portrait| portrait.hd_image.is_some()) {
            return Err(game_err!("modern HD full reward: HD portrait unavailable"));
        }
        let scene =
            p.hd.as_ref()
                .and_then(|hd| hd.scene.as_ref())
                .ok_or_else(|| game_err!("modern HD full reward: modern HD compound map: frozen source absent"))?;
        self.steady_world_from(scene, &p.source)
            .map(Some)
            .map_err(|err| game_err!("modern HD full reward: {}", err.message()))
    }

    /// 換主題或換介面時替進行中的完整獎勵提示重新準備世界（Go `applyTheme` 的 `prepareModernHDFullRewardWorld(p, set)`）。
    /// 進行中的提示可能同時存在於 `native_death_reward_ui` 與系統結束回合介面的 `death_reward`（Go 是同一個指標）。
    pub(crate) fn stage_modern_hd_full_reward(&self) -> Result<StagedAction> {
        let mut worlds: Vec<(bool, Option<Arc<ModernHDMapFrame>>)> = Vec::new();
        if let Some(p) = self.native_death_reward_ui.as_ref() {
            worlds.push((false, self.prepare_modern_hd_full_reward_world(p)?));
        }
        if let Some(p) = self.native_system_end_turn_ui.as_ref().and_then(|s| s.death_reward.as_ref()) {
            worlds.push((true, self.prepare_modern_hd_full_reward_world(p)?));
        }
        let token = self.modern_theme_token();
        Ok(Box::new(move |g: &mut Game| {
            for (nested, world) in worlds {
                let p = if nested {
                    g.native_system_end_turn_ui.as_mut().and_then(|s| s.death_reward.as_mut())
                } else {
                    g.native_death_reward_ui.as_mut()
                };
                if let Some(hd) = p.and_then(|p| p.hd.as_mut()) {
                    (hd.world, hd.theme) = (world, token);
                }
            }
        }))
    }

    /// Go：`modern_hd_full_reward.go:287`，`func (g *Game) drawModernHDFullReward(screen *ebiten.Image) bool`
    pub(crate) fn draw_modern_hd_full_reward(&mut self, screen: &mut Picture) -> bool {
        let Some(state) = self.native_system_end_turn_ui.as_ref() else {
            return false;
        };
        let Some(p) = state.death_reward.as_ref().filter(|p| p.hd.is_some()) else {
            return false;
        };
        if !self.hd_presentation_enabled() || self.native_class_ui.is_none() || self.native_preparation_ui.is_none() {
            return false;
        }
        let hd = p.hd.as_ref().unwrap();
        let job = self.native_class_ui_job.as_ref();
        let (mut kind, mut index) = (hd.kind, -1);
        if let Some(job) = job {
            if job.serial == 0 || job.serial != hd.job {
                return false;
            }
            index = job.frame;
        } else if self.native_system_end_turn_confirm {
            kind = FULL_REWARD_CHOICE;
        } else if self.native_system_end_turn_delay <= 0 {
            return false;
        }
        let restore = job.is_some_and(|job| job.frame == job.frames.len() as i64 && !job.restore.is_empty());
        let (choice, pulse) = (state.choice, self.native_class_ui_pulse / 2);
        let palette = self.native_class_ui.as_ref().unwrap().palette.clone();
        let mut capture = None;
        if self.modern_hd_text.is_some() {
            let text = ModernHDIndexedText::new(palette.clone());
            text.lock().writes = Some(Vec::new());
            capture = Some(text);
        }
        let ui = self.native_preparation_ui.as_ref().unwrap();
        let font = self.modern_hd_facility_font(ui.status.font.as_ref(), capture.as_ref());
        let (frame, shift) = match modern_hd_full_reward_frame(
            ui,
            p,
            &p.source,
            font.as_ref(),
            kind,
            index,
            choice,
            pulse,
            capture.as_ref(),
        ) {
            Ok(framed) => framed,
            Err(err) => {
                self.load_err = err.message().to_string();
                return false;
            }
        };
        let mut region = rect_intersect(rect(5, 112 + shift, 315, 198 + shift), rect(0, 0, 320, 200));
        if restore {
            region = Rectangle::default();
        }
        let world_current = self.modern_hd_world_current(hd.world.as_ref(), hd.theme);
        // 覆蓋層：同一個原生產生器在兩種底色上各畫一次，兩次相同的像素才是它實際寫入的像素。
        let mask = if self.modern_hd_world_visible && world_current {
            let layer = overwrite_layer(64000, &palette, |dst| {
                let (pixels, _) =
                    modern_hd_full_reward_frame(ui, p, dst, ui.status.font.as_ref(), kind, index, choice, pulse, None)?;
                dst.copy_from_slice(&pixels);
                Ok(())
            });
            match layer {
                Ok(layer) => Some(layer.iter().map(|pixel| pixel[3] != 0).collect::<Vec<bool>>()),
                Err(err) => {
                    self.load_err = err.message().to_string();
                    return false;
                }
            }
        } else {
            None
        };
        let (chrome, confirmation, killer_fig) = (
            hd.chrome.clone(),
            hd.confirmation.clone(),
            p.killer.and_then(|killer| self.st.as_ref().map(|st| st.units[killer].battle_fig)),
        );
        if let Some(mask) = mask {
            let Ok(pixels) = masked_dialogue_picture(&frame, &mask, &palette) else {
                self.load_err = String::from("modern HD dialogue: incomplete pixels");
                return false;
            };
            self.clear_modern_hd_text();
            let mut op = DrawImageOptions::default();
            op.geo_m.scale(2.0, 2.0);
            screen.draw_image(&pixels, &op);
        } else {
            self.present_native_class_frame(screen, &frame);
        }
        if !rect_empty(&region) {
            self.append_modern_hd_dialogue_chrome(chrome.as_ref(), shift);
            let clip = rect(region.min.x * 2, region.min.y * 2, region.max.x * 2, region.max.y * 2);
            for run in modern_hd_written_runs(capture.as_ref()) {
                let mut run = run.freeze_layout();
                run.y += (shift * 2) as f64;
                run.clip = rect_intersect(rect_add(run.clip, Point { x: 0, y: shift * 2 }), clip);
                if !rect_empty(&run.clip)
                    && let Some(text) = self.modern_hd_text.as_ref()
                {
                    text.runs.push(run);
                }
            }
            if let Some(portrait) = killer_fig
                .and_then(|fig| self.modern_story_portraits.as_ref().and_then(|set| set.portraits.get(&fig)))
                .filter(|portrait| portrait.hd_image.is_some())
            {
                self.modern_hd_overlay = Some(ModernHDOverlay {
                    portrait: Some(portrait.clone()),
                    mirror_x: true,
                    rect: rect(16, (115 + shift) * 2, 176, (195 + shift) * 2),
                    clip,
                });
            }
            if let Err(err) = self.append_modern_hd_confirmation(confirmation.as_ref(), kind, index, choice, pulse) {
                self.load_err = err.message().to_string();
                return false;
            }
        }
        if let Some(job) = self.native_class_ui_job.as_mut() {
            job.drawn = true;
        }
        true
    }
}

#[cfg(test)]
#[path = "modern_hd_reward_test.rs"]
mod tests;
