//! Go 來源：`remake/cmd/fd2/modern_hd_action_icon.go`（134 行）。
//!
//! #332 第一片：HD 介面的指令環圖示。保留原版 FDOTHER #2 的立體框與選取相位，圖面是金框圖示
//! （[`Game::gold_action_frame`]）。HD 美術與原版美術共用這個介面繪製器。三個函式全部移植：
//! `Game::draw_modern_action_icon`、`Game::draw_modern_native_map_ring`、`Game::draw_native_ring_cursor_unit`。
//!
//! 偏離 Go 的地方：Go 的 `drawModernActionIcon` 直接畫進 `*ebiten.Image` 目標；Rust 的目標有兩種（邏輯畫面與 HD 世界
//! 的子影像），所以先由 [`Game::modern_action_icon_draw`] 回傳金框圖與 `DrawImageOptions`，
//! [`Game::draw_modern_action_icon`] 畫在 `Picture` 上，HD 世界的呼叫端（`modern_hd_map_gpu.rs`）自己畫在子影像上。

use super::*;

impl Game {
    /// `refreshThemeVisuals`（`player_shortcuts.go:284`）裡與指令環有關的兩段：金框圖示快取清空（`resetGoldActionFrames`），
    /// 環的備用圖示先讀回原版圖檔，介面主題有四個戰鬥指令圖示時換成主題的（`interfaceAssetTheme().battleActionIcons`）。
    /// `refreshThemeVisuals` 其餘部分（地圖圖塊與人物圖庫）Rust 在主題安裝時另外處理，維持 `r8`。
    pub(crate) fn refresh_ring_icons(&mut self) {
        self.reset_gold_action_frames();
        for (i, name) in ["attack", "status", "item", "wait"].into_iter().enumerate() {
            self.ring_icons[i] = fd2_formats::vfs::read(asset_path(&format!("assets/ui/ring_{name}.png")))
                .ok()
                .and_then(|raw| decode_png_picture(&raw))
                .map(Arc::new);
        }
        let icons = self
            .interface_asset_theme()
            .filter(|style| style.battle_action_icons.len() == 4)
            .map(|style| style.battle_action_icons.clone());
        if let Some(icons) = icons {
            for (i, icon) in icons.into_iter().enumerate() {
                self.ring_icons[i] = icon;
            }
        }
    }

    /// `drawModernActionIcon` 的前半：核對來源後取金框圖，算出貼到 `rect` 的縮放與平移。
    ///
    /// Go：`modern_hd_action_icon.go:15`，`func (g *Game) drawModernActionIcon(target, icon *ebiten.Image, rect image.Rectangle, index int, enabled bool) error`
    pub(crate) fn modern_action_icon_draw(
        &mut self,
        icon: Option<&Arc<Picture>>,
        area: Rectangle,
        index: i64,
        enabled: bool,
    ) -> Result<(Arc<Picture>, DrawImageOptions)> {
        let cell_ready =
            usize::try_from(index).ok().and_then(|i| self.native_action_cells.get(i)).is_some_and(Option::is_some);
        if icon.is_none() || !cell_ready || rect_empty(&area) {
            return Err(game_err!("modern action icon: native frame unavailable"));
        }
        let frame = self.gold_action_frame(index, enabled)?;
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(
            (area.max.x - area.min.x) as f64 / frame.width as f64,
            (area.max.y - area.min.y) as f64 / frame.height as f64,
        );
        op.geo_m.translate(area.min.x as f64, area.min.y as f64);
        Ok((frame, op))
    }

    /// Go：`modern_hd_action_icon.go:15`，`func (g *Game) drawModernActionIcon(target, icon *ebiten.Image, rect image.Rectangle, index int, enabled bool) error`
    pub(crate) fn draw_modern_action_icon(
        &mut self,
        target: &mut Picture,
        icon: Option<&Arc<Picture>>,
        area: Rectangle,
        index: i64,
        enabled: bool,
    ) -> Result<()> {
        let (frame, op) = self.modern_action_icon_draw(icon, area, index, enabled)?;
        target.draw_image(&frame, &op);
        Ok(())
    }

