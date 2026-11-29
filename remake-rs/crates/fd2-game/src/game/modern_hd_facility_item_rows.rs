//! Go 來源：`remake/cmd/fd2/modern_hd_facility_item_rows.go`（316 行）。
//!
//! 骨架：Go 檔的 8 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #330 第五片：設施清單轉場的綁定（`bindModernFacilityList`）在 F2 與忠實模式都要核對物品列的原生來源，所以只讀原生狀態與
//! 原生像素的部分先移植：`facilityItemRowSource`、`validSources`、`frozen`、`modernFacilityItemRowSource`、`placements`。
//! 需要主題 HD 圖示的 `prepareModernHDFacilityItemRows`、`modernHDFacilityItemRowPlacements`（`uiPanelIcons` 載入器未移植）
//! 仍是 blocked，見 `modern_hd_service_icons.rs`。

use super::*;

/// Go：`modern_hd_facility_item_rows.go:18`，`var facilityItemRowCategories`
fn facility_item_row_categories() -> [ModernLMIHDDescriptor; 3] {
    let d =
        |index: i64, sha: &str| ModernLMIHDDescriptor { index, width: 24, height: 20, pixels_sha256: sha.to_string() };
    [
        d(59, "924ccec7fb6b235945c8fe6849d3e23a0371c69ac7fa05d6d3258eef217e859f"),
        d(60, "e30156258340ca382a651007bbc6a3eb9526ba4a06ee7bbea9666e2e36cdbb62"),
        d(61, "406893316358233bc1ac97442c4d7f265f8e785b78c8e0996b88cc26e292a9d1"),
    ]
}

/// Go：`modern_hd_facility_item_rows.go:24`，`var facilityItemRowLabels`：（圖格編號、文字、寬、像素雜湊）。
const FACILITY_ITEM_ROW_LABELS: [(i64, &str, i64, &str); 5] = [
    (64, "+AP", 21, "486252ca6298087c31b5f3be81e3f6caedd7e53acbe7bfbf53b9627ae7a91024"),
    (65, "+DP", 21, "5817807474e22435305cfd6ea01735afdd803ab3085aea70d0bde9892fd02010"),
    (66, "+HP", 21, "811fd7f03545d1bd961a8ea633afc0a5d8a2e7b156ff775b67e44f7afc34dfc1"),
    (67, "+MP", 21, "e16ad4cb92472f537551505afce6632fca04ab029cb5d2bf54f86c9a8cee49ef"),
    (15, "$", 6, "99dc9cc4c66cc7eb8d41176489540835171ce49d29808888646235abebc9734b"),
];

/// Go：`modern_hd_facility_item_rows.go:43`
#[derive(Clone, Default)]
pub(crate) struct FacilityItemRowSource {
    /// Go 的 `assets battle.NativeItemPanelDataAssets` 只讀 `RawCells`，Rust 只留這一欄（不複製字型與字串）。
    pub(crate) raw_cells: BTreeMap<i64, fdother::RawCell>,
    pub(crate) price: fdother::RawCell,
    pub(crate) rows: Vec<u8>,
    /// Visible raw item IDs, after the owner's compact-slot mapping.
    pub(crate) ids: Vec<i64>,
    pub(crate) start: i64,
    pub(crate) selected: i64,
}

/// Go：`modern_hd_facility_item_rows.go:50`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FacilityItemRowPlacement {
    pub(crate) index: i64,
    pub(crate) origin: Point,
}

impl FacilityItemRowSource {
    /// Go：`modern_hd_facility_item_rows.go:55`，`func (s facilityItemRowSource) cell(index int) fdother.RawCell`
    ///
    /// Go 對缺少的圖格取 map 的零值；Rust 取預設的空圖格。
    pub(crate) fn cell(&self, index: i64) -> fdother::RawCell {
        if index == 15 {
            return self.price.clone();
        }
        self.raw_cells.get(&index).cloned().unwrap_or_default()
    }

    /// Go：`modern_hd_facility_item_rows.go:62`，`func (s facilityItemRowSource) validSources() bool`
    pub(crate) fn valid_sources(&self) -> bool {
        for source in facility_item_row_categories() {
            if modern_ui_raw_description(source.index, &self.cell(source.index)) != source {
                return false;
            }
        }
        for (index, _, width, sha) in FACILITY_ITEM_ROW_LABELS {
            let cell = self.cell(index);
            if cell.width != width
                || cell.height != 8
                || cell.pixels.len() as i64 != width * 8
                || sha256_hex(&cell.pixels) != sha
            {
                return false;
            }
        }
        true
    }

