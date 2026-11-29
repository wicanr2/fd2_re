//! Go 來源：`remake/cmd/fd2/modern_hd_facility_list_transition.go`（476 行）。
//!
//! #330 第五片：設施清單（商店與教會的名冊、物品清單、復活清單）的開收轉場綁定與 HD 繪製。
//!
//! 綁定（`bindModernFacilityList`）在原生工作公開之前執行，只讀字型與狀態，忠實模式也照 Go 執行：逐項核對原生畫格、
//! 寫入遮罩與 HD 文字擷取，全部吻合才把描述掛到工作上；描述不改原生畫格、時序與延續。繪製
//! （`drawModernHDFacilityList`）只在 HD 美術（F2）或 HD 文字層開著時有作用，忠實模式回 false。
//!
//! Rust 與 Go 不同的地方：
//!
//! - Go 的描述靠工作指標辨識身分（`activeFacilityListJob(owner) == job`、`plan.job.facilityList != nil`）。Rust 的描述由
//!   工作持有（`NativeClassUIJob::facility_list`），身分改以遞增的 `id` 記錄；繪圖以 [`FacilityJobSlot`] 指出是哪一個工作欄位。
//! - 繪圖時把描述從工作取出、畫完放回（避免同時借用 `Game` 與工作），所有路徑都會放回。
//! - 字型身分（Go 比 `*Font`）以 [`FacilityFontId`] 記錄：同一份 TTF（`Arc` 位址）、基準尺寸與字級倍率。

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

static FACILITY_DESCRIPTOR_ID: AtomicU64 = AtomicU64::new(1);

/// Rust 新增：描述的身分（Go 以工作指標辨識）。
pub(crate) fn next_facility_descriptor_id() -> u64 {
    FACILITY_DESCRIPTOR_ID.fetch_add(1, Ordering::Relaxed)
}

/// Rust 新增：描述綁定當時的字型身分（Go 的 `font *Font`，繪圖時比 `g.font != d.font`）。
///
/// 同 `same_panel_font` 的定義：同一份 TTF（`Arc` 位址相同）且基準尺寸與字級倍率相同。不保存整個 `Font`
/// （它帶著各字級的字面快取與區域字型），綁定時不必複製。
#[derive(Debug, Clone, Default)]
pub(crate) struct FacilityFontId {
    sf: Option<Arc<SfntFont>>,
    base: f64,
    user_scale: f64,
    present: bool,
}

impl FacilityFontId {
    pub(crate) fn of(font: Option<&Font>) -> FacilityFontId {
        match font {
            Some(font) => {
                FacilityFontId { sf: font.sf.clone(), base: font.base, user_scale: font.user_scale, present: true }
            }
            None => FacilityFontId::default(),
        }
    }

    /// Go `g.font == d.font`。
    pub(crate) fn is(&self, font: Option<&Font>) -> bool {
        match font {
            None => !self.present,
            Some(font) => {
                self.present
                    && match (&self.sf, &font.sf) {
                        (None, None) => true,
                        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                        _ => false,
                    }
                    && self.base == font.base
                    && self.user_scale == font.user_scale
            }
        }
    }
}

/// Rust 新增：設施工作在 `Game` 裡的欄位（Go 的 `activeFacilityListJob` 回傳指標，Rust 以欄位識別）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FacilityJobSlot {
    /// `g.nativeShopUIJob`
    Shop,
    /// `g.nativeClassUIJob`
    Class,
}

impl FacilityJobSlot {
    /// Go `activeFacilityListJob(owner)` 對應的欄位。
    pub(crate) fn of_owner(owner: &str) -> Option<FacilityJobSlot> {
        match owner {
            "shop" => Some(FacilityJobSlot::Shop),
            "church" => Some(FacilityJobSlot::Class),
            _ => None,
        }
    }
}

/// Go：`modern_hd_facility_list_transition.go:16`
///
/// 簽名改寫：`id` 是 Rust 新增的身分；`font` 是 [`FacilityFontId`]；`palette` 是 256 色的 `Vec`（Go 的 `[256]color.RGBA`）；
/// `final_frame` 是 Go 的 `final`（Rust 保留字）。
///
/// 不 derive `Debug`／`Clone`：欄位含名冊計畫與整份畫格，只由工作持有一份。
#[derive(Default)]
pub(crate) struct NativeFacilityListPresentation {
    pub(crate) id: u64,
    pub(crate) variant: i64,
    pub(crate) resource: i64,
    pub(crate) mode: String,
    pub(crate) locale: String,
    pub(crate) owner: String,
    pub(crate) closing: bool,
    pub(crate) font: FacilityFontId,
    pub(crate) palette: Vec<ColorRgba>,
    pub(crate) source: Vec<u8>,
    pub(crate) final_frame: Vec<u8>,
    pub(crate) source_hd: Vec<u8>,
    pub(crate) final_hd: Vec<u8>,
    pub(crate) source_runs: Vec<ModernHDTextRun>,
    pub(crate) final_runs: Vec<ModernHDTextRun>,
    pub(crate) source_mask: Vec<u8>,
    pub(crate) final_mask: Vec<u8>,
    pub(crate) raw_frames: Vec<Vec<u8>>,
    pub(crate) panel: fdother::LMI1Entry,
    pub(crate) comparison: [fdother::LMI1Entry; 5],
    pub(crate) chrome: Option<ModernHDDialogueChrome>,
    pub(crate) roster: Option<ModernFacilityRoster>,
    pub(crate) item_rows: Option<FacilityItemRowSource>,
    pub(crate) fee_currency: Option<NativeChurchFeeCurrency>,
}

