//! Go 來源：`remake/cmd/fd2/modern_hd_facility_success.go`（327 行）。
//!
//! #330 第一片移植美術層的補丁圖層（`drawModernHDFacilitySuccessPatch`）；第五片補上成功演出的時間軸綁定
//! （`bindModernFacilitySuccessTimeline`）、金幣滾動的繼承（`inheritModernFacilitySuccess`）與 HD 繪製
//! （`drawModernHDFacilitySuccess`）：只開 HD 美術（F2）時，商店購買與教會復活的成功演出以 HD 場景加 HD 頭像補丁與
//! 白光呈現。
//!
//! 綁定在時間軸公開之前執行，忠實模式也照 Go 執行；它不改任何畫格、延遲、ACK 或交易延續。Rust 與 Go 不同的地方：
//! 同一條時間軸的所有步驟共用一份描述（Go 是指標），Rust 以 `Arc` 共用，`last_draw` 放在 `Mutex` 裡。

use std::sync::Mutex;

use super::*;

/// Go：`modern_hd_facility_success.go:16`
///
/// 簽名改寫：`font` 是 [`FacilityFontId`]；`last_draw` 在 `Mutex` 內（描述由時間軸的各步驟以 `Arc` 共用）。
#[derive(Debug, Default)]
pub(crate) struct NativeFacilitySuccessPresentation {
    pub(crate) owner: String,
    pub(crate) locale: String,
    pub(crate) resource: i64,
    pub(crate) variant: i64,
    pub(crate) font: FacilityFontId,
    pub(crate) source: ModernChurchConfirmationSource,
    /// base, original animation entries, restored final
    pub(crate) raw: Vec<Vec<u8>>,
    pub(crate) hd: Vec<Vec<u8>>,
    pub(crate) native: Vec<ModernLMIHDDescriptor>,
    pub(crate) chrome: Option<ModernHDDialogueChrome>,
    pub(crate) last_draw: Mutex<Option<ModernChurchConfirmationDraw>>,
}

impl NativeFacilitySuccessPresentation {
    /// Rust 新增：讀取最近一次實際繪製的紀錄。
    pub(crate) fn last_draw(&self) -> Option<ModernChurchConfirmationDraw> {
        self.last_draw.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).clone()
    }

    fn set_last_draw(&self, draw: Option<ModernChurchConfirmationDraw>) {
        *self.last_draw.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = draw;
    }
}

/// Go：`modern_hd_facility_success.go:27`
///
/// `stage`：-1 是底圖，-2 是製作端的最後一格，其餘是動畫項目。`frame`、`effects` 是畫格與特效遮罩的 SHA-256。
/// 比較（`PartialEq`）不含描述的身分，只看步驟自己的欄位與描述是否存在。
#[derive(Debug, Clone, Default)]
pub(crate) struct NativeFacilitySuccessStep {
    pub(crate) presentation: Option<Arc<NativeFacilitySuccessPresentation>>,
    /// -1 = base; -2 = producer's final; otherwise animation entry
    pub(crate) stage: i64,
    pub(crate) delta: i64,
    pub(crate) duration: GoDuration,
    pub(crate) frame: [u8; 32],
    pub(crate) effects: [u8; 32],
    pub(crate) palette: Vec<ColorRgba>,
}

impl PartialEq for NativeFacilitySuccessStep {
    fn eq(&self, other: &Self) -> bool {
        self.presentation.is_some() == other.presentation.is_some()
            && self.stage == other.stage
            && self.delta == other.delta
            && self.duration == other.duration
            && self.frame == other.frame
            && self.effects == other.effects
            && self.palette == other.palette
    }
}

impl Eq for NativeFacilitySuccessStep {}

/// Go：`modern_hd_facility_success.go:33`，`var facilitySuccessMaskSHA`
fn facility_success_mask_sha(resource: i64) -> &'static str {
    match resource {
        12 => "5097f3b6b028aff4894241596048da4d4b5644bd21bb034657511bbf0dc16d3d",
        29 => "d7a0584afe942d1ce0065e1cd4ee75f2f33d12149886eab03463885a59250f3c",
        63 => "10b104d0c0d4c9d195ac19212d092fdc156d88fe9d91554c768ab08dce063925",
        14 => "6acf95f515743e1c0485d811685cbf247857ba14c40318f2142915fe89a666f6",
        _ => "",
    }
}

