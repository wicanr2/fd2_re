//! Go 來源：`remake/cmd/fd2/native_shop_transaction_ui.go`（262 行）。
//!
//! 骨架：Go 檔的 8 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。

use super::*;

/// Go：`native_shop_transaction_ui.go:10`，`func cloneNativeShopUnit(source battle.Unit) battle.Unit`
pub(crate) fn clone_native_shop_unit(source: &battle::Unit) -> battle::Unit {
    // Go 逐一複製 `Inventory`、`Equipped`、`InventorySlots`、`NativeInventoryFlags`、`Spells` 的底層陣列；
    // Rust 的 `Unit::clone` 本來就是深複製。
    source.clone()
}

/// 裝備收件人單欄名冊的上下移動與三列視窗；狀態無效時回傳 `None`。
///
/// Go：`native_shop_ui.go:27`，`func advanceNativeShopEquipmentRecipient(count, selected, start int, up, down bool) (nextSelected, nextStart int, ok bool)`
pub(crate) fn advance_native_shop_equipment_recipient(
    count: i64,
    mut selected: i64,
    start: i64,
    up: bool,
    down: bool,
) -> Option<(i64, i64)> {
    if count <= 0 || selected < 0 || selected >= count || start < 0 {
        return None;
    }
    if up && selected > 0 {
        selected -= 1;
    }
    if down && selected + 1 < count {
        selected += 1;
    }
    let (start, visible) = campaign::native_three_row_window(count, selected, start);
    (visible > 0).then_some((selected, start))
}

/// 收件人名冊與其回覆畫面每次更新讀到的輸入。
///
/// Go：`native_shop_recipient_input.go:11`
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct NativeShopRecipientInput {
    pub(crate) enter: bool,
    pub(crate) escape: bool,
    pub(crate) left: bool,
    pub(crate) right: bool,
    pub(crate) up: bool,
    pub(crate) down: bool,
}

/// Go `nativeShopSuccessTimeline` 在 `modernShopEffectMasks` 無效（或與動畫格數不符）時整條失敗
/// （`native_shop_transaction_ui.go:224`）。Rust 的原版模式不讀遮罩，所以只有 HD 場景存在（`scene_needs_masks`）時才照
/// Go 失敗，否則回空遮罩，原版模式的流程不變。
pub(crate) fn resolve_shop_effect_masks(
    masks: Option<(Vec<Vec<u8>>, Vec<u8>)>,
    animation_frames: usize,
    scene_needs_masks: bool,
) -> Result<(Vec<Vec<u8>>, Vec<u8>)> {
    match masks {
        Some((masks, last)) if masks.len() == animation_frames => Ok((masks, last)),
        _ if scene_needs_masks => Err(game_err!("商店成功演出缺少有效的特效遮罩")),
        _ => Ok((Vec::new(), Vec::new())),
    }
}

/// 收件人的八格物品欄是否全滿；欄位長度不對時回 false。
///
/// Go：`native_shop_recipient_ui.go:238`，`func nativeShopInventoryFull(unit battle.Unit) bool`
pub(crate) fn native_shop_inventory_full(unit: &battle::Unit) -> bool {
    unit.inventory_slots.len() == 8
        && unit.native_inventory_flags.len() == 8
        && unit.native_inventory_flags.iter().all(|flag| flag & 0x80 == 0)
}

impl Game {
    pub(crate) fn selected_native_shop_good(&self) -> Option<campaign::Good> {
        self.camp.as_ref()?.shop_goods().get(usize::try_from(self.shop_sel).ok()?).cloned()
    }

