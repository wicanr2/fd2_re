use super::*;

impl Game {
    /// 獨立裝備的名冊與道具面板輸入。
    ///
    /// Go：`native_shop_equip_ui.go:8`，`func (g *Game) handleNativeShopEquipInput(input nativeShopTransferInput) bool` 的
    /// `equip_roster` 分支；道具面板沿用 Rust 的畫格工作（Go 用 `nativeItemPanel` 的 `itemAnimStep`）。
    pub(super) fn handle_native_secret_equip(&mut self, input: &TickInput, enter: bool) {
        let escape = input.is_just_pressed(Key::Escape);
        let delta = native_shop_direction(input);
        if self.native_shop_mode == "equip_roster" {
            let count = self.party_join_order.len() as i64;
            if delta != 0 {
                self.native_shop_equip_unit_sel =
                    campaign::advance_native_two_column_selection(self.native_shop_equip_unit_sel, count, delta);
                self.native_shop_equip_roster_top = campaign::native_two_column_window(
                    count,
                    self.native_shop_equip_unit_sel,
                    self.native_shop_equip_roster_top,
                )
                .0;
            }
            if escape {
                self.close_native_shop_then(Game::begin_native_shop_equip_roster_closing, |g: &mut Game| {
                    g.native_shop_mode = "menu".into();
                    g.native_shop_service_sel = 2;
                    g.begin_native_shop_service_opening();
                });
                return;
            }
            if enter && count != 0 {
                self.close_native_shop_then(Game::begin_native_shop_equip_roster_closing, |g: &mut Game| {
                    if g.open_native_secret_equip_panel().is_err() {
                        g.native_shop_mode.clear();
                        g.msg = "原版商店 equip item panel 無法還原".into();
                    }
                });
            }
            return;
        }
        if let Err(err) = self.step_native_secret_equip_panel(input, enter) {
            self.msg = err.message().into();
        }
    }

    /// 檢查隊伍的原版物品欄資料後切到獨立裝備名冊；資料不全時回 false。
    ///
    /// Go：`native_shop_equip_ui.go:75`，`func (g *Game) setupNativeShopEquipRoster() bool`
    pub(crate) fn setup_native_shop_equip_roster(&mut self) -> bool {
        if self.party_join_order.is_empty()
            || self.party_join_order.iter().any(|id| {
                !self.party_roster.get(id).is_some_and(|unit| {
                    unit.has_native_identity
                        && unit.has_map_selector_key
                        && unit.inventory_slots.len() == 8
                        && unit.native_inventory_flags.len() == 8
                })
            })
        {
            return false;
        }
        self.native_shop_mode = "equip_roster".into();
        self.native_shop_equip_unit_sel = 0;
        self.native_shop_equip_roster_top = 0;
        true
    }

    /// 關掉道具面板，回到獨立裝備名冊（保留游標）並播放六幀展開。
    ///
    /// Go：`native_shop_equip_ui.go:93`，`func (g *Game) returnToNativeShopEquipRoster()`
    pub(crate) fn return_to_native_shop_equip_roster(&mut self) {
        self.clear_native_item_panel();
        let count = self.party_join_order.len() as i64;
        if count == 0 {
            self.native_shop_mode.clear();
            return;
        }
        self.native_shop_equip_unit_sel = self.native_shop_equip_unit_sel.clamp(0, count - 1);
        self.native_shop_mode = "equip_roster".into();
        self.native_shop_equip_roster_top = campaign::native_two_column_window(
            count,
            self.native_shop_equip_unit_sel,
            self.native_shop_equip_roster_top,
        )
        .0;
        self.begin_native_shop_equip_roster_opening();
    }

    /// 獨立裝備名冊畫面；模式不符或合成失敗時回傳 `None`。
    pub(crate) fn compose_native_shop_equip_roster_frame(&mut self) -> Option<Vec<u8>> {
        if self.native_shop_mode != "equip_roster" {
            return None;
        }
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok {
            return None;
        }
        self.compose_native_shop_equip_roster(&stable).ok()
    }