/// Go：`modern_hd_facility_success.go:40`，`func facilitySuccessDescription(index int, f fdother.Frame) modernLMIHDDescriptor`
pub(crate) fn facility_success_description(index: i64, f: &fdother::Frame) -> ModernLMIHDDescriptor {
    ModernLMIHDDescriptor { index: 23 + index, width: f.width, height: f.height, pixels_sha256: sha256_hex(&f.indexed) }
}

/// Go：`modern_hd_facility_success.go:130`，`func facilitySuccessPosition(stage, count int) int`
///
/// 無效的階段回傳 -1（Go 同）。
pub(crate) fn facility_success_position(stage: i64, count: i64) -> i64 {
    if stage == -1 {
        return 0;
    }
    if stage == -2 {
        return count + 1;
    }
    if stage >= 0 && stage < count {
        return stage + 1;
    }
    -1
}

/// Gold-roll producers retain the exact restored face while changing only the
/// existing 48x9 digit window. The caller still owns the gold commit and ACK.
///
/// Go：`modern_hd_facility_success.go:145`，`func inheritModernFacilitySuccess(final nativeClassUITimelineStep, timeline []nativeClassUITimelineStep)`
pub(crate) fn inherit_modern_facility_success(
    final_step: &NativeClassUITimelineStep,
    timeline: &mut [NativeClassUITimelineStep],
) {
    let Some(final_success) = final_step.facility_success.as_ref().filter(|s| s.stage == -2) else {
        return;
    };
    for target in timeline.iter() {
        if target.frame.len() != 64000 || final_step.frame.len() != 64000 {
            return;
        }
        for at in 0..final_step.frame.len() {
            let (x, y) = (at % 320, at / 320);
            if (16..64).contains(&x) && (98..107).contains(&y) {
                continue;
            }
            if target.frame[at] != final_step.frame[at] {
                return;
            }
        }
    }
    for target in timeline.iter_mut() {
        let mut s = final_success.clone();
        s.frame = sha256_bytes(&target.frame);
        s.effects = sha256_bytes(&target.shop_effect_mask);
        s.duration = target.duration;
        target.facility_success = Some(s);
    }
}

/// Go：`modern_hd_facility_success.go:173`，`func facilitySuccessWhite(ink color.RGBA, delta int) color.RGBA`
pub(crate) fn facility_success_white(ink: ColorRgba, delta: i64) -> ColorRgba {
    let add = delta * 255 / 63;
    let channel = |v: u8| -> u8 { (i64::from(v) + add).min(255) as u8 };
    ColorRgba { r: channel(ink.r), g: channel(ink.g), b: channel(ink.b), a: ink.a }
}

