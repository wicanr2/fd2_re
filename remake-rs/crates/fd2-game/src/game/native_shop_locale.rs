//! Go 來源：`remake/cmd/fd2/native_shop_locale.go`（317 行）。
//!
//! 這裡是非繁中語系（或 HD 擷取文字時）的商店與名冊文字：斷行經 `Font::wrap`（外殼注入的量測器），
//! 點陣化經 B 組的 `draw_indexed_localized_text`（R5）。忠實模式繁中不經過這裡。
//!
//! 商品清單的兩個合成函式（`composeLocalizedNativeShopItemIDs`、`composeLocalizedNativeShopPurchaseList`）
//! 在 Go 收 `assets` 參數；呼叫端拿到的永遠是 `nativeShopState` 的同一份素材，Rust 在函式內以
//! `native_shop_state` 取得，避免借用 `native_shop_ui` 時又要 `&mut self`。

use super::*;

pub(crate) const LOCALIZED_SHOP_MESSAGE_X: i64 = 12;

pub(crate) const LOCALIZED_SHOP_MESSAGE_Y: i64 = 119;

pub(crate) const LOCALIZED_SHOP_MESSAGE_WIDTH: i64 = 292;

pub(crate) const LOCALIZED_SHOP_MESSAGE_LINE_STEP: i64 = 19;

pub(crate) const LOCALIZED_SHOP_MESSAGE_ROWS: i64 = 3;

pub(crate) const LOCALIZED_SHOP_MESSAGE_SCALE: f64 = 0.78;

pub(crate) const LOCALIZED_EQUIPMENT_RECIPIENT_NAME_WIDTH: i64 = 80;

pub(crate) const LOCALIZED_EQUIPMENT_RECIPIENT_NAME_SCALE: f64 = 0.55;

pub(crate) const LOCALIZED_ROSTER_NAME_WIDTH: i64 = 100;

pub(crate) const LOCALIZED_ROSTER_NAME_HEIGHT: i64 = 16;

pub(crate) const LOCALIZED_ROSTER_NAME_SCALE: f64 = 0.65;

pub(crate) const LOCALIZED_SHOP_ITEM_NAME_WIDTH: i64 = 67;

pub(crate) const LOCALIZED_SHOP_ITEM_NAME_HEIGHT: i64 = 16;

pub(crate) const LOCALIZED_SHOP_ITEM_MAX_SCALE: f64 = 0.65;

pub(crate) const LOCALIZED_SHOP_ITEM_MIN_SCALE: f64 = 0.40;

/// 從 0.65 每次減 0.05 找出商品名放得進 67 點安全框的最大字級；放不進或字型缺席時回 false。
///
/// Go：`native_shop_locale.go:307`，`func localizedShopItemScale(displayFont *Font, text string) (float64, bool)`
pub(crate) fn localized_shop_item_scale(display_font: Option<&mut Font>, text: &str) -> (f64, bool) {
    let Some(display_font) = display_font else {
        return (0.0, false);
    };
    if text.is_empty() {
        return (0.0, false);
    }
    // Go 以同樣的浮點累減走 0.65、0.60……，下限留 0.001 的容差。
    let mut scale = LOCALIZED_SHOP_ITEM_MAX_SCALE;
    while scale >= LOCALIZED_SHOP_ITEM_MIN_SCALE - 0.001 {
        if display_font.width(text, scale) <= LOCALIZED_SHOP_ITEM_NAME_WIDTH as f64 {
            return (scale, true);
        }
        scale -= 0.05;
    }
    (0.0, false)
}

impl Game {
    /// Go 商店各合成函式的在地化分支條件 `(g.localeID != "" && g.localeID != "zh-Hant") || g.modernHDShopText()`；
    /// Go 在每個呼叫點各寫一次，Rust 收成一個述詞。教會名冊（`native_church_roster_ui.go:47`）只看語系，不用這個。
    pub(crate) fn native_shop_text_localized(&self) -> bool {
        (!self.locale_id.is_empty() && self.locale_id != "zh-Hant") || self.modern_hd_shop_text()
    }

