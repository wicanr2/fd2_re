//! Bevy 外殼（docs/goal/119 的 R5 起逐步填入）。
//!
//! R5 階段 4（r5w）：視窗、畫格呈現（[`video`]）、輸入對應（[`input`]）、Ebiten 的 TPS 時鐘（[`clock`]）、
//! 腳本驅動的驗證（[`script`]）與 Bevy 主迴圈（[`shell`]）。遊戲狀態與 CPU 畫格在 `fd2-game`。
//! R5 階段 4（r5o）：音訊解碼與播放（[`audio`]）。
//! R5 階段 4（r5v）：照 Go 移植的音訊解碼鏈，`rust-port-no-go-stdlib` 的具名例外：[`go_vorbis`]
//! （jfreymuth/vorbis v1.0.2）、[`go_oggvorbis`]（jfreymuth/oggvorbis v1.0.5）、[`go_ebiten_audio`]
//! （Ebiten v2.6.6 的 `audio/vorbis`、`audio/wav`、`audio/internal/convert`），以及它們共用的 Go `io` 契約
//! [`go_io`]。原授權在各模組文件與 `third_party/`。

/// 封包的版本字串，對應 Go 的 `buildVersion`（`-ldflags "-X main.buildVersion=..."`）。封包腳本（`remake-rs/packaging/`）
/// 以編譯期環境變數 `FD2_BUILD_VERSION` 傳入根目錄 `VERSION` 檔的內容；沒有設定的開發建置退回 Cargo 套件版本。
/// Go 用在自我檢查訊息、執行紀錄與視窗標題（`main.go:13503`～`13514`）。
pub const BUILD_VERSION: &str = match option_env!("FD2_BUILD_VERSION") {
    Some(version) => version,
    None => env!("CARGO_PKG_VERSION"),
};

pub mod audio;
pub mod clock;
pub mod go_ebiten_audio;
pub mod go_io;
pub mod go_oggvorbis;
pub mod go_vorbis;
// R5 階段 5（r5g）：GPU 加速模式（顯示清單的 GPU 合成器與外殼接線）。
pub mod gpu;
pub mod gpu_shell;
pub mod input;
pub mod script;
pub mod shell;
pub mod video;
// R7：網頁版入口（wasm32-unknown-unknown）。
#[cfg(target_arch = "wasm32")]
pub mod web;

/// 原生 Android 由 NativeActivity 呼叫，與桌面共用 Bevy 外殼。
#[cfg(target_os = "android")]
#[bevy::prelude::bevy_main]
fn main() {
    let Some(app) = bevy::android::ANDROID_APP.get() else { return };
    let (Some(root), Some(files)) = (app.internal_data_path(), app.external_data_path()) else {
        eprintln!("Android 資料目錄無法使用");
        return;
    };
    if let Err(error) = fd2_game::init_mobile_dirs(&root, &files) {
        eprintln!("{error}");
        return;
    }
    fd2_game::open_run_log(BUILD_VERSION);
    shell::run();
}
