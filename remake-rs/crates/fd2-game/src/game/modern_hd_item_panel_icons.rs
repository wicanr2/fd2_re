//! Go 來源：`remake/cmd/fd2/modern_hd_item_panel_icons.go`（214 行）。
//!
//! #330 第六片：FDOTHER #5 面板圖格的 HD 重繪（十張，`uiPanelIcons`）的載入器、來源核對與貼圖。`modernUIRawDescription` 與
//! `ModernUIPanelIcon` 在 `modern_hd_service_icons.rs`（第四片起）。載入器與服務選單圖示共用清冊掃描
//! （[`ModernStoryPortraitSet::load_ui_icon_art`]）。
//!
//! 物品列的類別與屬性標籤（`facilityItemRowCategories`）、整備狀態面板的上半部圖示（`paintModernHDItemPanelUpperIcons`）、
//! 單位狀態與道具面板的圖示（`prepareModernHDItemPanelIcons`）都從這十張取圖。
//!
//! 偏離 Go 的地方：Go 的函式收 `*nativeUnitStatusData`（含一整份素材）；Rust 收 [`ItemPanelSource`]（借用），不複製素材。
//! `d.itemIcons` 的凍結快取（Go 在 `d` 上）由呼叫端以 `frozen` 參數傳入。

use std::path::Path;

use super::*;

/// Go：`modern_hd_item_panel_icons.go:20`，`var modernUIPanelIconIndices`
pub(crate) const MODERN_UI_PANEL_ICON_INDICES: [i64; 10] = [53, 54, 55, 56, 57, 59, 60, 61, 62, 63];

/// HD 面板函式讀的原生單位狀態資料（Go `*nativeUnitStatusData` 的唯讀部分，Rust 新增）：借用，不複製素材。
#[derive(Clone, Copy)]
pub(crate) struct ItemPanelSource<'a> {
    pub(crate) record: &'a [u8],
    pub(crate) base: &'a [u8],
    pub(crate) item_rows: &'a [u8],
    pub(crate) assets: &'a battle::NativeItemPanelDataAssets,
    /// Go `d.commandIDs`、`d.commandBook`（#331 第一片：物品列與指令列標籤的封印與位置用；整備的狀態面板沒有指令，傳空）。
    pub(crate) command_ids: &'a [i64],
    pub(crate) command_book: &'a [battle::NativeCommandRecord],
}

impl ItemPanelSource<'_> {
    /// Go `d.assets.RawCells[index]`：缺的格取零值。
    pub(crate) fn raw_cell(&self, index: i64) -> fdother::RawCell {
        self.assets.raw_cells.as_ref().and_then(|cells| cells.get(&index)).cloned().unwrap_or_default()
    }
}

/// Go：`modern_hd_item_panel_icons.go:27`
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModernHDItemPanelIcons {
    pub(crate) seal: [u8; 32],
    pub(crate) upper: Arc<ModernHDItemPanelValues>,
    pub(crate) items: Arc<ModernHDItemPanelValues>,
}

/// Go：`modern_hd_item_row_labels.go:17`，`modernHDItemRowLabels`（型別；`prepareModernHDItemRowLabels` 在 `modern_hd_item_row_labels.rs`，#331 第一片）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDItemRowLabels {
    pub(crate) seal: [u8; 32],
    pub(crate) items: Option<Arc<ModernHDItemPanelValues>>,
    pub(crate) commands: Option<Arc<ModernHDItemPanelValues>>,
}

/// Go：`modern_hd_item_panel_icons.go:38`，`func modernUIPanelIconSize(index int) image.Point`
///
/// 簽名改寫：不支援的索引回 `None`（Go 的零值 `image.Point{}`）。
pub(crate) fn modern_ui_panel_icon_size(index: i64) -> Option<Point> {
    if !MODERN_UI_PANEL_ICON_INDICES.contains(&index) {
        return None;
    }
    Some(if index == 53 || index == 54 { Point { x: 29, y: 24 } } else { Point { x: 24, y: 20 } })
}

