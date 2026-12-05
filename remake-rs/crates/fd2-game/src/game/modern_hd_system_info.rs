//! Go 來源：`remake/cmd/fd2/modern_hd_system_info.go`（350 行）。
//!
//! #331 第二片：戰場資訊（0x1B41D）的 HD 介面。HD 介面（`interface_mode = HD`）時，四塊面板在 1920×1200 的圖上以 CPU
//! 重畫（斜角外框、TTF 文字、章節與回合等數字），原生 320×200 畫格不畫，只在開收動畫每一格的複製區域放上對應的子範圍
//! （`window_layers` 的系統資訊圖層，Go `drawModernHDSystemInfo`）。
//!
//! 刻意不照 Go（使用者 2026-11-15 定案，KNOWN_DIFFERENCES `system-info-locale-hd-overlay`）：Go 在非繁中語系不管 F2／
//! F11 都強制走這個 HD 合成（`prepareNativeSystemInfoUI` 與 `drawNativeSystemInfoUI` 的 `localeID != "zh-Hant"` 分支）。
//! Rust 只在 HD 介面時走；`nativeChrome`（沿用原生外框像素）保留在合成函式裡，HD 介面開著時恆為 false。
//!
//! 偏離 Go 的地方：
//! - `font`（Go 的 `*Font` 指標）以字型身分（TTF 的位址、基準尺寸、字級倍率）代替；字級倍率改變時重畫，Go 只比指標。
//! - `gpu`（Go 的 `*ebiten.Image`）不存；`picture` 是共用的 `Arc<Picture>`，外殼依位址決定要不要重傳貼圖。
//! - Go `prepareModernHDSystemInfo` 複製 `s.hd` 後才修改，成功才存回；Rust 取走 `s.hd` 就地修改，失敗時存回已修改的
//!   版本（`picture` 已清空、下一幀重試），畫面都不會輸出。

use std::collections::HashMap;

use sha2::{Digest, Sha256};

use super::*;

/// Go：`modern_hd_system_info.go:19`
pub(crate) const MODERN_SYSTEM_INFO_RECTS: [(i64, i64, i64, i64); 4] =
    [(109, 19, 211, 36), (75, 37, 245, 154), (75, 155, 245, 171), (129, 172, 192, 187)];

/// Go：`modern_hd_system_info.go:24`
pub(crate) const MODERN_SYSTEM_INFO_SOURCE_SHA: [&str; 4] = [
    "e40a03784b4273c5b360cc3a7219b6ce3db550ecada04956efdef1d8a516012d",
    "10fdacd294882d462979f14e70ffebd2442060c8fd23afac0fdd9dcf603551e2",
    "31b768b39e431d680879c9e07cbafc4261fa2d2d7fa877042e60c6de19c2c781",
    "81ee2b6c9b21b40f905ab609c2ba19564195d6eaafba8e0f3e9c72ef9d1a5fd2",
];

/// 字型身分（Go 比 `*Font` 指標）：TTF 的位址、基準尺寸與字級倍率的位元。
pub(crate) type SystemInfoFontId = (usize, u64, u64);

/// Go：`modern_hd_system_info.go:33`
///
/// 簽名改寫：固定長度 256 的陣列以 `Vec` 存（`Default` 的限制）；`font` 是字型身分；沒有 `gpu`。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDSystemInfo {
    pub(crate) input: campaign::NativeSystemInfoInput,
    pub(crate) lines: [Vec<String>; 2],
    pub(crate) captions: [String; 8],
    pub(crate) native_chrome: bool,
    pub(crate) panels: [Vec<u8>; 4],
    pub(crate) used_native: Vec<bool>,
    pub(crate) native_palette: Vec<ColorRgba>,
    /// background, outer, light, dark, captions, text, shadow, numbers, gold, inner
    pub(crate) colours: [u8; 10],
    pub(crate) font: Option<SystemInfoFontId>,
    pub(crate) palette: [ColorRgba; 10],
    pub(crate) picture: Option<Arc<Picture>>,
    pub(crate) digest: [u8; 32],
}

