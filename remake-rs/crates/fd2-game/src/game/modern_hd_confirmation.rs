//! Go 來源：`remake/cmd/fd2/modern_hd_confirmation.go`（280 行）。
//!
//! 骨架：Go 檔的 7 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

use super::*;

/// Go：`modern_hd_confirmation.go:18`
pub(crate) static MODERN_HD_CONFIRMATION_INDICES: LazyLock<[i64; 6]> = LazyLock::new(|| [16, 17, 48, 49, 51, 52]);

/// Go：`modern_hd_confirmation.go:20`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct ModernHDConfirmationCell {
    pub(crate) height: i64,
    pub(crate) background: ColorRgba,
    pub(crate) ink: ColorRgba,
    pub(crate) shadow: ColorRgba,
}

/// Go：`modern_hd_confirmation.go:25`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDConfirmation {
    pub(crate) cells: BTreeMap<i64, ModernHDConfirmationCell>,
    pub(crate) labels: BTreeMap<String, [String; 2]>,
    pub(crate) fonts: BTreeMap<String, Font>,
    pub(crate) bounds: BTreeMap<String, [Rectangle; 2]>,
}

/// Go：`modern_hd_confirmation.go:33`，`modernHDConfirmationImageKey`
///
/// Go 的 `cell` 是指標、`images` 存在擁有者上；Rust 的圖層建構是 `&self`，貼圖快取放在 `Game`
/// （[`ModernHDPanelCache`]），所以鍵改成內容：按鈕的原生顏色、語系、選項、位移、字級倍率，加上標籤與字型身分
/// （同一份 TTF 的位址）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModernHDConfirmationImageKey {
    pub(crate) cell: ModernHDConfirmationCell,
    pub(crate) locale: String,
    pub(crate) option: i64,
    pub(crate) pulse: i64,
    pub(crate) scale: u64,
    pub(crate) label: String,
    pub(crate) font: usize,
}

/// Go：`modern_hd_confirmation.go:40`
///
/// #330 第四片為 `ModernHDTextFrame::choices` 補上型別；#330 第六片移植 `appendModernHDConfirmation` 與
/// `drawModernHDConfirmation` 的圖層版（整備與設施的確認按鈕）。`owner` 是產生它的凍結來源（Go 的指標）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDConfirmationPlacement {
    pub(crate) cell: Option<ModernHDConfirmationCell>,
    pub(crate) source_index: i64,
    /// Native 320x200 coordinates.
    pub(crate) rect: Rectangle,
    pub(crate) option: i64,
    pub(crate) pulse: i64,
    pub(crate) owner: Option<Arc<ModernHDConfirmation>>,
    pub(crate) locale: String,
    /// Optional native crop; render the complete cached button first.
    pub(crate) clip: Rectangle,
}

impl ModernHDConfirmation {
    /// Go：`modern_hd_confirmation.go:148`，`func (c *modernHDConfirmation) placements(kind fullRewardPhase, index, choice, pulse int) ([]modernHDConfirmationPlacement, error)`
    ///
    /// 沒有按鈕的相位回空清單（Go 的 `nil, nil`）。`owner`、`locale` 由呼叫端填。#330 第五片起設施的確認轉場用它排按鈕的原生位置。
    pub(crate) fn placements(
        &self,
        kind: FullRewardPhase,
        index: i64,
        choice: i64,
        pulse: i64,
    ) -> Result<Vec<ModernHDConfirmationPlacement>> {
        let (mut spread, mut indices, mut pulse) = (16i64, [48i64, 51], pulse);
        if kind == FULL_REWARD_CHOICE {
            if !(0..=1).contains(&choice) || !(0..=1).contains(&pulse) {
                return Err(GameError::new("modern HD confirmation: invalid selection"));
            }
            indices[choice as usize] += pulse;
        } else if kind == FULL_REWARD_OPENING {
            if index < 6 {
                return Ok(Vec::new());
            }
            if index > 9 {
                return Err(GameError::new("modern HD confirmation: opening index outside source"));
            }
            (spread, indices, pulse) = ((index - 5) * 4, [16, 17], 0);
        } else if kind == FULL_REWARD_CHOICE_CLOSING {
            if !(0..=3).contains(&index) {
                return Err(GameError::new("modern HD confirmation: closing index outside source"));
            }
            (spread, indices, pulse) = (12 - index * 4, [16, 17], 0);
        } else {
            return Ok(Vec::new());
        }
        let mut result = Vec::new();
        for (option, &index) in indices.iter().enumerate() {
            let Some(&cell) = self.cells.get(&index) else {
                return Err(GameError::new("modern HD confirmation: frozen cell unavailable"));
            };
            let x = if option == 1 { 248 + spread } else { 248 - spread };
            let shift = if kind == FULL_REWARD_CHOICE && option as i64 == choice { pulse } else { 0 };
            result.push(ModernHDConfirmationPlacement {
                cell: Some(cell),
                source_index: index,
                rect: rect(x, 168, x + 24, 168 + cell.height),
                option: option as i64,
                pulse: shift,
                ..Default::default()
            });
        }
        Ok(result)
    }
}