/// Go：`modern_hd_facility_list_transition.go:35`
///
/// 簽名改寫：Go 記 `job *nativeClassUIJob` 與 `theme *modernStoryPortraitSet`（比指標）。Rust 記描述的 `owner`、`id`
/// （工作身分）、`frame`，以及計畫取用的 HD 人物圖 `pictures`（與 `units` 同序，比 `Arc` 位址，主題換掉或圖被換掉就不貼）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernFacilityListRoster {
    /// 描述的擁有者（`shop` 或 `church`）；空字串表示沒有工作（測試用的佔位）。
    pub(crate) owner: String,
    /// 描述的身分（Go `plan.job`）。
    pub(crate) id: u64,
    pub(crate) frame: i64,
    pub(crate) pictures: Vec<Arc<Picture>>,
    pub(crate) units: Vec<ModernFacilityRosterUnit>,
    pub(crate) shift: i64,
    pub(crate) clip: Rectangle,
}

/// 把 `compose` 的 `Option` 結果轉成 Go 的 `([]byte, bool)`。
pub(crate) fn frame_result(frame: Option<Vec<u8>>) -> (Vec<u8>, bool) {
    match frame {
        Some(frame) => (frame, true),
        None => (Vec::new(), false),
    }
}

/// Go：`modern_hd_facility_list_transition.go:44`，`func captureModernFacilityListText(g *Game, compose func() ([]byte, bool)) ([]byte, []modernHDTextRun, bool)`
///
/// 簽名改寫：`compose` 收 `&mut dyn FnMut(&mut Game)`（Go 是讀 `g` 的方法值）。
///
/// Go 暫時換上空的 `modernHDText`，以 `beginModernHDFacilityText` 把設施字型換成會記錄 HD 文字的呈現器，字型的
/// `indexedHD` 指到擷取，共用十進位字模與商店數字換成 HD 佔位字模，再重組一次畫面；收尾依相反順序換回。Go 的
/// `nativeClassUI` 是複本（`digits` 在複本上改），Rust 就地改，所以十進位字模在收尾明確換回原本。
pub(crate) fn capture_modern_facility_list_text(
    g: &mut Game,
    compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool),
) -> (Vec<u8>, Vec<ModernHDTextRun>, bool) {
    assert!(g.font.is_some(), "captureModernFacilityListText: g.font is nil");
    let previous_frame = g.modern_hd_text.take();
    let previous_indexed = g.font.as_ref().and_then(|f| f.indexed_hd.clone());
    g.modern_hd_text = Some(ModernHDTextFrame::default());
    let (capture, restore_class) = g.begin_modern_hd_facility_text();
    let result = match capture {
        None => (Vec::new(), Vec::new(), false),
        Some(capture) => {
            g.font.as_mut().expect("g.font 非 nil").indexed_hd = Some(capture.clone());
            let original_digits =
                g.native_class_ui.as_ref().expect("beginModernHDFacilityText 保證 nativeClassUI 非 nil").digits.clone();
            for (digit, frame) in original_digits.iter().enumerate() {
                let sprite = g.modern_hd_decimal_sprite(frame, digit as i64);
                g.native_class_ui.as_mut().unwrap().digits[digit] = sprite;
            }
            let restore_digits = g.begin_modern_hd_shop_digits();
            let (frame, ok) = compose(g);
            if let Some(mut restore_digits) = restore_digits {
                restore_digits(g);
            }
            g.native_class_ui.as_mut().unwrap().digits = original_digits;
            let runs = capture.lock().runs.clone();
            (frame, runs, ok)
        }
    };
    if let Some(mut restore_class) = restore_class {
        restore_class(g);
    }
    g.modern_hd_text = previous_frame;
    if let Some(font) = g.font.as_mut() {
        font.indexed_hd = previous_indexed;
    }
    result
}

