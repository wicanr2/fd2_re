//! Go 來源：`remake/cmd/fd2/modern_hd_map_hud.go`（97 行）。
//!
//! #332 第一片：HD 地圖的 HUD 單位圖。原版 HUD 把單位圖放在地形與攻防數值之上、血量之下；24×24 的面板內部不透明，
//! 所以整塊補丁也能在指令環開著時還原「HUD 蓋在環上」的順序，不會累積半透明邊緣。兩個函式全部移植：
//! `Game::prepare_modern_hd_map_hud_unit`、`clear_modern_hd_hud_unit_pixels`。

use super::*;

/// Go：`modern_hd_map_hud.go:15`，`modernHDMapHUDUnit`。`base`、`above` 是 24×24 的補丁。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDMapHUDUnit {
    pub(crate) unit: ModernHDMapUnitDraw,
    pub(crate) base: Option<Arc<Picture>>,
    pub(crate) above: Option<Arc<Picture>>,
}

impl Game {
    /// Go：`modern_hd_map_hud.go:20`，`func (g *Game) prepareModernHDMapHUDUnit(in indexedmap.NativeFrameInput, palette color.Palette) (*modernHDMapHUDUnit, error)`
    ///
    /// 簽名改寫：多一個 `theme`（Go 的呼叫端用 `view := *g; view.modernStoryPortraits = set` 換上候選主題，Rust 的準備函式
    /// 是 `&self`，改成明確傳入）。
    pub(crate) fn prepare_modern_hd_map_hud_unit(
        &self,
        input: &indexedmap::NativeFrameInput<'_>,
        palette: &[ColorRgba],
        theme: Option<&ModernStoryPortraitSet>,
    ) -> Result<Option<ModernHDMapHUDUnit>> {
        let hud = &input.hud;
        let Some(u) = hud.optional_unit.filter(|_| hud.display_gate_a && hud.display_gate_b) else {
            return Ok(None);
        };
        let (Some(units), Some(cache)) = (input.hud_units, input.hud_cache) else {
            return Err(game_err!("modern HD HUD: native unit source absent"));
        };
        fdicon::native_map_hud_unit_frame_index(u.selector_slot, u.raw_state)?;
        let cycle = if u.raw_state == 3 { 1 } else { u.raw_state };
        units.sprite_for_native_slot(cache, u.selector_slot, 0, cycle)?;
        let group = cache.key_for_slot(u.selector_slot)?;
        if !fdicon::native_source_group_has_pixels(group) {
            return Ok(None);
        }
        let Some(theme) = theme else {
            return Err(game_err!("modern HD HUD: theme absent"));
        };
        let selected =
            theme.map_sprites_hd.get(&group).and_then(|frames| frames.get(cycle as usize)).and_then(Option::as_ref);
        if selected.is_none_or(|picture| (picture.width, picture.height) != (144, 144)) {
            return Err(game_err!("modern HD HUD: selected HD unit source absent or wrong size"));
        }
        let layout = fdicon::native_map_hud_layout_for(hud.anchor_x, fdicon::NATIVE_MAP_STRIDE)?;
        let base_input = indexedmap::NativeMapHUDInput { optional_unit: None, ..*hud };
        let size = (fdicon::NATIVE_MAP_STRIDE * 200) as usize;
        let base = overwrite_layer(size, palette, |dst| {
            indexedmap::blit_native_map_hud(
                &input.frames,
                input.hud_terrain,
                Some(units),
                Some(cache),
                dst,
                &base_input,
            )?;
            Ok(())
        })?;
        let above = overwrite_layer(size, palette, |dst| {
            indexedmap::blit_native_map_hud_hp(&input.frames, dst, hud.anchor_x, u.current, u.maximum)?;
            Ok(())
        })?;
        let (mut base_patch, mut above_patch) = (Picture::new_image(24, 24), Picture::new_image(24, 24));
        for y in 0..24usize {
            for x in 0..24usize {
                let at = layout.unit as usize + y * fdicon::NATIVE_MAP_STRIDE as usize + x;
                if base[at][3] != 255 {
                    return Err(game_err!("modern HD HUD: native panel icon interior is not opaque"));
                }
                base_patch.pixels_mut()[(y * 24 + x) * 4..(y * 24 + x) * 4 + 4].copy_from_slice(&base[at]);
                above_patch.pixels_mut()[(y * 24 + x) * 4..(y * 24 + x) * 4 + 4].copy_from_slice(&above[at]);
            }
        }
        let (x, y) = (layout.unit % fdicon::NATIVE_MAP_STRIDE + 4, layout.unit / fdicon::NATIVE_MAP_STRIDE + 4);
        Ok(Some(ModernHDMapHUDUnit {
            unit: ModernHDMapUnitDraw {
                group,
                frame: cycle,
                rect: rect(x * 6, y * 6, (x + 24) * 6, (y + 24) * 6),
                work_offset: 0,
                palette_band: false,
                colour_image: None,
            },
            base: Some(Arc::new(base_patch)),
            above: Some(Arc::new(above_patch)),
        }))
    }
}