    /// 獨立裝備名冊的六幀展開。
    ///
    /// Go：`native_shop_equip_ui.go:173`，`func (g *Game) beginNativeShopEquipRosterOpening() bool`
    pub(crate) fn begin_native_shop_equip_roster_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_equip_roster_frame();
        self.begin_native_shop_list_opening(composed)
    }

    /// 獨立裝備名冊的五幀收合。
    ///
    /// Go：`native_shop_equip_ui.go:190`，`func (g *Game) beginNativeShopEquipRosterClosing(after func()) bool`
    pub(crate) fn begin_native_shop_equip_roster_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_equip_roster_frame();
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 開啟選定角色的道具面板並排入十二幀展開（Rust 的面板畫格工作）。
    fn open_native_secret_equip_panel(&mut self) -> Result<()> {
        let (_, unit) = self.native_shop_equip_unit()?;
        let pixels = self.render_native_shop_equip_items(unit, 0)?;
        let stable = self.native_shop_service_background()?;
        let frames =
            (0..=11).rev().map(|frame| composite_equip_panel(&stable, &pixels, frame)).collect::<Result<Vec<_>>>()?;
        self.native_item_panel_base = pixels;
        self.item_sel = 0;
        self.native_shop_mode = "equip_panel".into();
        self.native_shop_ui_job = Some(NativeClassUIJob { frames, ..Default::default() });
        self.msg.clear();
        Ok(())
    }

    fn step_native_secret_equip_panel(&mut self, input: &TickInput, enter: bool) -> Result<()> {
        let escape = input.is_just_pressed(Key::Escape);
        let (id, unit) = self.native_shop_equip_unit()?;
        let scan = match native_shop_direction(input) {
            -2 => 72,
            2 => 80,
            -1 => 75,
            1 => 77,
            _ => 0,
        };
        if escape || enter && unit.inventory.is_empty() {
            let stable = self.native_shop_service_background()?;
            let frames = (0..=11)
                .map(|frame| composite_equip_panel(&stable, &self.native_item_panel_base, frame))
                .collect::<Result<Vec<_>>>()?;
            self.native_shop_ui_job = Some(NativeClassUIJob {
                frames,
                restore: stable,
                after: Some(Box::new(Game::return_to_native_shop_equip_roster)),
                ..Default::default()
            });
            return Ok(());
        }
        if scan != 0 && !unit.inventory.is_empty() {
            let (selected, _) =
                battle::advance_native_item_selector(self.item_sel, unit.inventory.len() as i64, scan, false, 0)?;
            if selected != self.item_sel {
                self.native_item_panel_base = self.render_native_shop_equip_items(unit, selected)?;
                self.item_sel = selected;
            }
        }
        if enter {
            self.apply_native_secret_equip(id)?;
        }
        self.msg.clear();
        Ok(())
    }

    pub(crate) fn native_shop_equip_unit(&self) -> Result<(i64, &battle::Unit)> {
        let id = *self
            .party_join_order
            .get(self.native_shop_equip_unit_sel as usize)
            .ok_or_else(|| game_err!("裝備缺少角色"))?;
        let unit = self.party_roster.get(&id).ok_or_else(|| game_err!("裝備缺少角色資料"))?;
        Ok((id, unit))
    }

    fn apply_native_secret_equip(&mut self, id: i64) -> Result<()> {
        let mut unit = self.party_roster[&id].clone();
        let item = unit.inventory.get(self.item_sel as usize).ok_or_else(|| game_err!("裝備缺少物品"))?;
        if !self
            .shop_item_types
            .get(item)
            .is_some_and(|&ty| campaign::can_equip(unit.class_id, ty, &self.shop_equip_types))
        {
            return Ok(());
        }
        campaign::equip_native_compact_slot(Some(&mut unit), self.item_sel, &self.shop_item_stats)?;
        let pixels = self.render_native_shop_equip_items(&unit, self.item_sel)?;
        self.party_roster.insert(id, unit);
        self.native_item_panel_base = pixels;
        Ok(())
    }

    pub(crate) fn render_native_shop_equip_items(&self, unit: &battle::Unit, selection: i64) -> Result<Vec<u8>> {
        let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("裝備缺少道具素材"))?;
        battle::validate_native_inventory_projection(Some(unit))?;
        let record = battle::native_item_panel_record_for_unit(Some(unit))?;
        let selected = unit
            .native_inventory_flags
            .iter()
            .enumerate()
            .filter(|(_, flag)| **flag & 0x80 == 0)
            .nth(selection as usize)
            .map_or(-1, |(slot, _)| slot as i64);
        let mut pixels = vec![0; 320 * 200];
        battle::render_native_item_panel_base_resources(
            &separated_asset_path(""),
            &separated_asset_path("portraits"),
            record[7] as i64,
            &mut pixels,
        )?;
        battle::render_native_item_panel_data(&ui.item_assets, &record, &mut pixels)?;
        battle::render_native_item_panel_rows(&ui.item_assets, &record, selected, &ui.effect_rows, &mut pixels)?;
        Ok(pixels)
    }

    pub(super) fn compose_native_shop_equip_roster(&mut self, stable: &[u8]) -> Result<Vec<u8>> {
        let ids = self.party_join_order.clone();
        let (frame, start) = self.compose_native_shop_party_roster(
            stable,
            &ids,
            self.native_shop_equip_unit_sel,
            self.native_shop_equip_roster_top,
            0,
        )?;
        self.native_shop_equip_roster_top = start;
        Ok(frame)
    }

    pub(super) fn compose_native_shop_equip_panel(&self, stable: &[u8]) -> Result<Vec<u8>> {
        composite_equip_panel(stable, &self.native_item_panel_base, 0)
    }
}