    /// 裝備收件人單欄名冊的譯名：三列以內，選中列用 0xc9，其餘 0xcd。
    ///
    /// Go：`native_shop_locale.go:27`，`func (g *Game) drawLocalizedEquipmentRecipientNames( frame []byte, identities []int, selected int, ) ([]byte, error)`
    pub(crate) fn draw_localized_equipment_recipient_names(
        &mut self,
        frame: &[u8],
        identities: &[i64],
        selected: i64,
    ) -> Result<Vec<u8>> {
        if frame.len() != 320 * 200
            || identities.is_empty()
            || identities.len() > 3
            || selected < 0
            || selected >= identities.len() as i64
            || self.locale_entities.is_none()
            || self.font.is_none()
        {
            return Err(game_err!("localized equipment recipient names are invalid"));
        }
        let entities = self.locale_entities.as_ref().unwrap();
        let font = self.font.as_mut().unwrap();
        let mut result = frame.to_vec();
        for (row, &identity) in identities.iter().enumerate() {
            let name = entities.character_name(identity)?;
            if font.width(&name, LOCALIZED_EQUIPMENT_RECIPIENT_NAME_SCALE)
                > LOCALIZED_EQUIPMENT_RECIPIENT_NAME_WIDTH as f64
            {
                return Err(game_err!("localized character {identity} name {name:?} exceeds equipment rectangle"));
            }
            let foreground = if row as i64 == selected { 0xc9 } else { 0xcd };
            draw_indexed_localized_text(
                &mut result,
                Some(&mut *font),
                &name,
                40,
                121 + 26 * row as i64,
                LOCALIZED_EQUIPMENT_RECIPIENT_NAME_WIDTH,
                LOCALIZED_ROSTER_NAME_HEIGHT,
                LOCALIZED_EQUIPMENT_RECIPIENT_NAME_SCALE,
                foreground,
                0x4c,
            )?;
        }
        Ok(result)
    }

    /// 兩欄名冊不畫原版姓名字模，改以譯名覆蓋；名字超出 100 點時回錯誤。
    ///
    /// Go：`native_shop_locale.go:64`，`func (g *Game) composeLocalizedNativeRoster( stable []byte, panel fdother.LMI1Entry, rows []campaign.NativeRosterRow, nativeIdentities []int, selected int, ) ([]byte, error)`
    pub(crate) fn compose_localized_native_roster(
        &mut self,
        stable: &[u8],
        panel: &fdother::LMI1Entry,
        rows: &[campaign::NativeRosterRow],
        native_identities: &[i64],
        selected: i64,
    ) -> Result<Vec<u8>> {
        self.clear_modern_hd_shop_text();
        if rows.len() != native_identities.len() || self.locale_entities.is_none() || self.font.is_none() {
            return Err(game_err!("localized roster state is invalid"));
        }
        let mut frame = campaign::compose_native_roster_frame_without_names(stable, panel, rows, selected)?;
        let entities = self.locale_entities.as_ref().unwrap();
        let font = self.font.as_mut().unwrap();
        for (index, &identity) in native_identities.iter().enumerate() {
            let name = entities.character_name(identity)?;
            let (column, line) = (index as i64 % 2, index as i64 / 2);
            let foreground = if index as i64 == selected { 0xc9 } else { 0xcd };
            if font.width(&name, LOCALIZED_ROSTER_NAME_SCALE) > LOCALIZED_ROSTER_NAME_WIDTH as f64 {
                return Err(game_err!("localized character {identity} name {name:?} exceeds roster rectangle"));
            }
            draw_indexed_localized_text(
                &mut frame,
                Some(&mut *font),
                &name,
                40 + 132 * column,
                121 + 26 * line,
                LOCALIZED_ROSTER_NAME_WIDTH,
                LOCALIZED_ROSTER_NAME_HEIGHT,
                LOCALIZED_ROSTER_NAME_SCALE,
                foreground,
                0x4c,
            )?;
        }
        Ok(frame)
    }

