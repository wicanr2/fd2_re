//! Go 來源：`remake/cmd/fd2/native_shop_ui.go`（2228 行）。
//!
//! 骨架：Go 檔的 52 個函式中產生 7 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! E 組另補移植 `stepNativeShopUIPulseTick`（`r8`，`stepNativeShopUILifecycle` 在商店主選單每幀呼叫）。
//! 商店的購買、販賣、裝備與轉移交易都在 `r8` 函式（`handleNativeShopInput` 等），第一章重播沒有執行到。

use super::*;

pub(super) mod native_shop_equip_ui;
mod native_shop_sell_ui;
mod native_shop_transfer_ui;

fn native_shop_direction(input: &TickInput) -> i64 {
    [(Key::ArrowLeft, -1), (Key::ArrowRight, 1), (Key::ArrowUp, -2), (Key::ArrowDown, 2)]
        .into_iter()
        .find_map(|(key, delta)| input.is_just_pressed(key).then_some(delta))
        .unwrap_or(0)
}

/// Go：`native_shop_ui.go:16`
///
/// 不 derive `Debug`／`Clone`：欄位含 callback（`Box<dyn FnOnce>`）、檔案或亂數產生器等做不到的型別。
#[derive(Clone, Default)]
pub(crate) struct NativeShopUIAssets {
    pub(crate) shops: BTreeMap<i64, campaign::NativeShopAssets>,
    pub(crate) portraits: BTreeMap<i64, dato::Frame>,
    pub(crate) item_assets: battle::NativeItemPanelDataAssets,
    pub(crate) effect_rows: Vec<u8>,
}

/// Go 商店轉場的 `after func()`；`None` 對應 Go 測試傳入的 `nil`。
pub(crate) type NativeShopAfter = Box<dyn FnOnce(&mut Game) + Send>;

/// Go `map[int]int{1: 12, 3: 29, 5: 63}`（變體 → FDOTHER 資源）。
const NATIVE_SHOP_RESOURCES: [(i64, i64); 3] = [(1, 12), (3, 29), (5, 63)];
/// Go `map[int]int{1: 0x80, 3: 0x82, 5: 0x84}`（變體 → DATO 頭像）。
const NATIVE_SHOP_PORTRAITS: [(i64, i64); 3] = [(1, 0x80), (3, 0x82), (5, 0x84)];

/// Go：`native_shop_ui.go:1040`，`func loadNativeShopUIAssets( shared *nativeClassUIAssets, ) (*nativeShopUIAssets, error)`
///
/// Go 以 `range` map 載入三個變體（順序隨機）；Rust 依變體排序。只影響同時有多個缺件時回報哪一個。
pub(crate) fn load_native_shop_ui_assets(shared: Option<&NativeClassUIAssets>) -> Result<Option<NativeShopUIAssets>> {
    if !shared.is_some_and(|s| {
        s.units.is_some() && s.strings.is_some() && s.font.is_some() && s.dialogue.len() > 17 && s.digits.len() == 10
    }) {
        return Err(game_err!("native shop UI: shared facility assets unavailable"));
    }
    let pack_root = separated_asset_path("");
    let mut out = NativeShopUIAssets::default();
    for (variant, resource_id) in NATIVE_SHOP_RESOURCES {
        let assets = campaign::load_separated_native_shop_assets(&pack_root, resource_id)?;
        out.shops.insert(variant, assets);
    }
    for (variant, portrait_id) in NATIVE_SHOP_PORTRAITS {
        let frames = load_native_separated_portrait(portrait_id)?;
        let Some(first) = frames.into_iter().next() else {
            return Err(game_err!("native shop UI: DATO portrait has no frames"));
        };
        out.portraits.insert(variant, first);
    }
    out.item_assets = battle::load_native_item_panel_data_assets(&separated_asset_path(""))?;
    out.effect_rows =
        battle::load_native_item_effect_row_prefix(&asset_path("assets/data/native_item_effect_rows.json"))?;
    Ok(Some(out))
}

impl Game {
    fn native_shop_service_background(&mut self) -> Result<Vec<u8>> {
        let (frame, valid) = self.compose_native_shop_stable();
        if !valid {
            return Err(game_err!("缺少商店畫面"));
        }
        Ok(frame)
    }

