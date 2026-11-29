//! Go 來源：`remake/cmd/fd2/modern_hd_facility_success_assets.go`（125 行）。
//!
//! #330 第一片：商店與教會復活的成功頭像組（`facility_success_portrait_hd_set`）素材載入與群組檢查。播放它的
//! `drawModernHDFacilitySuccess` 依賴 HD 文字擷取，屬下一片。

use std::path::Path;

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_facility_success_assets.go:15`
///
/// `frames[i].hd_image` 與 `pictures[i]` 是同一個 `Arc`（Go 比指標）。`scene`、`scene_image` 在整組驗證完才連結
/// （`link_modern_facility_success_scenes`），因為場景的配對記錄要先寫完才能共用。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernFacilitySuccessBank {
    pub(crate) pictures: Vec<Arc<Picture>>,
    pub(crate) digests: Vec<[u8; 32]>,
    pub(crate) frames: Vec<ModernStoryPortraitFrame>,
    pub(crate) native: Vec<ModernLMIHDDescriptor>,
    pub(crate) base_file: String,
    pub(crate) base_sha: String,
    pub(crate) scene: Option<Arc<ModernFacilityScene>>,
    pub(crate) scene_image: Option<Arc<Picture>>,
}

/// Go：`modern_hd_facility_success_assets.go:25`，`func facilitySuccessShape(resource int) (count, width, height, offset int, roi image.Rectangle)`
///
/// 不認得的資源回傳全零（Go 的具名回傳零值）。
pub(crate) fn facility_success_shape(resource: i64) -> (i64, i64, i64, i64, Rectangle) {
    match resource {
        12 => (5, 25, 17, 0x10bb, rect(253, 181, 385, 264)),
        29 => (1, 16, 19, 0x0f63, rect(278, 165, 397, 239)),
        63 => (7, 65, 31, 0x0e3c, rect(254, 202, 390, 293)),
        14 => (9, 3, 6, 0x0576, rect(156, 180, 192, 227)),
        _ => (0, 0, 0, 0, Rectangle::default()),
    }
}

/// Catalog declarations bind the original indexed entries, not their PNG colors.
///
/// Go：`modern_hd_facility_success_assets.go:40`，`func loadModernFacilitySuccessBank(set *modernStoryPortraitSet, a modernThemeAsset, root string) error`
pub(crate) fn load_modern_facility_success_bank(
    set: &mut ModernStoryPortraitSet,
    a: &ModernFacilityAsset,
    root: &Path,
) -> Result<()> {
    let resource = a.source_resource;
    let (count, w, h, offset, _) = facility_success_shape(resource);
    let invalid = || game_err!("modern facility success {resource}: invalid contract");
    if count == 0
        || a.role != "facility_success_portrait_hd_set"
        || !matches!(a.status.as_str(), "runtime_candidate" | "runtime_ready")
        || a.consumer_contract != "native_facility_success_portrait_hd6_v1"
        || a.source_archive != "FDOTHER.DAT"
        || a.source_metadata_sha256 != modern_facility_metadata(resource)
        || a.width != 480
        || a.height != 480
        || a.alpha_contract != "opaque"
        || a.cycle_policy != "native_timeline"
        || a.layout_policy != "native_portrait_patch_hd6"
        || a.frame_count != count
        || a.files.len() as i64 != count
        || a.frame_sha256.len() as i64 != count
        || a.native_lmi_frames.len() as i64 != count
        || !(2..=3).contains(&a.source_files.len())
        || a.source_sha256.len() != a.source_files.len()
        || a.source_files.get(1) != Some(&a.master_file)
        || a.native_source_rect != [offset % 320, offset / 320, 80, 80]
    {
        return Err(invalid());
    }
    if set.facility_success.contains_key(&resource) {
        return Err(game_err!("modern facility success: duplicate resource"));
    }
    let mut bank = ModernFacilitySuccessBank {
        native: a.native_lmi_frames.clone(),
        base_file: a.source_files[0].clone(),
        base_sha: a.source_sha256[0].clone(),
        ..Default::default()
    };
    let mut seen = BTreeSet::new();
    for (i, name) in a.files.iter().enumerate() {
        let d = &a.native_lmi_frames[i];
        if d.index != 23 + i as i64
            || d.width != w
            || d.height != h
            || d.pixels_sha256.len() != 64
            || theme_file_extension(name) != Some("png")
            || !seen.insert(name.as_str())
        {
            return Err(game_err!("modern facility success: invalid source or path"));
        }
        let raw = read_theme_file(&root.join(name))?;
        if sha256_hex(&raw) != a.frame_sha256[i] {
            return Err(game_err!("modern facility success: sha256 mismatch"));
        }
        if png_dimensions(&raw) != Some((480, 480)) {
            return Err(game_err!("modern facility success: invalid geometry"));
        }
        let picture = decode_opaque_png_with_size(&raw, 480, 480)
            .ok_or_else(|| game_err!("modern facility success: nonopaque pixel"))?;
        bank.digests.push(Sha256::digest(&picture.pix).into());
        let picture = Arc::new(picture);
        bank.frames.push(ModernStoryPortraitFrame { image: None, hd_image: Some(picture.clone()) });
        bank.pictures.push(picture);
    }
    set.facility_success.insert(resource, bank);
    set.has_hd = true;
    Ok(())
}

/// Go：`modern_hd_facility_success_assets.go:96`，`func validateModernFacilitySuccessBanks(set *modernStoryPortraitSet) error`
///
/// 簽名改寫：Go 在這裡順便把 `b.scene`、`b.sceneImage` 指向場景；Rust 拆到
/// `link_modern_facility_success_scenes`（場景的配對記錄寫完之後）。
pub(crate) fn validate_modern_facility_success_banks(set: &ModernStoryPortraitSet) -> Result<()> {
    if set.facility_success.is_empty() {
        return Ok(());
    }
    if set.facility_success.len() != 4 {
        return Err(game_err!("modern facility success: incomplete four-resource group"));
    }
    for resource in [12, 29, 63, 14] {
        let (Some(b), Some(s)) = (set.facility_success.get(&resource), set.facility_scenes.get(&resource)) else {
            return Err(game_err!("modern facility success: base scene differs"));
        };
        if s.file != b.base_file || s.sha256 != b.base_sha {
            return Err(game_err!("modern facility success: base scene differs"));
        }
        let (_, _, _, offset, roi) = facility_success_shape(resource);
        let (ox, oy) = (offset % 320 * 6, offset / 320 * 6);
        for f in &b.frames {
            let Some(image) = f.hd_image.as_ref() else {
                return Err(game_err!("modern facility success: change escaped edit region"));
            };
            for y in 0..480 {
                let scene_row = |x0: i64, x1: i64| {
                    let from = (((oy + y) * s.image.width + ox + x0) * 4) as usize;
                    from..from + ((x1 - x0) * 4) as usize
                };
                let frame_row = |x0: i64, x1: i64| {
                    let from = ((y * 480 + x0) * 4) as usize;
                    from..from + ((x1 - x0) * 4) as usize
                };
                // 範圍內的像素不比；其餘必須和場景同一位置逐像素相同。
                let spans: &[(i64, i64)] =
                    if (roi.min.y..roi.max.y).contains(&y) { &[(0, roi.min.x), (roi.max.x, 480)] } else { &[(0, 480)] };
                for &(x0, x1) in spans {
                    if image.pix[frame_row(x0, x1)] != s.image.pix[scene_row(x0, x1)] {
                        return Err(game_err!("modern facility success: change escaped edit region"));
                    }
                }
            }
        }
    }
    Ok(())
}

/// Go 在 `validateModernFacilitySuccessBanks` 末尾寫的 `b.scene, b.sceneImage = s, s.image`。
pub(crate) fn link_modern_facility_success_scenes(set: &mut ModernStoryPortraitSet) {
    for (resource, bank) in &mut set.facility_success {
        if let Some(scene) = set.facility_scenes.get(resource) {
            bank.scene_image = Some(scene.image.clone());
            bank.scene = Some(scene.clone());
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_facility_success_assets_test.rs"]
mod tests;
