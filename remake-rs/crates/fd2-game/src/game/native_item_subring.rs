//! 戰場道具子環（原版 `0x1BBDC`）：指令環第 2 格收環後開的四格環，依序是使用、交付或交換、裝備、丟棄。
//! 原版證據見 `docs/data/ida/fd2_battle_item_subring_20261208.json`，規格見 56「2026-12-08 戰場道具子環」。
//!
//! R8 新增，沒有 Go 對應（Go 版凍結時指令環第 2 格直接開道具面板）。

use super::*;

/// 道具面板目前的用途。使用沿用既有的模式 1 選擇器（`0x1B932(actor, 1)`）；其他四種走模式 0
/// （`0x1B932(…, 0)` 與 `0x1BFFE` 的 `0x1B9DE(actor, 0)`），不擋 row+0x0D 為 0 的物品。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum NativeItemPanelAction {
    #[default]
    Use,
    /// 分支 1：選要交出的格子。
    Give,
    /// 分支 1 對象八格已滿：在對象的面板選要換回的格子（`0x1BF5A`）。
    Exchange,
    /// 分支 2：`0x1BFFE`。
    Equip,
    /// 分支 3。
    Drop,
}

/// 交付進行中的資料：行動者交出的格子（compact 索引）與互換的對象。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct NativeItemGive {
    pub(crate) slot: i64,
    pub(crate) target: Option<UnitIdx>,
}

impl Game {
    /// `0x1BBDC` 進場：`0x1B8A6` 為 0 時回 -1，`0x18D8C` 回 0，`0x18890` 重呼 `0x18D8C` 開指令環（`0x173E7` 選
    /// 第一個可用方向）。否則以 `0x14818(游標, NULL, 1, 1, 3)` 數相鄰我方，0 個時子環第 1 格不可用，再由 `0x173E7`
    /// 選第一個可用方向開環。可用表每次進場重算，原版也是每次從 `0x53F32` 複製。相鄰計數算不出來時第 1 格當不可用。
    pub(crate) fn open_native_item_subring(&mut self) {
        (self.native_item_panel_action, self.native_item_give, self.native_item_panel_after) =
            (NativeItemPanelAction::Use, None, None);
        let (Some(actor), Some(st)) = (self.sel, self.st.as_ref()) else {
            self.native_item_subring = None;
            return;
        };
        let unit = &st.units[actor];
        let occupied = if unit.native_inventory_flags.len() == 8 {
            battle::native_inventory_available_count(&unit.native_inventory_flags).unwrap_or(0)
        } else {
            unit.inventory.len() as i64
        };
        if occupied == 0 {
            self.native_item_subring = None;
            self.begin_battle_action_overlay();
            return;
        }
        let origin = battle::Cell { x: unit.x, y: unit.y };
        let give_blocked = st
            .native_command_base_flags()
            .ok()
            .and_then(|flags| battle::native_attack_candidates(st.w, st.h, origin, 1, 1, 3, &flags, &st.units).ok())
            .is_none_or(|targets| targets.is_empty());
        let state = fdother::native_item_action_overlay_state(give_blocked);
        self.native_item_subring = Some(state);
        self.begin_action_overlay_open(fdother::action_overlay_initial_direction(state.availability));
    }

    /// 子環開著時的輸入；方向閘門已由 `apply_native_overlay_direction_input` 處理。ESC 是 `0x177FC` 回 -1：
    /// `0x1BBDC` 回 -1、指令環重開。Enter 收環（`0x176B4`）後存下游標（`0x1BCB3..0x1BCC1`），再依方向分派。
    pub(crate) fn native_item_subring_input(&mut self, enter: bool, esc: bool) -> bool {
        let Some(state) = self.native_item_subring else {
            return false;
        };
        if esc {
            self.begin_action_overlay_close(Some(Box::new(|g: &mut Game| {
                g.native_item_subring = None;
                g.msg.clear();
                g.begin_battle_action_overlay();
            })));
            return true;
        }
        if !enter {
            return true;
        }
        if !fdother::action_overlay_accepts_direction(state.availability, self.ring_sel) {
            if let (message, true) = self.locale_message("battle.command.unavailable", &[]) {
                self.msg = message;
            }
            return true;
        }
        let action = match self.ring_sel {
            0 => NativeItemPanelAction::Use,
            1 => NativeItemPanelAction::Give,
            2 => NativeItemPanelAction::Equip,
            _ => NativeItemPanelAction::Drop,
        };
        self.begin_action_overlay_close(Some(Box::new(move |g: &mut Game| {
            g.native_item_subring = None;
            g.msg.clear();
            g.native_item_saved_cursor = g
                .st
                .as_ref()
                .filter(|st| st.has_native_map_view_state)
                .map(|st| battle::Cell { x: st.native_map_view_state.cursor_x, y: st.native_map_view_state.cursor_y });
            if let Some(actor) = g.sel {
                g.open_native_item_action_panel(actor, action);
            }
        })));
        true
    }