/// Go：`modern_hd_system_info.go:49`，`func modernSystemInfoLines(words []uint16, glyphs map[string]int) ([]string, error)`
pub(crate) fn modern_system_info_lines(words: &[u16], glyphs: &BTreeMap<String, i64>) -> Result<Vec<String>> {
    let mut reverse: HashMap<i64, &str> = HashMap::new();
    for (text, &index) in glyphs {
        if text.chars().count() == 1 {
            if let Some(prior) = reverse.get(&index)
                && *prior != text.as_str()
            {
                return Err(game_err!("modern HD system info: ambiguous glyph"));
            }
            reverse.insert(index, text);
        }
    }
    let mut rows = vec![String::new()];
    let mut column = 0;
    for &word in words {
        if word == 0xfffe {
            rows.push(String::new());
            column = 0;
            continue;
        }
        let text = reverse.get(&i64::from(word)).copied();
        let Some(text) = text.filter(|_| word < fdtxt::CONTROL_MIN) else {
            return Err(game_err!("modern HD system info: unmapped glyph {:#x}", word));
        };
        if column >= 12 {
            rows.push(String::new());
            column = 0;
        }
        rows.last_mut().unwrap().push_str(text);
        column += 1;
    }
    if rows.len() > 2 {
        return Err(game_err!("modern HD system info: more than two original rows"));
    }
    if rows.iter().any(|row| row.trim().is_empty()) {
        return Err(game_err!("modern HD system info: empty original row"));
    }
    Ok(rows)
}

/// Go：`modern_hd_system_info.go:89`，`func freezeModernHDSystemInfo(assets *campaign.NativeSystemInfoAssets, in campaign.NativeSystemInfoInput, glyphs map[string]int) (*modernHDSystemInfo, error)`
pub(crate) fn freeze_modern_hd_system_info(
    assets: Option<&campaign::NativeSystemInfoAssets>,
    input: &campaign::NativeSystemInfoInput,
    glyphs: &BTreeMap<String, i64>,
) -> Result<ModernHDSystemInfo> {
    let Some(assets) = assets.filter(|_| input.raw_chapter < 30 && input.currency <= 99_999_999) else {
        return Err(game_err!("modern HD system info: native assets absent"));
    };
    if input.raw_camp_counts.iter().any(|count| !(0..=99).contains(count)) {
        return Err(game_err!("modern HD system info: camp count out of range"));
    }
    let mut p = ModernHDSystemInfo { input: input.clone(), used_native: vec![false; 256], ..Default::default() };
    for (i, frame) in assets.panels.iter().enumerate() {
        let (x0, y0, x1, y1) = MODERN_SYSTEM_INFO_RECTS[i];
        let (w, h) = (x1 - x0, y1 - y0);
        if frame.width != w || frame.height != h {
            return Err(game_err!("modern HD system info: panel shape differs"));
        }
        let mut pixels = vec![0u8; (w * h) as usize];
        frame.blit_at(&mut pixels, w, 0, -1)?;
        if sha256_hex(&pixels) != MODERN_SYSTEM_INFO_SOURCE_SHA[i] {
            return Err(game_err!("modern HD system info: native panel pixels differ"));
        }
        for &index in &pixels {
            p.used_native[index as usize] = true;
        }
        if i == 0 {
            // Baked captions use 169/173/177 for their bright face; 76 is
            // the dark shadow. The native PNG seal above pins this source.
            let w = w as usize;
            p.colours = [
                pixels[5 * w + 35],
                pixels[1],
                pixels[2 * w + 2],
                pixels[w],
                169,
                0xcd,
                0x4c,
                16,
                169,
                pixels[3 * w + 3],
            ];
        }
        p.panels[i] = pixels;
    }
    for i in 0..2 {
        p.input.lines[i] = input.lines[i].clone();
        p.lines[i] = modern_system_info_lines(&input.lines[i], glyphs)?;
    }
    Ok(p)
}

/// 字型身分（TTF 的位址、基準尺寸與字級倍率）。沒有 TTF 的字型沒有身分。
pub(crate) fn system_info_font_id(f: &Font) -> Option<SystemInfoFontId> {
    f.sf.as_ref().map(|sf| (Arc::as_ptr(sf) as usize, f.base.to_bits(), f.user_scale.to_bits()))
}

