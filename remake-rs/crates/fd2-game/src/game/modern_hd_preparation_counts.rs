//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_counts.go`（140 行）。
//!
//! #330 第六片：整備名冊左上的人數面板（原版 137 號畫格，86×86）。「出戰人數」「剩餘人數」與兩個「×」以 TTF 在原生底色上
//! 重畫，內嵌的人頭符號有主題圖（`native_ui_embedded_icon_hd`）時換成 HD 圖；數字仍由原版兩組數字字模（`quotaDigits`、
//! `remainingDigits`）畫在原生畫格裡。只依 HD 文字層，不依美術層。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_preparation_counts.go:18`
///
/// `key` 是 Go 的 `json.Marshal` 後的 SHA-256；Rust 是自己的位元組序列（只與自己比對）。`font` 是 Go 的 `*Font` 指標，
/// 以 [`FacilityFontId`] 取代。Go 的 `chrome [2]modernHDDialogueChrome` 兩份相同，Rust 只存一份。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDPreparationCounts {
    pub(crate) key: [u8; 32],
    pub(crate) font: FacilityFontId,
    pub(crate) chrome: ModernHDDialogueChrome,
    pub(crate) labels: Arc<ModernHDItemPanelValues>,
    pub(crate) head: Option<Arc<ModernUIEmbeddedIcon>>,
}

/// Go `draw.Draw(dst, r, src, image.Point{}, draw.Over)`（`drawCopyOver`，`src` 是 `*image.RGBA`）：
/// `d = ((d * a) / m + s) >> 8`，`a = (m - sa) * 0x101`，各通道先乘 `0x101`（`m = 0xffff`）。
fn go_draw_over(dst: &mut Picture, at: Point, src: &Picture) {
    let m: u64 = 0xffff;
    for y in 0..src.height {
        for x in 0..src.width {
            let (dx, dy) = (at.x + x, at.y + y);
            if dx < 0 || dy < 0 || dx >= dst.width || dy >= dst.height {
                continue;
            }
            let from = ((y * src.width + x) * 4) as usize;
            let to = ((dy * dst.width + dx) * 4) as usize;
            let s = &src.read_pixels()[from..from + 4];
            let sa = u64::from(s[3]) * 0x101;
            let a = (m - sa) * 0x101;
            for (channel, &value) in dst.pixels_mut()[to..to + 4].iter_mut().zip(s) {
                *channel = ((u64::from(*channel) * a / m + u64::from(value) * 0x101) >> 8) as u8;
            }
        }
    }
}

