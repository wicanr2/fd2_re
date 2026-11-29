//! Go 來源：`remake/cmd/fd2/modern_hd_transient_expiry.go`（254 行）。
//!
//! #331 第一片：狀態到期框（攻擊、防禦、速度、毒、麻痺、沉默的到期提示）的 HD 呈現。每個到期工作建立一份
//! [`NativeTransientExpiryPresentation`]：來源畫格、頭像、凍結的對話外框，以及（HD 世界開著時）從穩定畫格凍結的 HD 世界。
//! 只開 HD 美術（F2）時，世界用 HD 地圖，原生對話框的像素疊在上面，外框、頭像與文字另外畫；HD 文字層開著時，文字
//! 改以擷取字型畫成 HD 文字列。
//!
//! 偏離 Go 的地方：世界不經 `modernHDCompoundMapScene` 重準備，而是取最近一次穩定合成的世界（見
//! `modern_hd_steady_world.rs`）；`theme` 存主題序號；預覽（`nativeTransientFocusPreview`）在 `self` 上就地執行再還原。

use super::*;

/// Go：`modern_hd_transient_expiry.go:19`
pub(crate) const NATIVE_TRANSIENT_EXPIRY_LOCALE_KEYS: [&str; 6] = [
    "battle.status.expiry.attack",
    "battle.status.expiry.defence",
    "battle.status.expiry.speed",
    "battle.status.expiry.poison",
    "battle.status.expiry.paralysis",
    "battle.status.expiry.silence",
];

/// This state belongs to one expiry job, including its final restore frame.
/// The scene is captured after that record's native focus, never during Draw.
///
/// Go：`modern_hd_transient_expiry.go:53`
///
/// 不 derive `Debug`／`PartialEq`：`ModernHDMapFrame` 與外框沒有全部實作。
#[derive(Clone, Default)]
pub(crate) struct NativeTransientExpiryPresentation {
    /// Go `selector`：到期單位的 DATO 選擇碼（`unit.BattleFig`）。
    pub(crate) selector: i64,
    pub(crate) counter: i64,
    pub(crate) portrait: dato::Frame,
    pub(crate) source: Vec<u8>,
    pub(crate) world: Option<Arc<ModernHDMapFrame>>,
    /// Go `theme`：建立（或換主題）時的主題身分，見 [`Game::modern_theme_token`]。
    pub(crate) theme: u64,
    pub(crate) chrome: Option<ModernHDDialogueChrome>,
    pub(crate) chrome_err: Option<GameError>,
    /// 建立時的穩定來源快照（Go `scene`）：換主題或換介面時重新準備世界用，原版模式也留住。
    pub(crate) steady: Option<NativeMapHDSteady>,
}

impl Game {
    /// Go `preflightModernHDTransientExpiry` 開頭的條件取反：HD 呈現開著，或主題帶 HD 地圖人物。
    pub(crate) fn modern_hd_expiry_wanted(&self) -> bool {
        self.hd_presentation_enabled()
            || self.modern_story_portraits.as_ref().is_some_and(|set| !set.map_sprites_hd.is_empty())
    }

    /// Go：`modern_hd_transient_expiry.go:64`，`func (g *Game) newNativeTransientExpiryPresentation(unit *battle.Unit, counter int, portrait dato.Frame) (*nativeTransientExpiryPresentation, error)`
    pub(crate) fn new_native_transient_expiry_presentation(
        &mut self,
        unit: UnitIdx,
        counter: i64,
        portrait: &dato::Frame,
    ) -> Result<NativeTransientExpiryPresentation> {
        let selector = self.st.as_ref().expect("Go：unit 指向 g.st.Units").units[unit].battle_fig;
        let ui = self.native_class_ui.as_ref().expect("Go：g.nativeClassUI 為 nil 時解參考 panic");
        let (chrome, chrome_err) = match freeze_modern_hd_dialogue_chrome(&ui.dialogue, &ui.palette) {
            Ok(chrome) => (chrome, None),
            Err(err) => (None, Some(err)),
        };
        let mut p = NativeTransientExpiryPresentation {
            selector,
            counter,
            portrait: portrait.clone(),
            source: self.native_map_vga.clone(),
            chrome,
            chrome_err,
            steady: self.native_map_hd_steady.clone(),
            ..Default::default()
        };
        p.world = self.prepare_modern_hd_transient_expiry_world(&p)?;
        p.theme = self.modern_theme_token();
        Ok(p)
    }

