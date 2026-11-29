//! Go 來源：`remake/cmd/fd2/modern_hd_facility_portrait.go`（90 行）。
//!
//! #330 第一片：酒店、教會頭像的 HD 靜態替換。頭像隨 HD 美術（F2），不隨 HD 介面（F11）。

use super::*;

/// These are indexed 80x80 bytes after the existing separated DATO loader,
/// not PNG file digests and not actor identifiers.
///
/// Go：`modern_hd_facility_portrait.go:15`，`var nativeFacilityPortraitFrameSHA = map[int][4]string{...}`
fn native_facility_portrait_frame_sha(speaker: i64) -> Option<[&'static str; 4]> {
    match speaker {
        129 => Some([
            "f9003ab74f96e25489dddcbbc78ec7a11f400232d3424eaaf1fa9803f415db9c",
            "3735b1263b2ac97dc68ec8ccdabda7815dea48bc944bde48e83d09be8058b6f0",
            "30a73145fdbd5a4b6fe9c492fc586be580bb25005a10c7aeea6321b5aa37e448",
            "b0377b9fd07f820b639ca0e0418296091fc7a0b0f8bb211f1684119667c3851a",
        ]),
        131 => Some([
            "445faaadb4faae86f562ca4367043a083e9e27f1bb3e8d9ae3396244217899d0",
            "8643ad5c92f4ca9006030e0bae3467a9e0a34295defac032d0120ef592f4a421",
            "cde2526cf5b29569144441c0a33fe62a41276d59afa65c854d4d7087e9b7314b",
            "bc2c69ecfd18b71f99598297270a0fa249a035d01500a89abcb231a3b9622983",
        ]),
        _ => None,
    }
}

/// Go：`modern_hd_facility_portrait.go:20`，`func nativeFacilityPortraitFramesMatch(speaker int, frames []dato.Frame) bool`
pub(crate) fn native_facility_portrait_frames_match(speaker: i64, frames: &[dato::Frame]) -> bool {
    let Some(hashes) = native_facility_portrait_frame_sha(speaker) else {
        return false;
    };
    if frames.len() != 4 {
        return false;
    }
    frames.iter().zip(hashes).all(|(frame, hash)| {
        frame.width == 80 && frame.height == 80 && frame.pixels.len() == 80 * 80 && sha256_hex(&frame.pixels) == hash
    })
}

impl Game {
    /// `appendModernHDFacilityPortraitFor` 的判斷與疊層建構，不寫入 `modernHDPanelPortraits`：呼叫端要借用自己的素材
    /// 當 `sources`，所以先在 `&self` 上算出疊層，再由 `&mut self` 的外殼加入。
    fn modern_hd_facility_portrait_overlay(
        &self,
        frame: &[u8],
        speaker: i64,
        sources: &[dato::Frame],
    ) -> Option<ModernHDOverlay> {
        if self.modern_story_portraits.is_none()
            || frame.len() != 320 * 200
            || self.native_class_ui_job.is_some()
            || !native_facility_portrait_frames_match(speaker, sources)
        {
            return None;
        }
        let portrait = self.modern_story_portraits.as_ref()?.portraits.get(&speaker)?;
        let (image, head) = (portrait.image.as_ref()?, portrait.hd_image.as_ref()?);
        if (image.width, image.height) != (80, 80) || (head.width, head.height) != (480, 480) {
            return None;
        }
        let offset = campaign::native_facility_portrait_offset(speaker);
        let (x, y) = (offset % 320, offset / 320);
        if x < 0 || y < 0 || x + 80 > 320 || y + 80 > 200 {
            return None;
        }
        let at = offset as usize;
        let visible = sources.iter().any(|source| {
            (0..80).all(|row| frame[at + row * 320..at + row * 320 + 80] == source.pixels[row * 80..row * 80 + 80])
        });
        if !visible {
            return None;
        }
        let rect = rect(x * 2, y * 2, (x + 80) * 2, (y + 80) * 2);
        Some(ModernHDOverlay { portrait: Some(portrait.clone()), rect, clip: rect, mirror_x: false })
    }

    /// Only a complete actual native portrait may receive the existing static HD
    /// replacement. Partial/covered regions and transition jobs retain native art.
    ///
    /// Go：`modern_hd_facility_portrait.go:39`，`func (g *Game) appendModernHDFacilityPortraitFor(frame []byte, speaker int, sources []dato.Frame) bool`
    pub(crate) fn append_modern_hd_facility_portrait_for(
        &mut self,
        frame: &[u8],
        speaker: i64,
        sources: &[dato::Frame],
    ) -> bool {
        let Some(overlay) = self.modern_hd_facility_portrait_overlay(frame, speaker, sources) else {
            return false;
        };
        self.modern_hd_panel_portraits.push(overlay);
        true
    }

    /// Go：`modern_hd_facility_portrait.go:76`，`func (g *Game) appendModernHDFacilityPortrait(frame []byte)`
    pub(crate) fn append_modern_hd_facility_portrait(&mut self, frame: &[u8]) {
        let Some(node) = self.camp.as_ref().and_then(|camp| camp.node()) else {
            return;
        };
        let overlay = match node.r#type.as_str() {
            "hotel" => self.native_hotel_ui.as_ref().filter(|_| !self.native_hotel_mode.is_empty()).and_then(|hotel| {
                self.modern_hd_facility_portrait_overlay(frame, NATIVE_HOTEL_PORTRAIT_ID, &hotel.portraits)
            }),
            "church" => self
                .native_class_ui
                .as_ref()
                .filter(|_| !self.church_mode.is_empty())
                .and_then(|ui| self.modern_hd_facility_portrait_overlay(frame, 131, &ui.portraits)),
            _ => None,
        };
        if let Some(overlay) = overlay {
            self.modern_hd_panel_portraits.push(overlay);
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_facility_portrait_test.rs"]
mod tests;