impl Game {
    /// These captions are embedded in the pinned original Frame137. Decimal values
    /// still come from the original two digit banks through their Draw-only adapter.
    ///
    /// Go：`modern_hd_preparation_counts.go:39`，`func (g *Game) prepareModernHDPreparationCounts(ui *nativePreparationUIAssets) *modernHDPreparationCounts`
    ///
    /// 簽名改寫：`ui` 取 `native_preparation_ui`（Go 的呼叫端都傳它）；快取鍵與字型身分都沒變就回同一份。
    pub(crate) fn prepare_modern_hd_preparation_counts(&mut self) -> Option<Arc<ModernHDPreparationCounts>> {
        let Self { native_preparation_ui, native_class_ui, font, camp, modern_hd_text, .. } = self;
        let (ui, class_ui) = (native_preparation_ui.as_ref()?, native_class_ui.as_ref()?);
        let roster = ui.roster.as_ref()?;
        if modern_hd_text.is_none()
            || font.as_ref()?.sf.is_none()
            || !self.prep_selecting
            || self.prep_confirm
            || self.prep_record_slots
            || self.native_class_ui_job.is_some()
            || camp.as_ref()?.node()?.r#type != "preparation"
            || self.prep_sel < 0
            || self.prep_sel >= self.prep_ids.len() as i64
            || !preparation_count_source_matches(&roster.upper_left)
        {
            return None;
        }
        let theme = interface_theme(
            &self.interface_mode,
            self.modern_story_portraits.as_ref(),
            self.modern_theme_cache.as_ref(),
            self.modern_story_portraits.as_ref(),
        );
        let head = modern_preparation_count_icon(Some(ui), theme).ok()?;
        let key: [u8; 32] = {
            let mut h = Sha256::new();
            h.update(&roster.upper_left.indexed);
            h.update(&roster.upper_left.mask);
            for cell in &ui.dialogue {
                h.update(cell.width.to_le_bytes());
                h.update(cell.height.to_le_bytes());
                h.update(&cell.pixels);
            }
            for c in &class_ui.palette {
                h.update([c.r, c.g, c.b, c.a]);
            }
            h.update(head.as_ref().map_or([0u8; 32], |head| head.digest));
            h.finalize().into()
        };
        if let Some(h) = self.prep_counts_hd.as_ref()
            && h.key == key
            && h.font.is(font.as_ref())
        {
            return Some(h.clone());
        }
        let (frame, palette) = (&roster.upper_left, &class_ui.palette);
        let chrome = freeze_modern_hd_dialogue_chrome(&ui.dialogue, palette).ok()??;
        let pal = |index: u8| -> Option<ColorRgba> {
            let c = *palette.get(usize::from(index))?;
            (c.a == 255).then_some(c)
        };
        let background = frame.indexed[4 * 86 + 4];
        let bg = pal(background)?;
        let mut picture = Picture::new_image(86 * 6, 86 * 6);
        let font = font.as_mut()?;
        for (text, label, size) in [
            ("出戰人數", rect(10, 4, 74, 20), 84),
            ("剩餘人數", rect(10, 42, 74, 58), 84),
            ("×", rect(45, 28, 53, 36), 48),
            ("×", rect(45, 66, 53, 74), 48),
        ] {
            let glyphs_ok = font
                .sf
                .as_ref()
                .zip(font.measure.0.as_ref())
                .is_some_and(|(sf, measure)| text.chars().all(|ch| measure.has_glyph(sf, ch)));
            if !glyphs_ok {
                return None;
            }
            let (mut best, mut ink) = (-1i64, ColorRgba::default());
            for y in label.min.y..label.max.y {
                for x in label.min.x..label.max.x {
                    let at = (y * 86 + x) as usize;
                    let index = frame.indexed[at];
                    if index == background || frame.mask[at] != 255 {
                        continue;
                    }
                    let c = pal(index)?;
                    let n = i64::from(c.r) + i64::from(c.g) + i64::from(c.b);
                    if n > best {
                        (best, ink) = (n, c);
                    }
                }
            }
            if best < 0 {
                return None;
            }
            let area = rect(label.min.x * 6, label.min.y * 6, label.max.x * 6, label.max.y * 6);
            picture.sub_image_mut(area).fill(bg);
            paint_modern_battle_panel_ink(&mut picture, font, text, area, size, ink).ok()?;
        }
        if let Some(head) = &head {
            for source in [
                head.source,
                rect(head.source.min.x, head.source.min.y + 38, head.source.max.x, head.source.max.y + 38),
            ] {
                let area = rect(source.min.x * 6, source.min.y * 6, source.max.x * 6, source.max.y * 6);
                picture.sub_image_mut(area).fill(bg);
                go_draw_over(&mut picture, area.min, &head.picture);
            }
        }
        let h = Arc::new(ModernHDPreparationCounts {
            key,
            font: FacilityFontId::of(Some(font)),
            chrome,
            labels: Arc::new(ModernHDItemPanelValues { seal: key, picture: Arc::new(picture) }),
            head,
        });
        self.prep_counts_hd = Some(h.clone());
        Some(h)
    }

    /// Go：`modern_hd_preparation_counts.go:134`，`func (g *Game) appendModernHDPreparationCounts(ui *nativePreparationUIAssets)`
    pub(crate) fn append_modern_hd_preparation_counts(&mut self) {
        let Some(h) = self.prepare_modern_hd_preparation_counts() else {
            return;
        };
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.panels.push(ModernHDDialoguePanel {
                chrome: Some(h.chrome.clone()),
                values: Some(h.labels.clone()),
                rect: rect(5, 7, 91, 93),
                status: true,
                ..Default::default()
            });
            text.panels.push(ModernHDDialoguePanel {
                chrome: Some(h.chrome.clone()),
                rect: rect(5, 94, 315, 193),
                status: true,
                ..Default::default()
            });
        }
    }
}