/// Go：`modern_hd_item_panel_icons.go:50`，`func loadModernUIPanelIcon(set *modernStoryPortraitSet, asset modernThemeAsset, root string) error`
///
/// 簽名改寫：`set` 是暫存集合（成功才併回）；`sources` 是原版來源快取（FDOTHER #5 只讀一次）。
pub(crate) fn load_modern_ui_panel_icon(
    set: &mut ModernStoryPortraitSet,
    asset: &ModernUIIconAsset,
    root: &Path,
    sources: &mut UiIconSources,
) -> Result<()> {
    if asset.source_resource != 5 {
        return load_modern_hd_service_icon(set, asset, root, sources);
    }
    let d = &asset.native_raw_cell;
    let proven = modern_ui_panel_icon_size(d.index).is_some_and(|size| {
        asset.role == "native_ui_icon_hd"
            && asset.source_archive == "FDOTHER.DAT"
            && asset.source_resource == 5
            && asset.source_metadata_sha256 == MODERN_UI_PANEL_ICON_METADATA_SHA
            && asset.consumer_contract == "native_raw_ui_icon_hd6_v1"
            && asset.layout_policy == "native_raw_cell_rect_hd6"
            && asset.alpha_contract == "opaque"
            && ui_icon_status_ok(&asset.status)
            && (d.width, d.height) == (size.x, size.y)
            && (asset.width, asset.height) == (size.x * 6, size.y * 6)
            && asset.source_files.len() == 1
            && asset.source_sha256.len() == 1
            && asset.source_files[0] == asset.master_file
    });
    if !proven {
        return Err(GameError::new("modern HD panel icon: invalid contract"));
    }
    if set.ui_panel_icons.contains_key(&d.index) {
        return Err(GameError::new("modern HD panel icon: duplicate index"));
    }
    if theme_file_extension(&asset.file) != Some("png") || theme_file_extension(&asset.master_file) != Some("png") {
        return Err(GameError::new("modern HD panel icon: unsafe path"));
    }
    if !is_sha256_hex(&asset.source_sha256[0]) {
        return Err(GameError::new("modern HD panel icon: invalid master provenance"));
    }
    let entries = sources.item_panel_entries("modern HD panel icon: original metadata differs")?;
    match entries.raw.get(&d.index) {
        Some(cell) if *d == modern_ui_raw_description(d.index, cell) => {}
        _ => return Err(GameError::new("modern HD panel icon: original raw cell differs")),
    }
    let picture = read_opaque_icon_picture(root, asset, asset.width, asset.height, "modern HD panel icon")?;
    let digest = sha256_bytes(picture.read_pixels());
    set.ui_panel_icons
        .insert(d.index, Arc::new(ModernUIPanelIcon { native: d.clone(), picture: Arc::new(picture), digest }));
    Ok(())
}

/// Go：`modern_hd_item_panel_icons.go:112`，`func modernHDItemPanelIconSources(d *nativeUnitStatusData, set *modernStoryPortraitSet) ([]any, error)`
///
/// 回傳每張圖示的（原生描述，圖片像素摘要），依 [`MODERN_UI_PANEL_ICON_INDICES`] 的順序；封印用。
pub(crate) fn modern_hd_item_panel_icon_sources(
    d: Option<&ItemPanelSource<'_>>,
    set: Option<&ModernStoryPortraitSet>,
) -> Result<Vec<(ModernLMIHDDescriptor, [u8; 32])>> {
    let (Some(d), Some(set)) = (d, set) else {
        return Err(GameError::new("modern HD panel icons: source unavailable"));
    };
    if set.ui_panel_icons.len() != 10 {
        return Err(GameError::new("modern HD panel icons: source unavailable"));
    }
    let mut sources = Vec::with_capacity(10);
    for index in MODERN_UI_PANEL_ICON_INDICES {
        let cell = d.raw_cell(index);
        let icon = set.ui_panel_icons.get(&index);
        // 圖片的像素摘要每個來源只算一次（Go 逐次重算兩遍）：與登錄時記的摘要相同才算沒被換過。
        let digest = icon.map(|icon| sha256_bytes(icon.picture.read_pixels()));
        let ok = icon.zip(digest).is_some_and(|(icon, digest)| {
            icon.native == modern_ui_raw_description(index, &cell)
                && icon.picture.bounds() == rect(0, 0, cell.width * 6, cell.height * 6)
                && digest == icon.digest
        });
        let (Some(icon), Some(digest), true) = (icon, digest, ok) else {
            return Err(game_err!("modern HD panel icons: source {index} differs"));
        };
        sources.push((icon.native.clone(), digest));
    }
    Ok(sources)
}

/// This raw-cell plan is shared with preparation; it selects no DATO portrait.
///
/// Go：`modern_hd_item_panel_icons.go:129`，`func paintModernHDItemPanelUpperIcons(upper *image.RGBA, d *nativeUnitStatusData, set *modernStoryPortraitSet) error`
pub(crate) fn paint_modern_hd_item_panel_upper_icons(
    upper: &mut Picture,
    d: &ItemPanelSource<'_>,
    set: &ModernStoryPortraitSet,
) -> Result<()> {
    let plan = battle::native_item_panel_data_plan_for();
    for call in std::iter::once(&plan.base_icon).chain(plan.flag_icons.iter()) {
        let flag = d.record.get(call.flag_offset as usize).copied().unwrap_or(0);
        if call.draw_when_flag_nonzero && flag == 0 {
            continue;
        }
        let mut index = call.fdother_entry;
        if call.use_alternate_when_flag_zero && flag == 0 {
            index = call.alternate_fdother_entry;
        }
        paint_modern_hd_item_panel_icon(
            upper,
            Point { x: 92, y: 7 },
            set,
            index,
            call.destination.x,
            call.destination.y,
        )?;
    }
    Ok(())
}

