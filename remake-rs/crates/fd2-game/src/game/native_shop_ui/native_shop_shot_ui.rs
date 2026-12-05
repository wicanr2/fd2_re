//! Go 來源：`remake/cmd/fd2/native_shop_ui.go` 的截圖狀態（`parseNativeShop*ShotState` 十一個、
//! `setNativeShop*ShotState` 十一個，46 行起至 1050 行）。
//!
//! 截圖模式專用：`FD2_SHOT_SHOP_*` 環境變數把正式商店 owner 固定在一個穩定畫面。每個設定函式只在
//! 正式 owner 已認領節點與素材之後，把原生選擇與視窗狀態寫進去，驗證不過就整個回復。
//!
//! 與 Go 的差異：
//!
//! - Go 的裝備、轉移、轉移成功三個設定函式用 `candidate := *g` 取私有複本，成功才 `*g = candidate`。`Game` 在 Rust
//!   不能複製，所以改成「先快照商店狀態、失敗時整組放回」（[`NativeShopShotSnapshot`]）。快照涵蓋這些函式與它們呼叫
//!   的 `setup`／`open`／`apply` 會動到的全部欄位，語意與整個複本相同，見 `PORTING.md` 的 `restage-tentative-install`
//!   同類差異。其餘八個函式 Go 本來就是逐欄快照，這裡共用同一個快照。
//! - Go 的獨立裝備面板用 `nativeItemPanel`、`itemAnimStep == 11`。Rust 的面板在畫格裡合成（`composite_equip_panel`，
//!   畫格 0 是展開完成的穩定畫面），所以「panel」狀態寫 `native_item_panel_base`、`item_sel` 與模式 `equip_panel`。

use super::*;

/// 商店截圖設定可能動到的欄位。見模組說明。
struct NativeShopShotSnapshot {
    mode: String,
    job: Option<NativeClassUIJob>,
    gold: i64,
    msg: String,
    shop_sel: i64,
    service_sel: i64,
    item_start: i64,
    confirm_sel: i64,
    recipients: Vec<i64>,
    recipient_sel: i64,
    recipient_start: i64,
    recipient_cycle: i64,
    sell_unit_sel: i64,
    sell_slot_sel: i64,
    sell_roster_top: i64,
    sell_roster_cycle: i64,
    sell_item_top: i64,
    sell_confirm_sel: i64,
    sell_item_ids: Vec<i64>,
    clock: NativeBIOSClock,
    pulse: i64,
    last_tick: i64,
    has_tick: bool,
    pending_unit: battle::Unit,
    pending_gold: i64,
    has_pending: bool,
    roster: BTreeMap<i64, battle::Unit>,
    equip_unit_sel: i64,
    equip_roster_top: i64,
    transfer_source: i64,
    transfer_item: i64,
    transfer_items: Vec<i64>,
    transfer_dest: i64,
    transfer_ids: Vec<i64>,
    transfer_sel: i64,
    transfer_top: i64,
    item_sel: i64,
    item_panel_base: Vec<u8>,
}

/// Go `strconv.Atoi`：可帶正負號的十進位。
fn atoi(s: &str) -> Option<i64> {
    s.parse::<i64>().ok()
}

/// 解析逗號分隔的非負整數；任一欄不是整數或為負就回 `None`。
fn parse_unsigned_list(parts: &[&str]) -> Option<Vec<i64>> {
    parts.iter().map(|part| atoi(part).filter(|v| *v >= 0)).collect()
}

/// Go：`native_shop_ui.go:46`，`func parseNativeShopShotState(spec string) (service, pulse, gold int, ok bool)`
pub(crate) fn parse_native_shop_shot_state(spec: &str) -> Option<(i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 3 {
        return None;
    }
    let service = atoi(parts[0]).filter(|v| (0..=3).contains(v))?;
    let pulse = atoi(parts[1]).filter(|v| (0..=3).contains(v))?;
    let gold = atoi(parts[2]).filter(|v| (0..=99999999).contains(v))?;
    Some((service, pulse, gold))
}

/// Go：`native_shop_ui.go:66`，`func parseNativeShopPurchaseShotState(spec string) (selection, start, gold int, ok bool)`
pub(crate) fn parse_native_shop_purchase_shot_state(spec: &str) -> Option<(i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 3 {
        return None;
    }
    let selection = atoi(parts[0]).filter(|v| *v >= 0)?;
    let start = atoi(parts[1]).filter(|v| *v >= 0 && v % 2 == 0)?;
    let gold = atoi(parts[2]).filter(|v| (0..=99999999).contains(v))?;
    Some((selection, start, gold))
}

