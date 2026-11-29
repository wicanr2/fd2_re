//! Rust 新增（沒有 Go 對應檔）：設施轉場綁定用的「畫格產生器」目錄。
//!
//! Go 的 `bindModernFacility*` 把 `g.composeNativeXxx` 方法值當 `compose func() ([]byte, bool)` 傳下去，綁定與
//! `captureModernFacilityConfirmationSource` 會在不同的暫時狀態下重複呼叫同一個產生器。Rust 的產生器需要 `&mut Game`，
//! 而且分散在商店與教會的各個檔案，所以以一個可複製的列舉指名產生器，由 [`Game::compose_facility_producer`] 呼叫。
//! 每個成員對應 Go 的一個 `composeNative*` 函式（見各成員的註解）；回傳 `(畫格, 是否成功)`，與 Go 相同。

use super::*;

/// 一個原生畫格產生器（Go 的 `composeNative*` 方法值）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FacilityProducer {
    /// `composeNativeShopStable`
    ShopStable,
    /// `composeNativeShopBare`
    ShopBare,
    /// `composeNativeShopRecipient`
    ShopRecipient,
    /// `composeNativeShopSellRoster`
    ShopSellRoster,
    /// `composeNativeShopEquipRoster`
    ShopEquipRoster,
    /// `composeNativeShopTransferRoster`
    ShopTransferRoster,
    /// `composeNativeShopPurchaseList`
    ShopPurchaseList,
    /// `composeNativeShopSellItems`
    ShopSellItems,
    /// `composeNativeShopTransferItems`
    ShopTransferItems,
    /// `composeNativeShopInsufficientGold`
    ShopInsufficientGold,
    /// `composeNativeShopRecipientFull`
    ShopRecipientFull,
    /// `composeNativeShopNoEligibleRecipient`
    ShopNoEligibleRecipient,
    /// `composeNativeShopSellEmpty`
    ShopSellEmpty,
    /// `composeNativeShopTransferMessage`
    ShopTransferMessage,
    /// `composeNativeShopPurchaseQuestion`
    ShopPurchaseQuestion,
    /// `composeNativeShopEquipQuestion`
    ShopEquipQuestion,
    /// `composeNativeShopSellQuestionBase`
    ShopSellQuestionBase,
    /// `nativeShopPostChoiceCloseFrame`
    ShopPostChoiceClose,
    /// `composeNativeChurchSourceFrame`
    ChurchSource,
    /// `composeNativeClassListFrame`
    ChurchClassList,
    /// `composeNativeChurchRosterFrame`
    ChurchRoster,
    /// `composeNativeChurchTransferItemFrame`
    ChurchTransferItem,
    /// `composeNativeChurchReviveListFrame`
    ChurchReviveList,
    /// `composeNativeChurchReviveMessage`
    ChurchReviveMessage,
    /// `composeNativeChurchTransferFullMessage`
    ChurchTransferFull,
    /// `composeNativeClassConfirmationQuestion`
    ChurchClassQuestion,
    /// `composeNativeChurchReviveQuestion`
    ChurchReviveQuestion,
    /// `composeNativeChurchDialogueBase`
    ChurchDialogueBase,
}

impl Game {
    /// 呼叫一個原生畫格產生器。
    pub(crate) fn compose_facility_producer(&mut self, producer: FacilityProducer) -> (Vec<u8>, bool) {
        use FacilityProducer::*;
        match producer {
            ShopStable => self.compose_native_shop_stable(),
            ShopBare => {
                let (assets, _, _, ok) = self.native_shop_state();
                let Some(ui) = self.native_class_ui.as_ref() else {
                    return (Vec::new(), false);
                };
                if !ok {
                    return (Vec::new(), false);
                }
                match campaign::compose_native_shop_bare_scene(assets, &ui.digits, self.gold) {
                    Ok(frame) => (frame, true),
                    Err(_) => (Vec::new(), false),
                }
            }
            ShopRecipient => frame_result(self.compose_native_shop_recipient()),
            ShopSellRoster => frame_result(self.compose_native_shop_sell_frame("sell_roster")),
            ShopEquipRoster => frame_result(self.compose_native_shop_equip_roster_frame()),
            ShopTransferRoster => {
                frame_result(self.compose_native_shop_transfer_frame(&["transfer_source", "transfer_dest"]))
            }
            ShopPurchaseList => frame_result(self.compose_native_shop_purchase_list()),
            ShopSellItems => frame_result(self.compose_native_shop_sell_frame("sell_items")),
            ShopTransferItems => frame_result(self.compose_native_shop_transfer_frame(&["transfer_items"])),
            ShopInsufficientGold => frame_result(self.compose_native_shop_insufficient_gold()),
            ShopRecipientFull => frame_result(self.compose_native_shop_recipient_full()),
            ShopNoEligibleRecipient => frame_result(self.compose_native_shop_no_eligible_recipient()),
            ShopSellEmpty => frame_result(self.compose_native_shop_sell_frame("sell_empty")),
            ShopTransferMessage => frame_result(self.compose_native_shop_transfer_message()),
            ShopPurchaseQuestion => frame_result(self.compose_native_shop_purchase_question()),
            ShopEquipQuestion => frame_result(self.compose_native_shop_equip_question()),
            ShopSellQuestionBase => frame_result(self.compose_native_shop_sell_question()),
            ShopPostChoiceClose => frame_result(self.native_shop_post_choice_close_frame()),
            ChurchSource => self.compose_native_church_source_frame(),
            ChurchClassList => frame_result(self.church_class_list_frame()),
            ChurchRoster => frame_result(self.church_roster_frame()),
            ChurchTransferItem => frame_result(self.church_transfer_item_frame()),
            ChurchReviveList => frame_result(self.church_revive_list_frame()),
            ChurchReviveMessage => frame_result(self.church_revive_message_frame()),
            ChurchTransferFull => frame_result(self.church_transfer_full_frame()),
            ChurchClassQuestion => self.compose_native_class_confirmation_question(),
            ChurchReviveQuestion => self.compose_native_church_revive_question(),
            ChurchDialogueBase => self.compose_native_church_dialogue_base(),
        }
    }
}