/// Go：`modern_hd_item_panel_icons.go:146`，`func paintModernHDItemPanelIcon(pic *image.RGBA, origin image.Point, set *modernStoryPortraitSet, index, x, y int) error`
///
/// 沒有這個索引的圖示就什麼都不畫（Go：`icon == nil` 回 nil）；圖示的矩形不在面板範圍內是錯誤。
pub(crate) fn paint_modern_hd_item_panel_icon(
    pic: &mut Picture,
    origin: Point,
    set: &ModernStoryPortraitSet,
    index: i64,
    x: i64,
    y: i64,
) -> Result<()> {
    let Some(icon) = set.ui_panel_icons.get(&index) else {
        return Ok(());
    };
    let (at_x, at_y) = ((x - origin.x) * 6, (y - origin.y) * 6);
    let (w, h) = (icon.picture.width, icon.picture.height);
    if at_x < 0 || at_y < 0 || at_x + w > pic.width || at_y + h > pic.height {
        return Err(GameError::new("modern HD panel icons: placement outside original panel"));
    }
    for row in 0..h {
        let from = (row * w * 4) as usize;
        let to = (((at_y + row) * pic.width + at_x) * 4) as usize;
        pic.pixels_mut()[to..to + (w * 4) as usize]
            .copy_from_slice(&icon.picture.read_pixels()[from..from + (w * 4) as usize]);
    }
    Ok(())
}

/// Go：`modern_hd_item_panel_icons.go:158`，`func prepareModernHDItemPanelIcons(d *nativeUnitStatusData, palette color.Palette, set *modernStoryPortraitSet, values *modernHDItemPanelValues, rows *modernHDItemRowLabels) (*modernHDItemPanelIcons, error)`
///
/// 簽名改寫：失敗回 `Err`，主題沒有面板圖示回 `Ok(None)`（Go 的 `nil, nil`）；`frozen` 是 Go 的 `d.itemIcons`。
/// 封印的位元組序列是 Rust 自己的（只與自己比對，同 `facility-dialogue-key-bytes`）。
pub(crate) fn prepare_modern_hd_item_panel_icons(
    d: Option<&ItemPanelSource<'_>>,
    palette: &ColorPalette,
    set: Option<&ModernStoryPortraitSet>,
    values: Option<&ModernHDItemPanelValues>,
    rows: Option<&ModernHDItemRowLabels>,
    frozen: Option<&Arc<ModernHDItemPanelIcons>>,
) -> Result<Option<Arc<ModernHDItemPanelIcons>>> {
    let Some(set) = set.filter(|set| !set.ui_panel_icons.is_empty()) else {
        return Ok(None);
    };
    let source_unavailable = || GameError::new("modern HD panel icons: source unavailable");
    let (Some(d), Some(values), Some(rows)) = (d, values, rows) else {
        return Err(source_unavailable());
    };
    let items_ok = rows.items.as_ref().is_none_or(|items| items.picture.bounds() == rect(0, 0, 310 * 6, 99 * 6));
    if d.record.len() != 80
        || set.ui_panel_icons.len() != 10
        || values.picture.bounds() != rect(0, 0, 223 * 6, 86 * 6)
        || !items_ok
    {
        return Err(source_unavailable());
    }
    let sources = modern_hd_item_panel_icon_sources(Some(d), Some(set))?;
    let seal = {
        use sha2::{Digest as _, Sha256};
        let mut h = Sha256::new();
        for part in [d.record, d.item_rows] {
            h.update((part.len() as u64).to_le_bytes());
            h.update(part);
        }
        for c in palette {
            h.update([c.r, c.g, c.b, c.a]);
        }
        h.update(values.seal);
        h.update(rows.seal);
        for (native, digest) in &sources {
            h.update(native.index.to_le_bytes());
            h.update(native.width.to_le_bytes());
            h.update(native.height.to_le_bytes());
            h.update(native.pixels_sha256.as_bytes());
            h.update(digest);
        }
        let seal: [u8; 32] = h.finalize().into();
        seal
    };
    if let Some(frozen) = frozen {
        if frozen.seal != seal {
            return Err(GameError::new("modern HD panel icons: frozen source changed"));
        }
        return Ok(Some(frozen.clone()));
    }
    let copy_art = |old: Option<&ModernHDItemPanelValues>, width: i64, height: i64| {
        let mut pic = Picture::new_image(width * 6, height * 6);
        if let Some(old) = old {
            pic.pixels_mut().copy_from_slice(old.picture.read_pixels());
        }
        pic
    };
    let mut upper = copy_art(Some(values), 223, 86);
    let mut items = copy_art(rows.items.as_deref(), 310, 99);
    paint_modern_hd_item_panel_upper_icons(&mut upper, d, set)?;
    let cells = battle::native_item_selector_cells(d.record, 0, -1, d.item_rows)?;
    for cell in cells {
        paint_modern_hd_item_panel_icon(
            &mut items,
            Point { x: 5, y: 94 },
            set,
            cell.category_icon,
            cell.label_x - 29,
            cell.label_y - 2,
        )?;
    }
    Ok(Some(Arc::new(ModernHDItemPanelIcons {
        seal,
        upper: Arc::new(ModernHDItemPanelValues { seal, picture: Arc::new(upper) }),
        items: Arc::new(ModernHDItemPanelValues { seal, picture: Arc::new(items) }),
    })))
}

#[cfg(test)]
#[path = "modern_hd_item_panel_icons_test.rs"]
mod tests;