    /// 以道具 ID 列出的兩欄清單（販賣、轉讓）：保留原版圖示與價格，譯名逐格縮放到安全框內。
    ///
    /// Go：`native_shop_locale.go:103`，`func (g *Game) composeLocalizedNativeShopItemIDs( stable []byte, assets *campaign.NativeShopAssets, itemIDs []int, start, selected int, priceMode battle.NativeFacilityPriceMode, ) ([]byte, error)`
    ///
    /// 簽名改寫：`assets` 在函式內取 `native_shop_state`（見檔頭）。
    pub(crate) fn compose_localized_native_shop_item_ids(
        &mut self,
        stable: &[u8],
        item_ids: &[i64],
        start: i64,
        selected: i64,
        price_mode: battle::NativeFacilityPriceMode,
    ) -> Result<Vec<u8>> {
        self.clear_modern_hd_shop_text();
        if self.locale_entities.is_none() || self.font.is_none() {
            return Err(game_err!("localized shop item catalog or font is unavailable"));
        }
        let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("localized shop item assets are unavailable"))?;
        let mut frame = campaign::compose_native_shop_item_list_frame_without_names(
            stable,
            self.native_shop_state().0,
            &ui.item_assets,
            item_ids,
            start,
            selected,
            &ui.effect_rows,
            price_mode,
        )?;
        let visible = (item_ids.len() as i64 - start).min(6);
        let entities = self.locale_entities.as_ref().unwrap();
        let font = self.font.as_mut().unwrap();
        for index in 0..visible.max(0) {
            let item_id = item_ids[(start + index) as usize];
            let name = entities.item_name(item_id)?;
            let (column, line) = (index % 2, index / 2);
            let foreground = if start + index == selected { 0xc9 } else { 0xcd };
            let (scale, ok) = localized_shop_item_scale(Some(&mut *font), &name);
            if !ok {
                return Err(game_err!("localized shop item {item_id} name {name:?} exceeds safe rectangle"));
            }
            draw_indexed_localized_text(
                &mut frame,
                Some(&mut *font),
                &name,
                38 + 148 * column,
                122 + 26 * line,
                LOCALIZED_SHOP_ITEM_NAME_WIDTH,
                LOCALIZED_SHOP_ITEM_NAME_HEIGHT,
                scale,
                foreground,
                0x4c,
            )?;
        }
        Ok(frame)
    }

    /// Go：`native_shop_locale.go:151`，`func (g *Game) localizedShopKey(weaponKey, otherKey string) string`
    pub(crate) fn localized_shop_key(&self, weapon_key: &str, other_key: &str) -> String {
        if self.native_shop_variant == 1 {
            return weapon_key.to_string();
        }
        other_key.to_string()
    }

    /// Go：`native_shop_locale.go:158`，`func (g *Game) composeLocalizedNativeShopStable( assets *campaign.NativeShopAssets, portrait dato.Frame, portraitID int, ) ([]byte, error)`
    pub(crate) fn compose_localized_native_shop_stable(
        &mut self,
        assets: &campaign::NativeShopAssets,
        portrait: &dato::Frame,
        portrait_id: i64,
    ) -> Result<Vec<u8>> {
        let key = self.localized_shop_key("shop.greeting.weapon", "shop.greeting.item");
        let (message, ok) = self.locale_message(&key, &[]);
        if !ok {
            return Err(game_err!("localized shop greeting is unavailable"));
        }
        // Go 直接解參考 `g.nativeClassUI`（呼叫端 `composeNativeShopStable` 已確認它存在）。
        let shared = self.native_class_ui.as_ref().expect("composeLocalizedNativeShopStable: nativeClassUI is nil");
        let frame = campaign::compose_native_shop_scene_without_text(
            Some(assets),
            &shared.dialogue,
            &shared.digits,
            portrait,
            portrait_id,
            self.gold,
        )?;
        self.draw_localized_shop_message(&frame, &message, LOCALIZED_SHOP_MESSAGE_Y, LOCALIZED_SHOP_MESSAGE_ROWS)
    }

    /// 購買詢問：以譯名與價格填入武器店或道具店的詢問句，疊在店員對話框上。
    ///
    /// Go：`native_shop_locale.go:178`，`func (g *Game) composeLocalizedNativeShopPurchaseQuestion( source []byte, portrait dato.Frame, portraitID int, good campaign.Good, ) ([]byte, error)`
    ///
    /// Go 直接解參考 `g.localeEntities` 與 `g.nativeClassUI`；Rust 缺件時回錯誤。
    pub(crate) fn compose_localized_native_shop_purchase_question(
        &mut self,
        source: &[u8],
        portrait: &dato::Frame,
        portrait_id: i64,
        good: &campaign::Good,
    ) -> Result<Vec<u8>> {
        let name = self
            .locale_entities
            .as_ref()
            .ok_or_else(|| game_err!("localized shop item catalog is unavailable"))?
            .item_name(good.id)?;
        let key = self.localized_shop_key("shop.purchase.question.weapon", "shop.purchase.question.item");
        let (message, ok) =
            self.locale_message(&key, &[localization::FormatArg::Str(name), localization::FormatArg::Int(good.price)]);
        if !ok {
            return Err(game_err!("localized shop purchase question is unavailable"));
        }
        let shared =
            self.native_class_ui.as_ref().ok_or_else(|| game_err!("localized shop dialogue is unavailable"))?;
        let frame = campaign::compose_native_church_dialogue_overlay_at(
            source,
            &shared.dialogue,
            portrait,
            campaign::native_facility_portrait_offset(portrait_id),
        )?;
        self.draw_localized_shop_message(&frame, &message, LOCALIZED_SHOP_MESSAGE_Y, LOCALIZED_SHOP_MESSAGE_ROWS)
    }

    /// 以語系鍵與參數合成店員的一般訊息（無人可收、滿欄、轉讓提示等）。
    ///
    /// Go：`native_shop_locale.go:203`，`func (g *Game) composeLocalizedNativeShopPlainMessage( source []byte, portrait dato.Frame, portraitID int, key string, args ...any, ) ([]byte, error)`
    ///
    /// Go 直接解參考 `g.nativeClassUI`；Rust 缺件時回錯誤。
    pub(crate) fn compose_localized_native_shop_plain_message(
        &mut self,
        source: &[u8],
        portrait: &dato::Frame,
        portrait_id: i64,
        key: &str,
        args: &[localization::FormatArg],
    ) -> Result<Vec<u8>> {
        let (message, ok) = self.locale_message(key, args);
        if !ok {
            return Err(game_err!("localized shop message is unavailable"));
        }
        let shared =
            self.native_class_ui.as_ref().ok_or_else(|| game_err!("localized shop dialogue is unavailable"))?;
        let frame = campaign::compose_native_church_dialogue_overlay_at(
            source,
            &shared.dialogue,
            portrait,
            campaign::native_facility_portrait_offset(portrait_id),
        )?;
        self.draw_localized_shop_message(&frame, &message, LOCALIZED_SHOP_MESSAGE_Y, LOCALIZED_SHOP_MESSAGE_ROWS)
    }

    /// Go：`native_shop_locale.go:224`，`func (g *Game) drawLocalizedShopMessage(frame []byte, message string, y, maxRows int) ([]byte, error)`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn draw_localized_shop_message(
        &mut self,
        frame: &[u8],
        message: &str,
        y: i64,
        max_rows: i64,
    ) -> Result<Vec<u8>> {
        self.clear_modern_hd_shop_text();
        if self.font.is_none() || frame.len() != 320 * 200 || message.is_empty() || max_rows <= 0 {
            return Err(game_err!("localized shop message state is invalid"));
        }
        let font = self.font.as_mut().unwrap();
        let lines = font.wrap(message, LOCALIZED_SHOP_MESSAGE_SCALE, LOCALIZED_SHOP_MESSAGE_WIDTH as f64);
        if lines.is_empty() || lines.len() as i64 > max_rows {
            return Err(game_err!("localized shop message requires {} rows, max {}", lines.len(), max_rows));
        }
        let mut result = frame.to_vec();
        for (index, line) in lines.iter().enumerate() {
            if line.is_empty() {
                return Err(game_err!("localized shop message contains an empty row"));
            }
            draw_indexed_localized_text(
                &mut result,
                Some(&mut *font),
                line,
                LOCALIZED_SHOP_MESSAGE_X,
                y + index as i64 * LOCALIZED_SHOP_MESSAGE_LINE_STEP,
                LOCALIZED_SHOP_MESSAGE_WIDTH,
                LOCALIZED_SHOP_MESSAGE_LINE_STEP,
                LOCALIZED_SHOP_MESSAGE_SCALE,
                0xcd,
                0x4c,
            )?;
        }
        Ok(result)
    }

    /// 商品清單（購買）：保留原版圖示與價格，譯名逐格縮放到安全框內；選中項跟 `shop_sel`。
    ///
    /// Go：`native_shop_locale.go:257`，`func (g *Game) composeLocalizedNativeShopPurchaseList( stable []byte, assets *campaign.NativeShopAssets, goods []campaign.Good, itemIDs []int, start int, ) ([]byte, error)`
    ///
    /// 簽名改寫：`assets` 在函式內取 `native_shop_state`（見檔頭）。Go 檢查接收者是否為 nil；Rust 不移植該分支。
    pub(crate) fn compose_localized_native_shop_purchase_list(
        &mut self,
        stable: &[u8],
        goods: &[campaign::Good],
        item_ids: &[i64],
        start: i64,
    ) -> Result<Vec<u8>> {
        self.clear_modern_hd_shop_text();
        if self.locale_entities.is_none() || self.font.is_none() {
            return Err(game_err!("localized shop item catalog or font is unavailable"));
        }
        let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("localized shop item assets are unavailable"))?;
        let mut frame = campaign::compose_native_shop_item_list_frame_without_names(
            stable,
            self.native_shop_state().0,
            &ui.item_assets,
            item_ids,
            start,
            self.shop_sel,
            &ui.effect_rows,
            battle::NATIVE_FACILITY_FULL_PRICE,
        )?;
        let visible = (goods.len() as i64 - start).min(6);
        let selected = self.shop_sel;
        let entities = self.locale_entities.as_ref().unwrap();
        let font = self.font.as_mut().unwrap();
        for index in 0..visible.max(0) {
            let good = &goods[(start + index) as usize];
            let name = entities.item_name(good.id)?;
            let (column, line) = (index % 2, index / 2);
            let x = 10 + 148 * column + 28;
            let y = 119 + 26 * line + 3;
            let foreground = if start + index == selected { 0xc9 } else { 0xcd };
            let (scale, ok) = localized_shop_item_scale(Some(&mut *font), &name);
            if !ok {
                return Err(game_err!("localized shop item {} name {name:?} exceeds safe rectangle", good.id));
            }
            draw_indexed_localized_text(
                &mut frame,
                Some(&mut *font),
                &name,
                x,
                y,
                LOCALIZED_SHOP_ITEM_NAME_WIDTH,
                LOCALIZED_SHOP_ITEM_NAME_HEIGHT,
                scale,
                foreground,
                0x4c,
            )?;
        }
        Ok(frame)
    }
}

#[cfg(test)]
#[path = "native_shop_locale/native_shop_locale_test.rs"]
mod native_shop_locale_test;
