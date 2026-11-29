//! Go 來源：`remake/cmd/fd2/modern_story_portrait.go`（515 行）。
//!
//! 骨架：Go 檔的 1 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。#330 第六片補上圖示（`ui_*_icons`）；
//! #333 第一片補上戰鬥素材（`battle_*`、`physical_sfx`、`notices`），載入器在 `modern_hd_battle_theme.rs`。

use std::path::{Component, Path};

use serde::{Deserialize, de::DeserializeOwned};
use sha2::{Digest as _, Sha256};

use super::*;

pub(crate) const MODERN_HANDPAINTED_THEME_ID: &str = "modern-handpainted-a";

#[derive(Deserialize)]
struct ThemeCatalog<T> {
    schema_version: u32,
    theme_id: String,
    assets: Vec<T>,
}

pub(crate) fn read_theme_catalog<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    let catalog: ThemeCatalog<T> =
        serde_json::from_slice(&read_theme_file(path)?).map_err(|err| game_err!("modern theme catalog: {err}"))?;
    if catalog.schema_version != 1 || catalog.theme_id != MODERN_HANDPAINTED_THEME_ID {
        return Err(game_err!("modern theme catalog: unsupported identity"));
    }
    Ok(catalog.assets)
}

pub(crate) fn theme_file_extension(name: &str) -> Option<&str> {
    let path = Path::new(name);
    let mut parts = path.components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(base)), None) if base == name && !name.contains('\\') => path.extension()?.to_str(),
        _ => None,
    }
}

pub(crate) fn read_theme_file(path: &Path) -> Result<Vec<u8>> {
    std::fs::read(path).map_err(|err| game_err!("modern theme: {}: {err}", path.display()))
}

pub(crate) fn read_verified_theme_file(path: &Path, sha256: &str) -> Result<Vec<u8>> {
    let bytes = read_theme_file(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != sha256 {
        return Err(game_err!("modern theme: SHA-256 differs for {}", path.display()));
    }
    Ok(bytes)
}

/// Go：`modern_story_portrait.go:21`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernStoryPortraitFrame {
    pub(crate) image: Option<Arc<Picture>>,
    pub(crate) hd_image: Option<Arc<Picture>>,
}

/// Go：`modern_story_portrait.go:27`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernStoryPortraitSet {
    pub(crate) has_hd: bool,
    pub(crate) portraits: BTreeMap<i64, ModernStoryPortraitFrame>,
    pub(crate) map_sprites: BTreeMap<i64, Vec<Option<Arc<Picture>>>>,
    pub(crate) map_sprites_hd: BTreeMap<i64, Vec<Option<Arc<Picture>>>>,
    pub(crate) map_sprite_feet: BTreeMap<i64, Vec<i64>>,
    pub(crate) terrain_hd: Option<super::modern_hd_terrain::ModernTerrainArt>,
    pub(crate) map_tilesets: BTreeMap<i64, Option<Arc<Picture>>>,
    pub(crate) battle_action_icons: Vec<Option<Arc<Picture>>>,
    /// Go `battleHUDPanel`（`modern_story_portrait.go:47`）：149×42 的戰鬥狀態欄面板，完全不透明。
    pub(crate) battle_hud_panel: Option<Arc<Picture>>,
    /// Go `battleAnimations`：FIGANI 動畫的 HD 畫格（按需解碼，見 `modern_hd_battle_assets.rs`）。
    pub(crate) battle_animations: BTreeMap<i64, ModernBattleHDResource>,
    /// Go `battleEffects`：FDOTHER 效果的 HD 畫格。
    pub(crate) battle_effects: BTreeMap<i64, ModernBattleHDResource>,
    /// Go `battleSurfaces`：以來源封存（`BG.DAT`、`TAI.DAT`）與資源編號為鍵的戰鬥背景與台座（按需解碼）。
    pub(crate) battle_surfaces: BTreeMap<String, BTreeMap<i64, ModernBattleSurfaceHD>>,
    pub(crate) map_overlays: Option<ModernMapOverlayHDResource>,
    /// Go `mapEffects`（`modern_story_portrait.go:54`）：FDOTHER #6 效果圖格的 HD 重繪。由 `load_map_overlay_art`
    /// （`modern_hd_map_overlay_assets.rs`，#334 B 片）載入；測試以合成的圖格組填入。
    pub(crate) map_effects: Option<ModernMapOverlayHDResource>,
    /// Go `mapStages`（`modern_story_portrait.go`）：第 23 章整張舞台底圖的 HD 重繪（鍵是 FDOTHER 資源 42）。由
    /// `load_map_stage`（`modern_hd_map_stage.rs`，#334 A 片）載入。
    pub(crate) map_stages: BTreeMap<i64, Arc<ModernMapStageHD>>,
    pub(crate) physical_sfx: BTreeMap<[i64; 2], Vec<u8>>,
    pub(crate) battle_presentation: Option<ModernBattlePresentationProfile>,
    /// Go `facilitySuccess`（`modern_story_portrait.go:29`）。
    pub(crate) facility_success: BTreeMap<i64, ModernFacilitySuccessBank>,
    /// Go `facilityScenes`（`modern_story_portrait.go:55`）。
    pub(crate) facility_scenes: BTreeMap<i64, Arc<ModernFacilityScene>>,
    /// Go `uiPanelIcons`（`modern_story_portrait.go:30`）：FDOTHER #5 面板圖格的 HD 重繪（十張，鍵是圖格索引）。
    /// 由 `load_ui_icon_art` 載入（#330 第六片）。
    pub(crate) ui_panel_icons: BTreeMap<i64, Arc<ModernUIPanelIcon>>,
    /// Go `uiServiceIcons`（`modern_story_portrait.go:31`）：服務選單圖示（40 張），鍵是（資源編號、圖格索引）。
    pub(crate) ui_service_icons: BTreeMap<[i64; 2], Arc<ModernHDServiceIcon>>,
    /// Go `uiEmbeddedIcons`：整備人數面板的內嵌圖示（鍵是 FDOTHER #5 的畫格索引 137）。
    pub(crate) ui_embedded_icons: BTreeMap<i64, Arc<ModernUIEmbeddedIcon>>,
    /// Go `notices`（`modern_story_portrait.go:58`）：延後檢查拒收的訊息，遊戲更新時取走顯示。複本共用同一份。
    pub(crate) notices: ModernThemeNotices,
}

