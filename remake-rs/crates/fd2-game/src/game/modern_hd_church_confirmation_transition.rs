//! Go 來源：`remake/cmd/fd2/modern_hd_church_confirmation_transition.go`（419 行）。
//!
//! #330 第五片：設施確認（教會轉職與復活確認、商店購買、裝備與販賣確認）的開收轉場綁定與 HD 繪製。回覆訊息
//! （`modern_hd_facility_reply_transition.rs`）沿用同一份描述型別，沒有選項相位。
//!
//! 綁定在原生工作公開之前執行，忠實模式也照 Go 執行；描述不改原生畫格、時序與延續。繪製只在 HD 美術（F2）或 HD
//! 文字層開著時有作用。Rust 與 Go 不同的地方見 `modern_hd_facility_list_transition.rs` 的檔頭（描述由工作持有、
//! 繪圖時取出放回、字型身分以 [`FacilityFontId`] 記錄）。

use super::*;

/// Go：`modern_hd_church_confirmation_transition.go:16`
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernChurchConfirmationSource {
    pub(crate) raw: Vec<u8>,
    pub(crate) hd: Vec<u8>,
    pub(crate) mask: Vec<u8>,
    pub(crate) runs: Vec<ModernHDTextRun>,
}

/// Go：`modern_hd_church_confirmation_transition.go:21`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernChurchConfirmationDraw {
    pub(crate) frame: i64,
    pub(crate) choice_frame: i64,
    pub(crate) phase: String,
    pub(crate) interface_hd: bool,
    pub(crate) art_hd: bool,
}

/// Go：`modern_hd_church_confirmation_transition.go:27`
///
/// 簽名改寫：`palette` 是 256 色的 `Vec`；`font` 是 [`FacilityFontId`]；`buttons` 是共用的確認按鈕凍結來源（Go 是指標）。
#[derive(Debug, Clone, Default)]
pub(crate) struct NativeChurchConfirmationPresentation {
    pub(crate) owner: String,
    pub(crate) variant: i64,
    pub(crate) resource: i64,
    pub(crate) choice_frames: i64,
    pub(crate) restore_source: bool,
    pub(crate) dialogue_choices: bool,
    pub(crate) pane_opening: bool,
    pub(crate) mode: String,
    pub(crate) kind: String,
    pub(crate) locale: String,
    pub(crate) font: FacilityFontId,
    pub(crate) palette: Vec<ColorRgba>,
    pub(crate) question: ModernChurchConfirmationSource,
    pub(crate) source: ModernChurchConfirmationSource,
    pub(crate) dialogue: ModernChurchConfirmationSource,
    pub(crate) choices: [fdother::RawCell; 2],
    pub(crate) raw_frames: Vec<Vec<u8>>,
    pub(crate) chrome: Option<ModernHDDialogueChrome>,
    pub(crate) buttons: Option<Arc<ModernHDConfirmation>>,
    pub(crate) last_draw: Option<ModernChurchConfirmationDraw>,
}

/// Go：`modern_hd_church_confirmation_transition.go:43`
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernChurchConfirmationFrame {
    pub(crate) choices: Vec<ModernHDConfirmationPlacement>,
    pub(crate) pixels: Vec<u8>,
    pub(crate) mask: Vec<u8>,
    pub(crate) runs: Vec<ModernHDTextRun>,
    pub(crate) panels: Vec<ModernHDDialoguePanel>,
    pub(crate) choice: bool,
    pub(crate) phase: FullRewardPhase,
    pub(crate) choice_frame: i64,
    pub(crate) name: String,
}

