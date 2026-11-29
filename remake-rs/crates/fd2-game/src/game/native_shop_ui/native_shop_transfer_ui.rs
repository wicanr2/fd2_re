use super::*;

/// 轉讓訊息畫面的四種模式（`composeNativeShopTransferMessage` 的分支）。
const NATIVE_SHOP_TRANSFER_MESSAGE_MODES: [&str; 4] =
    ["transfer_intro", "transfer_dest_prompt", "transfer_empty", "transfer_full"];

/// 角色可轉讓的道具（緊湊索引，依背包順序）；物品欄投影無效時回傳 `None`。
///
/// Go：`native_shop_transfer_ui.go:282`，`func nativeShopTransferItemSlots(unit battle.Unit) ([]int, bool)`
pub(crate) fn native_shop_transfer_item_slots(unit: &battle::Unit) -> Option<Vec<i64>> {
    battle::validate_native_inventory_projection(Some(unit)).ok()?;
    let mut slots = Vec::with_capacity(unit.inventory.len());
    for compact in 0..unit.inventory.len() as i64 {
        if battle::native_inventory_compact_eligible(&unit.native_inventory_flags, &unit.inventory_slots, compact)
            .ok()?
        {
            slots.push(compact);
        }
    }
    Some(slots)
}

impl Game {
    /// 轉讓的訊息、名冊與道具清單輸入。
    ///
    /// Go：`native_shop_ui.go:2072`，`handleNativeShopInputState` 的 `transfer_*` 分支
    pub(super) fn handle_native_shop_transfer(&mut self, input: &TickInput, enter: bool) {
        let escape = input.is_just_pressed(Key::Escape);
        let delta = native_shop_direction(input);
        match self.native_shop_mode.as_str() {
            "transfer_intro" if enter || escape => self.close_native_shop_then(
                Game::begin_native_shop_transfer_message_closing,
                Game::open_native_shop_transfer_source_roster,
            ),
            "transfer_empty" | "transfer_full" if enter || escape => {
                self.close_native_shop_then(Game::begin_native_shop_transfer_message_closing, |g: &mut Game| {
                    if !g.return_to_native_shop_transfer_loop() {
                        g.native_shop_mode.clear();
                        g.msg = "原版商店 transfer source prompt 無法還原".into();
                    }
                })
            }
            "transfer_dest_prompt" if enter || escape => self.close_native_shop_then(
                Game::begin_native_shop_transfer_message_closing,
                Game::open_native_shop_transfer_destination_roster,
            ),
            "transfer_source" | "transfer_dest" => {
                let count = self.native_shop_transfer_ids.len() as i64;
                if delta != 0 {
                    self.native_shop_transfer_sel =
                        campaign::advance_native_two_column_selection(self.native_shop_transfer_sel, count, delta);
                    self.native_shop_transfer_top = campaign::native_two_column_window(
                        count,
                        self.native_shop_transfer_sel,
                        self.native_shop_transfer_top,
                    )
                    .0;
                }
                if escape {
                    if self.native_shop_mode == "transfer_source" {
                        self.close_native_shop_then(Game::begin_native_shop_transfer_roster_closing, |g: &mut Game| {
                            g.native_shop_mode = "menu".into();
                            g.native_shop_service_sel = 3;
                            g.begin_native_shop_service_opening();
                        });
                    } else if !self.begin_native_shop_transfer_destination_cancel() {
                        self.native_shop_mode.clear();
                        self.msg = "原版商店 transfer destination cancel 無法還原".into();
                    }
                    return;
                }
                if !enter || count == 0 {
                    return;
                }
                let selected = self.native_shop_transfer_ids[self.native_shop_transfer_sel as usize];
                if self.native_shop_mode == "transfer_source" {
                    self.close_native_shop_then(
                        Game::begin_native_shop_transfer_roster_closing,
                        move |g: &mut Game| {
                            g.native_shop_transfer_source = selected;
                            // Go 以零值 `battle.Unit` 讀缺席的名冊鍵，投影驗證會失敗。
                            let Some(items) = g.party_roster.get(&selected).and_then(native_shop_transfer_item_slots)
                            else {
                                g.native_shop_mode.clear();
                                g.msg = "原版 transfer source raw 對映不一致".into();
                                return;
                            };
                            if items.is_empty() {
                                g.native_shop_mode = "transfer_empty".into();
                                if !g.begin_native_shop_transfer_message_opening() {
                                    g.native_shop_mode.clear();
                                }
                                return;
                            }
                            if !g.open_native_shop_transfer_items() {
                                g.native_shop_mode.clear();
                            }
                        },
                    );
                    return;
                }
                self.close_native_shop_then(Game::begin_native_shop_transfer_roster_closing, move |g: &mut Game| {
                    let flags = g.party_roster.get(&selected).map(|unit| unit.native_inventory_flags.clone());
                    let Some(Ok(count)) = flags.map(|flags| battle::native_inventory_available_count(&flags)) else {
                        g.native_shop_mode.clear();
                        g.msg = "原版 transfer destination flags 無法驗證".into();
                        return;
                    };
                    if count == 8 {
                        g.native_shop_transfer_dest = selected;
                        g.native_shop_mode = "transfer_full".into();
                        if !g.begin_native_shop_transfer_message_opening() {
                            g.native_shop_mode.clear();
                        }
                        return;
                    }
                    if !g.apply_native_shop_transfer(selected) || !g.return_to_native_shop_transfer_loop() {
                        g.native_shop_mode.clear();
                        g.msg = "原版 transfer transaction 無法還原".into();
                    }
                });
            }
            "transfer_items" => {
                let count = self.native_shop_transfer_items.len() as i64;
                if delta != 0 {
                    self.native_shop_transfer_sel =
                        campaign::advance_native_two_column_selection(self.native_shop_transfer_sel, count, delta);
                    self.native_shop_transfer_top = campaign::native_two_column_window(
                        count,
                        self.native_shop_transfer_sel,
                        self.native_shop_transfer_top,
                    )
                    .0;
                }
                if escape {
                    self.close_native_shop_then(Game::begin_native_shop_transfer_items_closing, |g: &mut Game| {
                        if !g.return_to_native_shop_transfer_loop() {
                            g.native_shop_mode.clear();
                        }
                    });
                    return;
                }
                if enter && count != 0 {
                    let compact = self.native_shop_transfer_items[self.native_shop_transfer_sel as usize];
                    self.close_native_shop_then(Game::begin_native_shop_transfer_items_closing, move |g: &mut Game| {
                        g.native_shop_transfer_item = compact;
                        g.native_shop_mode = "transfer_dest_prompt".into();
                        if !g.begin_native_shop_transfer_message_opening() {
                            g.native_shop_mode.clear();
                        }
                    });
                }
            }
            _ => {}
        }
    }