    /// 收件人名冊、滿欄訊息與「無人可收」訊息的輸入；其他模式回 false。
    ///
    /// Go：`native_shop_recipient_input.go:16`，`func (g *Game) handleNativeShopRecipientInput( input nativeShopRecipientInput, ) bool`
    pub(crate) fn handle_native_shop_recipient_input(&mut self, input: NativeShopRecipientInput) -> bool {
        match self.native_shop_mode.as_str() {
            "recipient_consumable" | "recipient_equipment" => {
                let count = self.shop_recipients.len() as i64;
                if self.native_shop_mode == "recipient_consumable" {
                    let delta = if input.left {
                        -1
                    } else if input.right {
                        1
                    } else if input.up {
                        -2
                    } else if input.down {
                        2
                    } else {
                        0
                    };
                    if delta != 0 {
                        self.shop_recipient_sel =
                            campaign::advance_native_two_column_selection(self.shop_recipient_sel, count, delta);
                        self.native_shop_recipient_start = campaign::native_two_column_window(
                            count,
                            self.shop_recipient_sel,
                            self.native_shop_recipient_start,
                        )
                        .0;
                    }
                } else {
                    let Some((selected, start)) = advance_native_shop_equipment_recipient(
                        count,
                        self.shop_recipient_sel,
                        self.native_shop_recipient_start,
                        input.up,
                        input.down,
                    ) else {
                        self.msg = "原版購買 recipient 游標狀態無效".into();
                        self.return_to_native_shop_purchase_list();
                        return true;
                    };
                    (self.shop_recipient_sel, self.native_shop_recipient_start) = (selected, start);
                }
                if input.escape {
                    self.close_native_shop_then(
                        Game::begin_native_shop_recipient_closing,
                        Game::return_to_native_shop_purchase_list,
                    );
                    return true;
                }
                if input.enter && count != 0 {
                    let id = self.shop_recipients[self.shop_recipient_sel as usize];
                    // Go 以零值 `battle.Unit` 讀缺席的名冊鍵，零值不算滿欄。
                    if self.party_roster.get(&id).is_some_and(native_shop_inventory_full) {
                        self.close_native_shop_then(Game::begin_native_shop_recipient_closing, |g: &mut Game| {
                            g.native_shop_mode = "recipient_full".into();
                            if !g.begin_native_shop_recipient_full_opening() {
                                g.msg = "原版購買滿欄訊息無法還原".into();
                                g.return_to_native_shop_purchase_list();
                            }
                        });
                        return true;
                    }
                    self.close_native_shop_then(Game::begin_native_shop_recipient_closing, |g: &mut Game| {
                        if !g.stage_native_shop_purchase() {
                            g.native_shop_has_pending_unit = false;
                            g.native_shop_pending_unit = battle::Unit::default();
                            g.msg = "原版購買交易缺少 raw 資料".into();
                            g.return_to_native_shop_purchase_list();
                        }
                    });
                }
                true
            }
            "recipient_full" => {
                if input.enter || input.escape {
                    self.close_native_shop_then(
                        Game::begin_native_shop_recipient_full_closing,
                        Game::return_to_native_shop_purchase_list,
                    );
                }
                true
            }
            "no_recipient" => {
                if input.enter || input.escape {
                    self.close_native_shop_then(
                        Game::begin_native_shop_no_eligible_recipient_closing,
                        Game::return_to_native_shop_purchase_list,
                    );
                }
                true
            }
            _ => false,
        }
    }

    /// 購買確認選「是」、選項收合後：金幣不足就留在對話框改顯示回覆，否則收掉對話框再開收件人名冊。
    ///
    /// Go：`native_shop_ui.go:1806`，`handleNativeShopInputState` 內 `afterChoiceClose := func()`
    pub(crate) fn after_native_shop_purchase_choice_close(&mut self, good: &campaign::Good) {
        if self.gold < good.price {
            self.native_shop_mode = "insufficient".into();
            return;
        }
        let open_recipient = |g: &mut Game| {
            if !g.setup_native_shop_recipients() {
                g.msg = "原版購買 recipient 缺少 raw 候選資料".into();
                g.return_to_native_shop_purchase_list();
                return;
            }
            if g.native_shop_mode == "no_recipient" {
                if !g.begin_native_shop_no_eligible_recipient_opening() {
                    g.msg = "原版購買無合適角色訊息無法還原".into();
                    g.return_to_native_shop_purchase_list();
                }
                return;
            }
            if !g.begin_native_shop_recipient_opening() {
                g.msg = "原版購買 recipient 面板無法還原".into();
                g.return_to_native_shop_purchase_list();
            }
        };
        match self.native_shop_post_choice_close_frame() {
            Some(frame) if self.begin_native_shop_dialogue_closing(&frame, Some(Box::new(open_recipient))) => {}
            _ => open_recipient(self),
        }
    }

    /// 選購裝備後「要裝備嗎」的輸入：選「是」先在暫存角色上裝備；不論是否裝備，收框後都進成功演出。
    ///
    /// Go：`native_shop_ui.go:1870`，`handleNativeShopInputState` 的 `case "equip_confirm"`
    pub(crate) fn handle_native_shop_equip_confirmation_input(&mut self, input: &TickInput, enter: bool) {
        if input.is_just_pressed(Key::ArrowLeft) {
            self.native_shop_equip_sel = campaign::advance_native_class_confirmation(self.native_shop_equip_sel, -1);
            self.reset_native_shop_ui_pulse();
        }
        if input.is_just_pressed(Key::ArrowRight) {
            self.native_shop_equip_sel = campaign::advance_native_class_confirmation(self.native_shop_equip_sel, 1);
            self.reset_native_shop_ui_pulse();
        }
        let cancel = input.is_just_pressed(Key::Escape) || enter && self.native_shop_equip_sel == 1;
        if !cancel && !enter {
            return;
        }
        if enter && !cancel {
            let mut staged = clone_native_shop_unit(&self.native_shop_pending_unit);
            // 原生購買沿 0x1c142，只更新有效格；保留 ignored 格的旗標與殘留值。
            if let Err(err) =
                campaign::equip_native_compact_slot(Some(&mut staged), self.shop_equip_slot, &self.shop_item_stats)
            {
                self.native_shop_has_pending_unit = false;
                self.native_shop_pending_unit = battle::Unit::default();
                self.msg = err.to_string();
                self.close_native_shop_then(
                    Game::begin_native_shop_equip_confirmation_closing,
                    Game::return_to_native_shop_purchase_list,
                );
                return;
            }
            self.native_shop_pending_unit = staged;
        }
        self.close_native_shop_then(Game::begin_native_shop_equip_confirmation_closing, |g: &mut Game| {
            if !g.begin_native_shop_purchase_success() {
                g.native_shop_has_pending_unit = false;
                g.native_shop_pending_unit = battle::Unit::default();
                g.msg = "原版購買成功演出無法還原".into();
                g.return_to_native_shop_purchase_list();
            }
        });
    }