    /// 以指定用途開 `unit` 的道具面板（`0x17E0B` 十二幀展開，選擇從第 0 格開始）。
    fn open_native_item_action_panel(&mut self, unit: UnitIdx, action: NativeItemPanelAction) {
        self.native_item_panel_action = action;
        (self.item_open, self.item_sel) = (true, 0);
        (self.item_anim_step, self.item_closing) = (0, false);
        self.prepare_native_item_panel(unit);
    }

    /// 道具面板收合之後：有排定的接續（交付選對象、互換、丟棄）就執行，否則是取消，`0x1BBDC` 回 0 後
    /// `0x18D8C` 重呼 `0x1BBDC`，子環重開。取消時的 `0x1B750(actor)` 不改任何值。
    pub(crate) fn after_native_item_panel_closed(&mut self) {
        match self.native_item_panel_after.take() {
            Some(after) => after(self),
            None => self.open_native_item_subring(),
        }
    }

    /// 交付、互換、裝備、丟棄四種面板的輸入（模式 0 選擇器）。面板缺原版素材時只能取消。
    pub(crate) fn native_item_action_panel_input(&mut self, enter: bool, esc: bool) -> bool {
        let action = self.native_item_panel_action;
        let owner = match action {
            NativeItemPanelAction::Exchange => self.native_item_give.and_then(|give| give.target),
            _ => self.sel,
        };
        let Some(owner) = owner.filter(|&owner| self.st.as_ref().is_some_and(|st| owner < st.units.len())) else {
            return false;
        };
        if esc {
            self.native_item_give = None;
            self.native_item_panel_after = None;
            self.begin_native_item_panel_close();
            return true;
        }
        if self.native_item_panel.is_none() {
            if enter && let (message, true) = self.locale_message("battle.item.data_incomplete", &[]) {
                self.msg = message;
            }
            return true;
        }
        let count = native_item_raw_slots(&self.st.as_ref().unwrap().units[owner]).len() as i64;
        if count == 0 {
            // 0x1BFFE 的 0x1C04E：0x1B8A6 為 0 就收合返回。
            self.native_item_give = None;
            self.native_item_panel_after = None;
            self.begin_native_item_panel_close();
            return true;
        }
        let input = self.tick_input.clone();
        let key = [(Key::ArrowUp, 72), (Key::ArrowDown, 80), (Key::ArrowLeft, 75), (Key::ArrowRight, 77)]
            .into_iter()
            .find(|&(k, _)| input.is_just_pressed(k))
            .map_or(0, |(_, code)| code);
        if key != 0
            && let Ok((selected, _)) = battle::advance_native_item_selector(self.item_sel, count, key, false, 0)
            && selected != self.item_sel
        {
            self.item_sel = selected;
            self.refresh_native_item_panel(owner);
        }
        let confirmed = enter
            && battle::advance_native_item_selector(self.item_sel, count, 28, false, 0)
                .is_ok_and(|(_, result)| result == battle::NATIVE_ITEM_SELECTOR_CONFIRM);
        if !confirmed {
            return true;
        }
        let slot = self.item_sel;
        match action {
            NativeItemPanelAction::Give => {
                // 0x1B932 確認後先收合，0x1BEB0 起才建相鄰我方欄位選對象。
                self.native_item_give = Some(NativeItemGive { slot, target: None });
                self.native_item_panel_after = Some(Box::new(|g: &mut Game| g.begin_native_item_give_targeting()));
                self.begin_native_item_panel_close();
            }
            NativeItemPanelAction::Exchange => {
                self.native_item_panel_after = Some(Box::new(move |g: &mut Game| g.apply_native_item_exchange(slot)));
                self.begin_native_item_panel_close();
            }
            NativeItemPanelAction::Drop => {
                self.native_item_panel_after = Some(Box::new(move |g: &mut Game| g.apply_native_item_drop(slot)));
                self.begin_native_item_panel_close();
            }
            NativeItemPanelAction::Equip => {
                if let Err(err) = self.apply_native_item_equip(owner) {
                    self.msg = err.message().to_string();
                }
            }
            NativeItemPanelAction::Use => {}
        }
        true
    }

    /// 行動者裝備中的物品都在重算表裡（`0x1B750` 的前提）；交易前先查，查不過就不改任何狀態。
    fn native_equipment_recompute_ready(&self, unit: UnitIdx) -> bool {
        let Some(u) = self.st.as_ref().and_then(|st| st.units.get(unit)) else {
            return false;
        };
        !self.shop_item_stats.is_empty()
            && u.equipped.iter().enumerate().all(|(index, &equipped)| {
                !equipped || u.inventory.get(index).is_some_and(|item| self.shop_item_stats.contains_key(item))
            })
    }

