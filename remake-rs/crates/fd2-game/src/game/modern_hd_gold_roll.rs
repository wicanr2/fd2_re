//! Go 來源：`remake/cmd/fd2/modern_hd_gold_roll.go`（132 行）。
//!
//! 骨架：Go 檔的 4 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

use super::*;

/// A job owns its background and window plan even if the live balance or theme
/// changes. No HD font or callback is installed while Update builds the job.
///
/// Go：`modern_hd_gold_roll.go:16`
///
/// 簽名改寫：`background` 是 48×9 的 `Vec`（Go 的 `[48*9]byte`，Rust 的陣列沒有大於 32 的 `Default`）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct NativeGoldRollText {
    pub(crate) background: Vec<u8>,
    pub(crate) windows: Vec<campaign::NativeGoldRollWindow>,
    pub(crate) foreground: u8,
    pub(crate) credit: bool,
}

impl Game {
    /// Go：`modern_hd_gold_roll.go:23`，`func (g *Game) snapshotNativeGoldRoll(assets *campaign.NativeShopAssets, oldGold, newGold int, credit bool) *nativeGoldRollText`
    ///
    /// 只讀共用十進位字模與商店素材，不裝 HD 字型或回呼（Update 建工作時沒有 HD 文字層）。任何來源不符回 `None`。
    pub(crate) fn snapshot_native_gold_roll(
        &self,
        assets: Option<&campaign::NativeShopAssets>,
        old_gold: i64,
        new_gold: i64,
        credit: bool,
    ) -> Option<NativeGoldRollText> {
        let assets = assets?;
        let class_ui = self.native_class_ui.as_ref()?;
        if class_ui.digits.len() != 10
            || assets.gold_roll_strip.width != 6
            || assets.gold_roll_strip.height != 99
            || assets.gold_roll_strip.pixels.len() != 6 * 99
        {
            return None;
        }
        let windows = campaign::plan_native_gold_roll(old_gold, new_gold, credit).ok()?;
        if windows.is_empty() {
            return None;
        }
        let mut digits = Vec::with_capacity(10);
        for (i, source) in class_ui.digits.iter().enumerate() {
            let width = if i == 1 { 5 } else { 6 }; // FDOTHER #5 frame 32; the counter still advances six pixels.
            if source.width != width || source.height != 8 {
                return None;
            }
            digits.push(source.text_placeholder(|_, _| {}).ok()?);
        }
        let bare = campaign::compose_native_shop_bare_scene(Some(assets), &digits, old_gold).ok()?;
        let mut d = NativeGoldRollText { background: vec![0; 48 * 9], windows, credit, ..Default::default() };
        for row in 0..9usize {
            let offset = campaign::NATIVE_SHOP_GOLD_ROLL_OFFSET as usize + row * 320;
            d.background[row * 48..(row + 1) * 48].copy_from_slice(&bare[offset..offset + 48]);
        }
        let mut best: i64 = -1;
        for &index in &assets.gold_roll_strip.pixels {
            let c = native_palette_color(&class_ui.palette, index, ColorRgba::default());
            let brightness = i64::from(c.r) + i64::from(c.g) + i64::from(c.b);
            if index != 0 && brightness > best {
                (d.foreground, best) = (index, brightness);
            }
        }
        if best < 0 {
            return None;
        }
        Some(d)
    }

