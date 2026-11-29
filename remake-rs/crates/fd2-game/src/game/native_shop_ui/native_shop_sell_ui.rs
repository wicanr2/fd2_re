//! Go 來源：`remake/cmd/fd2/native_shop_sell_ui.go` 與 `native_shop_ui.go` 的 `sell_*` 輸入分支。

use super::*;

/// 角色物品欄裡有效格的道具編號（依原始格序）；欄位長度不對時回傳 `None`。
///
/// Go：`native_shop_sell_ui.go:146`，`func nativeShopActiveItemIDs(unit battle.Unit) ([]int, bool)`
pub(crate) fn native_shop_active_item_ids(unit: &battle::Unit) -> Option<Vec<i64>> {
    if unit.inventory_slots.len() != 8 || unit.native_inventory_flags.len() != 8 {
        return None;
    }
    Some(
        unit.native_inventory_flags
            .iter()
            .zip(&unit.inventory_slots)
            .filter_map(|(&flag, &id)| (flag & 0x80 == 0).then_some(id))
            .collect(),
    )
}

impl Game {
    /// 販賣名冊、道具清單、空欄訊息與販賣確認的輸入。
    ///
    /// Go：`native_shop_ui.go:1917`，`handleNativeShopInputState` 的 `sell_roster`、`sell_empty`、`sell_items`、
    /// `sell_confirm` 分支
    pub(super) fn handle_native_secret_sale(&mut self, input: &TickInput, enter: bool) {
        let just = |key| input.is_just_pressed(key);
        let escape = just(Key::Escape);
        let delta = native_shop_direction(input);
        match self.native_shop_mode.as_str() {
            "sell_roster" => {
                let count = self.party_join_order.len() as i64;
                if delta != 0 {
                    self.shop_sell_unit_sel =
                        campaign::advance_native_two_column_selection(self.shop_sell_unit_sel, count, delta);
                    self.native_shop_sell_roster_top = campaign::native_two_column_window(
                        count,
                        self.shop_sell_unit_sel,
                        self.native_shop_sell_roster_top,
                    )
                    .0;
                }
                if escape {
                    self.close_native_shop_then(Game::begin_native_shop_sell_roster_closing, |g: &mut Game| {
                        g.native_shop_mode = "menu".into();
                        g.native_shop_service_sel = 1;
                        g.begin_native_shop_service_opening();
                        if g.cutscene_log {
                            eprintln!("[shop] sell menu returned");
                        }
                    });
                    return;
                }
                if enter && count != 0 {
                    let Some(items) =
                        self.native_secret_sale_unit().ok().and_then(|(_, unit)| native_shop_active_item_ids(unit))
                    else {
                        self.msg = "原版 sell inventory 缺少 raw 資料".into();
                        return;
                    };
                    let empty = items.is_empty();
                    self.close_native_shop_then(Game::begin_native_shop_sell_roster_closing, move |g: &mut Game| {
                        if empty {
                            g.native_shop_mode = "sell_empty".into();
                            if !g.begin_native_shop_sell_empty_opening() {
                                g.msg = "原版 sell empty 訊息無法還原".into();
                                g.setup_native_shop_sell_roster();
                            }
                            return;
                        }
                        if !g.setup_native_shop_sell_items() || !g.begin_native_shop_sell_items_opening() {
                            g.msg = "原版 sell item list 無法還原".into();
                            g.setup_native_shop_sell_roster();
                        }
                    });
                }
            }
            "sell_empty" => {
                if enter || escape {
                    self.close_native_shop_then(
                        Game::begin_native_shop_sell_empty_closing,
                        Game::return_to_native_shop_sell_roster,
                    );
                }
            }
            "sell_items" => {
                let count = self.native_shop_sell_item_ids.len() as i64;
                if delta != 0 {
                    self.shop_sell_slot_sel =
                        campaign::advance_native_two_column_selection(self.shop_sell_slot_sel, count, delta);
                    self.native_shop_sell_item_top = campaign::native_two_column_window(
                        count,
                        self.shop_sell_slot_sel,
                        self.native_shop_sell_item_top,
                    )
                    .0;
                }
                if escape {
                    self.close_native_shop_then(
                        Game::begin_native_shop_sell_items_closing,
                        Game::return_to_native_shop_sell_roster,
                    );
                    return;
                }
                if enter && count != 0 {
                    self.close_native_shop_then(Game::begin_native_shop_sell_items_closing, |g: &mut Game| {
                        g.native_shop_mode = "sell_confirm".into();
                        g.native_shop_sell_confirm_sel = 0;
                        if !g.begin_native_shop_sell_confirmation_opening() {
                            g.msg = "原版 sell confirmation 無法還原".into();
                            g.return_to_native_shop_sell_roster();
                        }
                    });
                }
            }
            "sell_confirm" => {
                if just(Key::ArrowLeft) {
                    self.native_shop_sell_confirm_sel =
                        campaign::advance_native_class_confirmation(self.native_shop_sell_confirm_sel, -1);
                    self.reset_native_shop_ui_pulse();
                }
                if just(Key::ArrowRight) {
                    self.native_shop_sell_confirm_sel =
                        campaign::advance_native_class_confirmation(self.native_shop_sell_confirm_sel, 1);
                    self.reset_native_shop_ui_pulse();
                }
                if escape || enter && self.native_shop_sell_confirm_sel == 1 {
                    self.close_native_shop_then(
                        Game::begin_native_shop_sell_confirmation_closing,
                        Game::return_to_native_shop_sell_roster,
                    );
                    return;
                }
                if enter {
                    self.close_native_shop_then(Game::begin_native_shop_sell_confirmation_closing, |g: &mut Game| {
                        if !g.begin_native_shop_sell_success() {
                            g.msg = "原版 sell transaction 無法還原".into();
                            g.return_to_native_shop_sell_roster();
                        }
                    });
                }
            }
            _ => {}
        }
    }

