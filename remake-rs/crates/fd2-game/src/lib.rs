//! 《炎龍騎士團 2》重製引擎的遊戲狀態機（R4，見 `docs/goal/120-goal-rust-r4-game-state-split-20261114.md`）。
//!
//! 對應凍結 Go 版 `remake/cmd/fd2` 的流程部分：給定狀態、輸入與亂數就有固定結果，不依賴 Bevy。
//! 畫面、音訊與平台在 `fd2-app`（R5）。模組結構與移植狀態見 `PORTING.md`、`PORTING.json`。

// 函式 doc 逐字保留 Go 註解（含條列與縮排），不改寫成 Markdown 慣例。
#![allow(clippy::doc_lazy_continuation, clippy::doc_overindented_list_items)]
// 簽名逐一對應 Go 版：參數個數與 callback 型別照 Go 保留（同 fd2-rules 的 crate 層設定）。
#![allow(clippy::too_many_arguments, clippy::type_complexity)]
// R4 階段 2 已移植完骨架範圍；`Game::update` 還沒有公開入口呼叫，R8 範圍的函式與欄位也尚未接上，
// 拿掉會出現約 900 個未使用警告（2026-11-15 試算）。階段 3 接上無畫面驅動端後再逐項清理並移除。
#![allow(unused, dead_code, unreachable_code, clippy::todo)]

pub mod game;
pub mod go_ebiten_keys;
mod go_json_float;
mod go_unicode;
mod go_x_image_font;
#[cfg(test)]
#[allow(dead_code)]
mod test_support;

pub use game::{Game, PlayerRunner, RunnerStep, open_run_log, package_self_check, run_log_printf};

/// 手機版只從指定目錄下的 FD2/assets 載入，不搜尋工作目錄。存檔綁到另一個私人目錄。
#[cfg(any(target_os = "android", target_os = "ios", test))]
pub fn init_mobile_dirs(root: &std::path::Path, documents: &std::path::Path) -> std::io::Result<()> {
    use std::io::{Error, ErrorKind};
    if !root.is_absolute() || !documents.is_absolute() {
        return Err(Error::new(ErrorKind::InvalidInput, "手機資料目錄必須是絕對路徑"));
    }
    let path = root.join("fd2_re");
    let bundle = documents.join("FD2");
    let assets = bundle.join("assets");
    for rel in ["manifest.json", "music_catalog.json", "themes/modern/catalog.json", "fonts/cjk.ttc"] {
        let file = assets.join(rel);
        if !fd2_formats::vfs::metadata(&file).is_ok_and(|m| m.is_file() && m.len() != 0) {
            return Err(Error::new(ErrorKind::NotFound, format!("找不到手機版素材 {}", file.display())));
        }
    }
    let dir = path.to_str().ok_or_else(|| Error::new(ErrorKind::InvalidInput, "無效的資料目錄"))?;
    let mut cached = game::USER_DATA_DIR_CACHED.write().unwrap();
    if !cached.is_empty() && cached.as_str() != dir {
        return Err(Error::new(ErrorKind::AlreadyExists, "遊戲已使用另一個資料目錄"));
    }
    fd2_formats::vfs::create_dir_all(&path)?;
    if game::MOBILE_ROOT.get_or_init(|| bundle.clone()) != &bundle {
        return Err(Error::new(ErrorKind::AlreadyExists, "遊戲已使用另一個素材目錄"));
    }
    *cached = dir.to_owned();
    Ok(())
}
