//! Go 來源：`remake/cmd/fd2/modern_hd_service_icons.go`（257 行）與 `modern_hd_item_panel_icons.go` 的
//! `modernUIRawDescription`。
//!
//! #330 第四片：HD 圖示（144×120 的原生 24×20 圖格六倍重繪）的型別、放置與圖層。設施的服務選單
//! （`appendModernHDServiceIcons`）、物品列與教會費用的 `$`（`modern_hd_facility_item_rows.rs`、
//! `modern_hd_church_fee_currency.rs`）都產生 [`ModernHDServiceIconPlacement`]，`DrawFinalScreen` 依序貼在文字之後。
//!
//! #330 第六片：主題清冊的圖示載入（`loadModernHDServiceIcon`、`validateModernHDServiceIconGroup`，以及清冊掃描
//! [`ModernStoryPortraitSet::load_ui_icon_art`]，與 `modern_hd_item_panel_icons.rs`、`modern_hd_ui_embedded_icon.rs`
//! 的載入器共用）。清冊的 `native_ui_icon_hd` 與 `native_ui_embedded_icon_hd` 在暫存集合上全部載入、驗證通過才併回，
//! 失敗時候選主題不變。

use std::path::Path;

use serde::Deserialize;

use super::*;

/// Go：`modern_hd_service_icons.go:20`，`var modernServiceMetadata`：來源資源編號 → 資源描述檔 SHA-256。
pub(crate) fn modern_service_metadata(resource: i64) -> Option<&'static str> {
    match resource {
        12 => Some("9a80b9a9d23b0d89d242c785900fbcf1a7048f540fbc609ae125d37a05a6a775"),
        13 => Some("4cb14409dbd9d2eb25fdf4d6a50f5f8a19e1313094e3d16ac3f71fce694491c5"),
        14 => Some("fabec30f3791617f5449239ac235bbeb69cf0b8ba51ad1ff9cc2e357c2728a12"),
        29 => Some("732b27ddb48a416d4efa0ff61355f446bacc10083726792b813370e31f6bb096"),
        63 => Some("c461d881cdfef918c09bcbdd7940d556b74e554a543f18509981b2b18831c838"),
        _ => None,
    }
}

/// Go：`modern_hd_item_panel_icons.go:24`，`modernUIPanelIcon`：FDOTHER #5 面板圖格（物品列的類別與屬性標籤等）的 HD 重繪。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernUIPanelIcon {
    pub(crate) native: ModernLMIHDDescriptor,
    pub(crate) picture: Arc<Picture>,
    pub(crate) digest: [u8; 32],
}

/// Go：`modern_hd_service_icons.go:28`
///
/// 簽名改寫：`picture` 是 `Arc<Picture>`（Go 是 `*image.RGBA`，另有 `gpu *ebiten.Image` 快取，外殼以 `Arc` 位址判斷
/// 要不要重傳貼圖）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDServiceIcon {
    pub(crate) native: ModernLMIHDDescriptor,
    pub(crate) picture: Arc<Picture>,
    pub(crate) digest: [u8; 32],
}

/// Go：`modern_hd_service_icons.go:34`
#[derive(Debug, Clone)]
pub(crate) struct ModernHDServiceIconPlacement {
    pub(crate) icon: Arc<ModernHDServiceIcon>,
    /// Native 320x200 coordinates.
    pub(crate) origin: Point,
    /// Optional native crop.
    pub(crate) clip: Rectangle,
}

/// Go：`modern_hd_item_panel_icons.go:35`，`func modernUIRawDescription(index int, cell fdother.RawCell) modernLMIHDDescriptor`
pub(crate) fn modern_ui_raw_description(index: i64, cell: &fdother::RawCell) -> ModernLMIHDDescriptor {
    ModernLMIHDDescriptor { index, width: cell.width, height: cell.height, pixels_sha256: sha256_hex(&cell.pixels) }
}