impl ModernHDSystemInfo {
    /// Go：`modern_hd_system_info.go:132`，`func (p *modernHDSystemInfo) compose(f *Font, palette color.Palette) error`
    ///
    /// 把四塊面板畫成 1920×1200 的圖（每個原生像素 6×6）。來源色、字型與調色盤都沒變就沿用上一張。
    pub(crate) fn compose(&mut self, f: Option<&mut Font>, palette: &ColorPalette) -> Result<()> {
        let Some(f) = f.filter(|f| f.sf.is_some() && palette.len() == 256) else {
            return Err(game_err!("modern HD system info: font or palette absent"));
        };
        let opaque = |raw: u8, translucent: &str| -> Result<ColorRgba> {
            let c = palette[raw as usize];
            if c.a != 255 {
                return Err(game_err!("{}", translucent));
            }
            Ok(ColorRgba { r: c.r, g: c.g, b: c.b, a: 255 })
        };
        let mut colours = [ColorRgba::default(); 10];
        for (i, &raw) in self.colours.iter().enumerate() {
            colours[i] = opaque(raw, "modern HD system info: source colour is translucent")?;
        }
        let mut native_colours = vec![ColorRgba::default(); 256];
        if self.native_chrome {
            for (index, slot) in native_colours.iter_mut().enumerate() {
                if self.used_native.get(index).copied().unwrap_or(false) {
                    *slot = opaque(index as u8, "system info locale: native colour translucent")?;
                }
            }
        }
        let font_id = system_info_font_id(f);
        if self.picture.is_some()
            && self.font == font_id
            && self.palette == colours
            && self.native_palette == native_colours
        {
            return Ok(());
        }
        let mut picture = Picture::new_image(1920, 1200);
        for &(x0, y0, x1, y1) in &MODERN_SYSTEM_INFO_RECTS {
            let r = rect(x0 * 6, y0 * 6, x1 * 6, y1 * 6);
            picture.sub_image_mut(r).fill(colours[0]);
            // The source's three-tone bevel is drawn at three physical pixels.
            for (inset, c) in [colours[1], colours[3], colours[2]].into_iter().enumerate() {
                let n = inset as i64 * 3;
                let x = rect(r.min.x + n, r.min.y + n, r.max.x - n, r.max.y - n);
                picture.sub_image_mut(rect(x.min.x, x.min.y, x.max.x, x.min.y + 3)).fill(c);
                picture.sub_image_mut(rect(x.min.x, x.max.y - 3, x.max.x, x.max.y)).fill(c);
                picture.sub_image_mut(rect(x.min.x, x.min.y, x.min.x + 3, x.max.y)).fill(c);
                picture.sub_image_mut(rect(x.max.x - 3, x.min.y, x.max.x, x.max.y)).fill(c);
            }
        }
        if self.native_chrome {
            for (i, &(x0, y0, x1, y1)) in MODERN_SYSTEM_INFO_RECTS.iter().enumerate() {
                let w = x1 - x0;
                for y in 0..y1 - y0 {
                    for x in 0..w {
                        let index = self.panels[i][(y * w + x) as usize];
                        picture
                            .sub_image_mut(rect((x0 + x) * 6, (y0 + y) * 6, (x0 + x + 1) * 6, (y0 + y + 1) * 6))
                            .fill(native_colours[index as usize]);
                    }
                }
                let inner = rect((x0 + 3) * 6, (y0 + 3) * 6, (x1 - 3) * 6, (y1 - 3) * 6);
                picture.sub_image_mut(inner).fill(colours[0]);
            }
        }
        let (sf, measure) = (f.sf.clone(), f.measure.0.clone());
        let mut ink = |value: &str, area: (i64, i64, i64, i64), maximum: i64, colour: usize| -> Result<()> {
            for ch in value.chars() {
                if !sf.as_ref().zip(measure.as_ref()).is_some_and(|(sf, measure)| measure.has_glyph(sf, ch)) {
                    return Err(game_err!("modern HD system info: font lacks {:?}", ch));
                }
            }
            let mut target = rect(area.0 * 6, area.1 * 6, area.2 * 6, area.3 * 6);
            if colour == 5 {
                target.max = Point { x: target.max.x - 1, y: target.max.y - 1 };
                let shifted = rect(target.min.x + 1, target.min.y + 1, target.max.x + 1, target.max.y + 1);
                paint_modern_battle_panel_ink(&mut picture, f, value, shifted, maximum, colours[6])?;
            }
            paint_modern_battle_panel_ink(&mut picture, f, value, target, maximum, colours[colour])
        };
        let labels: [(&str, (i64, i64, i64, i64), i64); 8] = [
            ("MAP·", (113, 24, 142, 32), 48),
            ("TURN·", (163, 24, 188, 32), 48),
            ("ENEMY·", (79, 159, 120, 167), 48),
            ("FRIEND·", (139, 159, 182, 167), 48),
            ("NPC·", (204, 159, 228, 167), 48),
            ("$", (133, 176, 139, 184), 48),
            ("·勝利條件·", (119, 41, 202, 58), 84),
            ("·失敗條件·", (119, 96, 202, 113), 84),
        ];
        let has_captions = self.captions != <[String; 8]>::default();
        for (i, (text, area, size)) in labels.into_iter().enumerate() {
            let text = if has_captions { self.captions[i].as_str() } else { text };
            ink(text, area, size, 4)?;
        }
        let input = &self.input;
        let values: [(i64, usize, i64, i64, usize); 6] = [
            (i64::from(input.raw_chapter) + 1, 2, 143, 24, 7),
            (i64::from(input.raw_round), 3, 188, 24, 7),
            (i64::from(input.currency), 8, 140, 176, 8),
            (input.raw_camp_counts[0], 2, 120, 159, 7),
            (input.raw_camp_counts[2], 2, 182, 159, 7),
            (input.raw_camp_counts[1], 2, 228, 159, 7),
        ];
        for (value, width, x, y, colour) in values {
            ink(&format!("{value:0width$}"), (x, y, x + 6 * width as i64, y + 8), 48, colour)?;
        }
        for (i, rows) in self.lines.iter().enumerate() {
            for (row, text) in rows.iter().enumerate() {
                let y = 61 + i as i64 * 55 + row as i64 * 19;
                ink(text, (80, y, 240, y + 16), 84, 5)?;
            }
        }
        self.digest = Sha256::digest(picture.read_pixels()).into();
        self.picture = Some(Arc::new(picture));
        self.font = font_id;
        self.palette = colours;
        self.native_palette = native_colours;
        Ok(())
    }
}

