//! Go 來源：`remake/cmd/fd2/assets_glob_js.go`（網頁版的 `assetGlob`，build tag `js`）。
//!
//! R7 網頁版：HTTP 沒有「列目錄」，wasm32 底下也沒有檔案系統可掃。Go 把萬用字元查找改成對
//! `tools/build_asset_manifest.py` 產生的索引（只收 `figani`、`portraits`、`sprites` 三個目錄）做 `path.Match`。
//! Rust 的虛擬檔案系統（`fd2_formats::vfs`）直接用資產包的目錄結構列目錄，所以沿用桌面版的 [`glob`]
//! （「目錄固定、檔名含 `*`」的子集，結果依檔名排序），不需要另一份索引，也不限於三個目錄。
//!
//! 網頁版的路徑是相對於資產包根目錄的 `assets/…`，沒有桌面版的五層查找（使用者資料夾、AppDir、bundle、執行檔旁、
//! cwd）。目錄不存在或樣式不支援時回空，呼叫端本來就把「找不到成對資源」當成失敗即關閉。

use super::assets_glob_native::glob;

/// Go：`assets_glob_js.go`，`func assetGlob(pattern string) []string`
pub(crate) fn asset_glob(pattern: &str) -> Vec<String> {
    glob(pattern)
}