/// 清冊的 `native_ui_icon_hd`、`native_ui_embedded_icon_hd` 項目：Go `modernThemeAsset`（`modern_story_portrait.go:62`）中圖示載入
/// 器用到的欄位。缺欄位取零值，與 Go 的 `json.Unmarshal` 相同，之後由契約檢查拒收。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub(crate) struct ModernUIIconAsset {
    /// Go 在載入函式內檢查 `Role`；Rust 由清冊分派（`serde(tag = "role")`）填入。
    #[serde(skip)]
    pub(crate) role: String,
    pub(crate) native_raw_cell: ModernLMIHDDescriptor,
    pub(crate) native_source_rect: Vec<i64>,
    pub(crate) native_lmi_frames: Vec<ModernLMIHDDescriptor>,
    pub(crate) master_file: String,
    pub(crate) source_files: Vec<String>,
    pub(crate) source_sha256: Vec<String>,
    pub(crate) status: String,
    pub(crate) file: String,
    pub(crate) width: i64,
    pub(crate) height: i64,
    pub(crate) sha256: String,
    pub(crate) consumer_contract: String,
    pub(crate) alpha_contract: String,
    pub(crate) layout_policy: String,
    pub(crate) source_archive: String,
    pub(crate) source_resource: i64,
    pub(crate) source_metadata_sha256: String,
}

#[derive(Deserialize)]
#[serde(tag = "role")]
enum UiIconCatalogEntry {
    #[serde(rename = "native_ui_icon_hd")]
    Icon(ModernUIIconAsset),
    #[serde(rename = "native_ui_embedded_icon_hd")]
    Embedded(ModernUIIconAsset),
    #[serde(other)]
    Other,
}

/// 圖示載入器共用的原版來源快取（Rust 新增）。Go 每張圖示各讀一次原版資源描述檔，面板圖示與內嵌圖示還各自呼叫
/// `LoadSeparatedItemPanelEntries`（讀 FDOTHER #5 的 100 多張 PNG）；清冊有 51 張圖示，這裡每個來源只讀一次、核對一次。
/// 任何一次核對失敗整份清冊都失敗，所以結果與 Go 相同。
#[derive(Default)]
pub(crate) struct UiIconSources {
    /// 已核對描述檔雜湊的原版資源目錄。
    verified: BTreeSet<String>,
    /// FDOTHER #5 的混合編碼圖格（先核對 `ui/fdother_005_item_panel/resource.json` 的雜湊）。
    panel_entries: Option<Arc<fdother::SeparatedItemPanelEntries>>,
}

impl UiIconSources {
    /// 讀 `directory/resource.json` 並核對 SHA-256（Go：`os.ReadFile` 加 `sha256.Sum256`）。
    fn verify_resource(&mut self, directory: &str, sha256: &str, error: &'static str) -> Result<()> {
        if self.verified.contains(directory) {
            return Ok(());
        }
        let data = read_theme_file(&Path::new(directory).join("resource.json"))?;
        if sha256_hex(&data) != sha256 {
            return Err(GameError::new(error));
        }
        self.verified.insert(directory.to_string());
        Ok(())
    }

    /// FDOTHER #5 的圖格：Go `fdother.LoadSeparatedItemPanelEntries(filepath.Dir(dir))`，`dir` 是
    /// `ui/fdother_005_item_panel`。
    pub(crate) fn item_panel_entries(
        &mut self,
        error: &'static str,
    ) -> Result<Arc<fdother::SeparatedItemPanelEntries>> {
        let directory = separated_asset_path("ui/fdother_005_item_panel");
        self.verify_resource(&directory, MODERN_UI_PANEL_ICON_METADATA_SHA, error)?;
        if let Some(entries) = &self.panel_entries {
            return Ok(entries.clone());
        }
        let entries = Arc::new(fdother::load_separated_item_panel_entries(separated_asset_path("ui"))?);
        self.panel_entries = Some(entries.clone());
        Ok(entries)
    }
}

/// Go：`modern_hd_item_panel_icons.go:22`，`const modernUIPanelIconMetadataSHA`
pub(crate) const MODERN_UI_PANEL_ICON_METADATA_SHA: &str =
    "a547f2f593b980fd9c1b269d1ba95be8727562d7ed31b44015615775d991efd3";

