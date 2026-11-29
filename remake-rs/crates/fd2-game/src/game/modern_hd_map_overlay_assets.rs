//! Go 來源：`remake/cmd/fd2/modern_hd_map_overlay_assets.go`（196 行）。
//!
//! 骨架：Go 檔的 5 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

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
