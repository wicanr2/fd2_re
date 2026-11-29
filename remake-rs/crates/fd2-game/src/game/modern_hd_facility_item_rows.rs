//! Go 來源：`remake/cmd/fd2/modern_hd_facility_item_rows.go`（316 行）。
//!
//! #330 第五片：設施清單轉場的綁定（`bindModernFacilityList`）在 F2 與忠實模式都要核對物品列的原生來源，所以只讀原生狀態與
//! 原生像素的部分先移植：`facilityItemRowSource`、`validSources`、`frozen`、`modernFacilityItemRowSource`、`placements`。
//!
//! #330 第六片：主題的面板圖示載入器（`modern_hd_item_panel_icons.rs`）移植後，`prepareModernHDFacilityItemRows`（類別圖示取自
//! 主題、屬性標籤與 `$` 以 TTF 在原生底色上重畫）、`modernHDFacilityItemRowPlacements` 與 `appendModernHDFacilityItemRows`
//! 一併移植。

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
                let sources = self.church_item_sources()?;
                (s.raw_cells, s.rows) = (sources.raw_cells.clone(), sources.rows.clone());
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
/// `key` 是 Go 的 `json.Marshal` 後的 SHA-256；Rust 是自己的位元組序列（只與自己比對）。`font` 是 Go 的 `*Font` 指標，
/// 以 [`FacilityFontId`] 取代。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDFacilityItemRows {
    pub(crate) key: [u8; 32],
    pub(crate) font: FacilityFontId,
    pub(crate) icons: BTreeMap<i64, Arc<ModernHDServiceIcon>>,
}

/// 教會轉讓物品清單與復活費用的原生來源（Rust 新增）：FDOTHER #5 的圖格與物品效果列。Go 在每次繪製時重讀
/// （`LoadNativeItemPanelDataAssets`、`LoadNativeItemEffectRowPrefix`）；這兩份資料在執行期不會變，Rust 每個遊戲只讀一次。
#[derive(Debug, Default)]
pub(crate) struct ChurchItemSources {
    pub(crate) raw_cells: BTreeMap<i64, fdother::RawCell>,
    pub(crate) rows: Vec<u8>,
}

impl Game {
    /// Rust 新增：載入（並快取）教會物品列的原生來源；失敗回 `None`（Go：`LoadNativeItemPanelDataAssets` 或
    /// `LoadNativeItemEffectRowPrefix` 回錯誤，呼叫端放棄 HD）。失敗不快取結果以外的狀態，下次繪製重試。
    pub(crate) fn church_item_sources(&self) -> Option<Arc<ChurchItemSources>> {
        if let Some(sources) = self.church_item_sources.get() {
            return Some(sources.clone());
        }
        let raw_cells =
            battle::load_native_item_panel_data_assets(&separated_asset_path("")).ok()?.raw_cells.unwrap_or_default();
        let rows =
            battle::load_native_item_effect_row_prefix(&asset_path("assets/data/native_item_effect_rows.json")).ok()?;
        let sources = Arc::new(ChurchItemSources { raw_cells, rows });
        Some(self.church_item_sources.get_or_init(|| sources).clone())
    }