/// Go：`native_shop_ui.go:88`，`func parseNativeShopConfirmShotState(spec string) (good, choice, pulse, gold int, ok bool)`
pub(crate) fn parse_native_shop_confirm_shot_state(spec: &str) -> Option<(i64, i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 4 {
        return None;
    }
    let good = atoi(parts[0]).filter(|v| *v >= 0)?;
    let choice = atoi(parts[1]).filter(|v| (0..=1).contains(v))?;
    let pulse = atoi(parts[2]).filter(|v| (0..=3).contains(v))?;
    let gold = atoi(parts[3]).filter(|v| (0..=99999999).contains(v))?;
    Some((good, choice, pulse, gold))
}

/// Go：`native_shop_ui.go:114`，`func parseNativeShopInsufficientShotState(spec string) (good, gold int, ok bool)`
pub(crate) fn parse_native_shop_insufficient_shot_state(spec: &str) -> Option<(i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 2 {
        return None;
    }
    let good = atoi(parts[0]).filter(|v| *v >= 0)?;
    let gold = atoi(parts[1]).filter(|v| (0..=99999999).contains(v))?;
    Some((good, gold))
}

/// Go：`native_shop_ui.go:132`，`func parseNativeShopEquipmentRecipientShotState(spec string) (good, selection, start, cycle, gold int, ok bool)`
pub(crate) fn parse_native_shop_equipment_recipient_shot_state(spec: &str) -> Option<(i64, i64, i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 5 {
        return None;
    }
    let values = parse_unsigned_list(&parts)?;
    if values[3] > 2 || values[4] > 99999999 {
        return None;
    }
    Some((values[0], values[1], values[2], values[3], values[4]))
}

/// Go：`native_shop_ui.go:153`，`func parseNativeShopEquipShotState(spec string) (mode string, unit, item, start, gold int, ok bool)`
pub(crate) fn parse_native_shop_equip_shot_state(spec: &str) -> Option<(String, i64, i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 5 || (parts[0] != "roster" && parts[0] != "panel") {
        return None;
    }
    let values = parse_unsigned_list(&parts[1..])?;
    if values[3] > 99999999 || (parts[0] == "roster" && values[1] != 0) {
        return None;
    }
    Some((parts[0].to_string(), values[0], values[1], values[2], values[3]))
}

/// Go：`native_shop_ui.go:174`，`func parseNativeShopTransferShotState(spec string) (mode string, source, item, selection, start, gold int, ok bool)`
pub(crate) fn parse_native_shop_transfer_shot_state(spec: &str) -> Option<(String, i64, i64, i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 6 || !matches!(parts[0], "intro" | "source" | "items" | "dest_prompt" | "dest") {
        return None;
    }
    let values = parse_unsigned_list(&parts[1..])?;
    if values[4] > 99999999 {
        return None;
    }
    Some((parts[0].to_string(), values[0], values[1], values[2], values[3], values[4]))
}

/// parseNativeShopTransferSuccessShotState 的結果：`mode`、來源、物品、目的、交易後來源、選擇、起點、金幣。
pub(crate) type NativeShopTransferSuccessShotState = (String, i64, i64, i64, i64, i64, i64, i64);

/// Go：`native_shop_ui.go:198`，`func parseNativeShopTransferSuccessShotState(spec string) (mode string, source, item, destination, postSource, selection, start, gold int, ok bool)`
pub(crate) fn parse_native_shop_transfer_success_shot_state(spec: &str) -> Option<NativeShopTransferSuccessShotState> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 8 || !matches!(parts[0], "success_intro" | "success_items") {
        return None;
    }
    let values = parse_unsigned_list(&parts[1..])?;
    if values[6] > 99999999 || (parts[0] == "success_intro" && (values[3] != 0 || values[4] != 0 || values[5] != 0)) {
        return None;
    }
    Some((parts[0].to_string(), values[0], values[1], values[2], values[3], values[4], values[5], values[6]))
}

/// Go：`native_shop_ui.go:223`，`func parseNativeShopSellShotState(spec string) (mode string, unit, selection, start, cycle, gold int, ok bool)`
pub(crate) fn parse_native_shop_sell_shot_state(spec: &str) -> Option<(String, i64, i64, i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 6 || (parts[0] != "roster" && parts[0] != "items") {
        return None;
    }
    let values = parse_unsigned_list(&parts[1..])?;
    if values[3] > 2 || values[4] > 99999999 {
        return None;
    }
    Some((parts[0].to_string(), values[0], values[1], values[2], values[3], values[4]))
}

/// Go：`native_shop_ui.go:244`，`func parseNativeShopSellConfirmShotState(spec string) (unit, item, choice, pulse, gold int, ok bool)`
pub(crate) fn parse_native_shop_sell_confirm_shot_state(spec: &str) -> Option<(i64, i64, i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 5 {
        return None;
    }
    let values = parse_unsigned_list(&parts)?;
    if values[2] > 1 || values[3] > 3 || values[4] > 99999999 {
        return None;
    }
    Some((values[0], values[1], values[2], values[3], values[4]))
}

