//! 平台差異墊片（R7 網頁版，`wasm32-unknown-unknown`）。
//!
//! `std::time::Instant::now()`、`SystemTime::now()` 與 `std::process::id()` 在 `wasm32-unknown-unknown` 上沒有實作，
//! 呼叫就 panic。桌面（非 wasm32）直接重新匯出標準函式庫的型別，行為與直接用 `std::time` 完全相同；
//! wasm32 改用 `web-time`（底層是瀏覽器的 `performance.now()` 與 `Date.now()`），介面與標準函式庫一致。
//!
//! 全工作區的正式程式碼取得時間與行程編號一律走這裡，不直接呼叫 `std::time` 的 `now()` 與 `std::process::id()`。

#[cfg(not(target_arch = "wasm32"))]
pub use std::time::{Instant, SystemTime, UNIX_EPOCH};
#[cfg(target_arch = "wasm32")]
pub use web_time::{Instant, SystemTime, UNIX_EPOCH};

/// 行程編號，用來讓暫存檔名不與其他行程相撞。瀏覽器沒有行程編號，回 0（暫存檔名另有遞增序號保證不重複）。
pub fn process_id() -> u32 {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::process::id()
    }
    #[cfg(target_arch = "wasm32")]
    {
        0
    }
}

/// 從 Unix 紀元起算的奈秒數（Go `time.Now().UnixNano()`）；時鐘早於紀元時回 0。
pub fn unix_nanos() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos() as i64).unwrap_or(0)
}