    /// 販賣、裝備與轉讓共用的兩欄隊員名冊。非繁中語系或 HD 擷取文字時照 Go 三個呼叫端
    /// （`native_shop_sell_ui.go:88`、`native_shop_equip_ui.go:161`、`native_shop_transfer_ui.go:234`）改畫譯名。
    fn compose_native_shop_party_roster(
        &mut self,
        stable: &[u8],
        ids: &[i64],
        selection: i64,
        top: i64,
        cycle: i64,
    ) -> Result<(Vec<u8>, i64)> {
        let (start, visible) = campaign::native_two_column_window(ids.len() as i64, selection, top);
        let shop = self.native_shop_state().0.ok_or_else(|| game_err!("缺少商店素材"))?;
        let shared = self.native_class_ui.as_ref().ok_or_else(|| game_err!("缺少設施素材"))?;
        let icons = shared.units.as_ref().ok_or_else(|| game_err!("缺少角色圖示"))?;
        let mut identities = Vec::new();
        let rows = ids[start as usize..(start + visible) as usize]
            .iter()
            .map(|id| {
                let unit = self
                    .party_roster
                    .get(id)
                    .filter(|unit| unit.has_native_identity && unit.has_map_selector_key)
                    .ok_or_else(|| game_err!("缺少角色資料"))?;
                let sprite = icons.sprite_for(unit.map_selector_key, 0, cycle)?.clone();
                identities.push(unit.native_identity);
                Ok(campaign::NativeRosterRow { sprite, name_text_index: unit.native_identity + 1 })
            })
            .collect::<Result<Vec<_>>>()?;
        if self.native_shop_text_localized() {
            let panel = shop.panel.clone();
            let frame = self.compose_localized_native_roster(stable, &panel, &rows, &identities, selection - start)?;
            return Ok((frame, start));
        }
        let frame = campaign::compose_native_roster_frame(
            stable,
            &shop.panel,
            &rows,
            selection - start,
            shared.strings.as_ref(),
            shared.font.as_ref(),
        )?;
        Ok((frame, start))
    }