impl Game {
    /// Go：`modern_hd_church_confirmation_transition.go:54`，`func (g *Game) captureModernFacilityConfirmationSource(owner string, compose func() ([]byte, bool)) (s modernChurchConfirmationSource, valid bool)`
    ///
    /// 簽名改寫：`compose` 收 `&mut dyn FnMut(&mut Game)`。Go 的 `compose` 是讀 `g` 的方法值，只在本次呼叫期間
    /// 重複呼叫、不被存起來；Rust 每次以 `&mut self` 傳入。
    pub(crate) fn capture_modern_facility_confirmation_source(
        &mut self,
        owner: &str,
        compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool),
    ) -> (ModernChurchConfirmationSource, bool) {
        let mut s = ModernChurchConfirmationSource::default();
        let (raw, ok) = compose(self);
        if !ok || raw.len() != 64000 {
            return (s, false);
        }
        s.raw = raw;
        let raw = s.raw.clone();
        let (mask, ok) = self.freeze_modern_facility_list_writer(owner, &raw, compose);
        s.mask = mask;
        if !ok {
            return (s, false);
        }
        let (hd, runs, ok) = capture_modern_facility_list_text(self, compose);
        (s.hd, s.runs) = (hd, runs);
        if !ok || s.hd.len() != 64000 {
            return (s, false);
        }
        for i in 0..s.raw.len() {
            if s.mask[i] == 0 && s.hd[i] != s.raw[i] {
                return (s, false);
            }
        }
        (s, true)
    }

    /// Bind before the original job is published. Native buffers, timing and
    /// continuation remain owned by their existing producer and lifecycle.
    ///
    /// Go：`modern_hd_church_confirmation_transition.go:78`，`func (g *Game) bindModernChurchConfirmation(job *nativeClassUIJob, kind string) *nativeClassUIJob`
    pub(crate) fn bind_modern_church_confirmation(&mut self, job: &mut NativeClassUIJob, kind: &str) {
        self.bind_modern_facility_confirmation(job, kind, &[]);
    }

    /// Go：`modern_hd_church_confirmation_transition.go:82`，`func (g *Game) bindModernFacilityConfirmation(job *nativeClassUIJob, kind string, explicitFinal []byte) *nativeClassUIJob`
    ///
    /// 簽名改寫：收 `&mut` 工作，成功時設 `job.church_confirmation`；`explicit_final` 的 nil 是空切片。
    pub(crate) fn bind_modern_facility_confirmation(
        &mut self,
        job: &mut NativeClassUIJob,
        kind: &str,
        explicit_final: &[u8],
    ) {
        let node_type = self.camp.as_ref().and_then(|camp| camp.node()).map(|node| node.r#type.clone());
        if kind == "dialogue_only" && node_type.as_deref() == Some("shop") && self.native_shop_mode == "insufficient" {
            self.bind_modern_facility_reply(job, explicit_final, true);
            return;
        }
        if self.native_class_ui.is_none()
            || !self.font.as_ref().is_some_and(|f| f.sf.is_some() && f.indexed_hd.is_none())
            || node_type.is_none()
            || self.native_class_ui_job.is_some()
            || self.native_church_ui_job.is_some()
            || self.native_shop_ui_job.is_some()
            || self.native_class_ui.as_ref().is_some_and(|ui| ui.choices.len() <= 17)
        {
            return;
        }
        let owner = node_type.expect("上面檢查過節點");
        let (mut mode, mut variant, mut resource) = (String::new(), 0i64, 14i64);
        let mut dialogue_choices = false;
        let (question, source, dialogue);
        match owner.as_str() {
            "church" => {
                mode = self.church_mode.clone();
                question = match mode.as_str() {
                    "class_confirm" => FacilityProducer::ChurchClassQuestion,
                    "revive_confirm" => FacilityProducer::ChurchReviveQuestion,
                    _ => return,
                };
                if kind != "opening" && kind != "closing" && kind != "choice_only"
                    || kind == "choice_only" && mode != "revive_confirm"
                {
                    return;
                }
                (source, dialogue) = (FacilityProducer::ChurchSource, FacilityProducer::ChurchDialogueBase);
            }
            "shop" => {
                let (assets, _, _, ok) = self.native_shop_state();
                let Some(assets) = assets.filter(|_| ok) else {
                    return;
                };
                let expected = match self.native_shop_variant {
                    1 => 12,
                    3 => 29,
                    5 => 63,
                    _ => 0,
                };
                let hub_variant =
                    self.camp.as_ref().and_then(|camp| camp.node()).map_or(0, |node| node.native_hub_variant);
                if self.native_shop_ui.is_none()
                    || hub_variant != self.native_shop_variant
                    || assets.resource_id != expected
                {
                    return;
                }
                (mode, variant, resource) =
                    (self.native_shop_mode.clone(), self.native_shop_variant, assets.resource_id);
                let dialogue_producer;
                match mode.as_str() {
                    "confirm" => {
                        question = FacilityProducer::ShopPurchaseQuestion;
                        if kind != "opening" && kind != "choice_only" && kind != "dialogue_only" {
                            return;
                        }
                        dialogue_producer = FacilityProducer::ShopPostChoiceClose;
                    }
                    "equip_confirm" => {
                        question = FacilityProducer::ShopEquipQuestion;
                        if kind != "opening" && kind != "closing" {
                            return;
                        }
                        // Go 的 `dialogue` 閉包：問句加選項的四格收合取最後一格（`dialogue_choices` 為真時）。
                        dialogue_choices = true;
                        dialogue_producer = FacilityProducer::ShopEquipQuestion;
                    }
                    "sell_confirm" => {
                        question = FacilityProducer::ShopSellQuestionBase;
                        if kind != "opening" && kind != "closing" {
                            return;
                        }
                        dialogue_choices = true;
                        dialogue_producer = FacilityProducer::ShopSellQuestionBase;
                    }
                    _ => return,
                }
                (source, dialogue) = (FacilityProducer::ShopStable, dialogue_producer);
            }
            _ => return,
        }
        let mut d = NativeChurchConfirmationPresentation {
            owner: owner.clone(),
            mode,
            kind: kind.to_string(),
            locale: self.locale_id.clone(),
            font: FacilityFontId::of(self.font.as_ref()),
            variant,
            resource,
            choice_frames: 4,
            restore_source: kind == "closing" || kind == "dialogue_only",
            dialogue_choices,
            ..Default::default()
        };
        if kind == "dialogue_only" {
            d.choice_frames = 0;
        }
        for (i, expected) in [
            "b5138a9cea25f705232cb051b5012fcb0d5e49c874b99afb8211c2e6c0245eed",
            "c15fd027c3c31a24d94c8274604f88e45427235defb7cbea43c8d5815db93a2f",
        ]
        .into_iter()
        .enumerate()
        {
            let cell = &self.native_class_ui.as_ref().expect("nativeClassUI 非 nil").choices[16 + i];
            if cell.width != 24 || cell.height != 20 || cell.pixels.len() != 480 || sha256_hex(&cell.pixels) != expected
            {
                return;
            }
            d.choices[i] = cell.clone();
        }
        let (palette, ok) = preparation_cursor_palette(&self.native_class_ui.as_ref().unwrap().palette);
        if !ok {
            return;
        }
        d.palette = palette;
        let (s, ok) =
            self.capture_modern_facility_confirmation_source(&owner, &mut |g| g.compose_facility_producer(question));
        if !ok {
            return;
        }
        d.question = s;
        let (s, ok) =
            self.capture_modern_facility_confirmation_source(&owner, &mut |g| g.compose_facility_producer(source));
        if !ok {
            return;
        }
        d.source = s;
        let (s, ok) = self.capture_modern_facility_confirmation_source(&owner, &mut |g| {
            if dialogue_choices {
                g.compose_choices_closing_last_frame(dialogue)
            } else {
                g.compose_facility_producer(dialogue)
            }
        });
        if !ok {
            return;
        }
        d.dialogue = s;
        if kind == "dialogue_only" && (explicit_final.len() != 64000 || explicit_final != d.dialogue.raw.as_slice()) {
            return;
        }
        match self.prepare_modern_hd_facility_dialogue() {
            Ok(Some(h))
                if facility_dialogue_border_visible(&d.question.raw, &h.borders[1])
                    && facility_dialogue_border_visible(&d.source.raw, &h.borders[1])
                    && facility_dialogue_border_visible(&d.dialogue.raw, &h.borders[1]) =>
            {
                (d.chrome, d.buttons) = (h.chrome.clone(), h.buttons.clone());
            }
            _ => return,
        }
        let choices = &self.native_class_ui.as_ref().unwrap().choices;
        if d.choice_frames != 0 {
            let frames = if kind == "opening" {
                campaign::native_class_confirmation_opening_frames(&d.question.raw, choices)
            } else {
                campaign::native_class_confirmation_closing_frames(&d.question.raw, choices)
            };
            match frames {
                Ok(frames) => d.raw_frames = frames,
                Err(_) => return,
            }
        }
        if d.restore_source {
            let Ok(tail) = campaign::native_class_list_closing_frames(&d.source.raw, &d.dialogue.raw) else {
                return;
            };
            if job.restore != d.source.raw {
                return;
            }
            d.raw_frames.extend(tail);
        } else if !job.restore.is_empty() {
            return;
        }
        if job.frames.len() != d.raw_frames.len() || d.raw_frames.iter().zip(&job.frames).any(|(a, b)| a != b) {
            return;
        }
        job.church_confirmation = Some(Box::new(d));
    }

    /// Go `bindModernFacilityConfirmation` 裡商店裝備與販賣確認的 `dialogue` 閉包：問句加選項的四格收合，取最後一格。
    fn compose_choices_closing_last_frame(&mut self, question: FacilityProducer) -> (Vec<u8>, bool) {
        let (q, ok) = self.compose_facility_producer(question);
        if !ok {
            return (Vec::new(), false);
        }
        let Some(ui) = self.native_class_ui.as_ref() else {
            return (Vec::new(), false);
        };
        match campaign::native_class_confirmation_closing_frames(&q, &ui.choices) {
            Ok(mut frames) if frames.len() == 4 => (frames.swap_remove(3), true),
            _ => (Vec::new(), false),
        }
    }
}