impl Game {
    /// Called by the existing producers before a timeline is published. Nothing in
    /// this binding changes a frame, a delay, its ACK, or the transaction callback.
    ///
    /// Go：`modern_hd_facility_success.go:49`，`func (g *Game) bindModernFacilitySuccessTimeline(timeline []nativeClassUITimelineStep, resource int, stages, deltas []int)`
    ///
    /// 簽名改寫：時間軸以 `&mut` 收，成功時為每一步設 `facility_success`，失敗時不動。
    pub(crate) fn bind_modern_facility_success_timeline(
        &mut self,
        timeline: &mut [NativeClassUITimelineStep],
        resource: i64,
        stages: &[i64],
        deltas: &[i64],
    ) {
        if timeline.is_empty()
            || stages.len() != timeline.len()
            || deltas.len() != timeline.len()
            || self.native_class_ui.is_none()
            || !self.font.as_ref().is_some_and(|f| f.sf.is_some() && f.indexed_hd.is_none())
        {
            return;
        }
        let Some(owner) = self.camp.as_ref().and_then(|camp| camp.node()).map(|node| node.r#type.clone()) else {
            return;
        };
        let mut d = NativeFacilitySuccessPresentation {
            resource,
            font: FacilityFontId::of(self.font.as_ref()),
            locale: self.locale_id.clone(),
            owner,
            ..Default::default()
        };
        let compose;
        let original: Vec<fdother::Frame>;
        if resource == 14 {
            if d.owner != "church" || self.church_mode != "revive_confirm" {
                return;
            }
            compose = FacilityProducer::ChurchReviveQuestion;
            original = self.native_class_ui.as_ref().unwrap().revive_fx.clone();
        } else {
            let (assets, _, _, ok) = self.native_shop_state();
            let hub_variant = self.camp.as_ref().and_then(|camp| camp.node()).map_or(0, |node| node.native_hub_variant);
            let Some(assets) = assets.filter(|a| ok && d.owner == "shop" && a.resource_id == resource) else {
                return;
            };
            if hub_variant != self.native_shop_variant {
                return;
            }
            d.variant = self.native_shop_variant;
            compose = FacilityProducer::ShopBare;
            original = assets.success_frames.clone();
        }
        let (count, w, h, _, _) = facility_success_shape(resource);
        if count == 0 || original.len() as i64 != count {
            return;
        }
        for (i, f) in original.iter().enumerate() {
            if f.width != w
                || f.height != h
                || f.indexed.len() as i64 != w * h
                || f.mask.len() as i64 != w * h
                || sha256_hex(&f.mask) != facility_success_mask_sha(resource)
            {
                return;
            }
            d.native.push(facility_success_description(i as i64, f));
        }
        let owner = d.owner.clone();
        let (source, ok) =
            self.capture_modern_facility_confirmation_source(&owner, &mut |g| g.compose_facility_producer(compose));
        if !ok {
            return;
        }
        d.source = source;
        for hd in [false, true] {
            let base = if hd { d.source.hd.clone() } else { d.source.raw.clone() };
            let Some((animation, final_frame)) = self.compose_facility_success_frames(resource, &base, d.variant)
            else {
                return;
            };
            if animation.len() as i64 != count {
                return;
            }
            let mut frames = vec![base];
            frames.extend(animation);
            frames.push(final_frame);
            if hd {
                d.hd = frames;
            } else {
                d.raw = frames;
            }
        }
        if resource == 14 {
            match self.prepare_modern_hd_facility_dialogue() {
                Ok(Some(h)) => d.chrome = h.chrome.clone(),
                _ => return,
            }
        }
        let d = Arc::new(d);
        let mut bindings = Vec::with_capacity(timeline.len());
        for (i, step) in timeline.iter().enumerate() {
            let stage = stages[i];
            let pos = facility_success_position(stage, count);
            let (palette, valid) = preparation_cursor_palette(&step.palette);
            if pos < 0 || !valid || deltas[i] < 0 || deltas[i] > 62 || step.frame != d.raw[pos as usize] {
                return;
            }
            bindings.push(NativeFacilitySuccessStep {
                presentation: Some(d.clone()),
                stage,
                delta: deltas[i],
                duration: step.duration,
                frame: sha256_bytes(&step.frame),
                effects: sha256_bytes(&step.shop_effect_mask),
                palette,
            });
        }
        for (step, binding) in timeline.iter_mut().zip(bindings) {
            step.facility_success = Some(binding);
        }
    }

    /// Go `bindModernFacilitySuccessTimeline` 的 `build` 閉包：教會復活（`ComposeNativeChurchReviveSuccessFrames`）或商店購買
    /// （`ComposeNativeShopPurchaseSuccessFrames`）的動畫與最後一格。
    fn compose_facility_success_frames(
        &self,
        resource: i64,
        source: &[u8],
        variant: i64,
    ) -> Option<(Vec<Vec<u8>>, Vec<u8>)> {
        let ui = self.native_class_ui.as_ref()?;
        if resource == 14 {
            campaign::compose_native_church_revive_success_frames(source, &ui.revive_fx, &ui.portrait).ok()
        } else {
            let (assets, portrait, portrait_id, _) = self.native_shop_state();
            campaign::compose_native_shop_purchase_success_frames(source, assets, &portrait, portrait_id, variant).ok()
        }
    }