impl Game {
    /// Go：`modern_hd_system_info.go:257`，`func (g *Game) prepareModernHDSystemInfo(s *nativeSystemInfoUIState) error`
    ///
    /// 簽名改寫：`s` 由呼叫端先從 `native_system_info_ui` 取出（合成要同時可變借用字型）。
    pub(crate) fn prepare_modern_hd_system_info(&mut self, s: &mut NativeSystemInfoUIState) -> Result<()> {
        let mut p = match s.hd.take() {
            Some(p) => p,
            None => freeze_modern_hd_system_info(
                self.native_system_info_assets.as_ref(),
                &s.input,
                &self.native_battle_glyphs,
            )?,
        };
        let result = self.compose_modern_hd_system_info(&mut p, s.text_index, &s.palette);
        s.hd = Some(p);
        result
    }

    /// `prepareModernHDSystemInfo` 在凍結之後的部分：語系文字、外框來源與合成。
    fn compose_modern_hd_system_info(
        &mut self,
        p: &mut ModernHDSystemInfo,
        text_index: i64,
        palette: &ColorPalette,
    ) -> Result<()> {
        if !self.locale_id.is_empty() {
            self.localize_system_info(p, text_index, self.locale_catalog.as_ref())?;
        }
        let native_chrome = !self.modern_hd_interface_enabled();
        if p.native_chrome != native_chrome {
            p.native_chrome = native_chrome;
            p.picture = None;
        }
        let locale = self.locale_id.clone();
        let font = self.font.as_mut().map(|font| {
            if font.hd_fonts.contains_key(&locale) { font.hd_fonts.get_mut(&locale).unwrap() } else { font }
        });
        p.compose(font, palette)
    }