    /// 原版美術（沒有 HD 世界）的指令環：四個圖示畫在邏輯畫面上（原生座標乘 2），再補畫游標上的單位。
    ///
    /// Go：`modern_hd_action_icon.go:30`，`func (g *Game) drawModernNativeMapRing(screen *ebiten.Image) error`
    pub(crate) fn draw_modern_native_map_ring(&mut self, screen: &mut Picture) -> Result<()> {
        let state = self.native_action_overlay_state();
        let (frame, closing) = self.action_overlay_render_state();
        let mut offsets = fdother::action_overlay_frame_offsets(frame, closing)?;
        let mut steady = !self.action_overlay_blocks_input();
        if steady && self.native_action_overlay_open_frame_variant {
            offsets = fdother::action_overlay_frame_offsets(3, false)?;
            steady = false;
        } else if steady {
            offsets = [-0x23a0, 0x378, 0x3a8, 0x2ac0];
        }
        let Some(view) = self.st.as_ref().map(|st| st.native_map_view_state) else {
            return Err(game_err!("modern HD ring: incomplete sources"));
        };
        let origin = fdother::action_overlay_origin(view.visible_cursor_x, view.visible_cursor_y)?;
        let base = indexedmap::native_unit_present_strip_layout_for(0, 0, 0, 0).work_offset;
        let stride = fdicon::NATIVE_MAP_STRIDE;
        for (direction, &offset) in offsets.iter().enumerate() {
            let direction = direction as i64;
            let enabled = fdother::action_overlay_accepts_direction(state.availability, direction);
            let mut index = state.cell_index(direction);
            if index.is_ok() && steady && direction == self.ring_sel && enabled {
                index = state.selected_cell_index(direction, self.action_overlay_blink.phase);
            }
            let index = index?;
            let position = origin + offset;
            let x = (position % stride - base % stride + 4) * 2;
            let y = (position / stride - base / stride + 4) * 2;
            let icon = self.ring_icons[direction as usize].clone();
            self.draw_modern_action_icon(screen, icon.as_ref(), rect(x, y, x + 56, y + 52), index, enabled)?;
        }
        if !closing {
            self.draw_native_ring_cursor_unit(screen, base)?;
        }
        self.mark_action_overlay_drawn();
        Ok(())
    }

    /// Reuse the native sprite, placement and palette-band writer. The normalized
    /// map sprite painter uses a different origin and must not redraw this unit.
    ///
    /// Go：`modern_hd_action_icon.go:80`，`func (g *Game) drawNativeRingCursorUnit(screen *ebiten.Image, base int) error`
    pub(crate) fn draw_native_ring_cursor_unit(&self, screen: &mut Picture, base: i64) -> Result<()> {
        let stride = fdicon::NATIVE_MAP_STRIDE;
        let (Some(st), Some(a)) = (self.st.as_ref(), self.native_map_assets.as_ref()) else {
            return Err(game_err!("modern action icon: native cursor unit unavailable"));
        };
        let view = st.native_map_view_state;
        for raw in &st.units {
            if raw.x != view.cursor_x || raw.y != view.cursor_y {
                continue;
            }
            let (entry, ok) = raw.native_unit_layer_entry();
            if !ok {
                return Err(game_err!("modern action icon: native cursor unit unavailable"));
            }
            if entry.inactive {
                continue;
            }
            let cycles = st.native_map_cycle_state;
            let cycle = fdicon::native_frame_index(entry.motion_offset, entry.force_base, cycles.idle, cycles.moving)?;
            let (Some(units), Some(cache)) = (a.units.as_ref(), st.native_map_selector_cache.as_ref()) else {
                return Err(game_err!("modern action icon: native cursor unit unavailable"));
            };
            let sprite = units.sprite_for_native_slot(cache, entry.slot, entry.pose, cycle)?;
            let shift = st.native_unit_pixel_shift_state.value;
            let offset = fdicon::native_placement_offset(
                entry.x,
                entry.y,
                view.camera_x,
                view.camera_y,
                entry.pose,
                entry.motion_offset,
                shift,
                entry.force_base,
            )?;
            let mut work = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
            units.blit_native_unit_layer(
                &mut work,
                stride,
                cache,
                &[entry],
                view.camera_x,
                view.camera_y,
                12,
                7,
                cycles.idle,
                cycles.moving,
                shift,
            )?;
            let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&self.native_map_dac)?);
            let mut picture = Picture::new_image(24, 24);
            for y in 0..24i64 {
                for x in 0..24i64 {
                    if sprite.mask[(y * 24 + x) as usize] != 0 {
                        let value = work[(offset + y * stride + x) as usize];
                        picture.set(x, y, palette[usize::from(value)]);
                    }
                }
            }
            let mut op = DrawImageOptions::default();
            op.geo_m.scale(2.0, 2.0);
            op.geo_m.translate(
                ((offset % stride - base % stride + 4) * 2) as f64,
                ((offset / stride - base / stride + 4) * 2) as f64,
            );
            screen.sub_image_mut(rect(8, 8, 632, 392)).draw_image(&picture, &op);
            return Ok(());
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "modern_hd_action_icon_test.rs"]
mod tests;