    /// Go：`modern_hd_gold_roll.go:101`，`func (g *Game) drawModernHDGoldRoll(screen *ebiten.Image, job *nativeClassUIJob, index int) bool`
    ///
    /// 簽名改寫：工作取自 `self.native_shop_ui_job`（Go 由呼叫端傳入同一個）。第 `index` 步的畫格先蓋上滾動窗的
    /// 背景，數字以 HD 文字列疊上；其餘照商店的原生畫格呈現（`drawModernHDShopFrame`，沒有就 `presentNativeClassFrameWithPalette`）。
    pub(crate) fn draw_modern_hd_gold_roll(&mut self, screen: &mut Picture, index: usize) -> bool {
        if self.modern_hd_text.is_none() {
            return false;
        }
        let Some(job) = self.native_shop_ui_job.as_ref() else {
            return false;
        };
        let Some(gold_text) = job.gold_text.as_ref() else {
            return false;
        };
        if gold_text.windows.len() != job.timeline.len() {
            return false;
        }
        let Some(step) = job.timeline.get(index) else {
            return false;
        };
        let (frame_source, palette, effects) =
            (step.frame.clone(), step.palette.clone(), step.shop_effect_mask.clone());
        let Some((frame, runs)) = gold_text.compose(&frame_source, index, self.modern_hd_run_font(), &palette) else {
            return false;
        };
        if !self.draw_modern_hd_shop_frame(screen, &frame, &palette, &effects) {
            self.present_native_class_frame_with_palette(screen, &frame, &palette);
        }
        if let Some(text) = self.modern_hd_text.as_ref() {
            text.runs.extend(runs);
        }
        true
    }
}

impl NativeGoldRollText {
    /// Go：`modern_hd_gold_roll.go:62`，`func (d *nativeGoldRollText) compose(source []byte, index int, font *Font, palette color.Palette) ([]byte, []modernHDTextRun, bool)`
    ///
    /// 簽名改寫：失敗回 `None`；`font` 是 `g.font` 的快照。每個滾動窗位數兩個數字：目前列的與下一個（上滾進來的）。
    pub(crate) fn compose(
        &self,
        source: &[u8],
        index: usize,
        font: Option<Arc<Font>>,
        palette: &ColorPalette,
    ) -> Option<(Vec<u8>, Vec<ModernHDTextRun>)> {
        if source.len() != 320 * 200 || index >= self.windows.len() || font.is_none() || self.background.len() != 48 * 9
        {
            return None;
        }
        let window = &self.windows[index];
        if window.rows.iter().any(|&row| !(0..=90).contains(&row)) {
            return None;
        }
        let mut frame = source.to_vec();
        for row in 0..9usize {
            let offset = campaign::NATIVE_SHOP_GOLD_ROLL_OFFSET as usize + row * 320;
            frame[offset..offset + 48].copy_from_slice(&self.background[row * 48..(row + 1) * 48]);
        }
        let mut runs = Vec::new();
        for (digit, &row) in window.rows.iter().enumerate() {
            let digit = digit as i64;
            let clip = rect(32 + digit * 12, 196, 44 + digit * 12, 214);
            let (value, offset) = ((row / 9) % 10, row % 9);
            let mut append_digit = |value: i64, y: i64| {
                runs.push(ModernHDTextRun {
                    font: font.clone(),
                    text: value.to_string(),
                    x: clip.min.x as f64,
                    y: (y * 2) as f64,
                    pixels: 20.0,
                    color: modern_hd_native_text_color(palette, self.foreground),
                    clip,
                    ink_top: true,
                    ..Default::default()
                });
            };
            append_digit(value, 99 - offset);
            if offset != 0 {
                append_digit((value + 1) % 10, 108 - offset);
            }
        }
        Some((frame, runs))
    }
}

impl NativeClassUIJob {
    /// Go：`modern_hd_gold_roll.go:117`，`func (job *nativeClassUIJob) timelinePosition() (index int, total time.Duration)`
    pub(crate) fn timeline_position(&self) -> (usize, GoDuration) {
        let mut elapsed = self.elapsed;
        let mut index = self.timeline.len().saturating_sub(1);
        let mut total = GoDuration(0);
        let mut selected = false;
        for (i, step) in self.timeline.iter().enumerate() {
            total.0 += step.duration.0;
            if !selected {
                if elapsed.0 < step.duration.0 {
                    (index, selected) = (i, true);
                } else {
                    elapsed.0 -= step.duration.0;
                }
            }
        }
        (index, total)
    }
}

#[cfg(test)]
#[path = "modern_hd_gold_roll_test.rs"]
mod tests;