    /// 檢查隊伍資料、清空轉讓狀態並開啟來源提示；資料不全或展開失敗時回 false。
    ///
    /// Go：`native_shop_transfer_ui.go:8`，`func (g *Game) setupNativeShopTransfer() bool`
    pub(crate) fn setup_native_shop_transfer(&mut self) -> bool {
        if self.party_join_order.is_empty() {
            return false;
        }
        for id in &self.party_join_order {
            let valid = self.party_roster.get(id).is_some_and(|unit| {
                unit.has_native_identity
                    && unit.has_map_selector_key
                    && battle::validate_native_inventory_projection(Some(unit)).is_ok()
            });
            if !valid {
                return false;
            }
        }
        self.return_to_native_shop_transfer_loop()
    }

    /// 清空轉讓的來源、道具與目的，回到來源提示並播放六幀展開。
    ///
    /// Go：`native_shop_transfer_ui.go:29`，`func (g *Game) returnToNativeShopTransferLoop() bool`
    pub(crate) fn return_to_native_shop_transfer_loop(&mut self) -> bool {
        self.native_shop_mode = "transfer_intro".into();
        self.native_shop_transfer_source = -1;
        self.native_shop_transfer_item = -1;
        self.native_shop_transfer_items.clear();
        self.native_shop_transfer_dest = -1;
        self.native_shop_transfer_ids.clear();
        self.native_shop_transfer_sel = 0;
        self.native_shop_transfer_top = 0;
        self.begin_native_shop_transfer_message_opening()
    }

