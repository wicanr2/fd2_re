//! 《炎龍騎士團 2》重製（Rust 版）主程式，對應 Go `remake/cmd/fd2` 的 `main()`（`main.go:13466`）。
//!
//! Go 的 `applyPackagedPlayerDefaults`（`packaged_startup.go:22`）在 `FD2_CAMPAIGN` 完全沒有設定時把它設成
//! `canonical`；明確設成空字串是測試與工具停用戰役的契約，不覆蓋。工作區禁用 `unsafe`，不能在行程內改環境變數，
//! 所以這裡以同一個執行檔、補上該變數重新啟動一次，結束碼照傳。

#[cfg(not(target_arch = "wasm32"))]
use std::process::ExitCode;

#[cfg(not(target_arch = "wasm32"))]
use fd2_app::BUILD_VERSION as VERSION;

/// R7 網頁版：沒有環境變數與子行程。`index.html` 先把資產包放進全域 `fd2Pak` 再載入 wasm，戰役固定用 `canonical`
/// （Go `applyPackagedPlayerDefaults` 在 js/wasm 底下的結果，見 `fd2-game` 的 `load_game`）。
#[cfg(target_arch = "wasm32")]
fn main() {
    fd2_app::web::start();
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> ExitCode {
    // Windows 完整包也允許直接開 fd2.exe。只認執行檔旁的完整包標記，保留明確指定的路徑。
    #[cfg(target_os = "windows")]
    if let Ok(exe) = std::env::current_exe()
        && let Some(root) = exe.parent()
        && root.join("FD2-LOCAL-FULL.json").is_file()
    {
        let mut child = std::process::Command::new(&exe);
        let mut restart = false;
        for (key, dir) in [("FD2_ASSET_PACK", "pack"), ("FD2_MODERN_THEME_PACK", "modern")] {
            if std::env::var_os(key).is_none() && root.join(dir).is_dir() {
                child.env(key, root.join(dir));
                restart = true;
            }
        }
        if restart {
            if std::env::var_os("FD2_CAMPAIGN").is_none() {
                child.env("FD2_CAMPAIGN", "canonical");
            }
            let status = child.args(std::env::args_os().skip(1)).status().expect("啟動本機完整版");
            return ExitCode::from(status.code().unwrap_or(1).clamp(0, 255) as u8);
        }
    }
    // Go `main` 的第一步（`main.go:13499`）：FD2_PACKAGE_SELF_CHECK=1 時只驗封包資料，不開視窗。
    if std::env::var("FD2_PACKAGE_SELF_CHECK").as_deref() == Ok("1") {
        return match fd2_game::package_self_check() {
            Ok(()) => {
                println!("FD2 {VERSION} 封裝自我檢查通過");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("封裝自我檢查失敗: {err}");
                ExitCode::FAILURE
            }
        };
    }
    #[cfg(target_os = "ios")]
    {
        let home = std::env::var_os("HOME").expect("iOS App 容器");
        let home = std::path::PathBuf::from(home);
        if let Err(error) =
            fd2_game::init_mobile_dirs(&home.join("Library/Application Support"), &home.join("Documents"))
        {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if std::env::var_os("FD2_CAMPAIGN").is_none() {
        let exe = std::env::current_exe().expect("取得執行檔路徑");
        let status = std::process::Command::new(exe)
            .args(std::env::args_os().skip(1))
            .env("FD2_CAMPAIGN", "canonical")
            .status()
            .expect("重新啟動");
        return ExitCode::from(status.code().unwrap_or(1).clamp(0, 255) as u8);
    }
    // Go `main` 在建立視窗前呼叫 `openRunLog()`（`main.go:13506`）。
    fd2_game::open_run_log(VERSION);
    match fd2_app::shell::run() {
        bevy::app::AppExit::Success => ExitCode::SUCCESS,
        bevy::app::AppExit::Error(code) => ExitCode::from(code.get()),
    }
}