#[derive(Deserialize)]
#[serde(tag = "role")]
enum PortraitCatalogEntry {
    #[serde(rename = "story_portrait_frame")]
    Base(PortraitAsset),
    #[serde(rename = "story_portrait_hd_frame")]
    Hd(PortraitAsset),
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
struct PortraitAsset {
    #[serde(default)]
    speaker_id: i64,
    #[serde(default)]
    frame: i64,
    mouth_state: String,
    status: String,
    consumer_contract: String,
    width: u32,
    height: u32,
    file: String,
    sha256: String,
}

impl ModernStoryPortraitSet {
    pub(crate) fn load_story_portraits(&mut self, catalog: &Path, root: &Path) -> Result<()> {
        let mut base = BTreeMap::new();
        let mut hd = BTreeMap::new();
        for entry in read_theme_catalog(catalog)? {
            let (asset, target, side, contract) = match entry {
                PortraitCatalogEntry::Base(asset) => (asset, &mut base, 80, "native_story_dialogue_rgba_overlay_v1"),
                PortraitCatalogEntry::Hd(asset) => (asset, &mut hd, 480, "native_story_dialogue_rgba_overlay_hd6_v1"),
                PortraitCatalogEntry::Other => continue,
            };
            let PortraitAsset {
                speaker_id,
                frame,
                mouth_state,
                status,
                consumer_contract,
                width,
                height,
                file,
                sha256,
            } = asset;
            if speaker_id < 0
                || frame != 0
                || mouth_state != "closed"
                || !matches!(status.as_str(), "runtime_candidate" | "runtime_ready")
                || consumer_contract != contract
                || (width, height) != (side, side)
            {
                return Err(game_err!("modern theme portrait {speaker_id} violates the static frame contract"));
            }
            if target.contains_key(&speaker_id) || theme_file_extension(&file) != Some("png") {
                return Err(game_err!("modern theme portrait {speaker_id} is duplicated or has an unsafe path"));
            }
            let bytes = read_verified_theme_file(&root.join(file), &sha256)?;
            let picture = decode_opaque_square_png(&bytes, side)
                .ok_or_else(|| game_err!("modern theme portrait {speaker_id}: invalid PNG geometry or opacity"))?;
            target.insert(speaker_id, Arc::new(picture));
        }
        if base.is_empty() {
            return Err(game_err!("modern theme catalog has no story portrait"));
        }
        if !hd.is_empty() && !hd.keys().eq(base.keys()) {
            return Err(game_err!("modern HD portrait group is incomplete"));
        }
        self.has_hd |= !hd.is_empty();
        self.portraits = base
            .into_iter()
            .map(|(id, image)| (id, ModernStoryPortraitFrame { image: Some(image), hd_image: hd.remove(&id) }))
            .collect();
        Ok(())
    }
}

#[cfg(test)]
#[path = "modern_story_portrait_test.rs"]
mod tests;