    /// 依選定商品列出可收貨的隊員並切到對應名冊模式；沒人能收時切到「無人可收」。隊伍或商品資料不全時回 false。
    ///
    /// Go：`native_shop_recipient_ui.go:8`，`func (g *Game) setupNativeShopRecipients() bool`
    pub(crate) fn setup_native_shop_recipients(&mut self) -> bool {
        let Some(good) = self.selected_native_shop_good() else {
            return false;
        };
        let Some(recipients) = self.native_shop_recipient_candidates(&good) else {
            return false;
        };
        let item_type = self.shop_item_types[&good.id];
        self.shop_recipient_sel = 0;
        self.native_shop_recipient_start = 0;
        self.native_shop_mode = if recipients.is_empty() {
            "no_recipient"
        } else if item_type < 0x20 {
            "recipient_equipment"
        } else {
            "recipient_consumable"
        }
        .into();
        self.shop_recipients = recipients;
        if self.cutscene_log {
            eprintln!("[shop] recipient selection item={}", good.id);
        }
        true
    }

    /// 可收貨的隊員（依入隊順序）；隊伍或商品資料不全時回傳 `None`。
    ///
    /// Go：`native_shop_recipient_ui.go:8`，`func (g *Game) setupNativeShopRecipients() bool` 的候選段
    fn native_shop_recipient_candidates(&self, good: &campaign::Good) -> Option<Vec<i64>> {
        if self.party_join_order.is_empty() {
            return None;
        }
        let &item_type = self.shop_item_types.get(&good.id)?;
        let mut recipients = Vec::new();
        for id in &self.party_join_order {
            let unit = self.party_roster.get(id).filter(|unit| {
                unit.has_native_identity
                    && unit.has_map_selector_key
                    && unit.inventory_slots.len() == 8
                    && unit.native_inventory_flags.len() == 8
            })?;
            if item_type >= 0x20
                || unit.has_native_record_class
                    && campaign::can_equip(unit.native_record_class as i64, item_type, &self.shop_equip_types)
            {
                recipients.push(*id);
            }
        }
        Some(recipients)
    }

    /// 收件人名冊（消耗品兩欄或裝備單欄）畫面；模式不符或合成失敗時回傳 `None`。
    ///
    /// Go：`native_shop_recipient_ui.go:191`，`func (g *Game) composeNativeShopRecipient() ([]byte, bool)`
    ///
    /// 模式分派；消耗品（`composeNativeShopConsumableRecipient`）與裝備（`composeNativeShopEquipmentRecipient`）
    /// 的本體與在地化分支在 `compose_native_secret_purchase`。
    pub(crate) fn compose_native_shop_recipient(&mut self) -> Option<Vec<u8>> {
        if !matches!(self.native_shop_mode.as_str(), "recipient_consumable" | "recipient_equipment") {
            return None;
        }
        self.compose_native_shop_purchase_mode_frame()
    }

    /// Go：`native_shop_recipient_ui.go:251`，`func (g *Game) composeNativeShopRecipientFull() ([]byte, bool)`
    ///
    /// 模式檢查；本體與在地化分支在 `compose_native_secret_purchase`。
    pub(crate) fn compose_native_shop_recipient_full(&mut self) -> Option<Vec<u8>> {
        if self.native_shop_mode != "recipient_full" {
            return None;
        }
        self.compose_native_shop_purchase_mode_frame()
    }

    /// Go：`native_shop_recipient_ui.go:323`，`func (g *Game) composeNativeShopNoEligibleRecipient() ([]byte, bool)`
    ///
    /// 模式檢查；本體在 `compose_native_secret_purchase`，在地化分支在 `native_shop_purchase_message`。
    pub(crate) fn compose_native_shop_no_eligible_recipient(&mut self) -> Option<Vec<u8>> {
        if self.native_shop_mode != "no_recipient" {
            return None;
        }
        self.compose_native_shop_purchase_mode_frame()
    }

    fn compose_native_shop_purchase_mode_frame(&mut self) -> Option<Vec<u8>> {
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok {
            return None;
        }
        self.compose_native_secret_purchase(&stable).ok()
    }