    /// `0x1B750(actor)`：依裝備重算行動者的有效能力值。
    fn recompute_native_item_actor(&mut self, actor: UnitIdx) {
        if let Some(st) = self.st.as_mut() {
            campaign::recompute_equipment(Some(&mut st.units[actor]), &self.shop_item_stats);
        }
    }

    /// 分支 2 `0x1BFFE` 的 Enter：`0x1C1C3` 以 actor+0x20 的職業列比對物品列 byte0，不相容就什麼都不做；
    /// 相容才 `0x1C142` 設裝備旗標、`0x1B750` 重算，再重畫面板。重畫保留選取列，與商店裝備相同。
    pub(crate) fn apply_native_item_equip(&mut self, actor: UnitIdx) -> Result<()> {
        let st = self.st.as_ref().ok_or_else(|| game_err!("裝備缺少戰場"))?;
        let unit = &st.units[actor];
        let item = *unit.inventory.get(self.item_sel as usize).ok_or_else(|| game_err!("裝備缺少物品"))?;
        let row = item * battle::NATIVE_ITEM_EFFECT_ROW_SIZE;
        let Some(&item_type) = usize::try_from(row).ok().and_then(|row| self.native_item_effect_rows.get(row)) else {
            return Err(game_err!("物品 {item:02X}h：原版物品列不完整"));
        };
        if !unit.has_native_record_class
            || !campaign::can_equip(unit.native_record_class as i64, item_type as i64, &self.shop_equip_types)
        {
            return Ok(());
        }
        if !self.native_equipment_recompute_ready(actor) {
            return Err(game_err!("裝備重算表不完整"));
        }
        let mut staged = unit.clone();
        campaign::equip_native_compact_slot(Some(&mut staged), self.item_sel, &self.shop_item_stats)?;
        self.st.as_mut().unwrap().units[actor] = staged;
        if self.native_item_panel.is_none() {
            return Ok(());
        }
        // 0x17EEF／0x184C0 重畫：能力值與裝備圖示都要從新的記錄重建，所以重新準備面板，不重播展開動畫。
        let (selected, step) = (self.item_sel, self.item_anim_step);
        if !self.prepare_native_item_panel(actor) {
            return Err(game_err!("裝備後道具面板無法重畫"));
        }
        (self.item_sel, self.item_anim_step) = (selected, step);
        self.refresh_native_item_panel(actor);
        Ok(())
    }

    /// 分支 3：`0x1BFE3` `0x1B8E7(actor, 格子)` 移除並左移，`0x1BFEC` 重算，子環重開。
    pub(crate) fn apply_native_item_drop(&mut self, slot: i64) {
        if let Some(actor) = self.sel {
            if !self.native_equipment_recompute_ready(actor) {
                self.msg = String::from("裝備重算表不完整");
            } else {
                let st = self.st.as_mut().unwrap();
                match battle::remove_native_compact_inventory(Some(&mut st.units[actor]), slot) {
                    Ok(()) => self.recompute_native_item_actor(actor),
                    Err(err) => self.msg = err.message().to_string(),
                }
            }
        }
        self.open_native_item_subring();
    }

    /// 分支 1 選完格子：`0x1BECF` 以 `0x14818(游標, buf, 1, 1, 3)` 建相鄰我方欄位，進 `0x115B6(3, …)` 選對象。
    /// 範圍模式不改。欄位算不出來時不進選對象，子環重開。
    pub(crate) fn begin_native_item_give_targeting(&mut self) {
        let (Some(actor), Some(give)) = (self.sel, self.native_item_give) else {
            self.open_native_item_subring();
            return;
        };
        let field = self.st.as_ref().and_then(|st| {
            let origin = battle::Cell { x: st.units[actor].x, y: st.units[actor].y };
            let flags = st.native_command_base_flags().ok()?;
            battle::native_command_target_field_bytes(st.w, st.h, origin, 1, 1, &flags)
                .ok()
                .filter(|field| field.len() == st.native_tile_blit_modes.len())
        });
        let Some(field) = field else {
            self.native_item_give = None;
            self.msg = String::from("交付：相鄰欄位無法建立");
            self.open_native_item_subring();
            return;
        };
        self.st.as_mut().unwrap().native_tile_blit_modes.copy_from_slice(&field);
        self.native_item_give_targeting = true;
        // 0x1BEDB：0x115B6(3, 數量, buf) 開頭聚焦第一個候選。
        self.native_target_candidate_focus(NativeTargetOwner::Give, 3);
        let item = self.st.as_ref().unwrap().units[actor].inventory.get(give.slot as usize).copied().unwrap_or(0);
        if let (message, true) = self.locale_message("battle.item.choose_target", &[localization::FormatArg::Int(item)])
        {
            self.publish_action_result_message(message);
        }
    }

