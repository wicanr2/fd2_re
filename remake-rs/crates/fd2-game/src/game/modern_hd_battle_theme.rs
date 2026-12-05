//! Go 來源：`remake/cmd/fd2/modern_story_portrait.go:109`（`loadModernStoryPortraitSetWithProgress` 的戰鬥角色
//! 各段）與 `remake/cmd/fd2/modern_theme_parallel.go`（戰鬥畫格、戰鬥背景的分組載入）。
//!
//! #333 第一片：主題載入器補上戰鬥素材。清冊角色：`battle_animation_hd_set`、`battle_effect_hd_set`、
//! `battle_surface_hd`、`battle_presentation_profile`、`battle_physical_sfx_hd`、`battle_hud_panel`、
//! `battle_action_icon_set`。Go 在一個迴圈內逐項載入；Rust 的主題載入分成數個互相獨立的清冊掃描
//! （`load_story_portraits`、`load_map_art`、`load_facility_art`、`load_ui_icon_art`），這是其中一個。
//!
//! 載入只核對檔案、路徑、SHA-256、PNG 標頭與原生來源，不解碼戰鬥畫格與背景（#317）：解碼延到戰鬥結算前的預備。
//! 失敗時 `self` 不變（全有或全無）。

use std::path::Path;

use serde::Deserialize;

use super::*;

#[derive(Deserialize)]
#[serde(tag = "role")]
enum BattleCatalogEntry {
    #[serde(rename = "battle_animation_hd_set")]
    Animation(Box<ModernBattleThemeAsset>),
    #[serde(rename = "battle_effect_hd_set")]
    Effect(Box<ModernBattleThemeAsset>),
    #[serde(rename = "battle_surface_hd")]
    Surface(Box<ModernBattleThemeAsset>),
    #[serde(rename = "battle_presentation_profile")]
    Presentation(Box<ModernBattleThemeAsset>),
    #[serde(rename = "battle_physical_sfx_hd")]
    PhysicalSfx(Box<ModernBattleThemeAsset>),
    #[serde(rename = "battle_hud_panel")]
    HudPanel(Box<ModernBattleThemeAsset>),
    #[serde(rename = "battle_action_icon_set")]
    ActionIcons(Box<ModernBattleThemeAsset>),
    #[serde(other)]
    Other,
}

/// Go：`modern_theme_parallel.go:94`，`func modernThemeVisualScaleAllowed(asset modernThemeAsset) bool`
///
/// 戰鬥角色只有 `battle_animation_hd_set` 可以帶 `visual_scale_percent`（Go 另允許 `map_sprite_hd_set`，不在這裡）。
fn modern_theme_visual_scale_allowed(asset: &ModernBattleThemeAsset) -> bool {
    asset.visual_scale_percent.valid() && (asset.visual_scale_percent.0 == 0 || asset.role == "battle_animation_hd_set")
}

/// Go：`modern_story_portrait.go:253`，`battle_hud_panel` 一段。
fn load_modern_battle_hud_panel(
    present: Option<&Arc<Picture>>,
    asset: &ModernBattleThemeAsset,
    root: &Path,
) -> Result<Arc<Picture>> {
    if !matches!(asset.status.as_str(), "runtime_candidate" | "runtime_ready") {
        return Err(game_err!("modern battle HUD has unsupported status {:?}", asset.status));
    }
    if asset.consumer_contract != "battle_status_panel_149x42_v1" || asset.width != 149 || asset.height != 42 {
        return Err(game_err!("modern battle HUD violates the panel contract"));
    }
    if present.is_some() {
        return Err(game_err!("modern battle HUD is duplicated"));
    }
    if theme_file_extension(&asset.file) != Some("png") {
        return Err(game_err!("modern battle HUD has an unsafe path"));
    }
    let raw = fd2_formats::vfs::read(root.join(&asset.file)).map_err(|err| game_err!("modern battle HUD: {err}"))?;
    if sha256_hex(&raw) != asset.sha256 {
        return Err(game_err!("modern battle HUD has a sha256 mismatch"));
    }
    if png_dimensions(&raw) != Some((149, 42)) {
        return Err(game_err!("modern battle HUD has invalid PNG geometry"));
    }
    decode_opaque_png_with_size(&raw, 149, 42)
        .map(Arc::new)
        .ok_or_else(|| game_err!("modern battle HUD is not fully opaque"))
}