    /// 「要裝備嗎」的對話框（不含選項）；沒有暫存交易時回傳 `None`。
    ///
    /// Go：`native_shop_transaction_ui.go:22`，`func (g *Game) composeNativeShopEquipQuestion() ([]byte, bool)`
    ///
    /// 在地化分支在 `native_shop_purchase_message`。
    pub(crate) fn compose_native_shop_equip_question(&mut self) -> Option<Vec<u8>> {
        if !self.native_shop_has_pending_unit {
            return None;
        }
        self.compose_native_shop_purchase_message_frame(campaign::NATIVE_SHOP_PURCHASE_EQUIP_QUESTION)
    }

    /// 以選定商品與穩定畫面合成店員的購買訊息（不含選項）。
    pub(crate) fn compose_native_shop_purchase_message_frame(
        &mut self,
        message: campaign::NativeShopPurchaseMessage,
    ) -> Option<Vec<u8>> {
        let good = self.selected_native_shop_good()?;
        let ok = self.native_shop_state().3;
        let (stable, stable_ok) = self.compose_native_shop_stable();
        if !ok || !stable_ok {
            return None;
        }
        self.native_shop_purchase_message(&stable, message, &good).ok()
    }

    /// 店員的購買訊息（不含選項）。非繁中語系或 HD 擷取文字時照 Go 各呼叫端改走在地化分支：
    /// 購買詢問 `native_shop_ui.go:1222`、要裝備嗎 `native_shop_transaction_ui.go:33`、無人可收
    /// `native_shop_recipient_ui.go:337`。
    fn native_shop_purchase_message(
        &mut self,
        stable: &[u8],
        message: campaign::NativeShopPurchaseMessage,
        good: &campaign::Good,
    ) -> Result<Vec<u8>> {
        let (_, portrait, portrait_id, _) = self.native_shop_state();
        if self.native_shop_text_localized() {
            if message == campaign::NATIVE_SHOP_PURCHASE_QUESTION {
                return self.compose_localized_native_shop_purchase_question(stable, &portrait, portrait_id, good);
            }
            let key = if message == campaign::NATIVE_SHOP_PURCHASE_EQUIP_QUESTION {
                String::from("shop.purchase.equip_question")
            } else if message == campaign::NATIVE_SHOP_PURCHASE_NO_ELIGIBLE_RECIPIENT {
                self.localized_shop_key("shop.purchase.no_recipient.weapon", "shop.purchase.no_recipient.item")
            } else {
                return Err(game_err!("localized shop purchase message is unsupported"));
            };
            return self.compose_localized_native_shop_plain_message(stable, &portrait, portrait_id, &key, &[]);
        }
        let shared = self.native_class_ui.as_ref().ok_or_else(|| game_err!("購買缺少設施素材"))?;
        Ok(campaign::compose_native_shop_purchase_message(
            stable,
            &shared.dialogue,
            &portrait,
            portrait_id,
            shared.strings.as_ref(),
            shared.font.as_ref(),
            message,
            self.native_shop_variant,
            good.id,
            good.price,
        )?)
    }