    /// Go：`modern_hd_transient_expiry.go:85`，`func (g *Game) prepareModernHDTransientExpiryWorld(p *nativeTransientExpiryPresentation, set *modernStoryPortraitSet) (*modernHDMapFrame, error)`
    ///
    /// 簽名改寫：只為目前的主題準備（換主題時舊世界作廢，見 `modern_hd_steady_world.rs`）；世界取穩定畫格的凍結結果。
    pub(crate) fn prepare_modern_hd_transient_expiry_world(
        &self,
        p: &NativeTransientExpiryPresentation,
    ) -> Result<Option<Arc<ModernHDMapFrame>>> {
        let set = self.modern_story_portraits.as_ref();
        if self.modern_hd_interface_enabled() || set.is_some_and(|set| set.has_hd) {
            if let Some(err) = &p.chrome_err {
                return Err(game_err!("modern HD expiry: {}", err.message()));
            }
            if p.chrome.is_none() {
                return Err(game_err!("modern HD expiry: dialogue chrome unavailable"));
            }
        }
        let Some(set) = set.filter(|set| !set.map_sprites_hd.is_empty()) else {
            return Ok(None); // Original and legacy portrait-only themes retain their world.
        };
        if set.map_sprites_hd.len() != 125 {
            return Err(game_err!("modern HD expiry: frozen source unavailable"));
        }
        let scene = p.steady.as_ref().ok_or_else(|| game_err!("modern HD compound map: frozen source absent"))?;
        self.steady_world_from(scene, &p.source).map(Some)
    }

    /// 換主題或換介面時替進行中的狀態到期框重新準備世界（Go `stageModernHDTransientExpiry`）。
    pub(crate) fn stage_modern_hd_transient_expiry(&self) -> Result<StagedAction> {
        let Some(p) = self.native_class_ui_job.as_ref().and_then(|job| job.expiry_text.as_ref()) else {
            return Ok(Box::new(|_| {}));
        };
        let world = self.prepare_modern_hd_transient_expiry_world(p)?;
        let token = self.modern_theme_token();
        Ok(Box::new(move |g: &mut Game| {
            if let Some(p) = g.native_class_ui_job.as_mut().and_then(|job| job.expiry_text.as_mut()) {
                (p.world, p.theme) = (world, token);
            }
        }))
    }

    /// Check the new HD sources on private states before publishing the countdown.
    /// Activation seals them again after the actual damage/death/focus sequence.
    ///
    /// Go：`modern_hd_transient_expiry.go:109`，`func (g *Game) preflightModernHDTransientExpiry(candidate *battle.State, expired []battle.NativeTransientExpiry, damage []battle.NativeTransientDamage) error`
    ///
    /// 簽名改寫：Go 的預覽是 `Game` 的淺複製，Rust 在 `self` 上就地執行再逐層還原（見
    /// `native_action_death_present.rs` 的 `NativeTransientPreviewSaved`），所以收 `&mut self`。
    pub(crate) fn preflight_modern_hd_transient_expiry(
        &mut self,
        candidate: &battle::State,
        expired: &[battle::NativeTransientExpiry],
        damage: &[battle::NativeTransientDamage],
    ) -> Result<()> {
        if expired.is_empty() || !self.modern_hd_expiry_wanted() {
            return Ok(());
        }
        let first = self.native_transient_death_preview(candidate, damage)?;
        let mut saved = vec![first];
        let result = self.preflight_modern_hd_transient_expiry_events(candidate, expired, &mut saved);
        while let Some(layer) = saved.pop() {
            self.restore_native_transient_preview(layer);
        }
        result
    }

    fn preflight_modern_hd_transient_expiry_events(
        &mut self,
        candidate: &battle::State,
        expired: &[battle::NativeTransientExpiry],
        saved: &mut Vec<NativeTransientPreviewSaved>,
    ) -> Result<()> {
        for event in expired {
            let slot = event.unit.map_or(-1, |unit| unit as i64);
            let current = self.st.as_ref().expect("預覽狀態已換入").clone();
            saved.push(self.native_transient_focus_preview(&current, &[slot])?);
            let (unit, counter) = native_transient_presentation_event(candidate, event)?;
            let battle_fig = self.st.as_ref().unwrap().units[unit].battle_fig;
            let portrait = match load_native_separated_portrait(battle_fig) {
                Ok(portraits) if !portraits.is_empty() => portraits.into_iter().next().unwrap(),
                _ => return Err(game_err!("modern HD expiry: portrait unavailable")),
            };
            self.new_native_transient_expiry_presentation(unit, counter, &portrait)?;
        }
        Ok(())
    }