    /// 檢查隊伍的原版物品欄資料後切到販賣名冊；資料不全時回 false。
    ///
    /// Go：`native_shop_sell_ui.go:10`，`func (g *Game) setupNativeShopSellRoster() bool`
    pub(crate) fn setup_native_shop_sell_roster(&mut self) -> bool {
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
        self.native_shop_mode = "sell_roster".into();
        self.shop_sell_unit_sel = 0;
        self.native_shop_sell_roster_top = 0;
        true
    }

    /// 回到販賣名冊（保留游標）並播放六幀展開。
    ///
    /// Go：`native_shop_sell_ui.go:28`，`func (g *Game) returnToNativeShopSellRoster()`
    pub(crate) fn return_to_native_shop_sell_roster(&mut self) {
        let count = self.party_join_order.len() as i64;
        if count == 0 {
            self.native_shop_mode.clear();
            return;
        }
        self.shop_sell_unit_sel = self.shop_sell_unit_sel.clamp(0, count - 1);
        self.native_shop_mode = "sell_roster".into();
        self.native_shop_sell_item_ids.clear();
        self.native_shop_sell_roster_top =
            campaign::native_two_column_window(count, self.shop_sell_unit_sel, self.native_shop_sell_roster_top).0;
        self.begin_native_shop_sell_roster_opening();
        if self.cutscene_log {
            eprintln!("[shop] sell_roster ready");
        }
    }

    /// 以目前模式合成販賣畫面；模式不是 `mode` 或合成失敗時回傳 `None`。
    ///
    /// Go `composeNativeShopSellRoster`／`composeNativeShopSellItems`／`composeNativeShopSellEmpty` 的模式檢查；本體在
    /// `compose_native_secret_sale`；名冊與道具清單的在地化分支在 `compose_native_shop_party_roster` 與 `sell_items` 段。
    pub(crate) fn compose_native_shop_sell_frame(&mut self, mode: &str) -> Option<Vec<u8>> {
        if self.native_shop_mode != mode {
            return None;
        }
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok {
            return None;
        }
        self.compose_native_secret_sale(&stable).ok()
    }