impl Game {
    /// Go：`modern_hd_facility_list_transition.go:64`，`func (g *Game) composeModernShopListMarker(fill byte, compose func() ([]byte, bool)) ([]byte, bool)`
    ///
    /// 簽名改寫：`compose` 收 `&mut dyn FnMut(&mut Game)`。Go 暫時把 `g.nativeShopUI` 換成背景與店員頭像填滿
    /// `fill` 的複本再重組，`defer` 換回。Rust 只暫換這兩樣、呼叫後放回原值，不深複製整份商店素材。
    pub(crate) fn compose_modern_shop_list_marker(
        &mut self,
        fill: u8,
        compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool),
    ) -> (Vec<u8>, bool) {
        // Go 直接解參考 `g.nativeShopUI` 與 `original.shops[g.nativeShopVariant]`。
        let variant = self.native_shop_variant;
        let ui = self.native_shop_ui.as_mut().expect("composeModernShopListMarker: nativeShopUI is nil");
        let assets = ui.shops.get_mut(&variant).expect("composeModernShopListMarker: shop variant is missing");
        let background = std::mem::replace(&mut assets.background, vec![fill; 64000]);
        let portrait = ui.portraits.insert(variant, dato::Frame { width: 80, height: 80, pixels: vec![fill; 6400] });
        let result = compose(self);
        let ui = self.native_shop_ui.as_mut().expect("composeModernShopListMarker: nativeShopUI is nil");
        ui.shops.get_mut(&variant).expect("composeModernShopListMarker: shop variant is missing").background =
            background;
        match portrait {
            Some(portrait) => {
                ui.portraits.insert(variant, portrait);
            }
            None => {
                ui.portraits.remove(&variant);
            }
        }
        result
    }

    /// Go：`modern_hd_facility_list_transition.go:84`，`func (g *Game) freezeModernShopListWriter(frame []byte, compose func() ([]byte, bool)) ([]byte, bool)`
    pub(crate) fn freeze_modern_shop_list_writer(
        &mut self,
        frame: &[u8],
        compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool),
    ) -> (Vec<u8>, bool) {
        self.freeze_modern_facility_list_writer("shop", frame, compose)
    }

    /// Go：`modern_hd_facility_list_transition.go:88`，`func (g *Game) freezeModernFacilityListWriter(owner string, frame []byte, compose func() ([]byte, bool)) ([]byte, bool)`
    ///
    /// 簽名改寫：`compose` 收 `&mut dyn FnMut(&mut Game)`（Go 只在本次呼叫內使用，不存起來）。
    pub(crate) fn freeze_modern_facility_list_writer(
        &mut self,
        owner: &str,
        frame: &[u8],
        compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool),
    ) -> (Vec<u8>, bool) {
        let mut marker = |g: &mut Game, fill: u8| -> (Vec<u8>, bool) {
            match owner {
                "shop" => g.compose_modern_shop_list_marker(fill, compose),
                "church" => g.compose_modern_facility_marker(
                    &ModernStableFacilitySource { resource: 14, ..Default::default() },
                    fill,
                    compose,
                ),
                _ => (Vec::new(), false),
            }
        };
        let (a, ok_a) = marker(self, 0);
        let (b, ok_b) = marker(self, 255);
        if !ok_a || !ok_b || frame.len() != 64000 || a.len() != 64000 || b.len() != 64000 {
            return (Vec::new(), false);
        }
        let mut mask = vec![0u8; 64000];
        for i in 0..mask.len() {
            if a[i] == b[i] {
                if a[i] != frame[i] {
                    return (Vec::new(), false);
                }
                mask[i] = 255;
            }
        }
        (mask, true)
    }

    /// This producer is called before publishing the original job. Its optional
    /// presentation recipe never changes the native buffers or continuation.
    ///
    /// Go：`modern_hd_facility_list_transition.go:117`，`func (g *Game) bindModernFacilityList(job *nativeClassUIJob, source, final []byte, closing bool) *nativeClassUIJob`
    ///
    /// 簽名改寫：Go 回傳同一個 `job`；Rust 收 `&mut` 工作，成功時設 `job.facility_list`，失敗時工作不變。
    pub(crate) fn bind_modern_facility_list(
        &mut self,
        job: &mut NativeClassUIJob,
        source: &[u8],
        final_frame: &[u8],
        closing: bool,
    ) {
        if self.native_class_ui.is_none()
            || !self.font.as_ref().is_some_and(|f| f.sf.is_some() && f.indexed_hd.is_none())
        {
            return;
        }
        let Some(owner) = self.camp.as_ref().and_then(|camp| camp.node()).map(|node| node.r#type.clone()) else {
            return;
        };
        let mut mode = String::new();
        let (mut variant, mut resource) = (0i64, 0i64);
        let panel;
        let mut comparison: [fdother::LMI1Entry; 5] = Default::default();
        let compose_source;
        let compose_final;
        let mut item_list = false;
        match owner.as_str() {
            "shop" => {
                let (assets, _, _, valid) = self.native_shop_state();
                let Some(assets) = assets.filter(|_| valid) else {
                    return;
                };
                if self.native_shop_ui.is_none() {
                    return;
                }
                (mode, variant, resource) =
                    (self.native_shop_mode.clone(), self.native_shop_variant, assets.resource_id);
                (panel, comparison) = (assets.panel.clone(), assets.compare_cells.clone());
                compose_source = FacilityProducer::ShopStable;
                compose_final = match mode.as_str() {
                    "recipient_consumable" | "recipient_equipment" => FacilityProducer::ShopRecipient,
                    "sell_roster" => FacilityProducer::ShopSellRoster,
                    "equip_roster" => FacilityProducer::ShopEquipRoster,
                    "transfer_source" | "transfer_dest" => FacilityProducer::ShopTransferRoster,
                    "purchase" => {
                        item_list = true;
                        FacilityProducer::ShopPurchaseList
                    }
                    "sell_items" => {
                        item_list = true;
                        FacilityProducer::ShopSellItems
                    }
                    "transfer_items" => {
                        item_list = true;
                        FacilityProducer::ShopTransferItems
                    }
                    _ => return,
                };
            }
            "church" => {
                (mode, resource) = (self.church_mode.clone(), 14);
                panel = self.native_class_ui.as_ref().expect("nativeClassUI 非 nil").panel.clone();
                compose_source = FacilityProducer::ChurchSource;
                compose_final = match mode.as_str() {
                    "class" => FacilityProducer::ChurchClassList,
                    "status_roster" | "transfer_source" | "transfer_dest" => FacilityProducer::ChurchRoster,
                    "transfer_item" => {
                        item_list = true;
                        FacilityProducer::ChurchTransferItem
                    }
                    "revive" => FacilityProducer::ChurchReviveList,
                    _ => return,
                };
            }
            _ => return,
        }
        let (mut roster, mut item_rows, mut fee_currency) = (None, None, None);
        if item_list {
            let Some(items) = self.modern_facility_item_row_source() else {
                return;
            };
            if items.placements(final_frame).is_none() {
                return;
            }
            item_rows = Some(items.frozen());
        } else {
            roster = self.prepare_native_facility_roster(final_frame);
            if roster.is_none() {
                return;
            }
            if owner == "church" && mode == "revive" {
                fee_currency = self.prepare_native_church_fee_currency(final_frame);
                if fee_currency.is_none() {
                    return;
                }
            }
        }
        let (palette, palette_ok) =
            preparation_cursor_palette(&self.native_class_ui.as_ref().expect("nativeClassUI 非 nil").palette);
        if !palette_ok || source.len() != 64000 {
            return;
        }
        let (rebuilt, ok) = self.compose_facility_producer(compose_source);
        if !ok || source != rebuilt.as_slice() {
            return;
        }
        let (rebuilt, ok) = self.compose_facility_producer(compose_final);
        if !ok || final_frame != rebuilt.as_slice() {
            return;
        }
        let mut d = NativeFacilityListPresentation {
            id: next_facility_descriptor_id(),
            variant,
            resource,
            owner: owner.clone(),
            mode,
            locale: self.locale_id.clone(),
            closing,
            font: FacilityFontId::of(self.font.as_ref()),
            palette,
            source: source.to_vec(),
            final_frame: final_frame.to_vec(),
            panel,
            comparison,
            roster,
            item_rows,
            fee_currency,
            ..Default::default()
        };
        let frames = if closing {
            campaign::native_class_list_closing_frames(&d.source, &d.final_frame)
        } else {
            campaign::native_class_list_opening_frames(&d.source, &d.final_frame)
        };
        let Ok(frames) = frames else {
            return;
        };
        d.raw_frames = frames;
        if d.raw_frames.len() != job.frames.len() || closing && job.restore != d.source {
            return;
        }
        if d.raw_frames.iter().zip(&job.frames).any(|(a, b)| a != b) {
            return;
        }
        let (mask, ok) = self
            .freeze_modern_facility_list_writer(&owner, source, &mut |g| g.compose_facility_producer(compose_source));
        if !ok {
            return;
        }
        d.source_mask = mask;
        let (mask, ok) = self.freeze_modern_facility_list_writer(&owner, final_frame, &mut |g| {
            g.compose_facility_producer(compose_final)
        });
        if !ok {
            return;
        }
        d.final_mask = mask;
        let (hd, runs, ok) =
            capture_modern_facility_list_text(self, &mut |g| g.compose_facility_producer(compose_source));
        if !ok {
            return;
        }
        (d.source_hd, d.source_runs) = (hd, runs);
        let (hd, runs, ok) =
            capture_modern_facility_list_text(self, &mut |g| g.compose_facility_producer(compose_final));
        if !ok {
            return;
        }
        (d.final_hd, d.final_runs) = (hd, runs);
        for i in 0..source.len() {
            if d.source_mask[i] == 0 && d.source_hd[i] != source[i]
                || d.final_mask[i] == 0 && d.final_hd[i] != final_frame[i]
            {
                return;
            }
        }
        match self.prepare_modern_hd_facility_dialogue() {
            Ok(Some(h))
                if facility_dialogue_border_visible(source, &h.borders[1])
                    && facility_dialogue_border_visible(final_frame, &h.borders[0]) =>
            {
                d.chrome = h.chrome.clone();
            }
            _ => return,
        }
        job.facility_list = Some(Box::new(d));
    }

    /// Go：`modern_hd_facility_list_transition.go:257`，`func (g *Game) activeFacilityListJob(owner string) *nativeClassUIJob`
    ///
    /// 簽名改寫：回傳工作欄位的借用（Go 回傳指標）。
    pub(crate) fn active_facility_list_job(&self, owner: &str) -> Option<&NativeClassUIJob> {
        self.facility_job(FacilityJobSlot::of_owner(owner)?)
    }

    /// Rust 新增：工作欄位的借用。
    pub(crate) fn facility_job(&self, slot: FacilityJobSlot) -> Option<&NativeClassUIJob> {
        match slot {
            FacilityJobSlot::Shop => self.native_shop_ui_job.as_ref(),
            FacilityJobSlot::Class => self.native_class_ui_job.as_ref(),
        }
    }

    /// Rust 新增：工作欄位的可變借用。
    pub(crate) fn facility_job_mut(&mut self, slot: FacilityJobSlot) -> Option<&mut NativeClassUIJob> {
        match slot {
            FacilityJobSlot::Shop => self.native_shop_ui_job.as_mut(),
            FacilityJobSlot::Class => self.native_class_ui_job.as_mut(),
        }
    }

    /// Rust 新增：HD 繪製共同的外部狀態檢查（說明畫面、暫時介面、玩家狀態窗、全黑與全白），任一成立就不畫 HD。
    pub(crate) fn facility_view_blocked(&self) -> bool {
        self.help_visible
            || self.transient_ui
            || self.native_player_status.is_some()
            || self.native_full_dac_black
            || self.native_full_dac_white
    }

    /// Go：`modern_hd_facility_list_transition.go:298`，`func (g *Game) drawModernHDFacilityList(screen *ebiten.Image, job *nativeClassUIJob) bool`
    ///
    /// 簽名改寫：`slot` 指出 `job` 是哪一個工作欄位。`D.lastDraw` 以外的狀態都在回傳 true 之前不寫。
    pub(crate) fn draw_modern_hd_facility_list(&mut self, screen: &mut Picture, slot: FacilityJobSlot) -> bool {
        self.facility_list_roster_hd = None;
        if self.native_class_ui.is_none() {
            return false;
        }
        // 忠實模式（沒有 HD 美術也沒有 HD 文字）每幀都在這裡結束；其餘檢查都只回 false，提前結束不改結果。
        if self.modern_story_portraits.is_none() && self.modern_hd_text.is_none() {
            return false;
        }
        let Some(job) = self.facility_job_mut(slot) else {
            return false;
        };
        let Some(d) = job.facility_list.take() else {
            return false;
        };
        let ok = self.draw_modern_hd_facility_list_with(screen, slot, &d);
        if let Some(job) = self.facility_job_mut(slot) {
            job.facility_list = Some(d);
        }
        ok
    }

    fn draw_modern_hd_facility_list_with(
        &mut self,
        screen: &mut Picture,
        slot: FacilityJobSlot,
        d: &NativeFacilityListPresentation,
    ) -> bool {
        let Some(node) = self.camp.as_ref().and_then(|camp| camp.node()) else {
            return false;
        };
        if FacilityJobSlot::of_owner(&d.owner) != Some(slot)
            || node.r#type != d.owner
            || self.locale_id != d.locale
            || !d.font.is(self.font.as_ref())
            || self.facility_view_blocked()
        {
            return false;
        }
        let hub_variant = node.native_hub_variant;
        if d.owner == "shop"
            && (hub_variant != d.variant
                || self.native_shop_variant != d.variant
                || self.native_shop_mode != d.mode
                || self.native_class_ui_job.is_some()
                || self.native_church_ui_job.is_some())
        {
            return false;
        }
        if d.owner == "church"
            && (d.resource != 14
                || self.church_mode != d.mode
                || self.native_shop_ui_job.is_some()
                || self.native_church_ui_job.is_some())
        {
            return false;
        }
        let (palette, ok) = preparation_cursor_palette(&self.native_class_ui.as_ref().unwrap().palette);
        if !ok || palette != d.palette {
            return false;
        }
        let job = self.facility_job(slot).expect("工作欄位在 draw 開頭取過描述");
        let frame_index = job.frame;
        let Some((shift, area)) = d.placement(frame_index) else {
            return false;
        };
        if frame_index < d.raw_frames.len() as i64 {
            if job.frames.len() != d.raw_frames.len()
                || job.frames[frame_index as usize] != d.raw_frames[frame_index as usize]
            {
                return false;
            }
        } else if job.restore != d.source {
            return false;
        }
        let (art, ui) = (self.modern_story_portraits.is_some(), self.modern_hd_text.is_some());
        let mut item_placements: Vec<ModernHDServiceIconPlacement> = Vec::new();
        if ui
            && let Some(items) = d.item_rows.as_ref()
            && !rect_empty(&area)
        {
            match self.modern_hd_facility_item_row_placements(&d.final_frame, items) {
                Some(placements) => item_placements = placements,
                None => return false,
            }
        }
        if ui
            && let Some(fee) = d.fee_currency.as_ref()
            && !rect_empty(&area)
        {
            match self.modern_hd_church_fee_currency_placements(&d.final_frame, fee) {
                Some(fees) => item_placements.extend(fees),
                None => return false,
            }
        }
        // 名冊人物的 HD 圖：整組 144×144 都在才畫（Go 逐一檢查 `mapSpritesHD[group][frame]`）。
        let mut pictures: Vec<Arc<Picture>> = Vec::new();
        if art && let Some(roster) = d.roster.as_ref() {
            let set = self.modern_story_portraits.as_ref().expect("art 為真");
            for unit in &roster.units {
                let picture = set
                    .map_sprites_hd
                    .get(&unit.group)
                    .and_then(|frames| frames.get(usize::try_from(unit.frame).ok()?))
                    .and_then(|frame| frame.as_ref())
                    .filter(|picture| (picture.width, picture.height) == (144, 144));
                match picture {
                    Some(picture) => pictures.push(picture.clone()),
                    None => return false,
                }
            }
        }
        let (source, final_pixels) = if ui { (&d.source_hd, &d.final_hd) } else { (&d.source, &d.final_frame) };
        let mut final_owned: Option<Vec<u8>> = None;
        if art
            && !rect_empty(&area)
            && let Some(roster) = d.roster.as_ref()
        {
            let mut covered = final_pixels.clone();
            for unit in &roster.units {
                for y in 0..24i64 {
                    let at = ((unit.origin.y + y) * 320 + unit.origin.x) as usize;
                    let start = ((unit.origin.y + y - 112) * 310 + unit.origin.x - 5) as usize;
                    covered[at..at + 24].copy_from_slice(&d.panel.pixels[start..start + 24]);
                }
            }
            final_owned = Some(covered);
        }
        let final_pixels: &Vec<u8> = final_owned.as_ref().unwrap_or(final_pixels);
        let (mut frame, mut mask): (Vec<u8>, Vec<u8>) = (source.clone(), d.source_mask.clone());
        if !rect_empty(&area) {
            for y in area.min.y..area.max.y {
                let (from, to) = (((y - shift) * 320 + 5) as usize, (y * 320 + 5) as usize);
                frame[to..to + 310].copy_from_slice(&final_pixels[from..from + 310]);
                mask[to..to + 310].copy_from_slice(&d.final_mask[from..from + 310]);
            }
        }
        if art {
            let scene = self.modern_facility(d.resource).cloned();
            let class_palette = self.native_class_ui.as_ref().unwrap().palette.clone();
            let presented = match scene {
                Some(scene) => self.present_modern_facility_frame(
                    screen,
                    &frame,
                    &mask,
                    &class_palette,
                    Some(ModernFacilitySceneOverlay {
                        scene: Some(scene),
                        source: rect(0, 0, MODERN_HD_WIDTH, MODERN_HD_HEIGHT),
                        ..Default::default()
                    }),
                ),
                None => false,
            };
            if !presented {
                return false;
            }
            if !rect_empty(&area) {
                // Empty units also record the latest actual item-list Draw for audit.
                let units = d.roster.as_ref().map(|roster| roster.units.clone()).unwrap_or_default();
                self.facility_list_roster_hd = Some(ModernFacilityListRoster {
                    owner: d.owner.clone(),
                    id: d.id,
                    frame: frame_index,
                    pictures,
                    units,
                    shift,
                    clip: area,
                });
            }
        } else {
            self.present_native_class_frame(screen, &frame);
        }
        if ui {
            self.append_modern_hd_facility_list_text(d, shift, area, item_placements);
        }
        true
    }

    /// `drawModernHDFacilityList` 的 HD 文字部分：凍結的問候語依移動中的面板切開，清單文字隨面板位移。
    fn append_modern_hd_facility_list_text(
        &mut self,
        d: &NativeFacilityListPresentation,
        shift: i64,
        area: Rectangle,
        item_placements: Vec<ModernHDServiceIconPlacement>,
    ) {
        let cover = rect_mul(area, 2);
        let panel = rect(5, 112, 315, 198);
        let comparison = if !rect_empty(&area) && d.mode == "recipient_equipment" && d.roster.is_some() {
            // Go：`prepareModernHDShopComparison(d.comparison)` 與 `shopComparisonPlacements`（`modern_hd_shop_comparison.go`）。
            // 比較圖示的 HD 圖在 `prepareModernHDShopComparison`（TTF 字面與圖格雜湊），尚未移植（#330 後續）。
            todo!("r6:modern_hd_shop_comparison.go:prepareModernHDShopComparison（裝備比較圖示，轉場分支）")
        } else {
            Vec::new()
        };
        let text = self.modern_hd_text.as_mut().expect("ui 為真時文字框存在");
        for run in &d.source_runs {
            let run = run.clone().freeze_layout();
            for clip in outside_facility_list(run.clip, cover) {
                let mut copy = run.clone();
                copy.clip = clip;
                text.runs.push(copy);
            }
        }
        for clip in outside_facility_list(panel, area) {
            text.panels.push(ModernHDDialoguePanel {
                chrome: d.chrome.clone(),
                rect: panel,
                clip,
                gold: true,
                ..Default::default()
            });
        }
        if !rect_empty(&area) {
            for run in &d.final_runs {
                let mut run = run.clone().freeze_layout();
                let clip = rect_intersect(run.clip, rect_mul(panel, 2));
                if rect_empty(&clip) {
                    continue;
                }
                run.y += (shift * 2) as f64;
                run.clip = rect_intersect(rect_add(clip, Point { x: 0, y: shift * 2 }), cover);
                if !rect_empty(&run.clip) {
                    text.runs.push(run);
                }
            }
            text.panels.push(ModernHDDialoguePanel {
                chrome: d.chrome.clone(),
                rect: rect_add(panel, Point { x: 0, y: shift }),
                clip: area,
                gold: true,
                ..Default::default()
            });
            text.service_icons.extend(comparison);
            for mut placement in item_placements {
                placement.origin = Point { x: placement.origin.x, y: placement.origin.y + shift };
                placement.clip = area;
                text.service_icons.push(placement);
            }
        }
    }

    /// Go `modernHDFacilityItemRowPlacements`（`modern_hd_facility_item_rows.go:278`）。
    ///
    /// 放置的原生核對（`placements`）已移植；放置要的 HD 圖示取自主題的 `uiPanelIcons`，載入器未移植
    /// （見 `modern_hd_service_icons.rs`）。Rust 的主題沒有那十張圖示，等於 Go 載入沒有圖示的主題：
    /// `prepareModernHDFacilityItemRows` 回 nil、整個清單轉場不畫 HD（回 `None`）。清冊宣告了圖示而 Rust 沒載入時
    /// 失敗即關閉（`todo!`）。
    fn modern_hd_facility_item_row_placements(
        &self,
        frame: &[u8],
        items: &FacilityItemRowSource,
    ) -> Option<Vec<ModernHDServiceIconPlacement>> {
        items.placements(frame)?;
        if let Some(set) = self.interface_asset_theme() {
            self.guard_unloaded_ui_icons(set);
            if set.ui_panel_icons.len() == 10 {
                todo!(
                    "r6:modern_hd_facility_item_rows.go:modernHDFacilityItemRowPlacements（面板圖示在主題裡，物品列放置尚未移植）"
                );
            }
        }
        None
    }

    /// Go `modernHDChurchFeeCurrencyPlacements`（`modern_hd_church_fee_currency.go:48`）。同上：費用圖示取自
    /// `uiPanelIcons[15]`，Rust 的主題沒有圖示時回 `None`。
    fn modern_hd_church_fee_currency_placements(
        &self,
        frame: &[u8],
        fee: &NativeChurchFeeCurrency,
    ) -> Option<Vec<ModernHDServiceIconPlacement>> {
        fee.placements(frame)?;
        if let Some(set) = self.interface_asset_theme() {
            self.guard_unloaded_ui_icons(set);
            if set.ui_panel_icons.len() == 10 {
                todo!(
                    "r6:modern_hd_church_fee_currency.go:modernHDChurchFeeCurrencyPlacements（面板圖示在主題裡，費用圖示放置尚未移植）"
                );
            }
        }
        None
    }
}