/// Go：`modern_hd_confirmation.go:51`，`func freezeModernHDConfirmation(cells []fdother.RawCell, palette color.Palette, font *Font) (*modernHDConfirmation, error)`
pub(crate) fn freeze_modern_hd_confirmation(
    cells: &[fdother::RawCell],
    palette: &ColorPalette,
    font: Option<&mut Font>,
) -> Result<Option<ModernHDConfirmation>> {
    if cells.len() <= 52 || palette.len() != 256 {
        return Err(GameError::new("modern HD confirmation: source unavailable"));
    }
    let mut result = ModernHDConfirmation::default();
    for &index in MODERN_HD_CONFIRMATION_INDICES.iter() {
        let cell = &cells[index as usize];
        let height = if index == 16 || index == 17 { 20 } else { 16 };
        if cell.width != 24 || cell.height != height || cell.pixels.len() as i64 != 24 * height {
            return Err(game_err!("modern HD confirmation: cell{index} shape differs"));
        }
        let color_at = |x: usize, y: usize| -> Result<ColorRgba> {
            let ink = palette[cell.pixels[y * 24 + x] as usize];
            if ink.a != 255 {
                return Err(GameError::new("modern HD confirmation: source color is not opaque"));
            }
            Ok(ColorRgba { r: ink.r, g: ink.g, b: ink.b, a: 255 })
        };
        let art = ModernHDConfirmationCell {
            height,
            background: color_at(3, 3)?,
            ink: color_at(12, 0)?,
            shadow: color_at(12, 1)?,
        };
        result.cells.insert(index, art);
    }
    let font = match font {
        Some(font) if font.sf.is_some() => font,
        _ => return Err(GameError::new("modern HD confirmation: font unavailable")),
    };
    for locale in ["zh-Hant", "zh-Hans", "en", "ja"] {
        let Some(catalog) = load_official_locale(locale)? else {
            return Err(GameError::new("modern HD confirmation: official locale unavailable"));
        };
        // Go：`font.hdFonts[locale]` 優先（#330 第四片起 `load_font_sized` 載入區域字型）。
        let mut f = font.hd_fonts.get(locale).cloned().unwrap_or_else(|| font.clone());
        let Some(sf) = f.sf.clone() else {
            return Err(GameError::new("modern HD confirmation: regional font unavailable"));
        };
        let (face, _) = f.face_for(40);
        let Some(face) = face else {
            return Err(GameError::new("modern HD confirmation: font face unavailable"));
        };
        // face_for 成功代表已注入量測器（見 font.rs）。
        let measure = f.measure.0.clone().expect("face_for 成功時已注入 TextMeasure");
        let mut labels: [String; 2] = Default::default();
        let mut bounds: [Rectangle; 2] = Default::default();
        for (option, key) in ["common.yes", "common.no"].into_iter().enumerate() {
            let label = match catalog.format(key, &[]) {
                Ok(label) if !label.is_empty() => label,
                _ => return Err(game_err!("modern HD confirmation: {locale}/{key} unavailable")),
            };
            if label.chars().any(|r| !measure.has_glyph(&sf, r)) {
                return Err(GameError::new("modern HD confirmation: label glyph unavailable"));
            }
            bounds[option] = measure.bound_string(&face, &label);
            // The smallest native cell is 24x16. Include a one-HD-pixel
            // shadow and the selected six-HD-pixel downward pulse.
            let b = &bounds[option];
            let (left, top) = ((144 - rect_dx(b)) / 2, (96 - rect_dy(b)) / 2);
            let ink = Rectangle {
                min: Point { x: left, y: top },
                max: Point { x: left + rect_dx(b) + 1, y: top + rect_dy(b) + 7 },
            };
            // Go `ink.In(image.Rect(12, 12, 132, 84))`（ink 不會是空矩形）。
            let inside = ink.min.x >= 12 && ink.max.x <= 132 && ink.min.y >= 12 && ink.max.y <= 84;
            if rect_empty(b) || !inside {
                return Err(game_err!("modern HD confirmation: {locale} label exceeds text-safe area"));
            }
            labels[option] = label;
        }
        result.labels.insert(locale.to_string(), labels);
        result.bounds.insert(locale.to_string(), bounds);
        result.fonts.insert(locale.to_string(), f);
    }
    Ok(Some(result))
}