    /// 販賣名冊的六幀展開。
    ///
    /// Go：`native_shop_sell_ui.go:100`，`func (g *Game) beginNativeShopSellRosterOpening() bool`
    pub(crate) fn begin_native_shop_sell_roster_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_sell_frame("sell_roster");
        self.begin_native_shop_list_opening(composed)
    }

    /// 販賣名冊的五幀收合。
    ///
    /// Go：`native_shop_sell_ui.go:117`，`func (g *Game) beginNativeShopSellRosterClosing(after func()) bool`
    pub(crate) fn begin_native_shop_sell_roster_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_sell_frame("sell_roster");
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 讀出選定角色的有效道具並切到販賣道具清單；沒有道具或資料不全時回 false。
    ///
    /// Go：`native_shop_sell_ui.go:160`，`func (g *Game) setupNativeShopSellItems() bool`
    pub(crate) fn setup_native_shop_sell_items(&mut self) -> bool {
        let Some(items) = self.native_secret_sale_unit().ok().and_then(|(_, unit)| native_shop_active_item_ids(unit))
        else {
            return false;
        };
        if items.is_empty() {
            return false;
        }
        self.native_shop_sell_item_ids = items;
        self.shop_sell_slot_sel = 0;
        self.native_shop_sell_item_top = 0;
        self.native_shop_mode = "sell_items".into();
        if self.cutscene_log {
            eprintln!("[shop] sell_items ready");
        }
        true
    }

    /// 販賣道具清單的六幀展開。
    ///
    /// Go：`native_shop_sell_ui.go:214`，`func (g *Game) beginNativeShopSellItemsOpening() bool`
    pub(crate) fn begin_native_shop_sell_items_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_sell_frame("sell_items");
        self.begin_native_shop_list_opening(composed)
    }

    /// 販賣道具清單的五幀收合。
    ///
    /// Go：`native_shop_sell_ui.go:231`，`func (g *Game) beginNativeShopSellItemsClosing(after func()) bool`
    pub(crate) fn begin_native_shop_sell_items_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_sell_frame("sell_items");
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 「沒有可賣的東西」訊息的六幀展開。
    ///
    /// Go：`native_shop_sell_ui.go:269`，`func (g *Game) beginNativeShopSellEmptyOpening() bool`
    pub(crate) fn begin_native_shop_sell_empty_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_sell_frame("sell_empty");
        self.begin_native_shop_list_opening(composed)
    }

    /// 「沒有可賣的東西」訊息的五幀收合。
    ///
    /// Go：`native_shop_sell_ui.go:286`，`func (g *Game) beginNativeShopSellEmptyClosing(after func()) bool`
    pub(crate) fn begin_native_shop_sell_empty_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_sell_frame("sell_empty");
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 販賣詢問對話框（不含選項）。
    pub(crate) fn compose_native_shop_sell_question(&mut self) -> Option<Vec<u8>> {
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok {
            return None;
        }
        self.native_secret_sale_question(&stable).ok()
    }

    /// 販賣確認的四幀選項展開。
    ///
    /// Go：`native_shop_sell_ui.go:365`，`func (g *Game) beginNativeShopSellConfirmationOpening() bool`
    pub(crate) fn begin_native_shop_sell_confirmation_opening(&mut self) -> bool {
        let Some(question) = self.compose_native_shop_sell_question() else {
            return false;
        };
        let Some(frames) = self.native_shop_confirmation_frames(&question, true) else {
            return false;
        };
        self.reset_native_shop_ui_pulse();
        let mut job = NativeClassUIJob { frames, ..Default::default() };
        self.bind_modern_facility_confirmation(&mut job, "opening", &[]);
        self.native_shop_ui_job = Some(job);
        if self.cutscene_log {
            eprintln!("[shop] sell_confirm ready");
        }
        true
    }

    /// 販賣確認先收選項四幀，再以清單收合五幀收掉對話框，最後還原穩定畫面。
    ///
    /// Go：`native_shop_sell_ui.go:381`，`func (g *Game) beginNativeShopSellConfirmationClosing(after func()) bool`
    pub(crate) fn begin_native_shop_sell_confirmation_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let Some(question) = self.compose_native_shop_sell_question() else {
            return false;
        };
        self.begin_native_shop_confirmation_dialogue_closing(&question, after)
    }

    /// 販賣成功演出：演出結束先入帳金幣並滾動數字，最後才移除道具、寫回名冊並回販賣名冊。
    ///
    /// Go：`native_shop_sell_ui.go:410`，`func (g *Game) beginNativeShopSellSuccess() bool`
    ///
    /// 入帳時間軸不帶特效遮罩（Go `native_shop_sell_ui.go:436`），沿用成功演出最後一格的 HD 描述
    /// （`inheritModernFacilitySuccess`，#330 第五片）。
    pub(crate) fn begin_native_shop_sell_success(&mut self) -> bool {
        self.try_begin_native_shop_sell_success().is_ok()
    }

    fn try_begin_native_shop_sell_success(&mut self) -> Result<()> {
        let (id, source) = self.native_secret_sale_unit()?;
        let mut staged = clone_native_shop_unit(source);
        let (item, full_price, _) = self.native_secret_sale_selection()?;
        let timeline = self.native_secret_shop_success_effect()?;
        let next_gold = campaign::sell_native_slot(
            self.gold,
            Some(&mut staged),
            self.shop_sell_slot_sel,
            full_price,
            &self.shop_item_stats,
        )?;
        let final_step = timeline.last().expect("shop success includes a final frame");
        let shop = self.native_shop_state().0.ok_or_else(|| game_err!("販賣缺少商店素材"))?;
        let (credit, credited_gold) = campaign::compose_native_gold_credit_frames(
            &final_step.frame,
            &shop.gold_roll_strip,
            self.gold,
            next_gold - self.gold,
        )?;
        if credited_gold != next_gold {
            return Err(game_err!("販賣入帳金額不一致"));
        }
        let mut credit = Self::native_secret_shop_gold_timeline(credit, final_step, false);
        inherit_modern_facility_success(final_step, &mut credit);
        let gold_text = self.snapshot_native_gold_roll(Some(shop), self.gold, next_gold, true);
        self.native_shop_pending_unit = staged;
        self.native_shop_pending_gold = next_gold;
        self.native_shop_has_pending_unit = true;
        self.native_shop_mode = "sell_success".into();
        if self.cutscene_log {
            eprintln!("[shop] sale staged item={item}");
        }
        let finish = move |g: &mut Game| {
            g.party_roster.insert(id, clone_native_shop_unit(&g.native_shop_pending_unit));
            g.native_shop_has_pending_unit = false;
            g.native_shop_pending_unit = battle::Unit::default();
            g.native_shop_sell_item_ids.clear();
            if g.cutscene_log {
                eprintln!("[shop] sale committed item={item} recipient={id} gold={}", g.gold);
            }
            g.return_to_native_shop_sell_roster();
        };
        self.native_shop_ui_job = Some(NativeClassUIJob {
            timeline,
            after: Some(Box::new(move |g| {
                // 0x2d3ff 在第一個向上 6x9 數字窗前就入帳；道具移除與重算跟在滾動之後。
                g.gold = g.native_shop_pending_gold;
                if credit.is_empty() {
                    finish(g);
                } else {
                    g.native_shop_ui_job = Some(NativeClassUIJob {
                        timeline: credit,
                        after: Some(Box::new(finish)),
                        gold_text,
                        ..Default::default()
                    });
                }
            })),
            ..Default::default()
        });
        Ok(())
    }

    fn native_secret_sale_unit(&self) -> Result<(i64, &battle::Unit)> {
        let id = *usize::try_from(self.shop_sell_unit_sel)
            .ok()
            .and_then(|i| self.party_join_order.get(i))
            .ok_or_else(|| game_err!("販賣缺少角色"))?;
        let unit = self.party_roster.get(&id).ok_or_else(|| game_err!("販賣缺少角色資料"))?;
        Ok((id, unit))
    }

    fn native_secret_sale_selection(&self) -> Result<(i64, i64, i64)> {
        let item = *usize::try_from(self.shop_sell_slot_sel)
            .ok()
            .and_then(|i| self.native_shop_sell_item_ids.get(i))
            .ok_or_else(|| game_err!("販賣缺少道具"))?;
        let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("販賣缺少道具資料"))?;
        let full = battle::native_facility_item_list_price(&ui.effect_rows, item, battle::NATIVE_FACILITY_FULL_PRICE)?;
        let sale = battle::native_facility_item_list_price(
            &ui.effect_rows,
            item,
            battle::NATIVE_FACILITY_THREE_QUARTER_PRICE,
        )?;
        Ok((item, full, sale))
    }

    pub(super) fn compose_native_secret_sale(&mut self, stable: &[u8]) -> Result<Vec<u8>> {
        let (assets, portrait, portrait_id, _) = self.native_shop_state();
        let shared = self.native_class_ui.as_ref().ok_or_else(|| game_err!("販賣缺少設施素材"))?;
        match self.native_shop_mode.as_str() {
            "sell_roster" => {
                let ids = self.party_join_order.clone();
                let (frame, start) = self.compose_native_shop_party_roster(
                    stable,
                    &ids,
                    self.shop_sell_unit_sel,
                    self.native_shop_sell_roster_top,
                    self.native_shop_sell_roster_cycle,
                )?;
                self.native_shop_sell_roster_top = start;
                Ok(frame)
            }
            "sell_items" => {
                let (start, _) = campaign::native_two_column_window(
                    self.native_shop_sell_item_ids.len() as i64,
                    self.shop_sell_slot_sel,
                    self.native_shop_sell_item_top,
                );
                if self.native_shop_text_localized() {
                    // Go `composeNativeShopSellItems`（`native_shop_sell_ui.go:198`）的在地化分支。
                    let ids = self.native_shop_sell_item_ids.clone();
                    let frame = self.compose_localized_native_shop_item_ids(
                        stable,
                        &ids,
                        start,
                        self.shop_sell_slot_sel,
                        battle::NATIVE_FACILITY_THREE_QUARTER_PRICE,
                    )?;
                    self.native_shop_sell_item_top = start;
                    return Ok(frame);
                }
                let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("販賣缺少道具素材"))?;
                let frame = campaign::compose_native_shop_item_list_frame(
                    stable,
                    assets,
                    &ui.item_assets,
                    &self.native_shop_sell_item_ids,
                    start,
                    self.shop_sell_slot_sel,
                    &ui.effect_rows,
                    battle::NATIVE_FACILITY_THREE_QUARTER_PRICE,
                )?;
                self.native_shop_sell_item_top = start;
                Ok(frame)
            }
            "sell_empty" => {
                let (_, unit) = self.native_secret_sale_unit()?;
                let strings = shared.strings.as_ref().ok_or_else(|| game_err!("販賣缺少文字素材"))?;
                let font = shared.font.as_ref().ok_or_else(|| game_err!("販賣缺少字型"))?;
                Ok(campaign::compose_native_shop_sell_empty(
                    stable,
                    &shared.dialogue,
                    &portrait,
                    portrait_id,
                    strings,
                    font,
                    self.native_shop_variant,
                    unit.battle_fig + 1,
                )?)
            }
            "sell_confirm" => Ok(campaign::compose_native_confirmation_choices(
                &self.native_secret_sale_question(stable)?,
                &shared.choices,
                self.native_shop_sell_confirm_sel,
                self.native_shop_ui_pulse / 2,
            )?),
            _ => Err(game_err!("無法顯示販賣選單")),
        }
    }

    fn native_secret_sale_question(&self, stable: &[u8]) -> Result<Vec<u8>> {
        let (item, _, price) = self.native_secret_sale_selection()?;
        let (_, portrait, portrait_id, _) = self.native_shop_state();
        let shared = self.native_class_ui.as_ref().ok_or_else(|| game_err!("販賣缺少設施素材"))?;
        Ok(campaign::compose_native_shop_sell_question_base(
            stable,
            &shared.dialogue,
            &portrait,
            portrait_id,
            shared.strings.as_ref(),
            shared.font.as_ref(),
            self.native_shop_variant,
            item,
            price,
        )?)
    }
}