/// 邏輯矩形乘整數倍（Go `image.Rectangle{Min: r.Min.Mul(k), Max: r.Max.Mul(k)}`）。
pub(crate) fn rect_mul(r: Rectangle, k: i64) -> Rectangle {
    Rectangle { min: Point { x: r.min.x * k, y: r.min.y * k }, max: Point { x: r.max.x * k, y: r.max.y * k } }
}

/// Go：`modern_hd_facility_list_transition.go:267`，`func outsideFacilityList(rect, cover image.Rectangle) []image.Rectangle`
pub(crate) fn outside_facility_list(r: Rectangle, cover: Rectangle) -> Vec<Rectangle> {
    let i = rect_intersect(r, cover);
    if rect_empty(&i) {
        return vec![r];
    }
    [
        rect(r.min.x, r.min.y, r.max.x, i.min.y),
        rect(r.min.x, i.max.y, r.max.x, r.max.y),
        rect(r.min.x, i.min.y, i.min.x, i.max.y),
        rect(i.max.x, i.min.y, r.max.x, i.max.y),
    ]
    .into_iter()
    .filter(|piece| !rect_empty(piece))
    .collect()
}

impl NativeFacilityListPresentation {
    /// Go：`modern_hd_facility_list_transition.go:284`，`func (d *nativeFacilityListPresentation) placement(index int) (shift int, rect image.Rectangle, ok bool)`
    ///
    /// 簽名改寫：失敗回 `None`，成功回 `(shift, rect)`。`index == len(rawFrames)` 是收框後的還原畫格，只在收框時有效，面板範圍是空的。
    pub(crate) fn placement(&self, index: i64) -> Option<(i64, Rectangle)> {
        let frames = self.raw_frames.len() as i64;
        if index < 0 || index > frames {
            return None;
        }
        if index == frames {
            return self.closing.then(Rectangle::default).map(|r| (0, r));
        }
        let mut shift = (5 - index) * 13;
        if self.closing {
            shift = (index + 1) * 13;
        }
        Some((shift, rect_intersect(rect(5, 112 + shift, 315, 198 + shift), rect(0, 0, 320, 200))))
    }
}

