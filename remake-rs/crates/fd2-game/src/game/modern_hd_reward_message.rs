//! Go 來源：`remake/cmd/fd2/modern_hd_reward_message.go`（151 行）。
//!
//! #331 第一片：敵人死亡掉落的獎勵訊息（0x1AA1D 物品型態 0／1：「獲得 XX」「獲得 NN 金幣」）的 HD 呈現。只開 HD 美術（F2）
//! 時以 HD 世界為底，只有原生對話框實際寫入的像素蓋在上面，外框、文字與頭像另外畫；HD 文字層開著時文字以擷取字型畫成 HD。
//!
//! 偏離 Go 的地方：世界取最近一次穩定合成的 HD 世界（`modern_hd_steady_world.rs`），不經 `modernHDCompoundMapScene`；
//! 開框、關框的工作以序號辨認（`NativeClassUIJob::serial`）。

use super::*;

impl Game {
    /// Go：`modern_hd_reward_message.go:13`，`func (g *Game) prepareModernHDRewardWorld(message *nativeDeathRewardMessageState, source []byte, set *modernStoryPortraitSet) (*modernHDMapFrame, error)`
    ///
    /// 簽名改寫：只為目前的主題準備（見 `modern_hd_steady_world.rs`）。
    pub(crate) fn prepare_modern_hd_reward_world(
        &self,
        message: &NativeDeathRewardMessageState,
        source: &[u8],
    ) -> Result<Option<Arc<ModernHDMapFrame>>> {
        let set = self.modern_story_portraits.as_ref();
        if set.is_some_and(|set| set.has_hd) {
            if let Some(err) = &message.chrome_err {
                return Err(game_err!("modern HD reward: {}", err.message()));
            }
            if message.chrome.is_none() {
                return Err(game_err!("modern HD reward: dialogue chrome unavailable"));
            }
        }
        if set.is_none_or(|set| set.map_sprites_hd.len() != 125) {
            return Ok(None); // Existing portrait-only themes retain the native world.
        }
        if source.len() != 64000 {
            return Err(game_err!("modern HD reward: frozen sources unavailable"));
        }
        let scene =
            message.hd_scene.as_ref().ok_or_else(|| game_err!("modern HD compound map: frozen source absent"))?;
        self.steady_world_from(scene, source).map(Some)
    }

    /// 換主題或換介面時替進行中的獎勵訊息重新準備世界（Go `applyTheme` 的 `prepareModernHDRewardWorld(state.rewardMessage, state.source, set)`）。
    pub(crate) fn stage_modern_hd_reward_message(&self) -> Result<StagedAction> {
        let Some(state) = self.native_system_end_turn_ui.as_ref() else { return Ok(Box::new(|_| {})) };
        let Some(message) = state.reward_message.as_ref() else { return Ok(Box::new(|_| {})) };
        let world = self.prepare_modern_hd_reward_world(message, &state.source)?;
        let token = self.modern_theme_token();
        Ok(Box::new(move |g: &mut Game| {
            if let Some(message) = g.native_system_end_turn_ui.as_mut().and_then(|state| state.reward_message.as_mut())
            {
                (message.hd_world, message.hd_theme) = (world, token);
            }
        }))
    }

    /// Returns the actual source-to-destination shift of the existing native job.
    /// A restore frame deliberately has no panel. Unrelated jobs are never adapted.
    ///
    /// Go：`modern_hd_reward_message.go:36`，`func modernHDRewardRegion(message *nativeDeathRewardMessageState, job *nativeClassUIJob) (int, image.Rectangle, bool)`
    pub(crate) fn modern_hd_reward_region(
        message: &NativeDeathRewardMessageState,
        job: Option<&NativeClassUIJob>,
    ) -> Option<(i64, Rectangle)> {
        let mut shift = 0;
        if let Some(job) = job {
            if job.serial == message.opening_job && job.frames.len() == 6 && (0..6).contains(&job.frame) {
                shift = (5 - job.frame) * 13;
            } else if job.serial == message.closing_job && job.frames.len() == 5 && (0..5).contains(&job.frame) {
                shift = (job.frame + 1) * 13;
            } else if job.serial == message.closing_job && job.frame == 5 && job.restore.len() == 64000 {
                return Some((0, Rectangle::default()));
            } else {
                return None;
            }
        } else if !message.await_ack {
            return None;
        }
        Some((shift, rect_intersect(rect(5, 112 + shift, 315, 198 + shift), rect(0, 0, 320, 200))))
    }