/// Go：`modern_story_portrait.go:200`，`battle_action_icon_set` 一段。
fn load_modern_battle_action_icons(
    present: &[Option<Arc<Picture>>],
    asset: &ModernBattleThemeAsset,
    root: &Path,
) -> Result<Vec<Option<Arc<Picture>>>> {
    if !matches!(asset.status.as_str(), "runtime_candidate" | "runtime_ready") {
        return Err(game_err!("modern action icons have unsupported status {:?}", asset.status));
    }
    if asset.consumer_contract != "battle_action_icons_4x28x26_v1"
        || asset.width != 28
        || asset.height != 26
        || asset.frame_count != 4
        || asset.files.len() != 4
        || asset.frame_sha256.len() != 4
        || asset.semantics.len() != 4
    {
        return Err(game_err!("modern action icons violate the set contract"));
    }
    for (index, semantic) in ["attack", "spell", "item", "wait"].into_iter().enumerate() {
        if asset.semantics[index] != semantic {
            return Err(game_err!("modern action icons have an invalid semantic order"));
        }
    }
    if !present.is_empty() {
        return Err(game_err!("modern action icons are duplicated"));
    }
    let mut icons = Vec::with_capacity(4);
    for (index, file) in asset.files.iter().enumerate() {
        if theme_file_extension(file) != Some("png") {
            return Err(game_err!("modern action icon {index} has an unsafe path"));
        }
        let raw =
            fd2_formats::vfs::read(root.join(file)).map_err(|err| game_err!("modern action icon {index}: {err}"))?;
        if sha256_hex(&raw) != asset.frame_sha256[index] {
            return Err(game_err!("modern action icon {index} has a sha256 mismatch"));
        }
        if png_dimensions(&raw) != Some((28, 26)) {
            return Err(game_err!("modern action icon {index} has invalid PNG geometry"));
        }
        let icon = decode_opaque_png_with_size(&raw, 28, 26)
            .ok_or_else(|| game_err!("modern action icon {index} is not fully opaque"))?;
        icons.push(Some(Arc::new(icon)));
    }
    Ok(icons)
}