    /// Go：`modern_hd_facility_item_rows.go:78`，`func (s facilityItemRowSource) frozen() *facilityItemRowSource`
    ///
    /// 複本只保留綁定後要核對的圖格（Go 同），不與活的來源共用位元組。
    pub(crate) fn frozen(&self) -> FacilityItemRowSource {
        let mut copy = self.clone();
        copy.ids = self.ids.clone();
        copy.rows = self.rows.clone();
        copy.price.pixels = self.price.pixels.clone();
        let mut cells = BTreeMap::new();
        for index in [59, 60, 61, 64, 65, 66, 67] {
            cells.insert(index, self.cell(index));
        }
        copy.raw_cells = cells;
        copy
    }

    /// This native proof also binds jobs created while original art/UI are active.
    /// Every source and complete opaque destination must match before publication.
    ///
    /// Go：`modern_hd_facility_item_rows.go:262`，`func (s facilityItemRowSource) placements(frame []byte) ([]facilityItemRowPlacement, bool)`
    pub(crate) fn placements(&self, frame: &[u8]) -> Option<Vec<FacilityItemRowPlacement>> {
        if frame.len() != 64000 || !self.valid_sources() || self.ids.is_empty() || self.ids.len() > 6 {
            return None;
        }
        let row_size = battle::NATIVE_ITEM_EFFECT_ROW_SIZE;
        let mut placements = Vec::new();
        for (i, &id) in self.ids.iter().enumerate() {
            let i = i as i64;
            if id < 0 || id >= self.rows.len() as i64 / row_size {
                return None;
            }
            let row = &self.rows[(id * row_size) as usize..((id + 1) * row_size) as usize];
            let (mut category, mut stat) = (61, 0);
            if row[0] < 0x15 {
                (category, stat) = (59, 64);
            } else if row[0] < 0x20 {
                (category, stat) = (60, 65);
            } else if row[0] == 0x20 && row[13] == 5 {
                stat = 66;
            } else if row[0] == 0x20 && row[13] == 11 {
                stat = 67;
            }
            let (x, y) = (10 + 148 * (i % 2), 119 + 26 * (i / 2));
            for p in [
                FacilityItemRowPlacement { index: category, origin: Point { x, y } },
                FacilityItemRowPlacement { index: stat, origin: Point { x: x + 95, y: y + 2 } },
                FacilityItemRowPlacement { index: 15, origin: Point { x: x + 95, y: y + 12 } },
            ] {
                if p.index == 0 {
                    continue;
                }
                let cell = self.cell(p.index);
                for line in 0..cell.height {
                    let at = ((p.origin.y + line) * 320 + p.origin.x) as usize;
                    let (from, to) = ((line * cell.width) as usize, ((line + 1) * cell.width) as usize);
                    if frame.get(at..at + cell.width as usize) != cell.pixels.get(from..to) {
                        return None;
                    }
                }
                placements.push(p);
            }
        }
        Some(placements)
    }
}