impl ModernHDConfirmationCell {
    /// Go：`modern_hd_confirmation.go:134`，`func (c *modernHDConfirmationCell) patch() *image.RGBA`
    ///
    /// 144 寬、`height * 6` 高：邊框色填滿，內縮 3 後填底色，再補內側下緣與右緣各一條陰影線。
    pub(crate) fn patch(&self) -> Picture {
        let h = self.height * 6;
        let mut canvas = Picture::new_image(144, h);
        canvas.fill(self.ink);
        canvas.sub_image_mut(rect(3, 3, 141, h - 3)).fill(self.background);
        // Thin inner lower/right shadow uses the same native cell's shade.
        for line in [rect(3, h - 4, 141, h - 3), rect(140, 3, 141, h - 3)] {
            canvas.sub_image_mut(line).fill(self.shadow);
        }
        canvas
    }
}

impl ModernHDConfirmation {
    /// Rasterize at the target HD size before composing each button. This retains
    /// native left-then-right occlusion when the opening/closing cells overlap.
    ///
    /// Go：`modern_hd_confirmation.go:178`，`func (c *modernHDConfirmation) buttonImage(p modernHDConfirmationPlacement) *ebiten.Image`
    ///
    /// 簽名改寫：回傳新畫的 [`Picture`]（快取在 [`ModernHDPanelCache`]）；缺語系、字型或標籤回 `None`（Go 會 panic）。
    pub(crate) fn button_picture(&self, p: &ModernHDConfirmationPlacement) -> Option<Picture> {
        let cell = p.cell?;
        let (face, label, at, measure) = self.label_layout(p)?;
        let mut result = cell.patch();
        let target = rect(12, 12, 132, result.height - 12);
        for (layer, ink) in [cell.shadow, cell.ink].into_iter().enumerate() {
            let offset = 1 - layer as i64;
            let mut op = DrawImageOptions::default();
            op.geo_m.translate((at.x + offset) as f64, (at.y + offset) as f64);
            op.color_scale.scale_with_color(ink);
            measure.draw_text_clipped(&face, &mut result, target, &label, &op);
        }
        Some(result)
    }

    /// Go：`modern_hd_confirmation.go:198`，`func (c *modernHDConfirmation) labelLayout(p modernHDConfirmationPlacement) (font.Face, string, image.Point)`
    ///
    /// 從 `int(40 * 字級倍率)` 往下找標籤（連同右下的陰影）放得進文字安全區的最大字級。額外回傳量測器（畫字用）。
    fn label_layout(
        &self,
        p: &ModernHDConfirmationPlacement,
    ) -> Option<(Arc<FontFace>, String, Point, Arc<dyn TextMeasure>)> {
        let mut f = self.fonts.get(&p.locale)?.clone();
        let label = self.labels.get(&p.locale)?.get(usize::try_from(p.option).ok()?)?.clone();
        let measure = f.measure.0.clone()?;
        let height = rect_dy(&p.rect) * 6;
        let safe = rect(12, 12, 132, height - 12);
        let mut size = (40.0 * normalize_font_scale(f.user_scale)) as i64;
        loop {
            let (face, _) = f.face_for(size);
            let face = face?;
            let bounds = measure.bound_string(&face, &label);
            let at = Point {
                x: (144 - rect_dx(&bounds)) / 2 - bounds.min.x,
                y: (height - rect_dy(&bounds)) / 2 + p.pulse * 6 - bounds.min.y,
            };
            let mut ink = rect_add(bounds, at);
            ink.max = Point { x: ink.max.x + 1, y: ink.max.y + 1 }; // The lower-right shadow is also text.
            if rect_in(ink, safe) || size <= 1 {
                return Some((face, label, at, measure));
            }
            size -= 1;
        }
    }