impl NativeChurchConfirmationPresentation {
    /// Go：`modern_hd_church_confirmation_transition.go:226`，`func (d *nativeChurchConfirmationPresentation) compose(index int, hd bool) (p modernChurchConfirmationFrame, ok bool)`
    ///
    /// 簽名改寫：`&self`（Go 只讀接收者）。Go 的 `d.buttons` 為 nil 時會解參考而 panic；繪圖在呼叫它之前已檢查過，
    /// Rust 在那種情況回失敗。
    pub(crate) fn compose(&self, index: i64, hd: bool) -> (ModernChurchConfirmationFrame, bool) {
        let mut p = ModernChurchConfirmationFrame::default();
        let frames = self.raw_frames.len() as i64;
        if index < 0 || index > frames || index == frames && !self.restore_source {
            return (p, false);
        }
        let panel = rect(5, 112, 315, 198);
        let mut base = &self.source;
        if index < self.choice_frames {
            base = &self.question;
        }
        (p.pixels, p.mask) = (base.raw.clone(), base.mask.clone());
        if hd {
            p.pixels = base.hd.clone();
        }
        if index < self.choice_frames {
            (p.name, p.choice, p.phase, p.choice_frame) = ("choices".to_string(), true, FULL_REWARD_OPENING, index + 6);
            if self.kind != "opening" {
                (p.phase, p.choice_frame) = (FULL_REWARD_CHOICE_CLOSING, index);
            }
            let Some(buttons) = self.buttons.as_ref() else {
                return (p, false);
            };
            let positions = match buttons.placements(p.phase, p.choice_frame, 0, 0) {
                Ok(positions) if positions.len() == 2 => positions,
                _ => return (p, false),
            };
            for (i, pos) in positions.iter().enumerate() {
                let cell = &self.choices[i];
                if cell.blit_at(&mut p.pixels, 320, pos.rect.min.x, pos.rect.min.y).is_err() {
                    return (p, false);
                }
                for y in 0..cell.height {
                    for x in 0..cell.width {
                        if cell.pixels[(y * cell.width + x) as usize] != 0 {
                            p.mask[((pos.rect.min.y + y) * 320 + pos.rect.min.x + x) as usize] = 255;
                        }
                    }
                }
            }
            if hd {
                p.runs = base.runs.clone();
                p.panels = vec![ModernHDDialoguePanel {
                    chrome: self.chrome.clone(),
                    rect: panel,
                    gold: true,
                    ..Default::default()
                }];
            }
            return (p, true);
        }
        p.name = "restore".to_string();
        if index == frames {
            if hd {
                p.runs = base.runs.clone();
                p.panels = vec![ModernHDDialoguePanel {
                    chrome: self.chrome.clone(),
                    rect: panel,
                    gold: true,
                    ..Default::default()
                }];
            }
            return (p, true);
        }
        p.name = "dialogue".to_string();
        let mut shift = (index - self.choice_frames + 1) * 13;
        if self.pane_opening {
            shift = (5 - index) * 13;
        }
        let cover = rect(5, 112 + shift, 315, (198 + shift).min(200));
        let final_pixels = if hd { &self.dialogue.hd } else { &self.dialogue.raw };
        for y in cover.min.y..cover.max.y {
            let (from, to) = (((y - shift) * 320 + 5) as usize, (y * 320 + 5) as usize);
            p.pixels[to..to + 310].copy_from_slice(&final_pixels[from..from + 310]);
            p.mask[to..to + 310].copy_from_slice(&self.dialogue.mask[from..from + 310]);
        }
        if hd {
            let cover2 = rect_mul(cover, 2);
            for run in &self.source.runs {
                let run = run.clone().freeze_layout();
                for clip in outside_facility_list(run.clip, cover2) {
                    let mut copy = run.clone();
                    copy.clip = clip;
                    p.runs.push(copy);
                }
            }
            for run in &self.dialogue.runs {
                let mut run = run.clone().freeze_layout();
                let clip = rect_intersect(run.clip, rect_mul(panel, 2));
                if !rect_empty(&clip) {
                    run.y += (shift * 2) as f64;
                    run.clip = rect_intersect(rect_add(clip, Point { x: 0, y: shift * 2 }), cover2);
                    if !rect_empty(&run.clip) {
                        p.runs.push(run);
                    }
                }
            }
            for clip in outside_facility_list(panel, cover) {
                p.panels.push(ModernHDDialoguePanel {
                    chrome: self.chrome.clone(),
                    rect: panel,
                    clip,
                    gold: true,
                    ..Default::default()
                });
            }
            p.panels.push(ModernHDDialoguePanel {
                chrome: self.chrome.clone(),
                rect: rect_add(panel, Point { x: 0, y: shift }),
                clip: cover,
                gold: true,
                ..Default::default()
            });
            if self.dialogue_choices {
                let Some(buttons) = self.buttons.as_ref() else {
                    return (p, false);
                };
                let Ok(choices) = buttons.placements(FULL_REWARD_CHOICE_CLOSING, 3, 0, 0) else {
                    return (p, false);
                };
                for mut choice in choices {
                    choice.rect = rect_add(choice.rect, Point { x: 0, y: shift });
                    choice.clip = rect_intersect(choice.rect, cover);
                    if !rect_empty(&choice.clip) {
                        p.choices.push(choice);
                    }
                }
                if !p.choices.is_empty() {
                    p.choice_frame = 3;
                }
            }
        }
        (p, true)
    }
}