    /// Go：`modern_hd_facility_item_rows.go:195`，`func (g *Game) prepareModernHDFacilityItemRows(s facilityItemRowSource, set *modernStoryPortraitSet) *modernHDFacilityItemRows`
    ///
    /// 簽名改寫：`set` 取自 `interfaceAssetTheme()`（Go 的呼叫端都傳它）；快取在 `facility_item_rows_hd`，鍵與字型身分都沒變就
    /// 回同一份。三張類別圖示直接用主題的圖（與原生圖格對得上才用），`+AP`、`+DP`、`+HP`、`+MP`、`$` 以 TTF 在原生圖格的
    /// 底色上重畫、墨色取原生圖格裡最亮的非底色。
    pub(crate) fn prepare_modern_hd_facility_item_rows(
        &mut self,
        s: &FacilityItemRowSource,
    ) -> Option<Arc<ModernHDFacilityItemRows>> {
        let set = self.interface_asset_theme()?;
        if set.ui_panel_icons.len() != 10 || self.font.as_ref()?.sf.is_none() || !s.valid_sources() {
            return None;
        }
        let palette = preparation_cursor_palette(&self.native_class_ui.as_ref()?.palette);
        if !palette.1 {
            return None;
        }
        let palette = palette.0;
        let mut cells: BTreeMap<i64, fdother::RawCell> = BTreeMap::new();
        let mut art: Vec<(i64, Arc<ModernUIPanelIcon>)> = Vec::new();
        for index in [59, 60, 61] {
            let cell = s.cell(index);
            let icon = set.ui_panel_icons.get(&index)?;
            if cell.width != 24
                || cell.height != 20
                || cell.pixels.len() != 480
                || icon.native != modern_ui_raw_description(index, &cell)
                || icon.picture.bounds() != rect(0, 0, 144, 120)
                || sha256_bytes(icon.picture.read_pixels()) != icon.digest
            {
                return None;
            }
            cells.insert(index, cell);
            art.push((index, icon.clone()));
        }
        for (index, _, width, sha) in FACILITY_ITEM_ROW_LABELS {
            let cell = s.cell(index);
            if cell.width != width
                || cell.height != 8
                || cell.pixels.len() as i64 != width * 8
                || sha256_hex(&cell.pixels) != sha
            {
                return None;
            }
            cells.insert(index, cell);
        }
        let font = self.font.as_ref()?;
        let key = {
            use sha2::{Digest as _, Sha256};
            let mut h = Sha256::new();
            for (index, cell) in &cells {
                h.update(index.to_le_bytes());
                h.update(cell.width.to_le_bytes());
                h.update(cell.height.to_le_bytes());
                h.update(&cell.pixels);
            }
            for (_, icon) in &art {
                h.update(icon.digest);
            }
            for c in &palette {
                h.update([c.r, c.g, c.b, c.a]);
            }
            h.update(font.effective_scale(48.0).to_bits().to_le_bytes());
            let key: [u8; 32] = h.finalize().into();
            key
        };
        if let Some(h) = self.facility_item_rows_hd.as_ref()
            && h.key == key
            && h.font.is(Some(font))
        {
            return Some(h.clone());
        }
        let mut h = ModernHDFacilityItemRows { key, font: FacilityFontId::of(Some(font)), icons: BTreeMap::new() };
        for (index, icon) in &art {
            h.icons.insert(
                *index,
                Arc::new(ModernHDServiceIcon {
                    picture: icon.picture.clone(),
                    digest: icon.digest,
                    ..Default::default()
                }),
            );
        }
        let font = self.font.as_mut()?;
        for (index, text, width, _) in FACILITY_ITEM_ROW_LABELS {
            let glyphs_ok = font
                .sf
                .as_ref()
                .zip(font.measure.0.as_ref())
                .is_some_and(|(sf, measure)| text.chars().all(|ch| measure.has_glyph(sf, ch)));
            if !glyphs_ok {
                return None;
            }
            let cell = &cells[&index];
            let background = cell.pixels[0];
            let (mut ink, mut best) = (palette[usize::from(background)], -1i64);
            for &pixel in &cell.pixels {
                if pixel == background {
                    continue;
                }
                let c = palette[usize::from(pixel)];
                let light = i64::from(c.r) + i64::from(c.g) + i64::from(c.b);
                if light > best {
                    (ink, best) = (c, light);
                }
            }
            if best < 0 {
                return None;
            }
            let mut picture = Picture::new_image(width * 6, 48);
            picture.fill(palette[usize::from(background)]);
            let bounds = picture.bounds();
            paint_modern_battle_panel_ink(&mut picture, font, text, bounds, 48, ink).ok()?;
            let digest = sha256_bytes(picture.read_pixels());
            h.icons.insert(
                index,
                Arc::new(ModernHDServiceIcon { picture: Arc::new(picture), digest, ..Default::default() }),
            );
        }
        let h = Arc::new(h);
        self.facility_item_rows_hd = Some(h.clone());
        Some(h)
    }

    /// Go：`modern_hd_facility_item_rows.go:278`，`func (g *Game) modernHDFacilityItemRowPlacements(frame []byte, s facilityItemRowSource, set *modernStoryPortraitSet) ([]modernHDServiceIconPlacement, bool)`
    ///
    /// 簽名改寫：失敗回 `None`（Go 的 `ok=false`）。
    pub(crate) fn modern_hd_facility_item_row_placements(
        &mut self,
        frame: &[u8],
        s: &FacilityItemRowSource,
    ) -> Option<Vec<ModernHDServiceIconPlacement>> {
        let plan = s.placements(frame)?;
        let h = self.prepare_modern_hd_facility_item_rows(s)?;
        plan.iter()
            .map(|p| {
                Some(ModernHDServiceIconPlacement {
                    icon: h.icons.get(&p.index)?.clone(),
                    origin: p.origin,
                    clip: Rectangle::default(),
                })
            })
            .collect()
    }

    /// The original ??? marker, names, numbers and transaction state remain owned
    /// by RenderNativeFacilityItemRows and its existing text/decimal adapters.
    ///
    /// Go：`modern_hd_facility_item_rows.go:300`，`func (g *Game) appendModernHDFacilityItemRows(frame []byte)`
    pub(crate) fn append_modern_hd_facility_item_rows(&mut self, frame: &[u8]) {
        if self.modern_hd_text.is_none() {
            return;
        }
        let Some(s) = self.modern_facility_item_row_source() else {
            return;
        };
        let Some(placements) = self.modern_hd_facility_item_row_placements(frame, &s) else {
            return;
        };
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.service_icons.extend(placements);
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_facility_item_rows_test.rs"]
mod tests;
