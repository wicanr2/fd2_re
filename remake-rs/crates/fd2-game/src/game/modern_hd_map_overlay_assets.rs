//! Go 來源：`remake/cmd/fd2/modern_hd_map_overlay_assets.go`（196 行）。
//!
//! 骨架：Go 檔的 5 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #334 B 片：移植主題載入器 `loadModernMapOverlayHDAsset`（`modernMapOverlayHDIndices`、
//! `loadModernMapOverlayHDWithNative`）與主題載入結束時的群組檢查（`hasPlayer9Results`），見 [`ModernStoryPortraitSet::load_map_overlay_art`]。

use std::path::Path;

use serde::Deserialize;
use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_map_overlay_assets.go:17`
///
/// #330 第一片補齊欄位（設施成功頭像組的 `native_lmi_frames` 清冊要用）。缺欄位取零值，與 Go 的 `json.Unmarshal` 相同。
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Deserialize)]
#[serde(default)]
pub(crate) struct ModernLMIHDDescriptor {
    pub(crate) index: i64,
    pub(crate) width: i64,
    pub(crate) height: i64,
    pub(crate) pixels_sha256: String,
}

/// Go：`modern_hd_map_overlay_assets.go:24`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernMapOverlayHDResource {
    pub(crate) frames: BTreeMap<i64, Rgba>,
    pub(crate) native: BTreeMap<i64, ModernLMIHDDescriptor>,
}

/// Go：`modern_hd_map_overlay_assets.go:106`，`func hasModernHDDeathBank(set *modernStoryPortraitSet) bool`
///
/// R4 B 組：Go `frames[index] != nil` 查 map 的值；Rust 的 `frames` 只放有圖的項目，以 `contains_key` 判斷。
pub(crate) fn has_modern_hd_death_bank(set: Option<&ModernStoryPortraitSet>) -> bool {
    let Some(overlays) = set.and_then(|s| s.map_overlays.as_ref()) else {
        return false;
    };
    (68..=79).any(|index| overlays.native.contains_key(&index) || overlays.frames.contains_key(&index))
}

/// 原生 LMI 圖格的身分：編號、寬高與像素的 SHA-256。HD 重繪必須宣告它重繪的是同一格。
///
/// Go：`modern_hd_map_overlay_assets.go:29`，`func modernLMIHDDescription(index int, entry fdother.LMI1Entry) modernLMIHDDescriptor`
pub(crate) fn modern_lmi_hd_description(index: i64, entry: &fdother::LMI1Entry) -> ModernLMIHDDescriptor {
    ModernLMIHDDescriptor { index, width: entry.width, height: entry.height, pixels_sha256: sha256_hex(&entry.pixels) }
}

/// 把 Go `image.RGBA` 形式的圖格轉成 [`Picture`]（兩者都是預乘 alpha；Go 的列距可能大於寬度乘 4）。
pub(crate) fn picture_from_go_rgba(image: &Rgba) -> Picture {
    let Rgba { pix, stride, rect: bounds } = image;
    let (width, height) = (bounds.max.x - bounds.min.x, bounds.max.y - bounds.min.y);
    let mut picture = Picture::new_image(width.max(0), height.max(0));
    let row = (width * 4) as usize;
    let data = picture.pixels_mut();
    for y in 0..height.max(0) as usize {
        let from = y * *stride as usize;
        if let Some(source) = pix.get(from..from + row) {
            data[y * row..(y + 1) * row].copy_from_slice(source);
        }
    }
    picture
}

/// 清冊中 `map_overlay_hd_set` 的項目（Go `modernThemeAsset` 中這個角色用到的欄位）。缺欄位取零值，與 Go 的
/// `json.Unmarshal` 相同；契約不符由載入函式拒收。
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub(crate) struct ModernMapOverlayAsset {
    /// Go 在載入函式內檢查 `Role`；Rust 由清冊分派（`serde(tag = "role")`）填入。
    #[serde(skip)]
    pub(crate) role: String,
    pub(crate) status: String,
    pub(crate) width: i64,
    pub(crate) height: i64,
    pub(crate) frame_count: i64,
    pub(crate) files: Vec<String>,
    pub(crate) frame_sha256: Vec<String>,
    pub(crate) consumer_contract: String,
    pub(crate) alpha_contract: String,
    pub(crate) cycle_policy: String,
    pub(crate) layout_policy: String,
    pub(crate) source_archive: String,
    pub(crate) source_resource: i64,
    pub(crate) source_metadata_sha256: String,
    pub(crate) native_lmi_frames: Vec<ModernLMIHDDescriptor>,
}

#[derive(Deserialize)]
#[serde(tag = "role")]
enum MapOverlayCatalogEntry {
    #[serde(rename = "map_overlay_hd_set")]
    Overlay(Box<ModernMapOverlayAsset>),
    #[serde(other)]
    Other,
}

/// 一組圖格宣告的 FDOTHER 圖格編號（Go：`modernMapOverlayHDIndices`）。回傳空表示不是已證實的組合。
///
/// Go：`modern_hd_map_overlay_assets.go:70`，`func modernMapOverlayHDIndices(resource, count int) []int`
pub(crate) fn modern_map_overlay_hd_indices(resource: i64, count: i64) -> Vec<i64> {
    let range = |first: i64, last: i64| (first..=last).collect::<Vec<_>>();
    match (resource, count) {
        (5, 12) => range(68, 79),
        (5, 13) => range(94, 103).into_iter().chain([116, 117, 118]).collect(),
        (6, 27) => range(87, 113),
        (5, 10) => range(105, 114),
        (6, 8) => range(49, 56),
        (6, 7) => range(57, 63),
        (6, 12) => range(64, 75),
        (6, 65) => range(126, 190),
        (6, 39) => range(191, 229),
        (6, 11) => range(114, 124),
        _ => Vec::new(),
    }
}

/// 讀原生 LMI1 圖庫並核對 `bank.json` 的雜湊，再載入一組覆蓋層（Go：`loadModernMapOverlayHDAsset`）。
///
/// Go：`modern_hd_map_overlay_assets.go:35`，`func loadModernMapOverlayHDAsset(set *modernStoryPortraitSet, asset modernThemeAsset, root string) error`
///
/// 簽名改寫：原生圖庫由呼叫端（[`ModernStoryPortraitSet::load_map_overlay_art`]）依資源編號快取，同一個圖庫只讀一次
/// （Go 每個清冊項目各讀一次，內容相同）。
pub(crate) fn read_native_lmi_bank(resource: i64, metadata_sha256: &str) -> Result<Vec<fdother::LMI1Entry>> {
    let dir = match resource {
        5 => separated_asset_path("ui/fdother_005_lmi1_opaque"),
        6 => separated_asset_path("effects/fdother_006_lmi1_opaque"),
        _ => return Err(game_err!("modern HD map overlay: unproved source resource")),
    };
    let dir = Path::new(&dir);
    read_verified_theme_file(&dir.join("bank.json"), metadata_sha256)
        .map_err(|_| game_err!("modern HD map overlay: source metadata sha256 mismatch"))?;
    Ok(fdother::load_separated_lmi1_bank(dir, resource)?)
}

/// 先解完每個宣告的來源，才發布選用的圖格組；沒有這個角色的舊主題保持原來的索引色演出（Go 註解）。
///
/// Go：`modern_hd_map_overlay_assets.go:115`，`func loadModernMapOverlayHDWithNative(set *modernStoryPortraitSet, asset modernThemeAsset, root string, native []fdother.LMI1Entry) error`
///
/// 簽名改寫：回傳不改 `set`，由呼叫端併入（Go 在函式內就地發布；兩者在失敗時都不改 `set`）。回傳的新圖格與 `previous`（同一個
/// 資源已載入的圖格）不重複，Go 對重複的圖格編號回報 `native entry %d mismatch`。
pub(crate) fn load_modern_map_overlay_hd_with_native(
    asset: &ModernMapOverlayAsset,
    root: &Path,
    native: &[fdother::LMI1Entry],
    previous: Option<&ModernMapOverlayHDResource>,
) -> Result<ModernMapOverlayHDResource> {
    let indices = modern_map_overlay_hd_indices(asset.source_resource, asset.frame_count);
    if indices.is_empty()
        || asset.role != "map_overlay_hd_set"
        || asset.source_archive != "FDOTHER.DAT"
        || asset.consumer_contract != "native_lmi1_rgba_hd6_v1"
        || asset.alpha_contract != "coverage"
        || asset.cycle_policy != "native_lmi1_entries"
        || asset.layout_policy != "native_lmi1_rect_hd6"
        || (asset.width, asset.height) != (HD_MAP_WIDTH, HD_MAP_HEIGHT)
        || !matches!(asset.status.as_str(), "runtime_candidate" | "runtime_ready")
        || asset.files.len() != indices.len()
        || asset.frame_sha256.len() != indices.len()
        || asset.native_lmi_frames.len() != indices.len()
    {
        return Err(game_err!("modern HD map overlay: invalid bank contract"));
    }
    if asset.source_resource == 5 && asset.frame_count == 12 {
        fdother::validate_native_ch28_post_lmi(native)?;
    }
    let mut bank = ModernMapOverlayHDResource::default();
    for (i, descriptor) in asset.native_lmi_frames.iter().enumerate() {
        let index = indices[i];
        let mismatch = || game_err!("modern HD map overlay: native entry {index} mismatch");
        let entry = usize::try_from(index).ok().and_then(|at| native.get(at)).ok_or_else(mismatch)?;
        if previous.is_some_and(|bank| bank.frames.contains_key(&index))
            || bank.frames.contains_key(&index)
            || *descriptor != modern_lmi_hd_description(index, entry)
            || descriptor.width < 1
            || descriptor.height < 1
            || descriptor.width > 128
            || descriptor.height > 128
        {
            return Err(mismatch());
        }
        let name = &asset.files[i];
        if theme_file_extension(name) != Some("png") {
            return Err(game_err!("modern HD map overlay: unsafe PNG path"));
        }
        let raw = read_theme_file(&root.join(name))?;
        if format!("{:x}", Sha256::digest(&raw)) != asset.frame_sha256[i] {
            return Err(game_err!("modern HD map overlay: entry {index} sha256 mismatch"));
        }
        let geometry = || game_err!("modern HD map overlay: entry {index} geometry mismatch");
        let size = png::Decoder::new(std::io::Cursor::new(&raw)).read_info().map_err(|_| geometry())?;
        if (i64::from(size.info().width), i64::from(size.info().height))
            != (descriptor.width * 6, descriptor.height * 6)
        {
            return Err(geometry());
        }
        let picture = decode_png_picture(&raw).ok_or_else(geometry)?;
        let alpha = picture.read_pixels().as_chunks::<4>().0.iter().map(|px| px[3]);
        let (transparent, visible) =
            alpha.fold((false, false), |(transparent, visible), a| (transparent || a == 0, visible || a != 0));
        if !transparent || !visible {
            return Err(game_err!("modern HD map overlay: entry {index} missing transparency or ink"));
        }
        let (width, height) = (picture.width, picture.height);
        let pix = picture.read_pixels().to_vec();
        bank.frames.insert(index, Rgba { pix, stride: width * 4, rect: rect(0, 0, width, height) });
        bank.native.insert(index, descriptor.clone());
    }
    Ok(bank)
}

/// 玩家指令 9 的結果圖格（#5 的 94）與效果圖格組（`map_effects`）必須同時存在或同時缺席。
///
/// Go：`modern_story_portrait.go:478`，`hasPlayer9Results` 與 `:482` 的檢查。
pub(crate) fn validate_map_overlay_groups(
    overlays: Option<&ModernMapOverlayHDResource>,
    effects: Option<&ModernMapOverlayHDResource>,
) -> Result<()> {
    let has_player9_results = overlays.is_some_and(|bank| bank.frames.contains_key(&94));
    if effects.is_some() != has_player9_results {
        return Err(game_err!("modern HD player9 effect/result group is incomplete"));
    }
    Ok(())
}

impl ModernStoryPortraitSet {
    /// 載入清冊的 `map_overlay_hd_set`（FDOTHER #5 與 #6 的 HD 重繪，十組）。全部成功才寫進 `self`；失敗時 `self` 不變。
    /// 資源 6 的圖格併進 `map_effects`，資源 5 的併進 `map_overlays`（Go：`mapEffects`、`mapOverlays`）。
    ///
    /// 載入結束時的群組檢查照 Go：玩家指令 9 的結果圖格（#5 的 94）與效果圖格組（`map_effects`）必須同時存在或同時缺席。
    ///
    /// Go：`modern_story_portrait.go:193` 的分派，與 `:478`、`:482` 的檢查。
    pub(crate) fn load_map_overlay_art(&mut self, catalog: &Path, root: &Path) -> Result<()> {
        let mut overlays = self.map_overlays.clone();
        let mut effects = self.map_effects.clone();
        let mut natives: BTreeMap<i64, Vec<fdother::LMI1Entry>> = BTreeMap::new();
        let mut loaded = false;
        for entry in read_theme_catalog::<MapOverlayCatalogEntry>(catalog)? {
            let MapOverlayCatalogEntry::Overlay(mut asset) = entry else { continue };
            asset.role = "map_overlay_hd_set".into();
            if let std::collections::btree_map::Entry::Vacant(slot) = natives.entry(asset.source_resource) {
                slot.insert(read_native_lmi_bank(asset.source_resource, &asset.source_metadata_sha256)?);
            }
            let target = if asset.source_resource == 6 { &mut effects } else { &mut overlays };
            let bank = load_modern_map_overlay_hd_with_native(
                &asset,
                root,
                &natives[&asset.source_resource],
                target.as_ref(),
            )?;
            let target = target.get_or_insert_with(Default::default);
            target.frames.extend(bank.frames);
            target.native.extend(bank.native);
            loaded = true;
        }
        validate_map_overlay_groups(overlays.as_ref(), effects.as_ref())?;
        (self.map_overlays, self.map_effects) = (overlays, effects);
        self.has_hd |= loaded;
        Ok(())
    }
}

#[cfg(test)]
#[path = "modern_hd_map_overlay_assets_test.rs"]
pub(crate) mod tests;