impl Game {
    /// Go：`modern_hd_facility_item_rows.go:128`，`func (g *Game) modernFacilityItemRowSource() (s facilityItemRowSource, ok bool)`
    ///
    /// 簽名改寫：失敗回 `None`（Go 的 `ok=false`，部分填寫的 `s` 沒有人讀）。
    pub(crate) fn modern_facility_item_row_source(&self) -> Option<FacilityItemRowSource> {
        let node = self.camp.as_ref()?.node()?;
        let class_ui = self.native_class_ui.as_ref()?;
        if self.native_class_ui_job.is_some()
            || self.native_church_ui_job.is_some()
            || self.native_shop_ui_job.is_some()
            || self.help_visible
            || self.transient_ui
            || self.native_player_status.is_some()
            || self.native_full_dac_black
            || self.native_full_dac_white
        {
            return None;
        }
        let mut s = FacilityItemRowSource::default();
        let mut ids: Vec<i64> = Vec::new();
        let (mut slots, mut source_id): (Option<Vec<i64>>, i64) = (None, 0);
        let (selected, start);
        match node.r#type.as_str() {
            "shop" => {
                let (assets, _, _, valid) = self.native_shop_state();
                let assets = assets.filter(|_| valid)?;
                let shop_ui = self.native_shop_ui.as_ref()?;
                let resource = match self.native_shop_variant {
                    1 => 12,
                    3 => 29,
                    5 => 63,
                    _ => 0,
                };
                if node.native_hub_variant != self.native_shop_variant || assets.resource_id != resource {
                    return None;
                }
                (s.raw_cells, s.price, s.rows) = (
                    shop_ui.item_assets.raw_cells.clone().unwrap_or_default(),
                    assets.price_cell.clone(),
                    shop_ui.effect_rows.clone(),
                );
                match self.native_shop_mode.as_str() {
                    "purchase" => {
                        ids = self.camp.as_ref()?.shop_goods().iter().map(|good| good.id).collect();
                        (selected, start) = (self.shop_sel, self.native_shop_item_start);
                    }
                    "sell_items" => {
                        ids = self.native_shop_sell_item_ids.clone();
                        (selected, start) = (self.shop_sell_slot_sel, self.native_shop_sell_item_top);
                    }
                    "transfer_items" => {
                        (slots, source_id) =
                            (Some(self.native_shop_transfer_items.clone()), self.native_shop_transfer_source);
                        (selected, start) = (self.native_shop_transfer_sel, self.native_shop_transfer_top);
                    }
                    _ => return None,
                }
            }
            "church" => {
                if self.church_mode != "transfer_item" || self.church_transfer_source < 0 {
                    return None;
                }
                s.raw_cells = battle::load_native_item_panel_data_assets(&separated_asset_path(""))
                    .ok()?
                    .raw_cells
                    .unwrap_or_default();
                s.rows =
                    battle::load_native_item_effect_row_prefix(&asset_path("assets/data/native_item_effect_rows.json"))
                        .ok()?;
                s.price = class_ui.price_cell.clone();
                (slots, source_id) = (Some(self.church_transfer_items.clone()), self.church_transfer_source);
                (selected, start) = (self.church_sel, self.church_item_start);
            }
            _ => return None,
        }
        if let Some(slots) = slots {
            let unit = self.party_roster.get(&source_id)?;
            for slot in slots {
                if slot < 0 || slot >= unit.inventory.len() as i64 {
                    return None;
                }
                ids.push(unit.inventory[slot as usize]);
            }
        }
        let (origin, visible) = campaign::native_two_column_window(ids.len() as i64, selected, start);
        if visible == 0 || origin != start {
            return None;
        }
        s.ids = ids[start as usize..(start + visible) as usize].to_vec();
        (s.start, s.selected) = (start, selected);
        Some(s)
    }
}

/// Go：`modern_hd_facility_item_rows.go:36`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDFacilityItemRows {}

impl Game {
    /// The original ??? marker, names, numbers and transaction state remain owned
    /// by RenderNativeFacilityItemRows and its existing text/decimal adapters.
    ///
    /// Go：`modern_hd_facility_item_rows.go:300`，`func (g *Game) appendModernHDFacilityItemRows(frame []byte)`
    ///
    /// 未移植（blocked：`set.uiPanelIcons` 的主題載入器還沒有）。Go 在主題沒有 10 張面板圖示時，
    /// `prepareModernHDFacilityItemRows` 回 nil，函式不放任何圖示；Rust 的主題沒有 `ui_panel_icons`，與那種主題相同，
    /// 所以這裡什麼都不做。清冊宣告了圖示、目前又是物品列畫面（商店購買、販賣、轉讓物品，教會轉讓物品）時，
    /// 失敗即關閉。
    pub(crate) fn append_modern_hd_facility_item_rows(&mut self, frame: &[u8]) {
        let _ = frame;
        if self.modern_hd_text.is_none() {
            return;
        }
        let item_row_screen = match self.camp.as_ref().and_then(|camp| camp.node()).map(|node| node.r#type.as_str()) {
            Some("shop") => matches!(self.native_shop_mode.as_str(), "purchase" | "sell_items" | "transfer_items"),
            Some("church") => self.church_mode == "transfer_item",
            _ => false,
        };
        if let Some(set) = self.interface_asset_theme()
            && item_row_screen
        {
            self.guard_unloaded_ui_icons(set);
            if set.ui_panel_icons.len() == 10 {
                todo!(
                    "r6:modern_hd_facility_item_rows.go:appendModernHDFacilityItemRows（面板圖示在主題裡，物品列放置尚未移植）"
                );
            }
        }
    }
}