    /// Go：`modern_hd_reward_message.go:62`，`func (g *Game) drawModernHDRewardMessage(screen *ebiten.Image) bool`
    pub(crate) fn draw_modern_hd_reward_message(&mut self, screen: &mut Picture) -> bool {
        let Some(state) = self.native_system_end_turn_ui.as_ref() else {
            return false;
        };
        let Some(message) = state.reward_message.as_ref() else {
            return false;
        };
        if !self.hd_presentation_enabled()
            || self.font.is_none()
            || self.native_preparation_ui.is_none()
            || self.native_class_ui.is_none()
        {
            return false;
        }
        let job = self.native_class_ui_job.as_ref();
        let Some((shift, region)) = Self::modern_hd_reward_region(message, job) else {
            return false;
        };
        let palette = self.native_class_ui.as_ref().unwrap().palette.clone();
        let mut capture = None;
        let mut frame = Vec::new();
        if !rect_empty(&region) {
            if self.modern_hd_text.is_some() {
                capture = Some(ModernHDIndexedText::new(palette.clone()));
            }
            let ui = self.native_preparation_ui.as_ref().unwrap();
            let font = self.modern_hd_facility_font(ui.status.font.as_ref(), capture.as_ref());
            let Ok(dialogue) = campaign::compose_native_preparation_confirmation_dialogue(
                &state.source,
                &ui.dialogue,
                &message.portrait,
            ) else {
                return false;
            };
            let Ok(composed) = campaign::compose_native_death_reward_message_frame(
                &dialogue,
                ui.status.strings.as_ref(),
                font.as_ref(),
                message.kind,
                message.value,
            ) else {
                return false;
            };
            frame = composed;
            if let Some(job) = job {
                let frames = if job.serial == message.opening_job {
                    campaign::native_class_list_opening_frames(&state.source, &frame)
                } else {
                    campaign::native_class_list_closing_frames(&state.source, &frame)
                };
                let picked = frames.ok().and_then(|frames| frames.into_iter().nth(job.frame as usize));
                let Some(picked) = picked else {
                    return false;
                };
                frame = picked;
            }
        } else if let Some(job) = job {
            frame = job.restore.clone();
        }
        let world_current = self.modern_hd_world_current(message.hd_world.as_ref(), message.hd_theme);
        let (chrome, killer) = (
            message.chrome.clone(),
            message.killer.and_then(|killer| self.st.as_ref().map(|st| st.units[killer].battle_fig)),
        );
        // Only the native panel writes cover the prepared HD world. Legacy themes
        // without a complete HD world still present the original full background.
        if self.modern_hd_world_visible && world_current {
            let mut mask = vec![false; 64000];
            for y in region.min.y..region.max.y {
                for x in region.min.x..region.max.x {
                    mask[(y * 320 + x) as usize] = true;
                }
            }
            let Ok(pixels) = masked_dialogue_picture(&frame, &mask, &palette) else {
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
            let runs = capture.map(|capture| capture.lock().runs.clone()).unwrap_or_default();
            for run in runs {
                let mut run = run.freeze_layout();
                run.y += (shift * 2) as f64;
                run.clip = rect_intersect(rect_add(run.clip, Point { x: 0, y: shift * 2 }), clip);
                if !rect_empty(&run.clip)
                    && let Some(text) = self.modern_hd_text.as_ref()
                {
                    text.runs.push(run);
                }
            }
            if let Some(portrait) = killer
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
        }
        if let Some(job) = self.native_class_ui_job.as_mut() {
            job.drawn = true;
        }
        true
    }
}