    /// Go：`native_shop_ui.go:1084`，`func (g *Game) setupNativeShop() bool`
    pub(crate) fn setup_native_shop(&mut self) -> bool {
        // Go 直接解參考 `g.camp`（呼叫端 `enterNode` 已確認 campaign 存在）。
        let Some(n) = self.camp.as_ref().expect("setupNativeShop: g.camp is nil").node() else {
            return false;
        };
        if n.r#type != "shop" || n.native_hub_variant == 0 {
            return false;
        }
        let variant = n.native_hub_variant;
        let Some(ui) = self.native_shop_ui.as_ref() else {
            return false;
        };
        if !ui.shops.contains_key(&variant) || !ui.portraits.contains_key(&variant) {
            return false;
        }
        self.native_shop_variant = variant;
        self.native_shop_mode = String::from("menu");
        self.native_shop_service_sel = 0;
        self.native_shop_item_start = 0;
        self.native_shop_confirm_sel = 0;
        self.shop_sel = 0;
        self.reset_native_shop_ui_pulse();
        self.begin_native_shop_service_opening()
    }

    /// Go：`native_shop_ui.go:1106`，`func (g *Game) nativeShopState() ( *campaign.NativeShopAssets, dato.Frame, int, bool, )`
    ///
    /// 簽名改寫：第一個回傳值借用 `native_shop_ui` 裡的素材（Go 回傳指向它的指標）。
    pub(crate) fn native_shop_state(&self) -> (Option<&campaign::NativeShopAssets>, dato::Frame, i64, bool) {
        let Some(ui) = self.native_shop_ui.as_ref() else {
            return (None, dato::Frame::default(), 0, false);
        };
        if self.native_class_ui.is_none() || !matches!(self.native_shop_variant, 1 | 3 | 5) {
            return (None, dato::Frame::default(), 0, false);
        }
        let assets = ui.shops.get(&self.native_shop_variant);
        let portrait = ui.portraits.get(&self.native_shop_variant);
        let portrait_id =
            NATIVE_SHOP_PORTRAITS.iter().find(|(v, _)| *v == self.native_shop_variant).map_or(0, |(_, id)| *id);
        let ok = assets.is_some() && portrait.is_some();
        (assets, portrait.cloned().unwrap_or_default(), portrait_id, ok)
    }

    /// Go：`native_shop_ui.go:1120`，`func (g *Game) composeNativeShopStable() ([]byte, bool)`
    pub(crate) fn compose_native_shop_stable(&mut self) -> (Vec<u8>, bool) {
        let (assets, portrait, portrait_id, ok) = self.native_shop_state();
        if !ok {
            return (Vec::new(), false);
        }
        let text_index = if self.native_shop_variant == 1 { 501 } else { 440 };
        if (!self.locale_id.is_empty() && self.locale_id != "zh-Hant") || self.modern_hd_shop_text() {
            let assets = assets.cloned().unwrap_or_default();
            return match self.compose_localized_native_shop_stable(&assets, &portrait, portrait_id) {
                Ok(frame) => (frame, true),
                Err(_) => (Vec::new(), false),
            };
        }
        // `native_shop_state` 成功表示 `native_class_ui` 存在。
        let shared = self.native_class_ui.as_ref().unwrap();
        match campaign::compose_native_shop_scene(
            assets,
            &shared.dialogue,
            &shared.digits,
            &portrait,
            portrait_id,
            shared.strings.as_ref(),
            shared.font.as_ref(),
            self.gold,
            text_index,
        ) {
            Ok(frame) => (frame, true),
            Err(_) => (Vec::new(), false),
        }
    }

    /// Go：`native_shop_ui.go:1312`，`func (g *Game) beginNativeShopServiceOpening() bool`
    pub(crate) fn begin_native_shop_service_opening(&mut self) -> bool {
        let ok = self.native_shop_state().3;
        let (stable, stable_ok) = self.compose_native_shop_stable();
        if !ok || !stable_ok {
            return false;
        }
        let assets = self.native_shop_state().0;
        let mut frames = Vec::with_capacity(4);
        for step in 0..4 {
            match campaign::compose_native_shop_service_opening_frame(&stable, assets, step) {
                Ok(frame) => frames.push(frame),
                Err(_) => return false,
            }
        }
        self.reset_native_shop_ui_pulse();
        let mut job = NativeClassUIJob { frames, ..Default::default() };
        job.service_menu = self.bind_modern_facility_service_menu(Some(&job), None, false).map(Box::new);
        self.native_shop_ui_job = Some(job);
        true
    }

    /// 服務選單的四幀收合，最後還原穩定畫面再執行 `after`。
    ///
    /// Go：`native_shop_ui.go:1334`，`func (g *Game) beginNativeShopServiceClosing(after func()) bool`
    pub(crate) fn begin_native_shop_service_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let ok = self.native_shop_state().3;
        let (stable, stable_ok) = self.compose_native_shop_stable();
        if !ok || !stable_ok {
            return false;
        }
        let assets = self.native_shop_state().0;
        let mut frames = Vec::with_capacity(4);
        for step in 0..4 {
            match campaign::compose_native_shop_service_closing_frame(&stable, assets, step) {
                Ok(frame) => frames.push(frame),
                Err(_) => return false,
            }
        }
        let mut job = NativeClassUIJob { frames, restore: stable, after, ..Default::default() };
        job.service_menu = self.bind_modern_facility_service_menu(Some(&job), None, true).map(Box::new);
        self.native_shop_ui_job = Some(job);
        true
    }

    /// 商品清單的六幀展開。
    ///
    /// Go：`native_shop_ui.go:1358`，`func (g *Game) beginNativeShopPurchaseOpening() bool`
    pub(crate) fn begin_native_shop_purchase_opening(&mut self) -> bool {
        let composed = self.compose_native_shop_purchase_list();
        self.begin_native_shop_list_opening(composed)
    }

    /// 商品清單的五幀收合，最後還原穩定畫面再執行 `after`。
    ///
    /// Go：`native_shop_ui.go:1375`，`func (g *Game) beginNativeShopPurchaseClosing(after func()) bool`
    pub(crate) fn begin_native_shop_purchase_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let composed = self.compose_native_shop_purchase_list();
        self.begin_native_shop_list_closing(composed, after)
    }

    /// 購買確認的四幀選項展開。
    ///
    /// Go：`native_shop_ui.go:1394`，`func (g *Game) beginNativeShopConfirmationOpening() bool`
    pub(crate) fn begin_native_shop_confirmation_opening(&mut self) -> bool {
        let Some(question) = self.compose_native_shop_purchase_question() else {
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

    /// 購買確認只收選項的四幀，對話框留著；不還原穩定畫面。
    ///
    /// Go：`native_shop_ui.go:1410`，`func (g *Game) beginNativeShopConfirmationChoiceClosing(after func()) bool`
    pub(crate) fn begin_native_shop_confirmation_choice_closing(&mut self, after: Option<NativeShopAfter>) -> bool {
        let Some(question) = self.compose_native_shop_purchase_question() else {
            return false;
        };
        let Some(frames) = self.native_shop_confirmation_frames(&question, false) else {
            return false;
        };
        let mut job = NativeClassUIJob { frames, after, ..Default::default() };
        self.bind_modern_facility_confirmation(&mut job, "choice_only", &[]);
        self.native_shop_ui_job = Some(job);
        true
    }

    /// 以清單收合的五幀收掉已合成的對話框，最後還原穩定畫面再執行 `after`。
    ///
    /// Go：`native_shop_ui.go:1425`，`func (g *Game) beginNativeShopDialogueClosing( composed []byte, after func(), ) bool`
    pub(crate) fn begin_native_shop_dialogue_closing(
        &mut self,
        composed: &[u8],
        after: Option<NativeShopAfter>,
    ) -> bool {
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok || composed.len() != 320 * 200 {
            return false;
        }
        match campaign::native_class_list_closing_frames(&stable, composed) {
            Ok(frames) if frames.len() == 5 => {
                let mut job = NativeClassUIJob { frames, restore: stable, after, ..Default::default() };
                self.bind_modern_facility_confirmation(&mut job, "dialogue_only", composed);
                self.native_shop_ui_job = Some(job);
                true
            }
            _ => false,
        }
    }

    /// 回到商品清單並播放六幀展開；展開失敗時離開原版商店畫面並留下訊息。
    ///
    /// Go：`native_shop_ui.go:1443`，`func (g *Game) returnToNativeShopPurchaseList()`
    pub(crate) fn return_to_native_shop_purchase_list(&mut self) {
        self.native_shop_mode = "purchase".into();
        if !self.begin_native_shop_purchase_opening() {
            self.native_shop_mode.clear();
            self.msg = "原版商店商品清單無法還原".into();
        }
        if self.cutscene_log {
            eprintln!("[shop] purchase list ready");
        }
    }

    /// 商品清單畫面；模式、商品或游標無效時回傳 `None`。
    ///
    /// Go：`native_shop_ui.go:1164`，`func (g *Game) composeNativeShopPurchaseList() ([]byte, bool)`
    ///
    pub(crate) fn compose_native_shop_purchase_list(&mut self) -> Option<Vec<u8>> {
        if self.native_shop_mode != "purchase" {
            return None;
        }
        let goods = self.camp.as_ref()?.shop_goods();
        let ids: Vec<_> = goods.iter().map(|good| good.id).collect();
        let (stable, stable_ok) = self.compose_native_shop_stable();
        let ok = self.native_shop_state().3;
        if !ok || !stable_ok || ids.is_empty() || self.shop_sel < 0 || self.shop_sel >= ids.len() as i64 {
            return None;
        }
        let (start, visible) =
            campaign::native_two_column_window(ids.len() as i64, self.shop_sel, self.native_shop_item_start);
        if visible == 0 {
            return None;
        }
        self.native_shop_item_start = start;
        if self.native_shop_text_localized() {
            return self.compose_localized_native_shop_purchase_list(&stable, &goods, &ids, start).ok();
        }
        let assets = self.native_shop_state().0;
        let ui = self.native_shop_ui.as_ref()?;
        campaign::compose_native_shop_item_list_frame(
            &stable,
            assets,
            &ui.item_assets,
            &ids,
            start,
            self.shop_sel,
            &ui.effect_rows,
            battle::NATIVE_FACILITY_FULL_PRICE,
        )
        .ok()
    }

    /// 購買詢問的對話框（不含選項）。
    ///
    /// Go：`native_shop_ui.go:1213`，`func (g *Game) composeNativeShopPurchaseQuestion() ([]byte, bool)`
    ///
    /// 在地化分支（`composeLocalizedNativeShopPurchaseQuestion`）在 `native_shop_purchase_message`。
    pub(crate) fn compose_native_shop_purchase_question(&mut self) -> Option<Vec<u8>> {
        self.compose_native_shop_purchase_message_frame(campaign::NATIVE_SHOP_PURCHASE_QUESTION)
    }

    /// 選項收合後留下的詢問對話框：0x197e5 播完四幀選項收合，0x19913 還原 310x86 的詢問區。
    ///
    /// Go：`native_shop_ui.go:1251`，`func (g *Game) nativeShopPostChoiceCloseFrame() ([]byte, bool)`
    pub(crate) fn native_shop_post_choice_close_frame(&mut self) -> Option<Vec<u8>> {
        let question = self.compose_native_shop_purchase_question()?;
        self.native_shop_confirmation_frames(&question, false)?;
        Some(question)
    }

    /// 金幣不足的回覆；疊在選項收合後的詢問對話框上。
    ///
    /// Go：`native_shop_ui.go:1267`，`func (g *Game) composeNativeShopInsufficientGold() ([]byte, bool)`
    ///
    /// 原版與在地化分支都由 `compose_native_secret_purchase` 合成。
    pub(crate) fn compose_native_shop_insufficient_gold(&mut self) -> Option<Vec<u8>> {
        if self.native_shop_mode != "insufficient" {
            return None;
        }
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok {
            return None;
        }
        self.compose_native_secret_purchase(&stable).ok()
    }

    /// 商店對話框的選項展開或收合四幀；`opening` 選方向。
    ///
    /// Go `beginNativeShop*Confirmation*` 共用的 `NativeClassConfirmation{Opening,Closing}Frames` 與四幀檢查。
    pub(crate) fn native_shop_confirmation_frames(&self, question: &[u8], opening: bool) -> Option<Vec<Vec<u8>>> {
        let choices = &self.native_class_ui.as_ref()?.choices;
        let frames = if opening {
            campaign::native_class_confirmation_opening_frames(question, choices)
        } else {
            campaign::native_class_confirmation_closing_frames(question, choices)
        };
        frames.ok().filter(|frames| frames.len() == 4)
    }

    /// Go 各 `beginNativeShop*Opening` 共用的六幀清單展開（`NativeClassListOpeningFrames`）。
    ///
    /// Go 由各呼叫端自己選 `bindModernFacilityList` 或 `bindModernFacilityReply`；Rust 的共用段依模式選
    /// （[`Game::bind_modern_shop_job`]）。
    pub(crate) fn begin_native_shop_list_opening(&mut self, composed: Option<Vec<u8>>) -> bool {
        let Some(composed) = composed else {
            return false;
        };
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok {
            return false;
        }
        match campaign::native_class_list_opening_frames(&stable, &composed) {
            Ok(frames) if frames.len() == 6 => {
                let mut job = NativeClassUIJob { frames, ..Default::default() };
                self.bind_modern_shop_job(&mut job, &stable, &composed, false);
                self.native_shop_ui_job = Some(job);
                true
            }
            _ => false,
        }
    }

    /// Go 各 `beginNativeShop*Closing` 共用的五幀清單收合（`NativeClassListClosingFrames`），最後還原穩定畫面。
    /// 綁定的選法同 [`Game::begin_native_shop_list_opening`]。
    pub(crate) fn begin_native_shop_list_closing(
        &mut self,
        composed: Option<Vec<u8>>,
        after: Option<NativeShopAfter>,
    ) -> bool {
        let Some(composed) = composed else {
            return false;
        };
        let (stable, ok) = self.compose_native_shop_stable();
        if !ok {
            return false;
        }
        match campaign::native_class_list_closing_frames(&stable, &composed) {
            Ok(frames) if frames.len() == 5 => {
                let mut job = NativeClassUIJob { frames, restore: stable.clone(), after, ..Default::default() };
                self.bind_modern_shop_job(&mut job, &stable, &composed, true);
                self.native_shop_ui_job = Some(job);
                true
            }
            _ => false,
        }
    }

    /// Rust 新增：商店清單開收框的 HD 綁定。Go 的呼叫端各自選綁定函式：名冊、物品清單走 `bindModernFacilityList`，
    /// 回覆訊息（金額不足、滿欄、無人可收、販賣清空、轉讓訊息）走 `bindModernFacilityReply`。兩個綁定函式一開頭就
    /// 拒收對方的模式，所以依模式選等於 Go 各呼叫端的選擇；其他模式不綁定。
    fn bind_modern_shop_job(&mut self, job: &mut NativeClassUIJob, source: &[u8], final_frame: &[u8], closing: bool) {
        match self.native_shop_mode.as_str() {
            "recipient_consumable"
            | "recipient_equipment"
            | "sell_roster"
            | "equip_roster"
            | "transfer_source"
            | "transfer_dest"
            | "purchase"
            | "sell_items"
            | "transfer_items" => self.bind_modern_facility_list(job, source, final_frame, closing),
            "insufficient"
            | "recipient_full"
            | "no_recipient"
            | "sell_empty"
            | "transfer_intro"
            | "transfer_empty"
            | "transfer_dest_prompt"
            | "transfer_full" => self.bind_modern_facility_reply(job, final_frame, closing),
            _ => {}
        }
    }

    /// Go 輸入處理裡反覆出現的 `if !g.beginXxxClosing(after) { after() }`：收框排不進去時立刻執行後續。
    pub(crate) fn close_native_shop_then<F>(
        &mut self,
        begin: impl FnOnce(&mut Game, Option<NativeShopAfter>) -> bool,
        after: F,
    ) where
        F: FnOnce(&mut Game) + Clone + Send + 'static,
    {
        if !begin(self, Some(Box::new(after.clone()))) {
            after(self);
        }
    }

    /// 轉場播放中擋住商店輸入。
    ///
    /// Go：`native_shop_ui.go:1612`，`func (g *Game) nativeShopUIBlocksInput() bool`
    pub(crate) fn native_shop_ui_blocks_input(&self) -> bool {
        self.native_shop_ui_job.is_some()
    }

    /// Go：`native_shop_ui.go:1452`，`func (g *Game) stepNativeShopUILifecycle(now time.Time)`
    pub(crate) fn step_native_shop_ui_lifecycle(&mut self, now: GameInstant) {
        if let Some(job) = self.native_shop_ui_job.as_mut()
            && !job.timeline.is_empty()
        {
            if job.started.is_zero() {
                job.started = now;
            }
            if job.drawn && now - job.started >= job.timeline[job.frame as usize].duration {
                job.frame += 1;
                job.drawn = false;
                job.started = now;
                if job.frame as usize == job.timeline.len()
                    && let Some(after) = self.native_shop_ui_job.take().and_then(|job| job.after)
                {
                    after(self);
                }
            }
            return;
        }
        if let Some(job) = self.native_shop_ui_job.as_mut()
            && job.drawn
        {
            job.drawn = false;
            let frames = job.frames.len() as i64;
            if job.frame < frames {
                job.frame += 1;
                if job.frame < frames || !job.restore.is_empty() {
                    return;
                }
            }
            if job.frame >= frames {
                let mut job = self.native_shop_ui_job.take().unwrap();
                if let Some(after) = job.after.take() {
                    after(self);
                }
            }
        }
        if self.native_shop_ui_job.is_none()
            && matches!(self.native_shop_mode.as_str(), "menu" | "confirm" | "equip_confirm" | "sell_confirm")
        {
            let tick = self.native_shop_ui_clock.sample(now);
            self.step_native_shop_ui_pulse_tick(tick);
        }
    }

    /// Go：`native_shop_ui.go:1617`，`func (g *Game) resetNativeShopUIPulse()`
    pub(crate) fn reset_native_shop_ui_pulse(&mut self) {
        self.native_shop_ui_clock.reset();
        self.native_shop_ui_pulse = 2;
        self.native_shop_ui_last_tick = 0;
        self.native_shop_ui_has_tick = false;
    }

    /// Go：`native_shop_ui.go:1624`，`func (g *Game) stepNativeShopUIPulseTick(rawTick int)`（`r8`，E 組隨
    /// `stepNativeShopUILifecycle` 補移植）
    pub(crate) fn step_native_shop_ui_pulse_tick(&mut self, raw_tick: i64) {
        if !self.native_shop_ui_has_tick {
            self.native_shop_ui_last_tick = raw_tick;
            self.native_shop_ui_has_tick = true;
            return;
        }
        let delta = (raw_tick as u16).wrapping_sub(self.native_shop_ui_last_tick as u16) as i16;
        if delta < 2 {
            return;
        }
        self.native_shop_ui_last_tick = raw_tick;
        self.native_shop_ui_pulse = (self.native_shop_ui_pulse + 1) & 3;
    }
}

#[cfg(test)]
mod native_shop_hd_test;
#[cfg(test)]
mod native_shop_ui_test;

// ---- R5 階段 1 骨架（tools/rust_r5_skeleton.sh 產生；本體由 R5 階段 2 移植）----

impl Game {
    /// Go：`native_shop_ui.go:1495`，`func (g *Game) drawNativeShopUIJob(screen *ebiten.Image) bool`
    ///
    /// 依 Go 的順序先試 HD 轉場：服務選單、確認、清單、設施成功演出（`drawModernHDFacilitySuccess`）、金幣滾動
    /// （`drawModernHDGoldRoll`），都失敗才畫 `drawModernHDShopFrame`（HD 場景加原生前景遮罩），再失敗才畫原版畫格；
    /// 原版模式（沒有設施場景）每一個都回 `false`，畫面與沒有綁定時相同（#330 第五片）。
    pub(crate) fn draw_native_shop_ui_job(&mut self, screen: &mut Picture) -> bool {
        if self.native_shop_ui_job.is_none() {
            return false;
        }
        // Go `drawNativeShopUIJob`（`native_shop_ui.go:1494`）：服務選單、確認、清單的 HD 轉場依序試，成功就結束。
        // `drawModernHDFacilityList` 開頭清掉 `facilityListRosterHD`。
        if self.draw_modern_hd_shop_service_menu(screen) {
            self.native_shop_ui_job.as_mut().unwrap().drawn = true;
            return true;
        }
        if self.draw_modern_hd_facility_confirmation(screen, FacilityJobSlot::Shop) {
            self.native_shop_ui_job.as_mut().unwrap().drawn = true;
            return true;
        }
        if self.draw_modern_hd_facility_list(screen, FacilityJobSlot::Shop) {
            self.native_shop_ui_job.as_mut().unwrap().drawn = true;
            return true;
        }
        let job = self.native_shop_ui_job.as_ref().unwrap();
        if !job.timeline.is_empty() {
            let step = &job.timeline[job.frame as usize];
            let (frame, palette, effects) = (step.frame.clone(), step.palette.clone(), step.shop_effect_mask.clone());
            // Go `drawNativeShopUIJob`：先試設施成功演出（HD 頭像補丁與白光），再試金幣滾動（HD 文字層開著且工作帶
            // 金幣滾動計畫時，數字以 HD 文字列疊上，`drawModernHDGoldRoll`），最後商店畫格。
            let index = usize::try_from(job.frame).expect("drawNativeShopUIJob：frame 為負");
            if !self.draw_modern_hd_facility_success(screen, FacilityJobSlot::Shop, index)
                && !self.draw_modern_hd_gold_roll(screen, index)
                && !self.draw_modern_hd_shop_frame(screen, &frame, &palette, &effects)
            {
                self.present_native_class_frame_with_palette(screen, &frame, &palette);
            }
            self.native_shop_ui_job.as_mut().unwrap().drawn = true;
            return true;
        }
        let pix = if job.frame < job.frames.len() as i64 {
            // Go 以負的 frame 索引切片會 panic；Rust 同樣 panic。
            job.frames[usize::try_from(job.frame).expect("drawNativeShopUIJob：frame 為負")].clone()
        } else if job.restore.len() == 320 * 200 {
            job.restore.clone()
        } else {
            return false;
        };
        let effects = self.native_shop_panel_effects();
        let palette = self.native_class_ui.as_ref().expect("drawNativeShopUIJob：nativeClassUI 為 nil").palette.clone();
        if !self.draw_modern_hd_shop_frame(screen, &pix, &palette, &effects) {
            self.present_native_class_frame(screen, &pix);
        }
        self.native_shop_ui_job.as_mut().unwrap().drawn = true;
        true
    }

    /// 商店各畫面的輸入；轉場播放中一律吃掉輸入。
    ///
    /// Go：`native_shop_ui.go:1668`，`func (g *Game) handleNativeShopInputState(input nativeShopTransferInput) bool`
    ///
    /// Go 把 Ebiten 輸入先包成 `nativeShopTransferInput`（`handleNativeShopInput`）；Rust 直接讀 `TickInput`。
    /// 獨立裝備的面板（`equip_panel`）沿用 Rust 的畫格工作，見 `handle_native_secret_equip`。
    pub(crate) fn handle_native_shop_input(&mut self, input: &TickInput, enter: bool) -> bool {
        if self.native_shop_mode.is_empty() {
            return false;
        }
        if self.native_shop_ui_blocks_input() {
            return true;
        }
        let just = |key| input.is_just_pressed(key);
        let escape = just(Key::Escape);
        let delta = native_shop_direction(input);
        match self.native_shop_mode.as_str() {
            "menu" => {
                if delta == -1 {
                    self.native_shop_service_sel = (self.native_shop_service_sel + 3) % 4;
                    self.reset_native_shop_ui_pulse();
                }
                if delta == 1 {
                    self.native_shop_service_sel = (self.native_shop_service_sel + 1) % 4;
                    self.reset_native_shop_ui_pulse();
                }
                if escape {
                    self.close_native_shop_then(Game::begin_native_shop_service_closing, Game::leave_shop);
                    return true;
                }
                if enter {
                    if self.native_shop_service_sel > 3 {
                        self.msg = "此原版商店服務的 production owner 尚未接線".into();
                        return true;
                    }
                    self.close_native_shop_then(
                        Game::begin_native_shop_service_closing,
                        Game::open_native_shop_service,
                    );
                    return true;
                }
            }
            "purchase" => {
                let len = self.camp.as_ref().map_or(0, |camp| camp.shop_goods().len()) as i64;
                if just(Key::ArrowLeft) && self.shop_sel > 0 {
                    self.shop_sel -= 1;
                }
                if just(Key::ArrowRight) && self.shop_sel + 1 < len {
                    self.shop_sel += 1;
                }
                if just(Key::ArrowUp) && self.shop_sel >= 2 {
                    self.shop_sel -= 2;
                }
                if just(Key::ArrowDown) && self.shop_sel + 2 < len {
                    self.shop_sel += 2;
                }
                if escape {
                    self.close_native_shop_then(Game::begin_native_shop_purchase_closing, |g: &mut Game| {
                        g.native_shop_mode = "menu".into();
                        g.native_shop_service_sel = 0;
                        g.begin_native_shop_service_opening();
                    });
                    return true;
                }
                if enter && len != 0 {
                    self.close_native_shop_then(Game::begin_native_shop_purchase_closing, |g: &mut Game| {
                        g.native_shop_mode = "confirm".into();
                        g.native_shop_confirm_sel = 0;
                        if g.cutscene_log {
                            eprintln!("[shop] purchase confirmation index={}", g.shop_sel);
                        }
                        if !g.begin_native_shop_confirmation_opening() {
                            g.native_shop_mode.clear();
                            g.msg = "原版購買確認視窗無法還原".into();
                        }
                    });
                    return true;
                }
            }
            "confirm" => {
                if just(Key::ArrowLeft) {
                    self.native_shop_confirm_sel =
                        campaign::advance_native_class_confirmation(self.native_shop_confirm_sel, -1);
                    self.reset_native_shop_ui_pulse();
                }
                if just(Key::ArrowRight) {
                    self.native_shop_confirm_sel =
                        campaign::advance_native_class_confirmation(self.native_shop_confirm_sel, 1);
                    self.reset_native_shop_ui_pulse();
                }
                if escape || enter && self.native_shop_confirm_sel == 1 {
                    self.close_native_shop_then(Game::begin_native_shop_confirmation_choice_closing, |g: &mut Game| {
                        match g.native_shop_post_choice_close_frame() {
                            Some(frame)
                                if g.begin_native_shop_dialogue_closing(
                                    &frame,
                                    Some(Box::new(Game::return_to_native_shop_purchase_list)),
                                ) => {}
                            _ => g.return_to_native_shop_purchase_list(),
                        }
                    });
                    return true;
                }
                if enter {
                    let Some(good) = self.selected_native_shop_good() else {
                        return true;
                    };
                    self.close_native_shop_then(
                        Game::begin_native_shop_confirmation_choice_closing,
                        move |g: &mut Game| {
                            g.after_native_shop_purchase_choice_close(&good);
                        },
                    );
                    return true;
                }
            }
            "insufficient" => {
                if enter || escape {
                    match self.compose_native_shop_insufficient_gold() {
                        Some(frame)
                            if self.begin_native_shop_dialogue_closing(
                                &frame,
                                Some(Box::new(Game::return_to_native_shop_purchase_list)),
                            ) => {}
                        _ => self.return_to_native_shop_purchase_list(),
                    }
                    return true;
                }
            }
            "recipient_consumable" | "recipient_equipment" => {
                return self.handle_native_shop_recipient_input(NativeShopRecipientInput {
                    enter,
                    escape,
                    left: just(Key::ArrowLeft),
                    right: just(Key::ArrowRight),
                    up: just(Key::ArrowUp),
                    down: just(Key::ArrowDown),
                });
            }
            "recipient_full" | "no_recipient" => {
                return self.handle_native_shop_recipient_input(NativeShopRecipientInput {
                    enter,
                    escape,
                    ..Default::default()
                });
            }
            "equip_confirm" => self.handle_native_shop_equip_confirmation_input(input, enter),
            mode if mode.starts_with("sell_") => self.handle_native_secret_sale(input, enter),
            "equip_roster" | "equip_panel" => self.handle_native_secret_equip(input, enter),
            mode if mode.starts_with("transfer_") => self.handle_native_shop_transfer(input, enter),
            _ => {}
        }
        true
    }

    /// 服務選單收合後進入選定的服務；Go 是 `handleNativeShopInputState` 的 `open` 閉包。
    ///
    /// Go：`native_shop_ui.go:1697`，`handleNativeShopInputState` 內 `open := func()`
    fn open_native_shop_service(&mut self) {
        match self.native_shop_service_sel {
            0 => {
                self.native_shop_mode = "purchase".into();
                self.shop_sel = 0;
                self.native_shop_item_start = 0;
                self.begin_native_shop_purchase_opening();
            }
            1 => {
                if !self.setup_native_shop_sell_roster() || !self.begin_native_shop_sell_roster_opening() {
                    self.native_shop_mode.clear();
                    self.msg = "原版商店 sell roster 無法還原".into();
                }
            }
            2 => {
                if !self.setup_native_shop_equip_roster() || !self.begin_native_shop_equip_roster_opening() {
                    self.native_shop_mode.clear();
                    self.msg = "原版商店 equip roster 無法還原".into();
                }
            }
            _ => {
                if !self.setup_native_shop_transfer() {
                    self.native_shop_mode.clear();
                    self.msg = "原版商店 transfer owner 無法還原".into();
                }
            }
        }
    }

    /// 商店各畫面（非轉場）的原生畫格。`None` 是穩定底圖合成失敗。
    pub(crate) fn compose_native_shop_service_frame(&mut self) -> Option<Vec<u8>> {
        let (stable, valid) = self.compose_native_shop_stable();
        if !valid {
            return None;
        }
        let frame = if self.native_shop_mode == "purchase" {
            self.compose_native_shop_purchase_list()
        } else if self.native_shop_mode == "menu" {
            campaign::compose_native_shop_service_steady_frame(
                &stable,
                self.native_shop_state().0,
                self.native_shop_service_sel,
                self.native_shop_ui_pulse,
            )
            .ok()
        } else if self.native_shop_mode.starts_with("sell_") {
            self.compose_native_secret_sale(&stable).ok()
        } else if self.native_shop_mode == "equip_roster" {
            self.compose_native_shop_equip_roster(&stable).ok()
        } else if self.native_shop_mode == "equip_panel" {
            self.compose_native_shop_equip_panel(&stable).ok()
        } else if self.native_shop_mode.starts_with("transfer_") {
            self.compose_native_shop_transfer(&stable).ok()
        } else {
            self.compose_native_secret_purchase(&stable).ok()
        };
        Some(frame.unwrap_or(stable))
    }

    /// Go `drawNativeShop`（`native_shop_ui.go:1543`）在 `drawNativeShopUIJob` 之後的部分。HD 文字層開著且有字型時，
    /// 字型的 `indexedHD` 先指到新的擷取、共用十進位字模換成 HD 佔位（`beginModernHDShopDigits`），畫完把擷取的文字列併進
    /// `modernHDText.runs`；Go 的 `defer` 先換回十進位字模、再把 `indexedHD` 設回 nil。
    fn draw_native_shop_service(&mut self, screen: &mut Picture) -> bool {
        let hd_text = self.modern_hd_text.is_some() && self.font.is_some() && self.native_class_ui.is_some();
        let mut restore_digits = None;
        if hd_text {
            let palette = self.native_class_ui.as_ref().unwrap().palette.clone();
            self.font.as_mut().unwrap().indexed_hd = Some(ModernHDIndexedText::new(palette));
            restore_digits = self.begin_modern_hd_shop_digits();
        }
        let ok = self.draw_native_shop_service_body(screen);
        if let Some(mut restore) = restore_digits {
            restore(self);
        }
        if hd_text {
            self.font.as_mut().unwrap().indexed_hd = None;
        }
        ok
    }

    fn draw_native_shop_service_body(&mut self, screen: &mut Picture) -> bool {
        let Some(frame) = self.compose_native_shop_service_frame() else {
            return false;
        };
        // Go 的商店畫面不畫 `g.msg`（只有戰場短訊畫它，`main.go:10136`），訊息只留給執行紀錄。
        // Go `drawNativeShop`（`native_shop_ui.go:1595`）：F2 先試 `drawModernHDShopFrame`，失敗才畫原版畫格。
        let effects = self.native_shop_panel_effects();
        let palette = self.native_class_ui.as_ref().expect("drawNativeShop：nativeClassUI 為 nil").palette.clone();
        if !self.draw_modern_hd_shop_frame(screen, &frame, &palette, &effects) {
            self.present_native_class_frame(screen, &frame);
        }
        if self.modern_hd_shop_text()
            && let (Some(capture), Some(text)) =
                (self.font.as_ref().and_then(|f| f.indexed_hd.as_ref()), self.modern_hd_text.as_ref())
        {
            text.runs.extend(capture.lock().runs.clone());
        }
        // Go `drawNativeShop`（`native_shop_ui.go:1601`）：呈現後依序接 `drawModernHDFacilityRosterUnderlay`、
        // `appendModernHDFacilityDialogue`、`appendModernHDServiceIcons`、`appendModernHDShopComparison`、
        // `appendModernHDFacilityItemRows`。
        self.draw_modern_hd_facility_roster_underlay(screen, &frame);
        self.append_modern_hd_facility_dialogue(&frame);
        self.append_modern_hd_service_icons(&frame);
        if self.modern_hd_text.is_some() && self.native_shop_mode == "recipient_equipment" {
            // 只在「選擇裝備收件者」的畫面起作用（Go 先查 `modernFacilityRosterSource`）。
            todo!("r6:modern_hd_shop_comparison.go:appendModernHDShopComparison（裝備比較圖示）");
        }
        self.append_modern_hd_facility_item_rows(&frame);
        true
    }

    /// Go：`native_shop_ui.go:1543`，`func (g *Game) drawNativeShop(screen *ebiten.Image) bool`
    pub(crate) fn draw_native_shop(&mut self, screen: &mut Picture) -> bool {
        if self.native_shop_mode.is_empty() {
            return false;
        }
        if self.draw_native_shop_ui_job(screen) {
            return true;
        }
        self.draw_native_shop_service(screen)
    }
}