/// Go：`native_shop_ui.go:265`，`func parseNativeShopSellSuccessShotState(spec string) (phase string, unit, item, state, gold int, ok bool)`
pub(crate) fn parse_native_shop_sell_success_shot_state(spec: &str) -> Option<(String, i64, i64, i64, i64)> {
    let parts: Vec<&str> = spec.split(',').collect();
    if parts.len() != 5 || !matches!(parts[0], "timeline" | "credit" | "return") {
        return None;
    }
    let values = parse_unsigned_list(&parts[1..])?;
    if values[3] > 99999999 || (parts[0] == "return" && values[2] > 2) {
        return None;
    }
    Some((parts[0].to_string(), values[0], values[1], values[2], values[3]))
}

impl Game {
    fn snapshot_native_shop_shot_state(&mut self) -> NativeShopShotSnapshot {
        NativeShopShotSnapshot {
            mode: self.native_shop_mode.clone(),
            job: self.native_shop_ui_job.take(),
            gold: self.gold,
            msg: self.msg.clone(),
            shop_sel: self.shop_sel,
            service_sel: self.native_shop_service_sel,
            item_start: self.native_shop_item_start,
            confirm_sel: self.native_shop_confirm_sel,
            recipients: self.shop_recipients.clone(),
            recipient_sel: self.shop_recipient_sel,
            recipient_start: self.native_shop_recipient_start,
            recipient_cycle: self.native_shop_recipient_cycle,
            sell_unit_sel: self.shop_sell_unit_sel,
            sell_slot_sel: self.shop_sell_slot_sel,
            sell_roster_top: self.native_shop_sell_roster_top,
            sell_roster_cycle: self.native_shop_sell_roster_cycle,
            sell_item_top: self.native_shop_sell_item_top,
            sell_confirm_sel: self.native_shop_sell_confirm_sel,
            sell_item_ids: self.native_shop_sell_item_ids.clone(),
            clock: self.native_shop_ui_clock,
            pulse: self.native_shop_ui_pulse,
            last_tick: self.native_shop_ui_last_tick,
            has_tick: self.native_shop_ui_has_tick,
            pending_unit: clone_native_shop_unit(&self.native_shop_pending_unit),
            pending_gold: self.native_shop_pending_gold,
            has_pending: self.native_shop_has_pending_unit,
            roster: self.party_roster.iter().map(|(id, unit)| (*id, clone_native_shop_unit(unit))).collect(),
            equip_unit_sel: self.native_shop_equip_unit_sel,
            equip_roster_top: self.native_shop_equip_roster_top,
            transfer_source: self.native_shop_transfer_source,
            transfer_item: self.native_shop_transfer_item,
            transfer_items: self.native_shop_transfer_items.clone(),
            transfer_dest: self.native_shop_transfer_dest,
            transfer_ids: self.native_shop_transfer_ids.clone(),
            transfer_sel: self.native_shop_transfer_sel,
            transfer_top: self.native_shop_transfer_top,
            item_sel: self.item_sel,
            item_panel_base: self.native_item_panel_base.clone(),
        }
    }

    fn restore_native_shop_shot_state(&mut self, snap: NativeShopShotSnapshot) {
        self.native_shop_mode = snap.mode;
        self.native_shop_ui_job = snap.job;
        self.gold = snap.gold;
        self.msg = snap.msg;
        self.shop_sel = snap.shop_sel;
        self.native_shop_service_sel = snap.service_sel;
        self.native_shop_item_start = snap.item_start;
        self.native_shop_confirm_sel = snap.confirm_sel;
        self.shop_recipients = snap.recipients;
        self.shop_recipient_sel = snap.recipient_sel;
        self.native_shop_recipient_start = snap.recipient_start;
        self.native_shop_recipient_cycle = snap.recipient_cycle;
        self.shop_sell_unit_sel = snap.sell_unit_sel;
        self.shop_sell_slot_sel = snap.sell_slot_sel;
        self.native_shop_sell_roster_top = snap.sell_roster_top;
        self.native_shop_sell_roster_cycle = snap.sell_roster_cycle;
        self.native_shop_sell_item_top = snap.sell_item_top;
        self.native_shop_sell_confirm_sel = snap.sell_confirm_sel;
        self.native_shop_sell_item_ids = snap.sell_item_ids;
        self.native_shop_ui_clock = snap.clock;
        self.native_shop_ui_pulse = snap.pulse;
        self.native_shop_ui_last_tick = snap.last_tick;
        self.native_shop_ui_has_tick = snap.has_tick;
        self.native_shop_pending_unit = snap.pending_unit;
        self.native_shop_pending_gold = snap.pending_gold;
        self.native_shop_has_pending_unit = snap.has_pending;
        self.party_roster = snap.roster;
        self.native_shop_equip_unit_sel = snap.equip_unit_sel;
        self.native_shop_equip_roster_top = snap.equip_roster_top;
        self.native_shop_transfer_source = snap.transfer_source;
        self.native_shop_transfer_item = snap.transfer_item;
        self.native_shop_transfer_items = snap.transfer_items;
        self.native_shop_transfer_dest = snap.transfer_dest;
        self.native_shop_transfer_ids = snap.transfer_ids;
        self.native_shop_transfer_sel = snap.transfer_sel;
        self.native_shop_transfer_top = snap.transfer_top;
        self.item_sel = snap.item_sel;
        self.native_item_panel_base = snap.item_panel_base;
    }