    /// Go：`modern_hd_facility_success.go:185`，`func (g *Game) drawModernHDFacilitySuccess(screen *ebiten.Image, job *nativeClassUIJob, index int) bool`
    ///
    /// 簽名改寫：`slot` 指出 `job` 是哪一個工作欄位（商店成功演出在 `nativeShopUIJob`，教會復活在 `nativeClassUIJob`）。
    pub(crate) fn draw_modern_hd_facility_success(
        &mut self,
        screen: &mut Picture,
        slot: FacilityJobSlot,
        index: usize,
    ) -> bool {
        let Some(job) = self.facility_job(slot) else {
            return false;
        };
        let Some(step) = job.timeline.get(index) else {
            return false;
        };
        let Some(s) = step.facility_success.as_ref() else {
            return false;
        };
        let Some(d) = s.presentation.clone() else {
            return false;
        };
        d.set_last_draw(None);
        // 忠實模式（沒有 HD 美術也沒有 HD 文字）每幀都在這裡結束；其餘檢查都只回 false，提前結束不改結果。
        if self.modern_story_portraits.is_none() && self.modern_hd_text.is_none() {
            return false;
        }
        let (ui_hd, art_hd) = (self.modern_hd_text.is_some(), self.modern_story_portraits.is_some());
        let (palette, ok) = preparation_cursor_palette(&step.palette);
        let Some(node) = self.camp.as_ref().and_then(|camp| camp.node()) else {
            return false;
        };
        if !ok
            || palette.len() != 256
            || step.duration != s.duration
            || sha256_bytes(&step.frame) != s.frame
            || sha256_bytes(&step.shop_effect_mask) != s.effects
            || node.r#type != d.owner
            || self.native_class_ui.is_none()
            || !d.font.is(self.font.as_ref())
            || self.locale_id != d.locale
            || self.facility_view_blocked()
        {
            return false;
        }
        if palette != s.palette {
            return false;
        }
        if d.owner == "shop" {
            if slot != FacilityJobSlot::Shop
                || self.native_shop_variant != d.variant
                || node.native_hub_variant != d.variant
                || (self.native_shop_mode != "success" && self.native_shop_mode != "sell_success")
            {
                return false;
            }
        } else if d.owner != "church" || slot != FacilityJobSlot::Class || self.church_mode != "revive_confirm" {
            return false;
        }
        let (count, _, _, offset, _) = facility_success_shape(d.resource);
        let pos = facility_success_position(s.stage, count);
        if pos < 0 || d.raw.len() as i64 != count + 2 || d.hd.len() as i64 != count + 2 {
            return false;
        }
        let (stage, delta) = (s.stage, s.delta);
        let (step_frame, step_palette) = (step.frame.clone(), step.palette.clone());
        let mut scene: Option<Arc<ModernFacilityScene>> = None;
        let mut patch: Option<ModernHDOverlay> = None;
        if art_hd {
            let set = self.modern_story_portraits.as_ref().expect("art 為真");
            let b = set.facility_success.get(&d.resource);
            scene = self.modern_facility(d.resource).cloned();
            let (Some(b), Some(scene)) = (b, scene.as_ref()) else {
                return false;
            };
            if !b.scene.as_ref().is_some_and(|linked| Arc::ptr_eq(linked, scene))
                || !b.scene_image.as_ref().is_some_and(|image| Arc::ptr_eq(image, &scene.image))
                || b.frames.len() as i64 != count
                || b.native.len() as i64 != count
            {
                return false;
            }
            let originals: &[fdother::Frame] = if d.resource == 14 {
                &self.native_class_ui.as_ref().unwrap().revive_fx
            } else {
                let (assets, _, _, valid) = self.native_shop_state();
                match assets {
                    Some(a) if valid && a.resource_id == d.resource => &a.success_frames,
                    _ => return false,
                }
            };
            if originals.len() as i64 != count {
                return false;
            }
            for (i, f) in originals.iter().enumerate() {
                if b.native[i] != d.native[i]
                    || facility_success_description(i as i64, f) != d.native[i]
                    || sha256_hex(&f.mask) != facility_success_mask_sha(d.resource)
                {
                    return false;
                }
            }
            if stage >= 0 {
                let at = stage as usize;
                let (Some(frame), Some(picture)) = (b.frames.get(at), b.pictures.get(at)) else {
                    return false;
                };
                if b.pictures.len() as i64 != count
                    || b.digests.len() as i64 != count
                    || !frame.hd_image.as_ref().is_some_and(|image| Arc::ptr_eq(image, picture))
                    || sha256_bytes(picture.read_pixels()) != b.digests[at]
                    || picture.bounds() != rect(0, 0, 480, 480)
                {
                    return false;
                }
                let (x, y) = (offset % 320 * 2, offset / 320 * 2);
                patch = Some(ModernHDOverlay {
                    portrait: Some(frame.clone()),
                    rect: rect(x, y, x + 160, y + 160),
                    ..Default::default()
                });
            }
        }
        let mut frame = if ui_hd { d.hd[pos as usize].clone() } else { d.raw[pos as usize].clone() };
        let mut runs: Vec<ModernHDTextRun> = if ui_hd { d.source.runs.clone() } else { Vec::new() };
        if let Some(gold_text) = job.gold_text.as_ref() {
            if d.owner != "shop" || stage != -2 || gold_text.windows.len() != job.timeline.len() {
                return false;
            }
            // The immutable HD source contains the pre-roll text; remove that window.
            runs.retain(|run| !(run.x >= 32.0 && run.x < 128.0 && run.y >= 190.0 && run.y < 216.0));
            if ui_hd {
                let Some((rolled, rolling)) =
                    gold_text.compose(&frame, index, self.modern_hd_run_font(), &step_palette)
                else {
                    return false;
                };
                frame = rolled;
                runs.extend(rolling);
            } else {
                frame = step_frame;
            }
        }
        if art_hd {
            let scene = scene.expect("art 為真時已取得場景");
            if !self.present_modern_facility_frame(
                screen,
                &frame,
                &d.source.mask,
                &step_palette,
                Some(ModernFacilitySceneOverlay {
                    scene: Some(scene),
                    source: rect(0, 0, MODERN_HD_WIDTH, MODERN_HD_HEIGHT),
                    success: patch,
                    white_delta: delta,
                    ..Default::default()
                }),
            ) {
                return false;
            }
        } else {
            self.present_native_class_frame_with_palette(screen, &frame, &step_palette);
        }
        if ui_hd {
            for run in &mut runs {
                run.color = facility_success_white(run.color, delta);
            }
            let text = self.modern_hd_text.as_mut().expect("ui 為真時文字框存在");
            text.runs.extend(runs);
            if d.chrome.is_some() {
                text.panels.push(ModernHDDialoguePanel {
                    chrome: d.chrome.clone(),
                    rect: rect(5, 112, 315, 198),
                    gold: true,
                    white_delta: delta,
                    ..Default::default()
                });
            }
        }
        d.set_last_draw(Some(ModernChurchConfirmationDraw {
            frame: index as i64,
            choice_frame: stage,
            phase: "success".to_string(),
            interface_hd: ui_hd,
            art_hd,
        }));
        true
    }
}

