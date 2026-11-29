//! Go 來源：`remake/cmd/fd2/modern_hd_ui_embedded_icon.go`（119 行）。
//!
//! #330 第六片：整備人數面板的內嵌圖示（FDOTHER #5 的 137 號畫格裡 20..44、22..40 的人頭符號，144×108 帶 alpha）的
//! 載入器與來源核對。載入器由清冊掃描（[`ModernStoryPortraitSet::load_ui_icon_art`]）呼叫。

use std::path::Path;

use super::*;

/// Go：`modern_hd_ui_embedded_icon.go:18`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernUIEmbeddedIcon {
    pub(crate) native: ModernLMIHDDescriptor,
    pub(crate) source: Rectangle,
    pub(crate) picture: Arc<Picture>,
    pub(crate) digest: [u8; 32],
}

/// Go：`modern_hd_preparation_counts.go:15`，`const preparationCountFrameSHA`
pub(crate) const PREPARATION_COUNT_FRAME_SHA: &str = "7768d4b208a32a48a0fc92998dd7f8f67e356e45156154d45828c3fd692b50a6";
/// Go：`modern_hd_preparation_counts.go:16`，`const preparationCountMaskSHA`
pub(crate) const PREPARATION_COUNT_MASK_SHA: &str = "ca901af74c6f663d21624279a281d0361cbab4cac12203b8b4cc624e08a27df8";

/// Go：`modern_hd_ui_embedded_icon.go:25`，`func preparationCountIconDescriptor() modernLMIHDDescriptor`
pub(crate) fn preparation_count_icon_descriptor() -> ModernLMIHDDescriptor {
    ModernLMIHDDescriptor { index: 137, width: 86, height: 86, pixels_sha256: PREPARATION_COUNT_FRAME_SHA.to_string() }
}

/// Go：`modern_hd_preparation_counts.go:25`，`func preparationCountSourceMatches(frame fdother.Frame) bool`
pub(crate) fn preparation_count_source_matches(frame: &fdother::Frame) -> bool {
    if frame.width != 86 || frame.height != 86 || frame.indexed.len() != 86 * 86 || frame.mask.len() != 86 * 86 {
        return false;
    }
    sha256_hex(&frame.indexed) == PREPARATION_COUNT_FRAME_SHA && sha256_hex(&frame.mask) == PREPARATION_COUNT_MASK_SHA
}

/// Go：`modern_hd_ui_embedded_icon.go:29`，`func loadModernUIEmbeddedIcon(set *modernStoryPortraitSet, asset modernThemeAsset, root string) error`
///
/// 簽名改寫：`set` 是暫存集合（成功才併回）；`sources` 是原版來源快取。圖片要有真的 alpha：最小值 0、最大值 255。
pub(crate) fn load_modern_ui_embedded_icon(
    set: &mut ModernStoryPortraitSet,
    asset: &ModernUIIconAsset,
    root: &Path,
    sources: &mut UiIconSources,
) -> Result<()> {
    let d = preparation_count_icon_descriptor();
    let proven = asset.role == "native_ui_embedded_icon_hd"
        && ui_icon_status_ok(&asset.status)
        && asset.source_archive == "FDOTHER.DAT"
        && asset.source_resource == 5
        && asset.source_metadata_sha256 == MODERN_UI_PANEL_ICON_METADATA_SHA
        && asset.consumer_contract == "native_embedded_ui_icon_hd6_v1"
        && asset.layout_policy == "native_frame_source_rect_hd6"
        && asset.alpha_contract == "true_alpha"
        && (asset.width, asset.height) == (144, 108)
        && asset.native_lmi_frames.len() == 1
        && asset.native_lmi_frames[0] == d
        && asset.native_source_rect == [20, 22, 44, 40];
    if !proven {
        return Err(GameError::new("modern HD embedded UI icon: unproved source contract"));
    }
    if set.ui_embedded_icons.contains_key(&137) {
        return Err(GameError::new("modern HD embedded UI icon: duplicate source"));
    }
    if theme_file_extension(&asset.file) != Some("png")
        || theme_file_extension(&asset.master_file) != Some("png")
        || asset.source_files.len() != 1
        || asset.source_files[0] != asset.master_file
        || asset.source_sha256.len() != 1
    {
        return Err(GameError::new("modern HD embedded UI icon: unsafe PNG provenance"));
    }
    if !is_sha256_hex(&asset.source_sha256[0]) {
        return Err(GameError::new("modern HD embedded UI icon: invalid master provenance"));
    }
    let entries = sources.item_panel_entries("modern HD embedded UI icon: original metadata differs")?;
    if !entries.frames.get(&137).is_some_and(preparation_count_source_matches) {
        return Err(GameError::new("modern HD embedded UI icon: original frame or mask differs"));
    }
    let raw = read_theme_file(&root.join(&asset.file))?;
    if sha256_hex(&raw) != asset.sha256 {
        return Err(GameError::new("modern HD embedded UI icon: PNG SHA differs"));
    }
    if png_dimensions(&raw) != Some((144, 108)) {
        return Err(GameError::new("modern HD embedded UI icon: PNG geometry differs"));
    }
    let picture =
        decode_png_picture(&raw).ok_or_else(|| GameError::new("modern HD embedded UI icon: PNG cannot be decoded"))?;
    let alphas = picture.read_pixels().as_chunks::<4>().0.iter().map(|pixel| pixel[3]);
    let (min, max) = alphas.fold((255u8, 0u8), |(min, max), a| (min.min(a), max.max(a)));
    if min != 0 || max != 255 {
        return Err(GameError::new("modern HD embedded UI icon: real alpha unavailable"));
    }
    let digest = sha256_bytes(picture.read_pixels());
    set.ui_embedded_icons.insert(
        137,
        Arc::new(ModernUIEmbeddedIcon { native: d, source: rect(20, 22, 44, 40), picture: Arc::new(picture), digest }),
    );
    Ok(())
}

/// Missing optional artwork retains the original count symbol. A changed
/// registered source must never reuse the previous material from the cache.
///
/// Go：`modern_hd_ui_embedded_icon.go:108`，`func modernPreparationCountIcon(ui *nativePreparationUIAssets, set *modernStoryPortraitSet) (*modernUIEmbeddedIcon, error)`
///
/// 簽名改寫：沒有圖示回 `Ok(None)`（Go 的 `nil, nil`）。
pub(crate) fn modern_preparation_count_icon(
    ui: Option<&NativePreparationUIAssets>,
    set: Option<&ModernStoryPortraitSet>,
) -> Result<Option<Arc<ModernUIEmbeddedIcon>>> {
    let Some(icon) = set.and_then(|set| set.ui_embedded_icons.get(&137)) else {
        return Ok(None);
    };
    let changed = || GameError::new("modern HD embedded UI icon: changed count-symbol source");
    let upper_left = ui.and_then(|ui| ui.roster.as_ref()).map(|roster| &roster.upper_left);
    if !upper_left.is_some_and(preparation_count_source_matches)
        || icon.native != preparation_count_icon_descriptor()
        || icon.source != rect(20, 22, 44, 40)
        || icon.picture.bounds() != rect(0, 0, 144, 108)
        || sha256_bytes(icon.picture.read_pixels()) != icon.digest
    {
        return Err(changed());
    }
    Ok(Some(icon.clone()))
}