    /// 目的名冊按 Escape：先收名冊五幀，`after` 才回來源提示。狀態不對或合成失敗時不改模式並回 false。
    ///
    /// Go：`native_shop_transfer_ui.go:44`，`func (g *Game) beginNativeShopTransferDestinationCancel() bool`
    pub(crate) fn begin_native_shop_transfer_destination_cancel(&mut self) -> bool {
        if self.native_shop_mode != "transfer_dest" || self.native_shop_ui_job.is_some() {
            return false;
        }
        self.begin_native_shop_transfer_roster_closing(Some(Box::new(|g: &mut Game| {
            if !g.return_to_native_shop_transfer_loop() {
                g.native_shop_mode.clear();
                g.msg = "原版商店 transfer source prompt 無法還原".into();
            }
        })))
    }

    /// 以目前模式合成轉讓畫面；模式不在 `modes` 或合成失敗時回傳 `None`。
    ///
    /// Go `composeNativeShopTransferMessage`／`composeNativeShopTransferRoster`／`composeNativeShopTransferItems` 的模式
    /// 檢查；本體與在地化分支在 `compose_native_shop_transfer`（名冊在 `compose_native_shop_party_roster`）。
    pub(crate) fn compose_native_shop_transfer_frame(&mut self, modes: &[&str]) -> Option<Vec<u8>> {
        if !modes.contains(&self.native_shop_mode.as_str()) {
            return None;
        }
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok {
            return None;
        }
        self.compose_native_shop_transfer(&stable).ok()
    }

    /// Go `composeNativeShopTransferMessage`：轉讓訊息（來源提示、空欄、目的提示、滿欄）畫面。#330 第五片起轉場綁定也用它。
    pub(crate) fn compose_native_shop_transfer_message(&mut self) -> Option<Vec<u8>> {
        self.compose_native_shop_transfer_frame(&NATIVE_SHOP_TRANSFER_MESSAGE_MODES)
    }