    /// 按鈕貼圖的快取鍵（Go `modernHDConfirmationImageKey`）。
    pub(crate) fn image_key(&self, p: &ModernHDConfirmationPlacement) -> Option<ModernHDConfirmationImageKey> {
        let f = self.fonts.get(&p.locale)?;
        Some(ModernHDConfirmationImageKey {
            cell: p.cell?,
            locale: p.locale.clone(),
            option: p.option,
            pulse: p.pulse,
            scale: normalize_font_scale(f.user_scale).to_bits(),
            label: self.labels.get(&p.locale)?.get(usize::try_from(p.option).ok()?)?.clone(),
            font: f.sf.as_ref().map_or(0, |sf| Arc::as_ptr(sf) as usize),
        })
    }
}

impl Game {
    /// Go：`modern_hd_confirmation.go:146`，`func (g *Game) appendModernHDConfirmation(c *modernHDConfirmation, kind fullRewardPhase, index, choice, pulse int) error`
    ///
    /// 簽名改寫：`c` 是 `Arc`（各個位置共用同一份凍結來源，不複製四個語系字型）。沒有 HD 文字層什麼都不做。
    pub(crate) fn append_modern_hd_confirmation(
        &mut self,
        c: Option<&Arc<ModernHDConfirmation>>,
        kind: FullRewardPhase,
        index: i64,
        choice: i64,
        pulse: i64,
    ) -> Result<()> {
        if self.modern_hd_text.is_none() {
            return Ok(());
        }
        let Some(c) = c else {
            return Err(GameError::new("modern HD confirmation: frozen source unavailable"));
        };
        let placements = c.placements(kind, index, choice, pulse)?;
        let locale = if self.locale_id.is_empty() { "zh-Hant".to_string() } else { self.locale_id.clone() };
        if !c.labels.contains_key(&locale) {
            return Err(GameError::new("modern HD confirmation: unsupported locale"));
        }
        if let Some(text) = self.modern_hd_text.as_mut() {
            for mut p in placements {
                (p.owner, p.locale) = (Some(c.clone()), locale.clone());
                text.choices.push(p);
            }
        }
        Ok(())
    }

    /// Go `drawModernHDConfirmation`（`modern_hd_confirmation.go:222`）的圖層版：每個按鈕貼它完整的快取貼圖（有 `clip` 時
    /// 取與 `clip×6` 的交集），原點是 `rect.Min × 6`。按鈕以目標字級先點陣化，左右按鈕重疊的開收畫格保持原生的先左後右遮蔽。
    pub(crate) fn append_modern_hd_confirmation_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let Some(frame) = self.modern_hd_text.as_ref() else {
            return;
        };
        for button in &frame.choices {
            let owner = button.owner.as_ref().expect("drawModernHDConfirmation：按鈕沒有擁有者");
            let Some(key) = owner.image_key(button) else {
                continue;
            };
            let Some(picture) = self.modern_hd_panel_cache.button(&key, || owner.button_picture(button)) else {
                continue;
            };
            let at = Point { x: button.rect.min.x * 6, y: button.rect.min.y * 6 };
            let on_screen = rect(at.x, at.y, at.x + picture.width, at.y + picture.height);
            let (mut visible, mut source) = (on_screen, None);
            if !rect_empty(&button.clip) {
                visible = rect_intersect(on_screen, rect_mul(button.clip, 6));
                if rect_empty(&visible) {
                    continue;
                }
                source = Some(rect(
                    visible.min.x - on_screen.min.x,
                    visible.min.y - on_screen.min.y,
                    visible.max.x - on_screen.min.x,
                    visible.max.y - on_screen.min.y,
                ));
            }
            layers.push(WindowLayer {
                image: picture,
                source,
                rect: rect(visible.min.x / 3, visible.min.y / 3, visible.max.x / 3, visible.max.y / 3),
                band: WindowLayerBand::BelowPortrait,
                brightness,
            });
        }
    }
}