impl ModernStoryPortraitSet {
    /// 戰鬥素材的清冊載入：HD 戰鬥畫格（FIGANI 動畫、FDOTHER 效果）、戰鬥背景與台座、呈現設定、撞擊音效、
    /// 狀態欄面板與指令圖示。全部成功才寫進 `self`；失敗時 `self` 不變。
    ///
    /// 動畫、效果、場景圖是三組互相獨立的載入（各只寫自己的表），各在一條執行緒上依清冊順序載入、遇錯即停；
    /// 回報的錯誤取清冊索引最小的那一個，和逐項依序載入時回報的錯誤相同（Go 的分組並行載入，
    /// `modern_theme_parallel.go`）。同時執行的條數最多用一半的處理器、最多三條，只有一條時依序載入。
    pub(crate) fn load_battle_art(&mut self, catalog: &Path, root: &Path) -> Result<()> {
        let mut animations = Vec::new();
        let mut effects = Vec::new();
        let mut surface_assets = Vec::new();
        let mut presentation = None::<ModernBattlePresentationProfile>;
        let mut sfx = BTreeMap::new();
        let mut hud = None::<Arc<Picture>>;
        let mut icons = Vec::new();
        let mut first_error: Option<(usize, GameError)> = None;
        let mut note = |index: usize, error: GameError| {
            if first_error.as_ref().is_none_or(|(at, _)| index < *at) {
                first_error = Some((index, error));
            }
        };
        for (index, entry) in read_theme_catalog::<BattleCatalogEntry>(catalog)?.into_iter().enumerate() {
            let (role, asset) = match entry {
                BattleCatalogEntry::Animation(asset) => ("battle_animation_hd_set", asset),
                BattleCatalogEntry::Effect(asset) => ("battle_effect_hd_set", asset),
                BattleCatalogEntry::Surface(asset) => ("battle_surface_hd", asset),
                BattleCatalogEntry::Presentation(asset) => (MODERN_BATTLE_PRESENTATION_ROLE, asset),
                BattleCatalogEntry::PhysicalSfx(asset) => (MODERN_PHYSICAL_SFX_ROLE, asset),
                BattleCatalogEntry::HudPanel(asset) => ("battle_hud_panel", asset),
                BattleCatalogEntry::ActionIcons(asset) => ("battle_action_icon_set", asset),
                BattleCatalogEntry::Other => continue,
            };
            let mut asset = *asset;
            asset.role = role.into();
            if !modern_theme_visual_scale_allowed(&asset) {
                note(index, game_err!("modern theme catalog: visual scale requires an HD character asset"));
                continue;
            }
            // 小項目依清冊順序載入；已經有較早的錯誤就不必再載。
            let small = |result: Result<()>, note: &mut dyn FnMut(usize, GameError)| {
                if let Err(error) = result {
                    note(index, error);
                }
            };
            match role {
                "battle_animation_hd_set" => animations.push((index, asset)),
                "battle_effect_hd_set" => effects.push((index, asset)),
                "battle_surface_hd" => surface_assets.push((index, asset)),
                MODERN_BATTLE_PRESENTATION_ROLE => small(
                    load_modern_battle_presentation(presentation.as_ref(), &asset, root)
                        .map(|p| presentation = Some(p)),
                    &mut note,
                ),
                MODERN_PHYSICAL_SFX_ROLE => small(load_modern_physical_sfx(&mut sfx, &asset, root), &mut note),
                "battle_hud_panel" => {
                    small(load_modern_battle_hud_panel(hud.as_ref(), &asset, root).map(|p| hud = Some(p)), &mut note)
                }
                _ => small(load_modern_battle_action_icons(&icons, &asset, root).map(|v| icons = v), &mut note),
            }
        }
        let notices = self.notices.clone();
        let cache = ModernBattleSurfaceCache::new(notices.clone());
        let load_banks = |assets: &[(usize, ModernBattleThemeAsset)]| {
            let mut banks = ModernBattleHDBanks { notices: notices.clone(), ..Default::default() };
            for (index, asset) in assets {
                if let Err(error) = load_modern_battle_hd_asset(&mut banks, asset, root) {
                    return (banks, Some((*index, error)));
                }
            }
            (banks, None)
        };
        let load_surfaces = |assets: &[(usize, ModernBattleThemeAsset)]| {
            let mut surfaces = BTreeMap::new();
            for (index, asset) in assets {
                if let Err(error) = load_modern_battle_surface_hd(&mut surfaces, asset, root, &cache) {
                    return (surfaces, Some((*index, error)));
                }
            }
            (surfaces, None)
        };
        // wasm32 沒有執行緒（R7 網頁版）：一個工作者就是同步執行，下面的 `thread::scope` 分支不會走到。
        let workers = if cfg!(target_arch = "wasm32") {
            1
        } else {
            std::thread::available_parallelism().map_or(1, |n| (n.get() / 2).clamp(1, 3))
        };
        let ((animation_banks, a), (effect_banks, e), (surfaces, s)) = if workers > 1 {
            std::thread::scope(|scope| {
                let animations = scope.spawn(|| load_banks(&animations));
                let surfaces = (workers > 2).then(|| scope.spawn(|| load_surfaces(&surface_assets)));
                let effects = load_banks(&effects);
                let surfaces =
                    surfaces.map_or_else(|| load_surfaces(&surface_assets), |h| h.join().expect("場景圖載入執行緒"));
                (animations.join().expect("動畫載入執行緒"), effects, surfaces)
            })
        } else {
            (load_banks(&animations), load_banks(&effects), load_surfaces(&surface_assets))
        };
        for (index, error) in [a, e, s].into_iter().flatten() {
            note(index, error);
        }
        if let Some((_, error)) = first_error {
            return Err(error);
        }
        validate_modern_physical_sfx_group(&sfx)?;
        self.has_hd |=
            !animation_banks.animations.is_empty() || !effect_banks.effects.is_empty() || !surfaces.is_empty();
        self.battle_animations = animation_banks.animations;
        self.battle_effects = effect_banks.effects;
        self.battle_surfaces = surfaces;
        self.battle_presentation = presentation;
        self.physical_sfx = sfx;
        self.battle_hud_panel = hud;
        self.battle_action_icons = icons;
        Ok(())
    }
}

#[cfg(test)]
#[path = "modern_hd_battle_theme_test.rs"]
mod tests;