    /// 轉讓訊息（來源提示、空欄、目的提示、滿欄）的六幀展開。
    ///
    /// Go：`native_shop_transfer_ui.go:137`，`func (g *Game) beginNativeShopTransferMessageOpening() bool`
    pub(crate) fn begin_native_shop_transfer_message_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_transfer_frame(&NATIVE_SHOP_TRANSFER_MESSAGE_MODES);
        let ok = self.begin_native_shop_list_opening(composed);
        if ok && self.cutscene_log {
            eprintln!("[shop] {} ready", self.native_shop_mode);
        }
        ok
    }

    /// 轉讓訊息的五幀收合。
    ///
    /// Go：`native_shop_transfer_ui.go:154`，`func (g *Game) beginNativeShopTransferMessageClosing(after func()) bool`
    pub(crate) fn begin_native_shop_transfer_message_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_transfer_frame(&NATIVE_SHOP_TRANSFER_MESSAGE_MODES);
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 開啟來源名冊（完整隊伍）並播放六幀展開。
    ///
    /// Go：`native_shop_transfer_ui.go:173`，`func (g *Game) openNativeShopTransferSourceRoster()`
    pub(crate) fn open_native_shop_transfer_source_roster(&mut self) {
        self.native_shop_mode = "transfer_source".into();
        self.native_shop_transfer_ids = self.party_join_order.clone();
        self.native_shop_transfer_sel = 0;
        self.native_shop_transfer_top = 0;
        self.begin_native_shop_transfer_roster_opening();
    }

    /// 開啟目的名冊並播放六幀展開。已證實：0x2f8ea 再以完整隊伍呼叫 0x2e6b8，沒有排除來源角色；選自己會依原始
    /// 背包順序執行 remove→append，並以未裝備狀態放到尾端。
    ///
    /// Go：`native_shop_transfer_ui.go:183`，`func (g *Game) openNativeShopTransferDestinationRoster()`
    pub(crate) fn open_native_shop_transfer_destination_roster(&mut self) {
        self.native_shop_mode = "transfer_dest".into();
        self.native_shop_transfer_ids = self.party_join_order.clone();
        self.native_shop_transfer_sel = 0;
        self.native_shop_transfer_top = 0;
        self.begin_native_shop_transfer_roster_opening();
    }

    /// 轉讓名冊的六幀展開。
    ///
    /// Go：`native_shop_transfer_ui.go:246`，`func (g *Game) beginNativeShopTransferRosterOpening() bool`
    pub(crate) fn begin_native_shop_transfer_roster_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_transfer_frame(&["transfer_source", "transfer_dest"]);
        self.begin_native_shop_list_opening(composed)
    }

    /// 轉讓名冊的五幀收合。
    ///
    /// Go：`native_shop_transfer_ui.go:263`，`func (g *Game) beginNativeShopTransferRosterClosing(after func()) bool`
    pub(crate) fn begin_native_shop_transfer_roster_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_transfer_frame(&["transfer_source", "transfer_dest"]);
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 讀出來源角色可轉讓的道具並開啟道具清單；沒有道具或資料不全時回 false。
    ///
    /// Go：`native_shop_transfer_ui.go:301`，`func (g *Game) openNativeShopTransferItems() bool`
    pub(crate) fn open_native_shop_transfer_items(&mut self) -> bool {
        let Some(items) =
            self.party_roster.get(&self.native_shop_transfer_source).and_then(native_shop_transfer_item_slots)
        else {
            return false;
        };
        if items.is_empty() {
            return false;
        }
        self.native_shop_transfer_items = items;
        self.native_shop_transfer_sel = 0;
        self.native_shop_transfer_top = 0;
        self.native_shop_mode = "transfer_items".into();
        self.begin_native_shop_transfer_items_opening()
    }

    /// 轉讓道具清單的六幀展開。
    ///
    /// Go：`native_shop_transfer_ui.go:363`，`func (g *Game) beginNativeShopTransferItemsOpening() bool`
    pub(crate) fn begin_native_shop_transfer_items_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_transfer_frame(&["transfer_items"]);
        self.begin_native_shop_list_opening(composed)
    }

    /// 轉讓道具清單的五幀收合。
    ///
    /// Go：`native_shop_transfer_ui.go:380`，`func (g *Game) beginNativeShopTransferItemsClosing(after func()) bool`
    pub(crate) fn begin_native_shop_transfer_items_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_transfer_frame(&["transfer_items"]);
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 把選定道具從來源移到目的（可為同一人），重算來源的裝備數值；失敗時名冊不變並回 false。
    ///
    /// Go：`native_shop_transfer_ui.go:399`，`func (g *Game) applyNativeShopTransfer(destinationID int) bool`
    pub(crate) fn apply_native_shop_transfer(&mut self, destination_id: i64) -> bool {
        let source_id = self.native_shop_transfer_source;
        let (Some(source), Some(destination)) =
            (self.party_roster.get(&source_id), self.party_roster.get(&destination_id))
        else {
            return false;
        };
        if self.native_shop_transfer_item < 0 || self.native_shop_transfer_item >= source.inventory.len() as i64 {
            return false;
        }
        let mut units = vec![clone_native_shop_unit(source)];
        if source_id != destination_id {
            units.push(clone_native_shop_unit(destination));
        }
        let dest = units.len() - 1;
        if battle::transfer_native_inventory_item(&mut units, Some(0), self.native_shop_transfer_item, Some(dest))
            .is_err()
        {
            return false;
        }
        campaign::recompute_equipment(units.first_mut(), &self.shop_item_stats);
        if source_id != destination_id {
            self.party_roster.insert(destination_id, units.pop().expect("轉讓有目的角色"));
        }
        self.party_roster.insert(source_id, units.pop().expect("轉讓有來源角色"));
        true
    }

    pub(super) fn compose_native_shop_transfer(&mut self, stable: &[u8]) -> Result<Vec<u8>> {
        let selected = self.native_shop_transfer_sel;
        let top = self.native_shop_transfer_top;
        if matches!(self.native_shop_mode.as_str(), "transfer_source" | "transfer_dest") {
            let ids = self.native_shop_transfer_ids.clone();
            let (frame, start) = self.compose_native_shop_party_roster(stable, &ids, selected, top, 0)?;
            self.native_shop_transfer_top = start;
            return Ok(frame);
        }
        let (assets, portrait, portrait_id, _) = self.native_shop_state();
        if self.native_shop_mode == "transfer_items" {
            let unit = self
                .party_roster
                .get(&self.native_shop_transfer_source)
                .ok_or_else(|| game_err!("轉讓缺少來源角色"))?;
            let items = self
                .native_shop_transfer_items
                .iter()
                .map(|&slot| usize::try_from(slot).ok().and_then(|i| unit.inventory.get(i)).copied())
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| game_err!("轉讓道具索引無效"))?;
            let (start, _) = campaign::native_two_column_window(items.len() as i64, selected, top);
            if self.native_shop_text_localized() {
                // Go `composeNativeShopTransferItems`（`native_shop_transfer_ui.go:347`）的在地化分支。
                let frame = self.compose_localized_native_shop_item_ids(
                    stable,
                    &items,
                    start,
                    selected,
                    battle::NATIVE_FACILITY_THREE_QUARTER_PRICE,
                )?;
                self.native_shop_transfer_top = start;
                return Ok(frame);
            }
            let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("轉讓缺少物品素材"))?;
            let frame = campaign::compose_native_shop_item_list_frame(
                stable,
                assets,
                &ui.item_assets,
                &items,
                start,
                selected,
                &ui.effect_rows,
                battle::NATIVE_FACILITY_THREE_QUARTER_PRICE,
            )?;
            self.native_shop_transfer_top = start;
            return Ok(frame);
        }
        if self.native_shop_text_localized() {
            return self.compose_localized_native_shop_transfer_message(stable, &portrait, portrait_id);
        }
        let shared = self.native_class_ui.as_ref().ok_or_else(|| game_err!("轉讓缺少設施素材"))?;
        if self.native_shop_mode == "transfer_full" {
            let dest =
                self.party_roster.get(&self.native_shop_transfer_dest).ok_or_else(|| game_err!("轉讓缺少目的角色"))?;
            return Ok(campaign::compose_native_shop_purchase_recipient_full(
                stable,
                &shared.dialogue,
                &portrait,
                portrait_id,
                shared.strings.as_ref(),
                shared.font.as_ref(),
                self.native_shop_variant,
                dest.native_identity + 1,
            )?);
        }
        let (message, name_index) = match self.native_shop_mode.as_str() {
            "transfer_empty" => (
                campaign::NATIVE_SHOP_TRANSFER_EMPTY_SOURCE,
                self.party_roster
                    .get(&self.native_shop_transfer_source)
                    .ok_or_else(|| game_err!("轉讓缺少來源角色"))?
                    .native_identity
                    + 1,
            ),
            "transfer_dest_prompt" => (campaign::NATIVE_SHOP_TRANSFER_DESTINATION_PROMPT, -1),
            _ => (campaign::NATIVE_SHOP_TRANSFER_SOURCE_PROMPT, -1),
        };
        Ok(campaign::compose_native_shop_transfer_message(
            stable,
            &shared.dialogue,
            &portrait,
            portrait_id,
            shared.strings.as_ref(),
            shared.font.as_ref(),
            message,
            name_index,
        )?)
    }

    /// 轉讓訊息的在地化分支：來源提示、目的提示、來源沒有可轉道具、目的滿欄。
    ///
    /// Go `composeNativeShopTransferMessage`（`native_shop_transfer_ui.go:57`）四個模式的在地化分支
    /// （`:65`、`:78`、`:95`、`:117`）。與原版分支相同，模式以外的值當成來源提示。
    fn compose_localized_native_shop_transfer_message(
        &mut self,
        stable: &[u8],
        portrait: &dato::Frame,
        portrait_id: i64,
    ) -> Result<Vec<u8>> {
        let named = |g: &Game, id: i64, what: &str| -> Result<String> {
            let unit = g.party_roster.get(&id).ok_or_else(|| game_err!("轉讓缺少{what}角色"))?;
            if !unit.has_native_identity {
                return Err(game_err!("轉讓{what}角色缺少原版身分"));
            }
            Ok(g.locale_entities
                .as_ref()
                .ok_or_else(|| game_err!("localized character catalog is unavailable"))?
                .character_name(unit.native_identity)?)
        };
        let (key, args) = match self.native_shop_mode.as_str() {
            "transfer_dest_prompt" => ("shop.transfer.destination_prompt", Vec::new()),
            "transfer_empty" => (
                "shop.transfer.empty_source",
                vec![localization::FormatArg::Str(named(self, self.native_shop_transfer_source, "來源")?)],
            ),
            "transfer_full" => (
                "shop.recipient.full",
                vec![localization::FormatArg::Str(named(self, self.native_shop_transfer_dest, "目的")?)],
            ),
            _ => ("shop.transfer.source_prompt", Vec::new()),
        };
        self.compose_localized_native_shop_plain_message(stable, portrait, portrait_id, key, &args)
    }
}