impl Game {
    /// Go：`modern_hd_church_confirmation_transition.go:337`，`func (g *Game) drawModernHDChurchConfirmation(screen *ebiten.Image, job *nativeClassUIJob) bool`
    pub(crate) fn draw_modern_hd_church_confirmation(&mut self, screen: &mut Picture, slot: FacilityJobSlot) -> bool {
        self.draw_modern_hd_facility_confirmation(screen, slot)
    }

    /// Go：`modern_hd_church_confirmation_transition.go:341`，`func (g *Game) drawModernHDFacilityConfirmation(screen *ebiten.Image, job *nativeClassUIJob) bool`
    ///
    /// 簽名改寫：`slot` 指出工作欄位。描述從工作取出、畫完放回（`last_draw` 寫回描述）。
    pub(crate) fn draw_modern_hd_facility_confirmation(&mut self, screen: &mut Picture, slot: FacilityJobSlot) -> bool {
        let Some(job) = self.facility_job_mut(slot) else {
            return false;
        };
        let Some(mut d) = job.church_confirmation.take() else {
            return false;
        };
        d.last_draw = None;
        // 忠實模式（沒有 HD 美術也沒有 HD 文字）每幀都在這裡結束；其餘檢查都只回 false，提前結束不改結果。
        let ok = if self.native_class_ui.is_some()
            && (self.modern_story_portraits.is_some() || self.modern_hd_text.is_some())
        {
            self.draw_modern_hd_facility_confirmation_with(screen, slot, &mut d)
        } else {
            false
        };
        if let Some(job) = self.facility_job_mut(slot) {
            job.church_confirmation = Some(d);
        }
        ok
    }

