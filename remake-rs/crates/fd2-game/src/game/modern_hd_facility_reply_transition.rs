//! Go 來源：`remake/cmd/fd2/modern_hd_facility_reply_transition.go`（109 行）。
//!
//! #330 第五片：設施回覆訊息（商店金額不足、收件人滿欄、無人可收、販賣清空、轉讓訊息，教會復活提示與轉讓滿欄）的
//! 開收轉場綁定。回覆沒有選項相位，完整訊息蓋過原本的問候語；繪製與確認共用
//! `draw_modern_hd_facility_confirmation`（描述型別同 [`NativeChurchConfirmationPresentation`]，`kind` 是
//! `pane_opening` 或 `pane_closing`）。

use super::*;

impl Game {
    /// Reply jobs have no choice phase. Their full message moves over the original
    /// greeting; the native producer still owns timing, ACK and continuation.
    ///
    /// Go：`modern_hd_facility_reply_transition.go:13`，`func (g *Game) bindModernFacilityReply(job *nativeClassUIJob, explicitFinal []byte, closing bool) *nativeClassUIJob`
    ///
    /// 簽名改寫：收 `&mut` 工作，成功時設 `job.church_confirmation`。
    pub(crate) fn bind_modern_facility_reply(
        &mut self,
        job: &mut NativeClassUIJob,
        explicit_final: &[u8],
        closing: bool,
    ) {
        let Some(owner) = self.camp.as_ref().and_then(|camp| camp.node()).map(|node| node.r#type.clone()) else {
            return;
        };
        if self.native_class_ui.is_none()
            || !self.font.as_ref().is_some_and(|f| f.sf.is_some() && f.indexed_hd.is_none())
            || self.native_class_ui_job.is_some()
            || self.native_church_ui_job.is_some()
            || self.native_shop_ui_job.is_some()
        {
            return;
        }
        let (mut mode, mut variant, mut resource) = (String::new(), 0i64, 14i64);
        let (source, final_producer);
        match owner.as_str() {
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
                source = FacilityProducer::ShopStable;
                final_producer = match mode.as_str() {
                    "insufficient" => {
                        if !closing {
                            return;
                        }
                        FacilityProducer::ShopInsufficientGold
                    }
                    "recipient_full" => FacilityProducer::ShopRecipientFull,
                    "no_recipient" => FacilityProducer::ShopNoEligibleRecipient,
                    "sell_empty" => FacilityProducer::ShopSellEmpty,
                    "transfer_intro" | "transfer_empty" | "transfer_dest_prompt" | "transfer_full" => {
                        FacilityProducer::ShopTransferMessage
                    }
                    _ => return,
                };
            }
            "church" => {
                mode = self.church_mode.clone();
                source = FacilityProducer::ChurchSource;
                final_producer = match mode.as_str() {
                    "revive_empty" => FacilityProducer::ChurchReviveMessage,
                    "revive_insufficient" => {
                        if !closing {
                            return;
                        }
                        FacilityProducer::ChurchReviveMessage
                    }
                    "transfer_full" => FacilityProducer::ChurchTransferFull,
                    _ => return,
                };
            }
            _ => return,
        }
        let mut d = NativeChurchConfirmationPresentation {
            owner: owner.clone(),
            mode,
            variant,
            resource,
            kind: if closing { "pane_closing" } else { "pane_opening" }.to_string(),
            pane_opening: !closing,
            restore_source: closing,
            locale: self.locale_id.clone(),
            font: FacilityFontId::of(self.font.as_ref()),
            ..Default::default()
        };
        let (palette, ok) = preparation_cursor_palette(&self.native_class_ui.as_ref().unwrap().palette);
        if !ok {
            return;
        }
        d.palette = palette;
        let (s, ok) =
            self.capture_modern_facility_confirmation_source(&owner, &mut |g| g.compose_facility_producer(source));
        if !ok {
            return;
        }
        d.source = s;
        let (s, ok) = self
            .capture_modern_facility_confirmation_source(&owner, &mut |g| g.compose_facility_producer(final_producer));
        if !ok || explicit_final.len() != 64000 || explicit_final != s.raw.as_slice() {
            return;
        }
        d.dialogue = s;
        d.question = d.dialogue.clone();
        match self.prepare_modern_hd_facility_dialogue() {
            Ok(Some(h))
                if facility_dialogue_border_visible(&d.source.raw, &h.borders[1])
                    && facility_dialogue_border_visible(&d.dialogue.raw, &h.borders[1]) =>
            {
                (d.chrome, d.buttons) = (h.chrome.clone(), h.buttons.clone());
            }
            _ => return,
        }
        let frames = if closing {
            if job.restore != d.source.raw {
                return;
            }
            campaign::native_class_list_closing_frames(&d.source.raw, &d.dialogue.raw)
        } else {
            if !job.restore.is_empty() {
                return;
            }
            campaign::native_class_list_opening_frames(&d.source.raw, &d.dialogue.raw)
        };
        let Ok(frames) = frames else {
            return;
        };
        d.raw_frames = frames;
        if job.frames.len() != d.raw_frames.len() || d.raw_frames.iter().zip(&job.frames).any(|(a, b)| a != b) {
            return;
        }
        job.church_confirmation = Some(Box::new(d));
    }
}