    /// 收件人名冊的六幀展開。
    ///
    /// Go：`native_shop_recipient_ui.go:202`，`func (g *Game) beginNativeShopRecipientOpening() bool`
    pub(crate) fn begin_native_shop_recipient_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_recipient();
        self.begin_native_shop_list_opening(composed)
    }

    /// 收件人名冊的五幀收合，最後還原穩定畫面再執行 `after`。
    ///
    /// Go：`native_shop_recipient_ui.go:219`，`func (g *Game) beginNativeShopRecipientClosing(after func()) bool`
    pub(crate) fn begin_native_shop_recipient_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_recipient();
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 收件人滿欄訊息的六幀展開。
    ///
    /// Go：`native_shop_recipient_ui.go:287`，`func (g *Game) beginNativeShopRecipientFullOpening() bool`
    pub(crate) fn begin_native_shop_recipient_full_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_recipient_full();
        self.begin_native_shop_list_opening(composed)
    }

    /// 收件人滿欄訊息的五幀收合。
    ///
    /// Go：`native_shop_recipient_ui.go:304`，`func (g *Game) beginNativeShopRecipientFullClosing(after func()) bool`
    pub(crate) fn begin_native_shop_recipient_full_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_recipient_full();
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 「無人可收」訊息的六幀展開。
    ///
    /// Go：`native_shop_recipient_ui.go:351`，`func (g *Game) beginNativeShopNoEligibleRecipientOpening() bool`
    pub(crate) fn begin_native_shop_no_eligible_recipient_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_no_eligible_recipient();
        self.begin_native_shop_list_opening(composed)
    }

    /// 「無人可收」訊息的五幀收合。
    ///
    /// Go：`native_shop_recipient_ui.go:368`，`func (g *Game) beginNativeShopNoEligibleRecipientClosing(after func()) bool`
    pub(crate) fn begin_native_shop_no_eligible_recipient_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_no_eligible_recipient();
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 「要裝備嗎」的四幀選項展開。
    ///
    /// Go：`native_shop_transaction_ui.go:63`，`func (g *Game) beginNativeShopEquipConfirmationOpening() bool`
    ///
    pub(crate) fn begin_native_shop_equip_confirmation_opening(&mut self) -> bool {
        let Some(question) = self.compose_native_shop_equip_question() else {
            return false;
        };
        let Some(frames) = self.native_shop_confirmation_frames(&question, true) else {
            return false;
        };
        self.reset_native_shop_ui_pulse();
        let mut job = NativeClassUIJob { frames, ..Default::default() };
        self.bind_modern_facility_confirmation(&mut job, "opening", &[]);
        self.native_shop_ui_job = Some(job);
        true
    }

    /// 「要裝備嗎」先收選項四幀，再以清單收合五幀收掉對話框，最後還原穩定畫面。
    ///
    /// Go：`native_shop_transaction_ui.go:79`，`func (g *Game) beginNativeShopEquipConfirmationClosing(after func()) bool`
    pub(crate) fn begin_native_shop_equip_confirmation_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let Some(question) = self.compose_native_shop_equip_question() else {
            return false;
        };
        self.begin_native_shop_confirmation_dialogue_closing(&question, after)
    }

    /// Go `beginNativeShopEquipConfirmationClosing` 與 `beginNativeShopSellConfirmationClosing` 共用的九幀收合：
    /// 選項收合四幀，接著從最後一幀做清單收合五幀，最後還原穩定畫面。
    pub(crate) fn begin_native_shop_confirmation_dialogue_closing(
        &mut self,
        question: &[u8],
        after: Option<NativeShopAfter>,
    ) -> bool {
        let Some(mut frames) = self.native_shop_confirmation_frames(question, false) else {
            return false;
        };
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok {
            return false;
        }
        let post_choice_close = frames.last().expect("四幀選項收合").clone();
        match campaign::native_class_list_closing_frames(&stable, &post_choice_close) {
            Ok(dialogue) if dialogue.len() == 5 => frames.extend(dialogue),
            _ => return false,
        }
        let mut job = NativeClassUIJob { frames, restore: stable, after, ..Default::default() };
        self.bind_modern_facility_confirmation(&mut job, "closing", &[]);
        self.native_shop_ui_job = Some(job);
        true
    }

    /// 以選定的收件人暫存一筆購買：裝備類先問要不要裝備，消耗品直接進成功演出。
    ///
    /// Go：`native_shop_transaction_ui.go:108`，`func (g *Game) stageNativeShopPurchase() bool`
    pub(crate) fn stage_native_shop_purchase(&mut self) -> bool {
        let Some(good) = self.selected_native_shop_good() else {
            return false;
        };
        let Some(&recipient_id) =
            usize::try_from(self.shop_recipient_sel).ok().and_then(|i| self.shop_recipients.get(i))
        else {
            return false;
        };
        let Some(source) = self.party_roster.get(&recipient_id) else {
            return false;
        };
        let mut staged = clone_native_shop_unit(source);
        let Ok(slot) = campaign::reserve_good(self.gold, Some(&mut staged), &good) else {
            return false;
        };
        self.shop_pending = good.clone();
        self.shop_equip_unit = recipient_id;
        self.shop_equip_slot = slot;
        self.native_shop_pending_unit = staged;
        self.native_shop_has_pending_unit = true;
        let Some(&item_type) = self.shop_item_types.get(&good.id) else {
            self.native_shop_has_pending_unit = false;
            return false;
        };
        if item_type < 0x20 {
            self.native_shop_mode = "equip_confirm".into();
            self.native_shop_equip_sel = 0;
            if !self.begin_native_shop_equip_confirmation_opening() {
                self.native_shop_has_pending_unit = false;
                return false;
            }
            return true;
        }
        self.begin_native_shop_purchase_success()
    }

    /// 購買成功演出：名冊在排入演出前寫回，演出結束後扣金幣並播放金幣滾動，最後回商品清單。
    ///
    /// Go：`native_shop_transaction_ui.go:146`，`func (g *Game) beginNativeShopPurchaseSuccess() bool`
    ///
    /// `shopEffectMask` 由 `native_secret_shop_success_effect` 與扣款時間軸帶上（F2 的 HD 商店場景用）。扣款工作帶
    /// `snapshotNativeGoldRoll`（HD 文字層的金幣滾動計畫，#330 第四片），扣款時間軸沿用成功演出最後一格的 HD 描述
    /// （`inheritModernFacilitySuccess`，#330 第五片）。
    pub(crate) fn begin_native_shop_purchase_success(&mut self) -> bool {
        self.try_begin_native_shop_purchase_success().is_ok()
    }

    fn try_begin_native_shop_purchase_success(&mut self) -> Result<()> {
        if !self.native_shop_has_pending_unit {
            return Err(game_err!("購買缺少已確認的商品"));
        }
        let timeline = self.native_secret_shop_success_effect()?;
        let good = self.selected_native_shop_good().ok_or_else(|| game_err!("購買缺少商品"))?;
        let final_step = timeline.last().expect("shop success includes a final frame");
        let shop = self.native_shop_state().0.ok_or_else(|| game_err!("購買缺少商店素材"))?;
        let (debit, next_gold) = campaign::compose_native_gold_debit_frames(
            &final_step.frame,
            &shop.gold_roll_strip,
            self.gold,
            good.price,
        )?;
        let mut debit = Self::native_secret_shop_gold_timeline(debit, final_step, true);
        inherit_modern_facility_success(final_step, &mut debit);
        let gold_text = self.snapshot_native_gold_roll(Some(shop), self.gold, next_gold, false);
        let id = self.shop_equip_unit;
        let item_id = good.id;
        // Go 在排入成功演出前就寫回名冊（`native_shop_transaction_ui.go:178`），金幣在演出結束後才扣。
        self.party_roster.insert(id, clone_native_shop_unit(&self.native_shop_pending_unit));
        self.native_shop_mode = "success".into();
        if self.cutscene_log {
            eprintln!("[shop] purchase staged item={item_id}");
        }
        let finish = |g: &mut Game| {
            g.native_shop_has_pending_unit = false;
            g.native_shop_pending_unit = battle::Unit::default();
            g.return_to_native_shop_purchase_list();
        };
        self.native_shop_ui_job = Some(NativeClassUIJob {
            timeline,
            after: Some(Box::new(move |g| {
                // 0x2d516 在成功演出之後才扣金幣，接著開第一個 6x9 數字窗。
                g.gold = next_gold;
                if g.cutscene_log {
                    eprintln!("[shop] purchase committed item={item_id} recipient={id} gold={next_gold}");
                }
                if debit.is_empty() {
                    finish(g);
                } else {
                    g.native_shop_ui_job = Some(NativeClassUIJob {
                        timeline: debit,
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

    /// 購買與販賣共用的成功演出時間軸：停留、動畫各格、還原頭像的最後一格。
    ///
    /// Go：`native_shop_transaction_ui.go:205`，`func (g *Game) nativeShopSuccessTimeline() ([]nativeClassUITimelineStep, bool)`
    ///
    /// 每格的 `shop_effect_mask`（Go `modernShopEffectMasks`）記錄動畫實際寫入的原生像素，HD 場景（F2）只在遮罩內
    /// 保留原生像素；原版模式不讀它，畫面與時序不受影響。Go 在遮罩無效時整條時間軸失敗，原版模式沒有 HD 場景，
    /// Rust 在那種情況改留空遮罩（原版模式的流程不變），有 HD 場景時才照 Go 失敗。
    ///
    /// 資料流：遮罩跟著時間軸的步驟走（與 `frame`、`palette`、`duration` 同一列），`draw_native_shop_ui_job` 以目前步驟
    /// 的遮罩呼叫 `draw_modern_hd_shop_frame`。步驟索引沿用 Rust 逐段推進的 `job.frame`（Go 以經過時間取位置），
    /// 兩者選到的是同一個步驟，所以遮罩與畫格一定成對。
    pub(crate) fn native_secret_shop_success_effect(&mut self) -> Result<Vec<NativeClassUITimelineStep>> {
        let (assets, portrait, portrait_id, _) = self.native_shop_state();
        let shared = self.native_class_ui.as_ref().ok_or_else(|| game_err!("商店缺少設施素材"))?;
        let background = campaign::compose_native_shop_bare_scene(assets, &shared.digits, self.gold)?;
        let (animation, final_frame) = campaign::compose_native_shop_purchase_success_frames(
            &background,
            assets,
            &portrait,
            portrait_id,
            self.native_shop_variant,
        )?;
        let plan = campaign::plan_native_shop_purchase_success(self.native_shop_variant)?;
        let (masks, final_mask) = resolve_shop_effect_masks(
            modern_shop_effect_masks(assets, self.native_shop_variant),
            animation.len(),
            self.modern_facility(plan.resource_id).is_some(),
        )?;
        let step = |frame, ticks, shop_effect_mask| NativeClassUITimelineStep {
            frame,
            duration: GoDuration(ticks * NATIVE_BIOS_TICK_PERIOD.0),
            palette: shared.palette.clone(),
            shop_effect_mask,
            ..Default::default()
        };
        let mut timeline = Vec::new();
        if plan.pre_delay_bios_ticks > 0 {
            timeline.push(step(background, plan.pre_delay_bios_ticks, Vec::new()));
        }
        let count = animation.len();
        let mut masks = masks.into_iter();
        for (index, frame) in animation.into_iter().enumerate() {
            let tail = if index + 1 == count { plan.post_delay_bios_ticks } else { 0 };
            timeline.push(step(frame, plan.per_frame_delay_bios_ticks + tail, masks.next().unwrap_or_default()));
        }
        timeline.push(step(final_frame, 0, final_mask));
        // Go `nativeShopSuccessTimeline` 末尾的 `bindModernFacilitySuccessTimeline`：階段是（停留 -1）、動畫各格、最後一格 -2，
        // 白光量全為 0。綁定不改任何畫格、延遲與延續，忠實模式也照 Go 執行。
        let resource = assets.map_or(0, |a| a.resource_id);
        let mut stages: Vec<i64> = Vec::with_capacity(timeline.len());
        if plan.pre_delay_bios_ticks > 0 {
            stages.push(-1);
        }
        stages.extend(0..count as i64);
        stages.push(-2);
        let deltas = vec![0i64; timeline.len()];
        self.bind_modern_facility_success_timeline(&mut timeline, resource, &stages, &deltas);
        Ok(timeline)
    }

    /// 金幣滾動（扣款或入帳）的時間軸。`final_step` 是成功演出的最後一格，畫面逐格換數字窗。
    ///
    /// Go：購買扣款沿用最後一格的特效遮罩（`native_shop_transaction_ui.go:171`），販賣入帳不設遮罩
    /// （`native_shop_sell_ui.go:436`），所以由 `inherit_effects` 決定。
    pub(crate) fn native_secret_shop_gold_timeline(
        frames: Vec<Vec<u8>>,
        final_step: &NativeClassUITimelineStep,
        inherit_effects: bool,
    ) -> Vec<NativeClassUITimelineStep> {
        frames
            .into_iter()
            .map(|frame| NativeClassUITimelineStep {
                frame,
                duration: GoDuration(campaign::NATIVE_GOLD_ROLL_DELAY_MILLISECONDS * 1_000_000),
                palette: final_step.palette.clone(),
                shop_effect_mask: if inherit_effects { final_step.shop_effect_mask.clone() } else { Vec::new() },
                ..Default::default()
            })
            .collect()
    }

    pub(crate) fn compose_native_secret_purchase(&mut self, stable: &[u8]) -> Result<Vec<u8>> {
        let good = self.selected_native_shop_good().ok_or_else(|| game_err!("購買缺少商品"))?;
        let (assets, portrait, portrait_id, _) = self.native_shop_state();
        let shared = self.native_class_ui.as_ref().ok_or_else(|| game_err!("購買缺少設施素材"))?;
        if matches!(self.native_shop_mode.as_str(), "recipient_consumable" | "recipient_equipment") {
            let count = self.shop_recipients.len() as i64;
            let selected = self.shop_recipient_sel;
            let equipment = self.native_shop_mode == "recipient_equipment";
            let (start, visible) = if equipment {
                campaign::native_three_row_window(count, selected, self.native_shop_recipient_start)
            } else {
                campaign::native_two_column_window(count, selected, self.native_shop_recipient_start)
            };
            let icons = shared.units.as_ref().ok_or_else(|| game_err!("購買缺少角色圖示"))?;
            let mut consumable_rows = Vec::new();
            let mut equipment_rows = Vec::new();
            let mut identities = Vec::new();
            for id in &self.shop_recipients[start as usize..(start + visible) as usize] {
                let unit = self.party_roster.get(id).ok_or_else(|| game_err!("隊伍缺少收件者"))?;
                let sprite = icons.sprite_for(unit.map_selector_key, 0, self.native_shop_recipient_cycle)?.clone();
                let name_text_index = unit.native_identity + 1;
                identities.push(unit.native_identity);
                if equipment {
                    let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("購買缺少商品素材"))?;
                    let record = campaign::native_shop_equipment_record_for_unit(Some(unit))?;
                    equipment_rows.push(campaign::NativeShopEquipmentRecipientRow {
                        sprite,
                        name_text_index,
                        current: campaign::native_shop_equipment_current_stats(&record)?,
                        candidate: campaign::native_shop_equipment_candidate_stats(&record, good.id, &ui.effect_rows)?,
                    });
                } else {
                    consumable_rows.push(campaign::NativeRosterRow { sprite, name_text_index });
                }
            }
            let localized = self.native_shop_text_localized();
            let frame = if equipment && localized {
                // Go `composeNativeShopEquipmentRecipient`（`native_shop_recipient_ui.go:172`）的在地化分支。
                self.clear_modern_hd_shop_text();
                let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("購買缺少商品素材"))?;
                let frame = campaign::compose_native_shop_equipment_recipient_frame_without_names(
                    stable,
                    self.native_shop_state().0,
                    &ui.item_assets,
                    &equipment_rows,
                    selected - start,
                )?;
                self.draw_localized_equipment_recipient_names(&frame, &identities, selected - start)?
            } else if localized {
                // Go `composeNativeShopConsumableRecipient`（`native_shop_recipient_ui.go:104`）的在地化分支。
                let panel = assets.ok_or_else(|| game_err!("購買缺少商店素材"))?.panel.clone();
                self.compose_localized_native_roster(stable, &panel, &consumable_rows, &identities, selected - start)?
            } else if equipment {
                let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("購買缺少商品素材"))?;
                campaign::compose_native_shop_equipment_recipient_frame(
                    stable,
                    assets,
                    &ui.item_assets,
                    &equipment_rows,
                    selected - start,
                )?
            } else {
                campaign::compose_native_shop_consumable_recipient_frame(
                    stable,
                    assets,
                    &consumable_rows,
                    selected - start,
                    self.shop_item_types[&good.id],
                    shared.strings.as_ref(),
                    shared.font.as_ref(),
                )?
            };
            self.native_shop_recipient_start = start;
            return Ok(frame);
        }
        if self.native_shop_mode == "recipient_full" {
            // Go `composeNativeShopRecipientFull`：姓名索引是 `BattleFig + 1`，不是名冊鍵。
            let unit = self
                .shop_recipients
                .get(self.shop_recipient_sel as usize)
                .and_then(|id| self.party_roster.get(id))
                .filter(|unit| (0..=0xff).contains(&unit.battle_fig))
                .ok_or_else(|| game_err!("購買缺少收件者"))?;
            let (fig, has_identity, identity) = (unit.battle_fig, unit.has_native_identity, unit.native_identity);
            if self.native_shop_text_localized() {
                // Go `native_shop_recipient_ui.go:266` 的在地化分支。
                if !has_identity {
                    return Err(game_err!("購買收件者缺少原版身分"));
                }
                let name = self
                    .locale_entities
                    .as_ref()
                    .ok_or_else(|| game_err!("localized character catalog is unavailable"))?
                    .character_name(identity)?;
                return self.compose_localized_native_shop_plain_message(
                    stable,
                    &portrait,
                    portrait_id,
                    "shop.recipient.full",
                    &[localization::FormatArg::Str(name)],
                );
            }
            return Ok(campaign::compose_native_shop_purchase_recipient_full(
                stable,
                &shared.dialogue,
                &portrait,
                portrait_id,
                shared.strings.as_ref(),
                shared.font.as_ref(),
                self.native_shop_variant,
                fig + 1,
            )?);
        }
        let message = match self.native_shop_mode.as_str() {
            "equip_confirm" => campaign::NATIVE_SHOP_PURCHASE_EQUIP_QUESTION,
            "no_recipient" => campaign::NATIVE_SHOP_PURCHASE_NO_ELIGIBLE_RECIPIENT,
            _ => campaign::NATIVE_SHOP_PURCHASE_QUESTION,
        };
        let mut question = self.native_shop_purchase_message(stable, message, &good)?;
        if self.native_shop_mode == "insufficient" && self.native_shop_text_localized() {
            // Go `composeNativeShopInsufficientGold`（`native_shop_ui.go:1275`）的在地化分支：回覆只佔一列，
            // 畫在 y=157；等待標記 FDOTHER#5 第 18 格缺席時失敗。
            let key = self.localized_shop_key("shop.purchase.insufficient.weapon", "shop.purchase.insufficient.item");
            let (message, ok) = self.locale_message(&key, &[]);
            if !ok {
                return Err(game_err!("localized shop insufficient message is unavailable"));
            }
            let mut frame = self.draw_localized_shop_message(&question, &message, 157, 1)?;
            let shared = self.native_class_ui.as_ref().ok_or_else(|| game_err!("購買缺少設施素材"))?;
            let marker = shared.dialogue.get(18).ok_or_else(|| game_err!("購買缺少等待標記"))?;
            marker.blit_opaque_at_offset(&mut frame, 320, 181 * 320 + 143)?;
            return Ok(frame);
        }
        let shared = self.native_class_ui.as_ref().ok_or_else(|| game_err!("購買缺少設施素材"))?;
        match self.native_shop_mode.as_str() {
            "no_recipient" => Ok(question),
            "insufficient" => {
                let mut reply = campaign::compose_native_shop_purchase_insufficient_gold(
                    &mut question,
                    shared.strings.as_ref(),
                    shared.font.as_ref(),
                    self.native_shop_variant,
                )?;
                if let Some(marker) = shared.dialogue.get(18) {
                    marker.blit_opaque_at_offset(&mut reply, 320, 181 * 320 + 143)?;
                }
                Ok(reply)
            }
            _ => {
                let selected = if self.native_shop_mode == "equip_confirm" {
                    self.native_shop_equip_sel
                } else {
                    self.native_shop_confirm_sel
                };
                Ok(campaign::compose_native_confirmation_choices(
                    &question,
                    &shared.choices,
                    selected,
                    self.native_shop_ui_pulse / 2,
                )?)
            }
        }
    }
}