/// 清冊裡的 `status` 只收這兩個（Go：`Status != "runtime_candidate" && != "runtime_ready"` 即拒收）。
pub(crate) fn ui_icon_status_ok(status: &str) -> bool {
    matches!(status, "runtime_candidate" | "runtime_ready")
}

/// Go `hex.DecodeString(s)` 得到 32 位元組（64 個十六進位字元）。
pub(crate) fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())
}

/// Go `image.Decode` 到 `*image.Paletted`：8 位元以下的索引色 PNG，每像素一個索引。其他型別回 `None`（Go 的型別斷言失敗）。
pub(crate) fn decode_indexed_png(data: &[u8]) -> Option<(i64, i64, Vec<u8>)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(data));
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buf).ok()?;
    if frame.color_type != png::ColorType::Indexed {
        return None;
    }
    let (width, height, depth) = (frame.width as usize, frame.height as usize, frame.bit_depth as usize);
    let mut pix = vec![0u8; width * height];
    for (y, line) in buf.chunks_exact(frame.line_size).take(height).enumerate() {
        let row = &mut pix[y * width..(y + 1) * width];
        if depth == 8 {
            row.copy_from_slice(&line[..width]);
            continue;
        }
        for (x, value) in row.iter_mut().enumerate() {
            let bit = x * depth;
            *value = (line[bit / 8] >> (8 - depth - bit % 8)) & ((1u8 << depth) - 1);
        }
    }
    Some((width as i64, height as i64, pix))
}

/// 讀 HD 圖示 PNG：核對 SHA-256 與尺寸、解碼並要求每個像素的 alpha 都是 255（Go `image.Decode`、`draw.Draw` 到 `image.RGBA`
/// 後逐像素檢查 `Pix[at] != 255`；`decode_png_picture` 同樣先把 16 位元縮成 8 位元再看 alpha）。
pub(crate) fn read_opaque_icon_picture(
    root: &Path,
    a: &ModernUIIconAsset,
    width: i64,
    height: i64,
    context: &str,
) -> Result<Picture> {
    let raw = read_theme_file(&root.join(&a.file))?;
    if sha256_hex(&raw) != a.sha256 {
        return Err(game_err!("{context}: PNG SHA differs"));
    }
    if png_dimensions(&raw).is_none_or(|size| (i64::from(size.0), i64::from(size.1)) != (width, height)) {
        return Err(game_err!("{context}: PNG geometry differs"));
    }
    let picture = decode_png_picture(&raw).ok_or_else(|| game_err!("{context}: PNG cannot be decoded"))?;
    if picture.read_pixels().as_chunks::<4>().0.iter().any(|pixel| pixel[3] != 255) {
        return Err(game_err!("{context}: PNG is not opaque"));
    }
    Ok(picture)
}

