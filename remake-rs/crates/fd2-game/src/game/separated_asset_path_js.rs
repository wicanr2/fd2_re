//! Go 來源：`remake/cmd/fd2/separated_asset_path_js.go`（build tag `js`）。
//!
//! R7 網頁版：桌面版用 `FD2_ASSET_PACK` 把原版衍生資產與公開庫資產分成兩個命名空間；瀏覽器沒有環境變數，
//! 所以改用固定前綴。兩邊各有 `fonts`／`maps`／`music`／`portraits`／`sfx`／`sprites`／`ui` 七個同名目錄，
//! 混在同一個路徑底下會互相蓋掉。

use super::*;

/// 網頁版取用分離素材的路徑前綴（Go `separatedAssetPackPrefix`）。
pub(crate) const SEPARATED_ASSET_PACK_PREFIX: &str = "pack";

/// Go：`separated_asset_path_js.go:14`，`func separatedAssetPath(relative string) string`
pub(crate) fn separated_asset_path(relative: &str) -> String {
    join_path(&[SEPARATED_ASSET_PACK_PREFIX, relative])
}