    /// Go：`modern_hd_transient_expiry.go:157`，`func modernHDTransientExpiryRegion(job *nativeClassUIJob) (int, image.Rectangle, bool)`
    pub(crate) fn modern_hd_transient_expiry_region(job: &NativeClassUIJob) -> Option<(i64, Rectangle)> {
        if job.expiry_text.is_none()
            || job.frames.len() != 11
            || job.restore.len() != 64000
            || job.frame < 0
            || job.frame > 11
        {
            return None;
        }
        if job.frame == 11 {
            return Some((0, Rectangle::default()));
        }
        let shift = if job.frame >= 6 { (job.frame - 5) * 13 } else { (5 - job.frame) * 13 };
        Some((shift, rect_intersect(rect(5, 112 + shift, 315, 198 + shift), rect(0, 0, 320, 200))))
    }

    /// Go：`modern_hd_transient_expiry.go:171`，`func (g *Game) modernHDTransientExpiryPortraitAllowed() bool`
    pub(crate) fn modern_hd_transient_expiry_portrait_allowed(&self) -> bool {
        self.modern_story_portraits.is_some()
            && self
                .native_class_ui_job
                .as_ref()
                .and_then(|job| job.expiry_text.as_ref())
                .is_some_and(|p| p.theme == self.modern_theme_token())
    }

    /// Go：`modern_hd_transient_expiry.go:176`，`func (g *Game) drawModernHDTransientExpiryMessage(screen *ebiten.Image, job *nativeClassUIJob) bool`
    ///
    /// 工作取自 `self.native_class_ui_job`。回 true 時已把 `job.drawn` 設好。
    pub(crate) fn draw_modern_hd_transient_expiry_message(&mut self, screen: &mut Picture) -> bool {
        let Some(job) = self.native_class_ui_job.as_ref() else {
            return false;
        };
        let Some((shift, region)) = Self::modern_hd_transient_expiry_region(job) else {
            return false;
        };
        if !self.hd_presentation_enabled() || self.font.is_none() || self.native_class_ui.is_none() {
            return false;
        }
        let p = job.expiry_text.as_ref().unwrap();
        let mut frame = job.restore.clone();
        let (job_frame, source) = (job.frame, p.source.clone());
        let (counter, portrait, selector) = (p.counter, p.portrait.clone(), p.selector);
        let (world_current, chrome) = (self.modern_hd_world_current(p.world.as_ref(), p.theme), p.chrome.clone());
        let palette = self.native_class_ui.as_ref().unwrap().palette.clone();
        let mut capture = None;
        if !rect_empty(&region) {
            if self.modern_hd_text.is_some() {
                capture = Some(ModernHDIndexedText::new(palette.clone()));
            }
            let source_font = self.native_class_ui.as_ref().unwrap().font.clone();
            let font = self.modern_hd_facility_font(source_font.as_ref(), capture.as_ref());
            let previous = self.font.as_ref().and_then(|f| f.indexed_hd.clone());
            self.font.as_mut().unwrap().indexed_hd = capture.clone();
            let final_frame =
                self.compose_native_transient_expiry_with_font(&source, &portrait, counter, font.as_ref());
            self.font.as_mut().unwrap().indexed_hd = previous;
            let Ok(final_frame) = final_frame else {
                return false;
            };
            let (frames, index) = if job_frame < 6 {
                (campaign::native_class_list_opening_frames(&source, &final_frame), job_frame)
            } else {
                (campaign::native_class_list_closing_frames(&source, &final_frame), job_frame - 6)
            };
            let Ok(frames) = frames else {
                return false;
            };
            let Some(picked) = frames.into_iter().nth(index as usize) else {
                return false;
            };
            frame = picked;
        }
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
            if let Some(portrait) = self
                .modern_story_portraits
                .as_ref()
                .and_then(|set| set.portraits.get(&selector))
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
        self.native_class_ui_job.as_mut().unwrap().drawn = true;
        true
    }
}
