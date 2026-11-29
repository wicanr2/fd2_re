//! Go 來源：`remake/cmd/fd2/modern_hd_story_text.go`（91 行）。
//!
//! #331 第二片：故事對白的 HD 文字層。HD 介面（`modernHDText` 存在）時，原生對白視窗內的逐字像素改由 TTF 文字列
//! 取代，頭像、箭頭、外框與視窗以外的像素維持實際畫格。

use super::*;

impl Game {
    /// Replaces only the existing native text window. Portrait, arrow, frame and
    /// outside pixels remain from the actual frame selected by the game clock.
    ///
    /// Go：`modern_hd_story_text.go:13`，`func (g *Game) modernHDStoryTextFrame(frame []byte, progress int) ([]byte, []modernHDTextRun)`
    ///
    /// 簽名改寫：收擁有的畫格（Go 在沒有 HD 文字層時原樣回傳同一個切片）；Go 在 `dlgPage` 超出頁數時索引越界
    /// panic，Rust 失敗即關閉，回傳原畫格與空文字列；視窗超出 320×200 時同樣回傳原畫格（Go 切片越界 panic）。
    pub(crate) fn modern_hd_story_text_frame(&self, frame: Vec<u8>, progress: i64) -> (Vec<u8>, Vec<ModernHDTextRun>) {
        let (Some(_), Some(font), Some(layout), Some(ui)) = (
            self.modern_hd_text.as_ref(),
            self.font.as_ref(),
            self.native_dialogue_layout.as_ref(),
            self.native_class_ui.as_ref(),
        ) else {
            return (frame, Vec::new());
        };
        if self.native_dialogue_portraits.is_empty() || frame.len() != 320 * 200 {
            return (frame, Vec::new());
        }
        let Ok((x, y, width, step, rows)) = campaign::native_story_dialogue_text_geometry(&layout.control) else {
            return (frame, Vec::new());
        };
        let Ok(base) = campaign::compose_native_story_dialogue_base_frame(
            &self.native_map_vga,
            &ui.dialogue,
            &self.native_dialogue_portraits[0],
            layout,
        ) else {
            return (frame, Vec::new());
        };
        let screen = rect(0, 0, 320, 200);
        let mut window = rect_intersect(rect(x - 1, y, x + width, y + 72), screen);
        let traditional = self.locale_id == "zh-Hant" || self.locale_id.is_empty();
        let mut glyphs: Vec<campaign::NativeStoryVisibleGlyph> = Vec::new();
        if traditional {
            match campaign::native_story_dialogue_visible_glyphs(layout, self.dlg_page, progress) {
                Ok(visible) => glyphs = visible,
                Err(_) => return (frame, Vec::new()),
            }
        } else {
            let Some(page) = usize::try_from(self.dlg_page).ok().and_then(|page| layout.pages.get(page)) else {
                return (frame, Vec::new());
            };
            let mut remaining = progress;
            for (row, line) in page.iter().enumerate() {
                let runes: Vec<char> = line.chars().collect();
                let n = (runes.len() as i64).min(remaining);
                if n > 0 {
                    glyphs.push(campaign::NativeStoryVisibleGlyph {
                        token: runes[..n as usize].iter().collect(),
                        x,
                        y: y + row as i64 * step,
                        glyph_id: 0,
                    });
                }
                remaining -= n;
                if remaining <= 0 {
                    break;
                }
            }
            window.max.y = y + step * rows;
        }
        if window.min.x < 0 || window.max.x > 320 || window.min.y < 0 || window.max.y > 200 {
            return (frame, Vec::new());
        }
        let mut result = frame.clone();
        for py in window.min.y..window.max.y {
            let (from, to) = ((py * 320 + window.min.x) as usize, (py * 320 + window.max.x) as usize);
            result[from..to].copy_from_slice(&base[from..to]);
        }
        let clip = rect(window.min.x * 2, window.min.y * 2, window.max.x * 2, window.max.y * 2);
        let run_font = self.modern_hd_run_font();
        let mut runs = Vec::new();
        for glyph in &glyphs {
            let mut known = font
                .sf
                .as_ref()
                .zip(font.measure.0.as_ref())
                .is_some_and(|(sf, measure)| glyph.token.chars().all(|r| measure.has_glyph(sf, r)));
            if traditional && glyph.token.chars().count() != 1 {
                known = false;
            }
            if traditional
                && glyph.glyph_id >= 0
                && self.native_battle_glyphs.get(&glyph.token).is_none_or(|&canonical| canonical != glyph.glyph_id)
            {
                known = false;
            }
            if !known {
                // Explicit fallback for original custom glyph tokens; no guessed Unicode.
                let r = rect_intersect(rect(glyph.x - 1, glyph.y, glyph.x + 16, glyph.y + 17), window);
                for py in r.min.y..r.max.y {
                    let (from, to) = ((py * 320 + r.min.x) as usize, (py * 320 + r.max.x) as usize);
                    result[from..to].copy_from_slice(&frame[from..to]);
                }
                continue;
            }
            for (offset, index) in [(1i64, 0x4cu8), (0, 0xcd)] {
                runs.push(ModernHDTextRun {
                    font: run_font.clone(),
                    text: glyph.token.clone(),
                    x: (glyph.x * 2) as f64 + offset as f64 / 3.0,
                    y: (glyph.y * 2) as f64 + offset as f64 / 3.0,
                    pixels: 28.0,
                    color: modern_hd_native_text_color(&ui.palette, index),
                    clip,
                    ..Default::default()
                });
            }
        }
        (result, runs)
    }
}

#[cfg(test)]
#[path = "modern_hd_story_text_test.rs"]
mod tests;