    fn draw_modern_hd_facility_confirmation_with(
        &mut self,
        screen: &mut Picture,
        slot: FacilityJobSlot,
        d: &mut NativeChurchConfirmationPresentation,
    ) -> bool {
        let Some(node) = self.camp.as_ref().and_then(|camp| camp.node()) else {
            return false;
        };
        if FacilityJobSlot::of_owner(&d.owner) != Some(slot)
            || node.r#type != d.owner
            || self.locale_id != d.locale
            || !d.font.is(self.font.as_ref())
            || self.facility_view_blocked()
            || d.chrome.is_none()
            || d.buttons.is_none()
        {
            return false;
        }
        let hub_variant = node.native_hub_variant;
        if d.owner == "church"
            && (self.church_mode != d.mode || self.native_shop_ui_job.is_some() || self.native_church_ui_job.is_some())
        {
            return false;
        }
        if d.owner == "shop"
            && (self.native_shop_mode != d.mode
                || self.native_shop_variant != d.variant
                || hub_variant != d.variant
                || self.native_class_ui_job.is_some()
                || self.native_church_ui_job.is_some())
        {
            return false;
        }
        let (palette, ok) = preparation_cursor_palette(&self.native_class_ui.as_ref().unwrap().palette);
        let job = self.facility_job(slot).expect("工作欄位在 draw 開頭取過描述");
        let frame_index = job.frame;
        let frames = d.raw_frames.len() as i64;
        if !ok
            || palette != d.palette
            || frame_index < 0
            || frame_index > frames
            || job.frames.len() != d.raw_frames.len()
        {
            return false;
        }
        if frame_index < frames {
            if job.frames[frame_index as usize] != d.raw_frames[frame_index as usize] {
                return false;
            }
        } else if !d.restore_source || job.restore != d.source.raw {
            return false;
        }
        let (ui, art) = (self.modern_hd_text.is_some(), self.modern_story_portraits.is_some());
        let (p, ok) = d.compose(frame_index, ui);
        if !ok {
            return false;
        }
        let mut choices: Vec<ModernHDConfirmationPlacement> = Vec::new();
        if ui {
            let buttons = d.buttons.clone().expect("上面檢查過按鈕");
            choices.extend(p.choices.iter().cloned());
            if p.choice {
                match buttons.placements(p.phase, p.choice_frame, 0, 0) {
                    Ok(positions) => choices.extend(positions),
                    Err(_) => return false,
                }
            }
            if !choices.is_empty() {
                let locale = if self.locale_id.is_empty() { "zh-Hant".to_string() } else { self.locale_id.clone() };
                if !buttons.labels.contains_key(&locale) || !buttons.fonts.contains_key(&locale) {
                    return false;
                }
                for choice in &mut choices {
                    choice.owner = Some(buttons.clone());
                    choice.locale = locale.clone();
                }
            }
        }
        if art {
            if !self.present_modern_facility_scene_frame(screen, d.resource, &p.pixels, &p.mask) {
                return false;
            }
        } else {
            self.present_native_class_frame(screen, &p.pixels);
        }
        if ui {
            let text = self.modern_hd_text.as_mut().expect("ui 為真時文字框存在");
            text.runs.extend(p.runs.iter().cloned());
            text.panels.extend(p.panels.iter().cloned());
            text.choices.extend(choices);
        }
        d.last_draw = Some(ModernChurchConfirmationDraw {
            frame: frame_index,
            choice_frame: p.choice_frame,
            phase: p.name,
            interface_hd: ui,
            art_hd: art,
        });
        true
    }

    /// Rust 新增：Go `presentModernFacilityFrame(screen, frame, mask, g.nativeClassUI.palette, &modernFacilitySceneOverlay{scene: scene, source: image.Rect(0, 0, 1920, 1200)})`
    /// 的共用段（設施轉場的 HD 場景呈現）。沒有場景或呈現失敗回 false。
    pub(crate) fn present_modern_facility_scene_frame(
        &mut self,
        screen: &mut Picture,
        resource: i64,
        frame: &[u8],
        mask: &[u8],
    ) -> bool {
        let Some(scene) = self.modern_facility(resource).cloned() else {
            return false;
        };
        let palette = self.native_class_ui.as_ref().expect("nativeClassUI 非 nil").palette.clone();
        self.present_modern_facility_frame(
            screen,
            frame,
            mask,
            &palette,
            Some(ModernFacilitySceneOverlay {
                scene: Some(scene),
                source: rect(0, 0, MODERN_HD_WIDTH, MODERN_HD_HEIGHT),
                ..Default::default()
            }),
        )
    }
}

#[cfg(test)]
#[path = "modern_hd_facility_confirmation_test.rs"]
mod tests;