    /// Go：`modern_hd_system_info.go:290`，`func (g *Game) stageModernHDSystemInfo(set *modernStoryPortraitSet) (func(), error)`
    ///
    /// 換主題時預先備好戰場資訊的 HD 圖。Rust 的主題發布不另設發布步驟（`interface_mode` 目前固定原版，介面切換在
    /// #331、#332 完成後接線）：成功時回傳備好的狀態，由呼叫端存回。
    pub(crate) fn stage_modern_hd_system_info(&mut self, has_hd_art: bool) -> Result<Option<ModernHDSystemInfo>> {
        if !has_hd_art || self.native_system_info_ui.is_none() {
            return Ok(None);
        }
        let mut candidate = self.native_system_info_ui.take().unwrap();
        let kept = candidate.hd.take();
        let result = self.prepare_modern_hd_system_info(&mut candidate);
        let prepared = candidate.hd.take();
        candidate.hd = kept;
        self.native_system_info_ui = Some(candidate);
        result.map(|()| prepared)
    }

    /// Go：`modern_hd_system_info.go:303`，`func (g *Game) drawModernHDSystemInfoUI(screen *ebiten.Image, s *nativeSystemInfoUIState) bool`
    ///
    /// HD 介面時清掉開收動畫這一格的複製區域（原生畫格不畫），HD 圖由 `window_layers` 的系統資訊圖層貼上。
    /// 回傳 true 表示已處理（含失敗：訊息存在 `load_err`，不輸出畫面）。
    pub(crate) fn draw_modern_hd_system_info_ui(&mut self, screen: &mut Picture) -> bool {
        if !self.modern_hd_interface_enabled() {
            return false;
        }
        let Some(mut s) = self.native_system_info_ui.take() else {
            return false;
        };
        let prepared = self.prepare_modern_hd_system_info(&mut s);
        let regions = match prepared {
            Ok(()) => fdother::native_system_info_regions(&s.phase, s.frame).map_err(GameError::from),
            Err(err) => Err(err),
        };
        let regions = match regions {
            Ok(regions) => regions,
            Err(err) => {
                self.load_err = err.message().to_string();
                self.native_system_info_ui = Some(s);
                return true;
            }
        };
        for region in &regions {
            let r = region.source;
            let (dx, dy) = region.destination;
            let cleared = rect(dx * 2, dy * 2, (dx + r.dx()) * 2, (dy + r.dy()) * 2);
            screen.sub_image_mut(cleared).clear();
            self.clear_modern_hd_text_region(cleared);
        }
        s.hd_presented = true;
        s.drawn = true;
        self.native_system_info_ui = Some(s);
        true
    }

    /// Go `drawModernHDSystemInfo`（`modern_hd_system_info.go:326`）的圖層版：HD 圖的每個複製區域（來源範圍乘 6）貼到
    /// 目的位置乘 2 的邏輯矩形。Go 以最近鄰濾鏡縮 1/3；外殼的圖層一律線性濾鏡（比例剛好 1/3，其他視窗比例比 Go 柔和）。
    pub(crate) fn append_modern_hd_system_info_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let Some(s) = self.native_system_info_ui.as_ref() else {
            return;
        };
        if !s.hd_presented || !self.modern_hd_interface_enabled() {
            return;
        }
        let Some(image) = s.hd.as_ref().and_then(|hd| hd.picture.clone()) else {
            return;
        };
        let Ok(regions) = fdother::native_system_info_regions(&s.phase, s.frame) else {
            return;
        };
        for region in regions {
            let r = region.source;
            let (dx, dy) = region.destination;
            layers.push(WindowLayer {
                image: image.clone(),
                source: Some(rect(r.min_x * 6, r.min_y * 6, r.max_x * 6, r.max_y * 6)),
                rect: rect(dx * 2, dy * 2, (dx + r.dx()) * 2, (dy + r.dy()) * 2),
                band: WindowLayerBand::BelowPortrait,
                brightness,
            });
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_system_info_test.rs"]
mod tests;