/// Go：`modern_hd_service_icons.go:40`，`func loadModernHDServiceIcon(set *modernStoryPortraitSet, a modernThemeAsset, root string) error`
///
/// 簽名改寫：`set` 是暫存集合（成功才併回）；`sources` 是原版來源快取。原版分離資源的目錄：商店在 `shop/FDOTHER_%03d`，
/// 教會在 `ui/fdother_014_church`。
pub(crate) fn load_modern_hd_service_icon(
    set: &mut ModernStoryPortraitSet,
    a: &ModernUIIconAsset,
    root: &Path,
    sources: &mut UiIconSources,
) -> Result<()> {
    let d = &a.native_raw_cell;
    let metadata = modern_service_metadata(a.source_resource);
    let Some(metadata) = metadata.filter(|metadata| {
        a.role == "native_ui_icon_hd"
            && a.source_archive == "FDOTHER.DAT"
            && a.source_metadata_sha256 == *metadata
            && a.consumer_contract == "native_raw_ui_icon_hd6_v1"
            && a.layout_policy == "native_raw_cell_rect_hd6"
            && a.alpha_contract == "opaque"
            && ui_icon_status_ok(&a.status)
            && (3..=10).contains(&d.index)
            && (d.width, d.height) == (24, 20)
            && (a.width, a.height) == (144, 120)
            && a.source_files.len() == 1
            && a.source_sha256.len() == 1
            && a.source_files[0] == a.master_file
    }) else {
        return Err(GameError::new("modern service icon: unproved source contract"));
    };
    let key = [a.source_resource, d.index];
    if set.ui_service_icons.contains_key(&key) {
        return Err(GameError::new("modern service icon: duplicate source"));
    }
    if theme_file_extension(&a.file) != Some("png") || theme_file_extension(&a.master_file) != Some("png") {
        return Err(GameError::new("modern service icon: unsafe path"));
    }
    if !is_sha256_hex(&a.source_sha256[0]) {
        return Err(GameError::new("modern service icon: invalid master SHA"));
    }
    let folder = if a.source_resource == 14 {
        "ui/fdother_014_church".to_string()
    } else {
        format!("shop/FDOTHER_{:03}", a.source_resource)
    };
    let directory = separated_asset_path(&folder);
    sources.verify_resource(&directory, metadata, "modern service icon: original metadata differs")?;
    let data = read_theme_file(&Path::new(&directory).join(format!("entry_{:03}/frame.png", d.index)))?;
    let Some((width, height, pixels)) = decode_indexed_png(&data).filter(|indexed| (indexed.0, indexed.1) == (24, 20))
    else {
        return Err(GameError::new("modern service icon: original indexed shape differs"));
    };
    let _ = (width, height);
    if *d != modern_ui_raw_description(d.index, &fdother::RawCell { width: 24, height: 20, pixels }) {
        return Err(GameError::new("modern service icon: original raw pixels differ"));
    }
    let picture = read_opaque_icon_picture(root, a, 144, 120, "modern service icon")?;
    let digest = sha256_bytes(picture.read_pixels());
    set.ui_service_icons
        .insert(key, Arc::new(ModernHDServiceIcon { native: d.clone(), picture: Arc::new(picture), digest }));
    Ok(())
}

/// Go：`modern_hd_service_icons.go:124`，`func validateModernHDServiceIconGroup(set *modernStoryPortraitSet) error`
pub(crate) fn validate_modern_hd_service_icon_group(set: &ModernStoryPortraitSet) -> Result<()> {
    if set.ui_service_icons.is_empty() {
        return Ok(());
    }
    if set.ui_service_icons.len() != 40 {
        return Err(GameError::new("modern service icon: incomplete40-source group"));
    }
    for resource in [12, 13, 14, 29, 63] {
        for index in 3..=10 {
            if !set.ui_service_icons.contains_key(&[resource, index]) {
                return Err(GameError::new("modern service icon: missing required source"));
            }
        }
    }
    Ok(())
}

impl ModernStoryPortraitSet {
    /// 清冊的圖示載入：`native_ui_icon_hd`（FDOTHER #5 的十張面板圖格與五個資源各八張服務選單圖示）與
    /// `native_ui_embedded_icon_hd`（整備人數的內嵌圖示）。Go 在 `loadModernStoryPortraitSet` 的主迴圈內逐項載入
    /// （`modern_story_portrait.go:174`、`:164`），最後做群組檢查（`:452`、`:488`）；Rust 的主題載入分成數個互相獨立的清冊
    /// 掃描，這是其中一個，與 `load_facility_art` 無先後之分。
    ///
    /// 失敗時 `self` 不變（全有或全無）。載入任何圖示都讓 `has_hd` 為真（Go `set.hasHD = true`）。
    pub(crate) fn load_ui_icon_art(&mut self, catalog: &Path, root: &Path) -> Result<()> {
        let mut scratch = ModernStoryPortraitSet::default();
        let mut sources = UiIconSources::default();
        for entry in read_theme_catalog::<UiIconCatalogEntry>(catalog)? {
            match entry {
                UiIconCatalogEntry::Icon(mut asset) => {
                    asset.role = "native_ui_icon_hd".into();
                    load_modern_ui_panel_icon(&mut scratch, &asset, root, &mut sources)?;
                    scratch.has_hd = true;
                }
                UiIconCatalogEntry::Embedded(mut asset) => {
                    asset.role = "native_ui_embedded_icon_hd".into();
                    load_modern_ui_embedded_icon(&mut scratch, &asset, root, &mut sources)?;
                    scratch.has_hd = true;
                }
                UiIconCatalogEntry::Other => {}
            }
        }
        if !scratch.ui_panel_icons.is_empty() && scratch.ui_panel_icons.len() != 10 {
            return Err(GameError::new("modern HD panel icon group is incomplete"));
        }
        validate_modern_hd_service_icon_group(&scratch)?;
        self.has_hd |= scratch.has_hd;
        self.ui_panel_icons = scratch.ui_panel_icons;
        self.ui_service_icons = scratch.ui_service_icons;
        self.ui_embedded_icons = scratch.ui_embedded_icons;
        Ok(())
    }
}

