//! 虛擬檔案系統（R7 網頁版，docs/goal/119 階段 R7；使用者 2026-12-05 定案）。
//!
//! 全工作區的正式程式碼讀寫檔案一律走這一層，不直接呼叫 `std::fs`。
//!
//! | 目標 | 實作 |
//! |---|---|
//! | 桌面（非 wasm32） | 直接重新匯出 `std::fs` 的函式與型別。傳回同一種 `std::io::Error`，錯誤訊息文字與直接呼叫 `std::fs` 完全相同（許多錯誤字串照 Go 輸出，測試會比對）。 |
//! | wasm32 | [`web`]：讀取先查可寫層再查資產包，寫入進可寫層並同步存進 `localStorage`，結構照 Go 網頁版 `remake/web/index.html`，見 [`mem`]。 |
//!
//! 可攜的核心（[`mem`]、[`pak`]）所有目標都編譯，桌面的單元測試直接測它。
//!
//! 提供的操作是正式程式碼實際用到的那一組：`read`、`read_to_string`、`write`、`create_dir_all`、`rename`、
//! `remove_file`、`metadata`、`canonicalize`、`read_dir`，型別 `File`、`OpenOptions`、`Metadata`、`ReadDir`、
//! `DirEntry`。新增呼叫點需要別的操作時，兩個後端一起補。

pub mod mem;
pub mod pak;

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::*;

#[cfg(target_arch = "wasm32")]
pub mod web;
#[cfg(target_arch = "wasm32")]
pub use web::*;

#[cfg(test)]
mod tests;