    /// 快照商店狀態後執行 `f`，回傳 false 就整組放回（Go 的 `candidate := *g` 與逐欄 `rollback`）。
    fn native_shop_shot_with_rollback(&mut self, f: impl FnOnce(&mut Game) -> bool) -> bool {
        let snap = self.snapshot_native_shop_shot_state();
        if f(self) {
            return true;
        }
        self.restore_native_shop_shot_state(snap);
        false
    }

    /// `n.Type == "shop"`、`n.NativeHubVariant == g.nativeShopVariant`，而且該變體的商店與頭像素材都在。
    fn native_shop_shot_node_admitted(&self) -> bool {
        let Some(n) = self.camp.as_ref().and_then(|camp| camp.node()) else {
            return false;
        };
        if n.r#type != "shop" || n.native_hub_variant != self.native_shop_variant {
            return false;
        }
        let Some(ui) = self.native_shop_ui.as_ref() else {
            return false;
        };
        ui.shops.contains_key(&n.native_hub_variant) && ui.portraits.contains_key(&n.native_hub_variant)
    }

    /// 共用設施素材足以畫確認對話框（Go 的 `len(choices) <= 52 || len(dialogue) <= 17 || strings == nil || font == nil`）。
    fn native_shop_shot_class_ui_ready(&self) -> bool {
        self.native_class_ui
            .as_ref()
            .is_some_and(|a| a.choices.len() > 52 && a.dialogue.len() > 17 && a.strings.is_some() && a.font.is_some())
    }

    /// setNativeShopShotState is a screenshot-only oracle hook. It may select a
    /// stable service-menu frame after setupNativeShop has claimed a proven native
    /// shop node. Gold is an explicit visible-state input for the one captured
    /// frame; the hook never synthesizes a shop, advances the campaign, or executes
    /// a transaction.
    ///
    /// Go：`native_shop_ui.go:292`，`func (g *Game) setNativeShopShotState(service, pulse, gold int) bool`
    pub(crate) fn set_native_shop_shot_state(&mut self, service: i64, pulse: i64, gold: i64) -> bool {
        if !(0..=3).contains(&service)
            || !(0..=3).contains(&pulse)
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_shop_ui.is_none()
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        if !self.native_shop_shot_node_admitted() {
            return false;
        }
        self.native_shop_ui_job = None;
        self.native_shop_service_sel = service;
        self.reset_native_shop_ui_pulse();
        self.native_shop_ui_pulse = pulse;
        self.gold = gold;
        true
    }

    /// setNativeShopPurchaseShotState is the stable purchase-panel counterpart to
    /// setNativeShopShotState. It accepts the native raw selection/window state
    /// only after the production shop owner has claimed the editable node.
    ///
    /// Go：`native_shop_ui.go:321`，`func (g *Game) setNativeShopPurchaseShotState( selection, start, gold int, ) bool`
    pub(crate) fn set_native_shop_purchase_shot_state(&mut self, selection: i64, start: i64, gold: i64) -> bool {
        if selection < 0
            || start < 0
            || start % 2 != 0
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_shop_ui.is_none()
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        if !self.native_shop_shot_node_admitted() {
            return false;
        }
        let count = self.camp.as_ref().unwrap().shop_goods().len() as i64;
        let (next_start, visible) = campaign::native_two_column_window(count, selection, start);
        if visible == 0 || next_start != start {
            return false;
        }
        self.native_shop_ui_job = None;
        self.native_shop_mode = "purchase".into();
        self.shop_sel = selection;
        self.native_shop_item_start = start;
        self.gold = gold;
        true
    }

    /// setNativeShopConfirmShotState is a screenshot-only stable-state adapter. It
    /// selects a real editable good and original Yes/No pulse only after the
    /// production native shop owner has admitted the node and its resources.
    ///
    /// Go：`native_shop_ui.go:359`，`func (g *Game) setNativeShopConfirmShotState( good, choice, pulse, gold int, ) bool`
    pub(crate) fn set_native_shop_confirm_shot_state(&mut self, good: i64, choice: i64, pulse: i64, gold: i64) -> bool {
        if good < 0
            || !(0..=1).contains(&choice)
            || !(0..=3).contains(&pulse)
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_shop_ui.is_none()
            || !self.native_shop_shot_class_ui_ready()
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        if !self.native_shop_shot_node_admitted() || good >= self.camp.as_ref().unwrap().shop_goods().len() as i64 {
            return false;
        }
        self.native_shop_ui_job = None;
        self.native_shop_mode = "confirm".into();
        self.shop_sel = good;
        self.native_shop_confirm_sel = choice;
        self.native_shop_ui_pulse = pulse;
        self.native_shop_ui_has_tick = false;
        self.gold = gold;
        true
    }

    /// setNativeShopInsufficientShotState exposes only the stable feedback reached
    /// after a real editable good fails the original affordability comparison.
    /// It never debits gold or mutates a recipient.
    ///
    /// Go：`native_shop_ui.go:399`，`func (g *Game) setNativeShopInsufficientShotState(good, gold int) bool`
    pub(crate) fn set_native_shop_insufficient_shot_state(&mut self, good: i64, gold: i64) -> bool {
        if good < 0
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_shop_ui.is_none()
            || !self.native_shop_shot_class_ui_ready()
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        let goods = self.camp.as_ref().unwrap().node().map(|_| self.camp.as_ref().unwrap().shop_goods());
        let Some(goods) = goods else {
            return false;
        };
        if !self.native_shop_shot_node_admitted() || good >= goods.len() as i64 || gold >= goods[good as usize].price {
            return false;
        }
        self.native_shop_shot_with_rollback(|g| {
            g.native_shop_ui_job = None;
            g.native_shop_mode = "insufficient".into();
            g.shop_sel = good;
            g.gold = gold;
            g.compose_native_shop_insufficient_gold().is_some()
        })
    }

    /// setNativeShopEquipmentRecipientShotState exposes only a recipient state
    /// admitted from an already materialized persistent party. The companion
    /// screenshot bootstrap may derive that party from a compiled LOADCH binding,
    /// but this adapter never invents names, classes, order, or stats.
    ///
    /// Go：`native_shop_ui.go:443`，`func (g *Game) setNativeShopEquipmentRecipientShotState( good, selection, start, cycle, gold int, ) bool`
    pub(crate) fn set_native_shop_equipment_recipient_shot_state(
        &mut self,
        good: i64,
        selection: i64,
        start: i64,
        cycle: i64,
        gold: i64,
    ) -> bool {
        if good < 0
            || selection < 0
            || start < 0
            || !(0..=2).contains(&cycle)
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_shop_ui.is_none()
            || self.native_class_ui.is_none()
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        let Some(goods) = self.camp.as_ref().unwrap().node().map(|_| self.camp.as_ref().unwrap().shop_goods()) else {
            return false;
        };
        if good >= goods.len() as i64 || gold < goods[good as usize].price {
            return false;
        }
        self.native_shop_shot_with_rollback(|g| {
            g.native_shop_ui_job = None;
            g.shop_sel = good;
            g.gold = gold;
            if !g.setup_native_shop_recipients()
                || g.native_shop_mode != "recipient_equipment"
                || selection >= g.shop_recipients.len() as i64
            {
                return false;
            }
            let (normalized_start, visible) =
                campaign::native_three_row_window(g.shop_recipients.len() as i64, selection, start);
            if visible == 0 || normalized_start != start {
                return false;
            }
            g.shop_recipient_sel = selection;
            g.native_shop_recipient_start = start;
            g.native_shop_recipient_cycle = cycle;
            g.compose_native_shop_recipient().is_some()
        })
    }

    /// setNativeShopEquipShotState 只公開正式獨立裝備 owner 的穩定狀態。角色與已占用
    /// 物品格都來自通過驗證的 typed/raw 隊伍，不接受注入的 record、能力或 item ID；
    /// 私有 Game 候選確保任何拒絕都不會留下部分狀態。
    ///
    /// Go：`native_shop_ui.go:502`，`func (g *Game) setNativeShopEquipShotState( mode string, unit, item, start, gold int, ) bool`
    pub(crate) fn set_native_shop_equip_shot_state(
        &mut self,
        mode: &str,
        unit: i64,
        item: i64,
        start: i64,
        gold: i64,
    ) -> bool {
        if self.shot_path.is_empty()
            || (mode != "roster" && mode != "panel")
            || unit < 0
            || item < 0
            || start < 0
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_shop_ui.is_none()
            || self.native_class_ui.is_none()
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        self.native_shop_shot_with_rollback(|g| {
            g.native_shop_ui_job = None;
            g.gold = gold;
            if !g.setup_native_shop_equip_roster() || unit >= g.party_join_order.len() as i64 {
                return false;
            }
            let (normalized_start, visible) =
                campaign::native_two_column_window(g.party_join_order.len() as i64, unit, start);
            if visible == 0 || normalized_start != start {
                return false;
            }
            g.native_shop_equip_unit_sel = unit;
            g.native_shop_equip_roster_top = start;
            if mode == "roster" {
                if item != 0 {
                    return false;
                }
                return g.compose_native_shop_equip_roster_frame().is_some();
            }
            let Ok((_, actor)) = g.native_shop_equip_unit() else {
                return false;
            };
            if item >= native_item_raw_slots(actor).len() as i64 {
                return false;
            }
            let Ok(pixels) = g.render_native_shop_equip_items(actor, item) else {
                return false;
            };
            g.native_item_panel_base = pixels;
            g.item_sel = item;
            g.native_shop_mode = "equip_panel".into();
            g.native_shop_ui_job = None;
            true
        })
    }

    /// setNativeShopTransferShotState 只公開正式物品轉移 owner 的五個穩定
    /// 狀態。來源、物品與目的角色均由通過驗證的 typed/raw 隊伍推導；
    /// 入口不執行 mutation，私有 Game 候選確保任何拒絕都不留部分狀態。
    ///
    /// Go：`native_shop_ui.go:555`，`func (g *Game) setNativeShopTransferShotState( mode string, source, item, selection, start, gold int, ) bool`
    pub(crate) fn set_native_shop_transfer_shot_state(
        &mut self,
        mode: &str,
        source: i64,
        item: i64,
        selection: i64,
        start: i64,
        gold: i64,
    ) -> bool {
        if self.shot_path.is_empty()
            || !matches!(mode, "intro" | "source" | "items" | "dest_prompt" | "dest")
            || source < 0
            || item < 0
            || selection < 0
            || start < 0
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_shop_ui.is_none()
            || self.native_class_ui.is_none()
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        self.native_shop_shot_with_rollback(|g| {
            g.native_shop_ui_job = None;
            g.gold = gold;
            if !g.setup_native_shop_transfer() {
                return false;
            }
            g.native_shop_ui_job = None;
            if mode == "intro" {
                if source != 0 || item != 0 || selection != 0 || start != 0 {
                    return false;
                }
                return g.compose_native_shop_transfer_message().is_some();
            }

            g.open_native_shop_transfer_source_roster();
            g.native_shop_ui_job = None;
            if source >= g.native_shop_transfer_ids.len() as i64 {
                return false;
            }
            let (normalized_start, visible) =
                campaign::native_two_column_window(g.native_shop_transfer_ids.len() as i64, source, start);
            if mode == "source" {
                if item != 0 || selection != 0 || visible == 0 || normalized_start != start {
                    return false;
                }
                g.native_shop_transfer_sel = source;
                g.native_shop_transfer_top = start;
                return g.compose_native_shop_transfer_frame(&["transfer_source", "transfer_dest"]).is_some();
            }

            g.native_shop_transfer_source = g.native_shop_transfer_ids[source as usize];
            if !g.open_native_shop_transfer_items() {
                return false;
            }
            g.native_shop_ui_job = None;
            if item >= g.native_shop_transfer_items.len() as i64 {
                return false;
            }
            let (item_start, item_visible) =
                campaign::native_two_column_window(g.native_shop_transfer_items.len() as i64, item, start);
            if mode == "items" {
                if selection != 0 || item_visible == 0 || item_start != start {
                    return false;
                }
                g.native_shop_transfer_sel = item;
                g.native_shop_transfer_top = start;
                return g.compose_native_shop_transfer_frame(&["transfer_items"]).is_some();
            }

            g.native_shop_transfer_item = g.native_shop_transfer_items[item as usize];
            g.native_shop_mode = "transfer_dest_prompt".into();
            if mode == "dest_prompt" {
                if selection != 0 || start != 0 {
                    return false;
                }
                return g.compose_native_shop_transfer_message().is_some();
            }

            g.open_native_shop_transfer_destination_roster();
            g.native_shop_ui_job = None;
            if selection >= g.native_shop_transfer_ids.len() as i64 {
                return false;
            }
            let (dest_start, dest_visible) =
                campaign::native_two_column_window(g.native_shop_transfer_ids.len() as i64, selection, start);
            if dest_visible == 0 || dest_start != start {
                return false;
            }
            g.native_shop_transfer_sel = selection;
            g.native_shop_transfer_top = start;
            g.compose_native_shop_transfer_frame(&["transfer_source", "transfer_dest"]).is_some()
        })
    }

    /// setNativeShopTransferSuccessShotState 在私有 party map 上執行正式成功交易，
    /// 再公開交易後的來源提示或角色物品清單。任何拒絕都不得改動呼叫者 roster。
    ///
    /// Go：`native_shop_ui.go:666`，`func (g *Game) setNativeShopTransferSuccessShotState( mode string, source, item, destination, postSource, selection, start, gold int, ) bool`
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn set_native_shop_transfer_success_shot_state(
        &mut self,
        mode: &str,
        source: i64,
        item: i64,
        destination: i64,
        post_source: i64,
        selection: i64,
        start: i64,
        gold: i64,
    ) -> bool {
        if self.shot_path.is_empty()
            || (mode != "success_intro" && mode != "success_items")
            || source < 0
            || item < 0
            || destination < 0
            || post_source < 0
            || selection < 0
            || start < 0
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_shop_ui.is_none()
            || self.native_class_ui.is_none()
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        self.native_shop_shot_with_rollback(|g| {
            g.native_shop_ui_job = None;
            g.gold = gold;
            if !g.setup_native_shop_transfer() {
                return false;
            }
            g.native_shop_ui_job = None;
            g.open_native_shop_transfer_source_roster();
            g.native_shop_ui_job = None;
            if source >= g.native_shop_transfer_ids.len() as i64 {
                return false;
            }
            g.native_shop_transfer_source = g.native_shop_transfer_ids[source as usize];
            if !g.open_native_shop_transfer_items() {
                return false;
            }
            g.native_shop_ui_job = None;
            if item >= g.native_shop_transfer_items.len() as i64 {
                return false;
            }
            g.native_shop_transfer_item = g.native_shop_transfer_items[item as usize];
            g.open_native_shop_transfer_destination_roster();
            g.native_shop_ui_job = None;
            if destination >= g.native_shop_transfer_ids.len() as i64 {
                return false;
            }
            let destination_id = g.native_shop_transfer_ids[destination as usize];
            if !g.apply_native_shop_transfer(destination_id)
                || !g.return_to_native_shop_transfer_loop()
                || g.gold != gold
            {
                return false;
            }
            g.native_shop_ui_job = None;
            if mode == "success_intro" {
                if post_source != 0 || selection != 0 || start != 0 {
                    return false;
                }
                return g.compose_native_shop_transfer_message().is_some();
            }

            g.open_native_shop_transfer_source_roster();
            g.native_shop_ui_job = None;
            if post_source >= g.native_shop_transfer_ids.len() as i64 {
                return false;
            }
            g.native_shop_transfer_source = g.native_shop_transfer_ids[post_source as usize];
            if !g.open_native_shop_transfer_items() {
                return false;
            }
            g.native_shop_ui_job = None;
            if selection >= g.native_shop_transfer_items.len() as i64 {
                return false;
            }
            let (normalized_start, visible) =
                campaign::native_two_column_window(g.native_shop_transfer_items.len() as i64, selection, start);
            if visible == 0 || normalized_start != start {
                return false;
            }
            g.native_shop_transfer_sel = selection;
            g.native_shop_transfer_top = start;
            g.compose_native_shop_transfer_frame(&["transfer_items"]).is_some()
        })
    }

    /// setNativeShopSellShotState exposes only stable states already owned by the
    /// production sell compositor. The caller must have materialized a complete
    /// typed/raw party; this adapter never invents actors, items, flags, or prices.
    ///
    /// Go：`native_shop_ui.go:752`，`func (g *Game) setNativeShopSellShotState( mode string, unit, selection, start, cycle, gold int, ) bool`
    pub(crate) fn set_native_shop_sell_shot_state(
        &mut self,
        mode: &str,
        unit: i64,
        selection: i64,
        start: i64,
        cycle: i64,
        gold: i64,
    ) -> bool {
        if (mode != "roster" && mode != "items")
            || unit < 0
            || selection < 0
            || start < 0
            || !(0..=2).contains(&cycle)
            || !(0..=99999999).contains(&gold)
            || self.camp.is_none()
            || self.native_shop_ui.is_none()
            || self.native_class_ui.is_none()
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        if !self.native_shop_shot_node_admitted() {
            return false;
        }
        self.native_shop_shot_with_rollback(|g| {
            g.native_shop_ui_job = None;
            g.gold = gold;
            g.native_shop_sell_roster_cycle = cycle;
            if !g.setup_native_shop_sell_roster() || unit >= g.party_join_order.len() as i64 {
                return false;
            }
            g.shop_sell_unit_sel = unit;
            if mode == "roster" {
                let (normalized, visible) =
                    campaign::native_two_column_window(g.party_join_order.len() as i64, selection, start);
                if selection != unit || visible == 0 || normalized != start {
                    return false;
                }
                g.native_shop_sell_roster_top = start;
                return g.compose_native_shop_sell_frame("sell_roster").is_some();
            }
            if !g.setup_native_shop_sell_items() {
                return false;
            }
            let (normalized, visible) =
                campaign::native_two_column_window(g.native_shop_sell_item_ids.len() as i64, selection, start);
            if visible == 0 || normalized != start {
                return false;
            }
            g.shop_sell_slot_sel = selection;
            g.native_shop_sell_item_top = start;
            g.compose_native_shop_sell_frame("sell_items").is_some()
        })
    }

    /// setNativeShopSellConfirmShotState exposes the stable Yes/No state only
    /// after the production sell owner has admitted a real actor and active raw
    /// inventory item. Price and text still come from the tracked native effect
    /// row; this adapter cannot inject either value.
    ///
    /// Go：`native_shop_ui.go:840`，`func (g *Game) setNativeShopSellConfirmShotState( unit, item, choice, pulse, gold int, ) bool`
    pub(crate) fn set_native_shop_sell_confirm_shot_state(
        &mut self,
        unit: i64,
        item: i64,
        choice: i64,
        pulse: i64,
        gold: i64,
    ) -> bool {
        if unit < 0
            || item < 0
            || !(0..=1).contains(&choice)
            || !(0..=3).contains(&pulse)
            || !(0..=99999999).contains(&gold)
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        self.native_shop_shot_with_rollback(|g| {
            g.native_shop_ui_job = None;
            g.gold = gold;
            if !g.setup_native_shop_sell_roster() || unit >= g.party_join_order.len() as i64 {
                return false;
            }
            g.shop_sell_unit_sel = unit;
            if !g.setup_native_shop_sell_items() || item >= g.native_shop_sell_item_ids.len() as i64 {
                return false;
            }
            g.shop_sell_slot_sel = item;
            g.native_shop_mode = "sell_confirm".into();
            g.native_shop_sell_confirm_sel = choice;
            g.native_shop_ui_pulse = pulse;
            g.compose_native_shop_sell_frame("sell_confirm").is_some()
        })
    }

    /// setNativeShopSellSuccessShotState is a bounded screenshot oracle for the
    /// production sell-success owner. "timeline" exposes one existing success
    /// frame without publishing the staged transaction. "credit" runs the first
    /// production callback and exposes one existing upward-odometer frame while
    /// the staged unit remains unpublished. "return" runs both callbacks, then
    /// exposes the stable roster. It never accepts injected item IDs, prices,
    /// frames, or post-sale gold.
    ///
    /// Go：`native_shop_ui.go:899`，`func (g *Game) setNativeShopSellSuccessShotState( phase string, unit, item, state, gold int, ) bool`
    pub(crate) fn set_native_shop_sell_success_shot_state(
        &mut self,
        phase: &str,
        unit: i64,
        item: i64,
        state: i64,
        gold: i64,
    ) -> bool {
        if self.shot_path.is_empty()
            || !matches!(phase, "timeline" | "credit" | "return")
            || unit < 0
            || item < 0
            || state < 0
            || !(0..=99999999).contains(&gold)
            || self.native_shop_mode != "menu"
        {
            return false;
        }
        self.native_shop_shot_with_rollback(|g| {
            if !g.set_native_shop_sell_confirm_shot_state(unit, item, 0, 0, gold)
                || !g.begin_native_shop_sell_success()
                || g.native_shop_ui_job.as_ref().is_none_or(|job| job.timeline.is_empty())
            {
                return false;
            }
            if phase == "timeline" {
                return g.publish_native_shop_shot_timeline_step(state);
            }

            let Some(after) = g.native_shop_ui_job.as_mut().and_then(|job| job.after.take()) else {
                return false;
            };
            g.native_shop_ui_job = None;
            after(g);
            if phase == "credit" {
                if g.native_shop_mode != "sell_success" || g.native_shop_ui_job.is_none() {
                    return false;
                }
                return g.publish_native_shop_shot_timeline_step(state);
            }
            if state > 2 {
                return false;
            }
            if g.native_shop_mode == "sell_success"
                && let Some(credit_after) = g.native_shop_ui_job.as_mut().and_then(|job| job.after.take())
            {
                g.native_shop_ui_job = None;
                credit_after(g);
            }
            if g.native_shop_mode != "sell_roster" || g.native_shop_has_pending_unit {
                return false;
            }
            // returnToNativeShopSellRoster owns the opening job. This hook exposes
            // the stable target after that formal return without inventing a frame.
            g.native_shop_ui_job = None;
            g.native_shop_sell_roster_cycle = state;
            g.compose_native_shop_sell_frame("sell_roster").is_some()
        })
    }

    /// 把目前工作時間軸的第 `state` 步換成「單步、持續 24 小時」的工作，畫面停在那一格且 callback 已移除，
    /// 擷取的畫格不會提交交易。步驟不存在或畫格、色盤不完整時回 false。
    ///
    /// Go：`native_shop_ui.go:947` 與 `:984` 兩處相同的內嵌段落。
    fn publish_native_shop_shot_timeline_step(&mut self, state: i64) -> bool {
        let Some(job) = self.native_shop_ui_job.as_ref() else {
            return false;
        };
        let Some(selected) = usize::try_from(state).ok().and_then(|i| job.timeline.get(i)) else {
            return false;
        };
        if selected.frame.len() != 320 * 200 || selected.palette.is_empty() {
            return false;
        }
        // Keep Draw on the selected production frame. The screenshot adapter
        // deliberately removes the callback so no captured frame can commit.
        let mut selected = selected.clone();
        selected.duration = GoDuration(24 * 3600 * 1_000_000_000);
        self.native_shop_ui_job = Some(NativeClassUIJob { timeline: vec![selected], ..Default::default() });
        true
    }
}