/// 服務選單的來源：資源編號、選取項、相位與四個選項各兩格。
pub(crate) struct ModernServiceMenuSource {
    pub(crate) resource: i64,
    pub(crate) selected: i64,
    pub(crate) phase: i64,
    pub(crate) cells: [[fdother::RawCell; 2]; 4],
}

impl Game {
    /// Go：`modern_hd_service_icons.go:141`，`func (g *Game) modernServiceMenuSource() (resource, selected, phase int, cells [4][2]fdother.RawCell, ok bool)`
    ///
    /// 簽名改寫：失敗回 `None`（Go 的 `ok=false`）。
    pub(crate) fn modern_service_menu_source(&self) -> Option<ModernServiceMenuSource> {
        let node = self.camp.as_ref()?.node()?;
        let class_ui = self.native_class_ui.as_ref()?;
        if self.native_class_ui_job.is_some()
            || self.native_church_ui_job.is_some()
            || self.native_shop_ui_job.is_some()
        {
            return None;
        }
        let (resource, selected, phase, cells);
        match node.r#type.as_str() {
            "shop" => {
                if self.native_shop_mode != "menu" {
                    return None;
                }
                let (assets, _, _, valid) = self.native_shop_state();
                let assets = assets.filter(|_| valid)?;
                (resource, selected, phase, cells) = (
                    assets.resource_id,
                    self.native_shop_service_sel,
                    self.native_shop_ui_pulse,
                    assets.service_cells.clone(),
                );
            }
            "hotel" => {
                if self.native_hotel_mode != "menu" {
                    return None;
                }
                let assets = self.native_hotel_ui.as_ref()?.assets.as_ref()?;
                (resource, selected, phase, cells) =
                    (assets.resource_id, self.hotel_sel, self.native_shop_ui_pulse, assets.service_cells.clone());
                if resource != 13 {
                    return None;
                }
            }
            "church" => {
                if self.church_mode != "menu" || class_ui.entries.len() <= 10 {
                    return None;
                }
                (resource, selected, phase) = (14, self.church_sel, self.native_church_ui_pulse);
                let mut church_cells: [[fdother::RawCell; 2]; 4] = Default::default();
                for (option, pair) in church_cells.iter_mut().enumerate() {
                    for (pulse, cell) in pair.iter_mut().enumerate() {
                        let c = &class_ui.entries[3 + 2 * option + pulse];
                        *cell = fdother::RawCell { width: c.width, height: c.height, pixels: c.pixels.clone() };
                    }
                }
                cells = church_cells;
            }
            _ => return None,
        }
        if modern_service_metadata(resource).is_none() || !(0..=3).contains(&selected) || !(0..=3).contains(&phase) {
            return None;
        }
        Some(ModernServiceMenuSource { resource, selected, phase, cells })
    }

    /// Go：`modern_hd_service_icons.go:185`，`func (g *Game) appendModernHDServiceIcons(frame []byte)`
    ///
    /// 把 `serviceIcons` 先清空；主題沒有 40 張服務圖示、畫格或調色盤不符、任何一格的原生像素與畫格不同就保持空。
    pub(crate) fn append_modern_hd_service_icons(&mut self, frame: &[u8]) {
        if self.modern_hd_text.is_none() {
            return;
        }
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.service_icons.clear();
        }
        let set = self.interface_asset_theme();
        let Some(source) = self.modern_service_menu_source() else {
            return;
        };
        let Some(set) = set else {
            return;
        };
        let Some(class_ui) = self.native_class_ui.as_ref() else {
            return;
        };
        if set.ui_service_icons.len() != 40
            || frame.len() != 64000
            || class_ui.palette.len() != 256
            || class_ui.palette[74] != (ColorRgba { r: 40, g: 69, b: 138, a: 255 })
        {
            return;
        }
        let mut placements = Vec::new();
        for option in 0..4i64 {
            let pulse = if option == source.selected { source.phase / 2 } else { 0 };
            let index = 3 + 2 * option + pulse;
            let cell = &source.cells[option as usize][pulse as usize];
            let Some(icon) = set.ui_service_icons.get(&[source.resource, index]) else {
                return;
            };
            if cell.width != 24
                || cell.height != 20
                || cell.pixels.len() != 480
                || icon.picture.bounds() != rect(0, 0, 144, 120)
                || icon.native != modern_ui_raw_description(index, cell)
                || sha256_bytes(icon.picture.read_pixels()) != icon.digest
            {
                return;
            }
            let (x0, y0) = (201 + 26 * option, 169);
            for y in 0..20i64 {
                for x in 0..24i64 {
                    let mut value = cell.pixels[(y * 24 + x) as usize];
                    if value == 0 {
                        value = 74;
                    }
                    if frame[((y0 + y) * 320 + x0 + x) as usize] != value {
                        return;
                    }
                }
            }
            placements.push(ModernHDServiceIconPlacement {
                icon: icon.clone(),
                origin: Point { x: x0, y: y0 },
                clip: Rectangle::default(),
            });
        }
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.service_icons = placements;
        }
    }

    /// Go `drawModernHDServiceIcons`（`modern_hd_service_icons.go:228`）的圖層版：圖示 144×120 縮 1/3，左上角在
    /// `origin*6/3` 即 `origin*2`（邏輯座標）；有 `clip` 時只貼與 `clip*6` 的交集（圖內取同一個子範圍）。
    pub(crate) fn append_modern_hd_service_icon_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let Some(frame) = self.modern_hd_text.as_ref() else {
            return;
        };
        for placement in &frame.service_icons {
            let icon = &placement.icon;
            let size = Point { x: icon.picture.width, y: icon.picture.height };
            let mut at = Point { x: placement.origin.x * 6, y: placement.origin.y * 6 };
            let mut source = None;
            if !rect_empty(&placement.clip) {
                let on_screen = rect(at.x, at.y, at.x + size.x, at.y + size.y);
                let visible = rect_intersect(
                    on_screen,
                    rect(
                        placement.clip.min.x * 6,
                        placement.clip.min.y * 6,
                        placement.clip.max.x * 6,
                        placement.clip.max.y * 6,
                    ),
                );
                if rect_empty(&visible) {
                    continue;
                }
                source = Some(rect(
                    visible.min.x - on_screen.min.x,
                    visible.min.y - on_screen.min.y,
                    visible.max.x - on_screen.min.x,
                    visible.max.y - on_screen.min.y,
                ));
                at = visible.min;
                let (w, h) = (rect_dx(&visible), rect_dy(&visible));
                layers.push(WindowLayer {
                    image: icon.picture.clone(),
                    source,
                    rect: rect(at.x / 3, at.y / 3, (at.x + w) / 3, (at.y + h) / 3),
                    band: WindowLayerBand::AboveGame,
                    brightness,
                });
                continue;
            }
            layers.push(WindowLayer {
                image: icon.picture.clone(),
                source,
                rect: rect(at.x / 3, at.y / 3, (at.x + size.x) / 3, (at.y + size.y) / 3),
                band: WindowLayerBand::AboveGame,
                brightness,
            });
        }
    }
}

/// Go `sha256.Sum256(b)`。
pub(crate) fn sha256_bytes(b: &[u8]) -> [u8; 32] {
    use sha2::{Digest as _, Sha256};
    Sha256::digest(b).into()
}

#[cfg(test)]
#[path = "modern_hd_service_icons_test.rs"]
mod tests;