impl Game {
    /// Go：`modern_hd_facility_list_transition.go:443`，`func (p *modernHDPresentation) drawModernHDFacilityListRoster(screen ebiten.FinalScreen, geometry ebiten.GeoM, brightness float64)`
    ///
    /// 簽名改寫：產生 `AboveGame` 圖層（取代直接畫到最終畫面）。每位成員的 144×144 HD 圖只貼與面板可視範圍
    /// （`clip`，乘 6）相交的部分，Go `Scale(1/3)`＋`Translate(visible.Min/3)`，亮度 `ColorScale`。`plan.job`、`plan.theme`
    /// 的檢查改成：描述的 `id` 與工作欄位的描述一致、`job.frame == plan.frame`、各張圖的 `Arc` 位址沒變。
    pub(crate) fn append_facility_list_roster_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let (Some(plan), Some(set)) = (self.facility_list_roster_hd.as_ref(), self.modern_story_portraits.as_ref())
        else {
            return;
        };
        let Some(job) = self.active_facility_list_job(&plan.owner) else {
            return;
        };
        let Some(d) = job.facility_list.as_ref() else {
            return;
        };
        if d.id != plan.id || job.frame != plan.frame || plan.units.len() != plan.pictures.len() {
            return;
        }
        let current = plan.units.iter().zip(&plan.pictures).all(|(unit, picture)| {
            set.map_sprites_hd
                .get(&unit.group)
                .and_then(|frames| frames.get(usize::try_from(unit.frame).ok()?))
                .and_then(|frame| frame.as_ref())
                .is_some_and(|now| Arc::ptr_eq(now, picture))
        });
        if !current {
            return;
        }
        let brightness = brightness.clamp(0.0, 1.0);
        let clip = rect_mul(plan.clip, 6);
        for (unit, picture) in plan.units.iter().zip(&plan.pictures) {
            let origin = Point { x: unit.origin.x * 6, y: (unit.origin.y + plan.shift) * 6 };
            let on_screen = rect(origin.x, origin.y, origin.x + 144, origin.y + 144);
            let visible = rect_intersect(on_screen, clip);
            if rect_empty(&visible) {
                continue;
            }
            let part = rect(
                visible.min.x - origin.x,
                visible.min.y - origin.y,
                visible.max.x - origin.x,
                visible.max.y - origin.y,
            );
            layers.push(WindowLayer {
                image: picture.clone(),
                source: (part != picture.bounds()).then_some(part),
                rect: rect(visible.min.x / 3, visible.min.y / 3, visible.max.x / 3, visible.max.y / 3),
                band: WindowLayerBand::AboveGame,
                brightness,
            });
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_facility_list_transition_test.rs"]
mod tests;