    /// 選對象時的 Enter：`0x115B6` 模式 3 的 Enter 判定（欄位不是 0xFF、半徑內有我方），通過才取游標格的單位。
    pub(crate) fn confirm_native_item_give_target(&mut self) {
        let Some(st) = self.st.as_ref() else {
            return;
        };
        let (x, y) = (self.cur_x, self.cur_y);
        if x < 0 || y < 0 || x >= st.w || y >= st.h || st.native_tile_blit_modes.len() as i64 != st.w * st.h {
            return;
        }
        let field_byte = st.native_tile_blit_modes[(y * st.w + x) as usize];
        match battle::native_cursor_confirmation_allowed(
            battle::Cell { x, y },
            field_byte,
            st.native_map_range_mode,
            3,
            &st.units,
        ) {
            Ok(true) => {}
            Ok(false) => return,
            Err(err) => {
                self.load_err = err.message().to_string();
                return;
            }
        }
        // 0x1BEE7 0x12C0D：游標格上第一個可用的單位。
        let target = st.unit_at(x, y);
        self.finish_native_item_give_targeting(target);
    }

    /// `0x1BEE7..0x1BF1A`：選對象結束（確認或 ESC），`0x4DBFC` 清欄位、`0x12CEA` 走回子環收環時存下的游標，
    /// 走完才做交易或回子環。
    pub(crate) fn finish_native_item_give_targeting(&mut self, target: Option<UnitIdx>) {
        self.native_item_give_targeting = false;
        self.reset_native_target_field();
        self.msg.clear();
        let then: Box<dyn FnOnce(&mut Game) + Send> = Box::new(move |g: &mut Game| g.apply_native_item_give(target));
        let has_view = self.st.as_ref().is_some_and(|st| st.has_native_map_view_state);
        match self.native_item_saved_cursor.take() {
            Some(cell) if has_view => {
                self.native_cursor_walk =
                    Some(NativeCursorWalk { target: cell, then: Some(then), ..Default::default() });
            }
            _ => then(self),
        }
    }

    /// 對象確定之後：對象有空格就 `0x1BB8C(對象, 物品)`、`0x1B8E7(actor, 格子)`；八格滿了就開對象面板互換。
    /// 對象是 -1（ESC）時走 `0x1BFB1`，子環重開。成功寫交付旗標（`0x1BFA7`），只重算行動者。
    pub(crate) fn apply_native_item_give(&mut self, target: Option<UnitIdx>) {
        let (Some(actor), Some(give)) = (self.sel, self.native_item_give.take()) else {
            self.open_native_item_subring();
            return;
        };
        let Some(target) = target.filter(|&target| target != actor) else {
            self.open_native_item_subring();
            return;
        };
        let st = self.st.as_ref().unwrap();
        let free = st.units[target].native_inventory_flags.iter().any(|&flag| flag & 0x80 != 0)
            && st.units[target].inventory.len() < 8;
        if !free {
            self.native_item_give = Some(NativeItemGive { slot: give.slot, target: Some(target) });
            self.open_native_item_action_panel(target, NativeItemPanelAction::Exchange);
            return;
        }
        if !self.native_equipment_recompute_ready(actor) {
            self.msg = String::from("裝備重算表不完整");
        } else {
            let units = &mut self.st.as_mut().unwrap().units;
            match battle::transfer_native_inventory_item(units, Some(actor), give.slot, Some(target)) {
                Ok(()) => {
                    self.native_item_handoff = true;
                    self.recompute_native_item_actor(actor);
                }
                Err(err) => self.msg = err.message().to_string(),
            }
        }
        self.open_native_item_subring();
    }

    /// 互換確認（`0x1BF66..0x1BF9F`）：對象移除、對象加入交出的物品、行動者移除、行動者加入換回的物品。
    pub(crate) fn apply_native_item_exchange(&mut self, target_slot: i64) {
        let (Some(actor), Some(NativeItemGive { slot, target: Some(target) })) =
            (self.sel, self.native_item_give.take())
        else {
            self.open_native_item_subring();
            return;
        };
        if !self.native_equipment_recompute_ready(actor) {
            self.msg = String::from("裝備重算表不完整");
        } else {
            let units = &mut self.st.as_mut().unwrap().units;
            match battle::exchange_native_inventory_items(units, actor, slot, target, target_slot) {
                Ok(()) => {
                    self.native_item_handoff = true;
                    self.recompute_native_item_actor(actor);
                }
                Err(err) => self.msg = err.message().to_string(),
            }
        }
        self.open_native_item_subring();
    }
}