pub(crate) fn composite_equip_panel(stable: &[u8], panel: &[u8], frame: i64) -> Result<Vec<u8>> {
    if stable.len() != 320 * 200 || panel.len() != 320 * 200 {
        return Err(game_err!("角色面板畫面尺寸無效"));
    }
    let pass = battle::native_item_panel_frame_for(frame)?;
    let mut pixels = stable.to_vec();
    for region in [pass.left, pass.upper, pass.bottom] {
        if !region.enabled || region.width <= 0 || region.height <= 0 {
            continue;
        }
        for row in 0..region.height {
            let source = ((region.source_y + row) * 320 + region.source_x) as usize;
            let dest = ((region.dest_y + row) * 320 + region.dest_x) as usize;
            let width = region.width as usize;
            pixels[dest..dest + width].copy_from_slice(&panel[source..source + width]);
        }
    }
    Ok(pixels)
}

/// 道具面板第 `frame` 步蓋住的原生像素（HD 場景的前景遮罩）。
///
/// Go 的獨立裝備面板在 `drawModernHDShopFrame` 之後以 `drawNativeItemPanel`（`native_item_panel_ui.go:935`）把左、上、下
/// 三個區域的原生像素畫在 HD 場景之上；Rust 的面板是合成在畫格裡的（`composite_equip_panel`），所以遮罩取同一組區域
/// 的目的矩形。無效的步數回全透明（沒有面板）。
pub(crate) fn equip_panel_mask(frame: i64) -> Vec<u8> {
    let mut mask = vec![0u8; 320 * 200];
    let Ok(pass) = battle::native_item_panel_frame_for(frame) else {
        return mask;
    };
    for region in [pass.left, pass.upper, pass.bottom] {
        if !region.enabled || region.width <= 0 || region.height <= 0 {
            continue;
        }
        for row in 0..region.height {
            let dest = ((region.dest_y + row) * 320 + region.dest_x) as usize;
            mask[dest..dest + region.width as usize].fill(255);
        }
    }
    mask
}

impl Game {
    /// `equip_panel` 模式下目前畫格的面板遮罩；其他模式與面板尚未或已經收完時是空的（不加前景）。
    ///
    /// Rust 的面板轉場是一組畫格工作：展開時 `frames[k]` 是面板第 `11 - k` 步（`open_native_secret_equip_panel`），
    /// 收合時 `frames[k]` 是第 `k` 步並以 `restore`（穩定畫面）收尾；穩定狀態是第 0 步。
    ///
    /// 只有 HD 場景讀這份遮罩（`draw_modern_hd_shop_frame`），沒有 HD 主題時不必配置。
    pub(crate) fn native_shop_panel_effects(&self) -> Vec<u8> {
        if self.native_shop_mode != "equip_panel" || self.modern_story_portraits.is_none() {
            return Vec::new();
        }
        match self.native_shop_ui_job.as_ref() {
            None => equip_panel_mask(0),
            Some(job) if job.frame < 0 || job.frame >= job.frames.len() as i64 => Vec::new(),
            Some(job) if job.restore.is_empty() => equip_panel_mask(11 - job.frame),
            Some(job) => equip_panel_mask(job.frame),
        }
    }
}