/// 成功演出把補丁頭像貼在場景上（`modernFacilitySceneOverlay.success`），`delta > 0` 時加白。
///
/// Go：`modern_hd_facility_success.go:313`，`func drawModernHDFacilitySuccessPatch(target modernHDImageTarget, geometry ebiten.GeoM, overlay *modernHDOverlay, delta int)`
///
/// 簽名改寫：回傳一個 [`FacilityDraw`]（`Scale(1/3)`＋`Translate(overlay.rect.Min)`，`ColorM.Translate(d, d, d, 0)`，
/// `d = delta/63`），由 `append_facility_scene_layers` 轉成外殼圖層。Go 對沒有 HD 影像的補丁會 nil 解參考而 panic；
/// Rust 不畫（`None`）。
pub(crate) fn draw_modern_hd_facility_success_patch(overlay: &ModernHDOverlay, delta: i64) -> Option<FacilityDraw> {
    let image = overlay.portrait.as_ref()?.hd_image.clone()?;
    let region = image.bounds();
    let add = if delta > 0 { (delta as f64 / 63.0 * 255.0) as f32 } else { 0.0 };
    Some(FacilityDraw { image, region, origin: (overlay.rect.min.x as f64, overlay.rect.min.y as f64), add })
}

#[cfg(test)]
#[path = "modern_hd_facility_success_test.rs"]
mod tests;
