//! Go 來源：`remake/cmd/fd2/modern_hd_shop_digits.go`（84 行）。
//!
//! 骨架：Go 檔的 3 個函式中產生 3 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

use super::*;

impl Game {
    /// Only the verified decimal banks are replaced. Overflow and other pictorial
    /// markers keep their source sprites. These copies exist for one Draw only.
    ///
    /// Go：`modern_hd_shop_digits.go:13`，`func (g *Game) beginModernHDShopDigits() func()`
    ///
    /// 就地換掉共用十進位字模與商店物品面板的數字圖格，回傳的收尾換回原本（Go 的 `defer` 呼叫端在 `drawNativeShop`）。
    pub(crate) fn begin_modern_hd_shop_digits(&mut self) -> Option<Box<dyn FnMut(&mut Game) + Send>> {
        if !self.modern_hd_shop_text() || self.native_class_ui.is_none() || self.native_shop_ui.is_none() {
            return Some(Box::new(|_: &mut Game| {}));
        }
        let old_digits = self.native_class_ui.as_ref().unwrap().digits.clone();
        let old_frames = self.native_shop_ui.as_ref().unwrap().item_assets.frames.clone();
        let digits: Vec<fdother::Frame> = old_digits
            .iter()
            .enumerate()
            .map(|(digit, frame)| self.modern_hd_decimal_sprite(frame, digit as i64))
            .collect();
        self.native_class_ui.as_mut().unwrap().digits = digits;
        let frames = old_frames.as_ref().map(|frames| self.modern_hd_decimal_frames(frames));
        self.native_shop_ui.as_mut().unwrap().item_assets.frames = frames;
        Some(Box::new(move |g: &mut Game| {
            if let Some(ui) = g.native_class_ui.as_mut() {
                ui.digits = old_digits.clone();
            }
            if let Some(shop) = g.native_shop_ui.as_mut() {
                shop.item_assets.frames = old_frames.clone();
            }
        }))
    }

    /// Go：`modern_hd_shop_digits.go:28`，`func (g *Game) modernHDDecimalFrames(source map[int]fdother.Frame) map[int]fdother.Frame`
    pub(crate) fn modern_hd_decimal_frames(
        &mut self,
        source: &BTreeMap<i64, fdother::Frame>,
    ) -> BTreeMap<i64, fdother::Frame> {
        let mut frames = source.clone();
        for base in [31i64, 42, 119] {
            for digit in 0..10 {
                if let Some(frame) = frames.get(&(base + digit)).cloned() {
                    let sprite = self.modern_hd_decimal_sprite(&frame, digit);
                    frames.insert(base + digit, sprite);
                }
            }
        }
        frames
    }

    /// Go：`modern_hd_shop_digits.go:43`，`func (g *Game) modernHDDecimalSprite(source fdother.Frame, digit int) fdother.Frame`
    ///
    /// 佔位字模的回呼在原生合成器寫入該格時被呼叫，把「這個位置畫這個數字」記進字型當下的 `indexedHD`
    /// （先刪掉同一個 `clip` 的舊數字）。Go 在回呼被呼叫時才讀 `g.font.indexedHD`；Rust 在建立佔位字模時取走擷取把手
    /// （所有呼叫端都是先設好 `indexedHD` 才建立佔位字模，見各呼叫端的順序），沒有擷取時回呼不做事。
    pub(crate) fn modern_hd_decimal_sprite(&mut self, source: &fdother::Frame, digit: i64) -> fdother::Frame {
        // Production separated frames have an explicit binary mask. An unverified
        // or archive-only representation retains its ordinary sprite renderer.
        if source.indexed.len() as i64 != source.width.wrapping_mul(source.height)
            || source.mask.len() != source.indexed.len()
        {
            return source.clone();
        }
        // Go 直接解參考 `g.nativeClassUI`。
        let palette = &self.native_class_ui.as_ref().expect("modernHDDecimalSprite: nativeClassUI is nil").palette;
        let mut best: i64 = -1;
        let mut foreground = 0u8;
        for (i, &index) in source.indexed.iter().enumerate() {
            if source.mask[i] != 255 {
                continue;
            }
            let c = native_palette_color(palette, index, ColorRgba::default());
            let brightness = c.r as i64 + c.g as i64 + c.b as i64;
            if brightness > best {
                foreground = index;
                best = brightness;
            }
        }
        if best < 0 {
            return source.clone();
        }
        let capture = self.font.as_ref().and_then(|f| f.indexed_hd.clone());
        let font = self.modern_hd_run_font();
        let (width, height) = (source.width, source.height);
        let paint = move |x: i64, y: i64| {
            let Some(capture) = capture.as_ref() else {
                return;
            };
            let clip = rect(x * 2, y * 2, (x + width) * 2, (y + height) * 2);
            let mut cap = capture.lock();
            cap.runs.retain(|run| !run.ink_top || run.clip != clip);
            let color = modern_hd_native_text_color(&cap.palette, foreground);
            cap.runs.push(ModernHDTextRun {
                font: font.clone(),
                text: digit.to_string(),
                x: (x * 2) as f64,
                y: (y * 2) as f64,
                pixels: 20.0,
                color,
                clip,
                ink_top: true,
                ..Default::default()
            });
        };
        match source.text_placeholder(paint) {
            Ok(placeholder) => placeholder,
            Err(_) => source.clone(),
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_shop_digits_test.rs"]
mod tests;