impl Game {
    /// `prepareModernHDMapFrameStageLayout` 在非走行幀（`!step`）準備 HUD 的那一段（Go `modern_hd_map_runtime.go:310..:331`）：
    /// 單位補丁、HD 介面時的面板；列震動（`row >= 0`）把兩者上移 `row` 個原生像素；補丁與面板蓋住的介面像素清成透明。
    /// Rust 的 `prepare_modern_hd_map_frame` 沒有 `Game`，HUD 在它之後由這裡補上。
    pub(crate) fn apply_modern_hd_map_hud(
        &self,
        frame: &mut ModernHDMapFrame,
        input: &indexedmap::NativeFrameInput<'_>,
        palette: &[ColorRgba],
        theme: &ModernStoryPortraitSet,
        row: Option<i64>,
    ) -> Result<()> {
        let mut hud_unit = self.prepare_modern_hd_map_hud_unit(input, palette, Some(theme))?;
        let mut hud_panel = if self.modern_hd_interface_enabled() {
            self.prepare_modern_hd_map_hud_panel(input, palette, Some(theme))?
        } else {
            None
        };
        if let Some(row) = row {
            let shift = Point { x: 0, y: -row * 6 };
            if let Some(unit) = hud_unit.as_mut() {
                unit.unit.rect = rect_add(unit.unit.rect, shift);
            }
            if let Some(panel) = hud_panel.as_mut() {
                panel.rect = rect_add(panel.rect, shift);
            }
        }
        if hud_unit.is_some() || hud_panel.is_some() {
            let ui = frame.ui.as_ref().ok_or_else(|| game_err!("modern HD world: incomplete published sources"))?;
            let mut ui = (**ui).clone();
            clear_modern_hd_hud_unit_pixels(&mut ui, hud_unit.as_ref());
            clear_modern_hd_hud_panel_pixels(&mut ui, hud_panel.as_ref());
            frame.ui = Some(Arc::new(ui));
        }
        frame.hud_unit = hud_unit;
        frame.hud_panel = hud_panel;
        Ok(())
    }
}

/// Go：`modern_hd_map_hud.go:87`，`func clearModernHDHUDUnitPixels(ui *image.RGBA, patch *modernHDMapHUDUnit)`
///
/// Go 在範圍外的 `ui.SetRGBA` 不寫；Rust 的 [`Picture::set`] 同樣不寫。
pub(crate) fn clear_modern_hd_hud_unit_pixels(ui: &mut Picture, patch: Option<&ModernHDMapHUDUnit>) {
    let Some(patch) = patch else { return };
    let r = patch.unit.rect;
    for y in r.min.y / 6..r.max.y / 6 {
        for x in r.min.x / 6..r.max.x / 6 {
            ui.set(x, y, ColorRgba::default());
        }
    }
}
