//! Go 來源：`remake/cmd/fd2/run_log.go`（74 行）。
//!
//! run_log.go — 玩家版執行紀錄。
//!
//! Windows 正式版以 -H=windowsgui 建置，沒有主控台；程式崩潰時 Go runtime 寫到
//! stderr 的 panic 與 fatal error 會整段遺失。這裡在啟動時把 stderr 與標準 log
//! 導向使用者資料夾的 fd2-run.log（前一次執行保留為 fd2-run.prev.log），並在
//! 每個 Update 尾端記錄 loadErr／狀態訊息的變化，讓玩家回報時能附上當時的錯誤。
//!
//! Rust 的對應：沒有 Go runtime 寫 fd 2 的堆疊，改裝 panic hook 把 panic 訊息與回溯寫進同一檔。Windows 的
//! `SetStdHandle` 轉向（Go `redirectProcessStderr`）沒有移植，`eprintln!` 仍寫原本的 stderr。

use super::*;
use std::io::Write as _;

/// Go：`run_log.go:18`
pub(crate) const RUN_LOG_NAME: &str = "fd2-run.log";

/// Go：`run_log.go:19`
pub(crate) const RUN_LOG_PREV_NAME: &str = "fd2-run.prev.log";

/// Windows 版預設啟用（`FD2_RUN_LOG=0` 關閉）；其他平台要 `FD2_RUN_LOG=1` 才啟用。
///
/// Go：`run_log_windows.go:12` 與 `run_log_other.go:9`，`func runLogWanted() bool`
pub(crate) fn run_log_wanted() -> bool {
    let value = std::env::var("FD2_RUN_LOG").unwrap_or_default();
    if cfg!(windows) { value != "0" } else { value == "1" }
}

/// 啟動時開執行紀錄：舊檔改名成 `fd2-run.prev.log`，新檔寫一行啟動資訊，再裝 panic hook。失敗時不影響遊戲啟動。
/// `version` 由外殼給（Go 的 `buildVersion`）。
///
/// Go：`run_log.go:25`，`func openRunLog()`
///
/// Go 的啟動行另寫主機時間；`fd2-game` 不讀主機時間（KNOWN_DIFFERENCES `run-log-no-wall-timestamp`），不寫。
pub fn open_run_log(version: &str) {
    if !run_log_wanted() || RUN_LOG_FILE.read().unwrap().is_some() {
        return;
    }
    let path = user_data_path(RUN_LOG_NAME);
    if file_exists(&path) {
        let _ = fd2_formats::vfs::rename(&path, user_data_path(RUN_LOG_PREV_NAME));
    }
    let Ok(mut file) = fd2_formats::vfs::OpenOptions::new().create(true).write(true).truncate(true).open(&path) else {
        return;
    };
    let _ = writeln!(file, "FD2 {version} {}/{} rust start", std::env::consts::OS, std::env::consts::ARCH);
    *RUN_LOG_FILE.write().unwrap() = Some(file);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // 鎖可能在 panic 的執行緒手上；拿不到就略過，不讓 hook 自己卡住。
        if let Ok(mut guard) = RUN_LOG_FILE.try_write()
            && let Some(file) = guard.as_mut()
        {
            let _ = writeln!(file, "panic: {info}\n{}", std::backtrace::Backtrace::force_capture());
            let _ = file.flush();
        }
        previous(info);
    }));
}

/// Go：`run_log.go:22`
///
/// Go 會在執行期改寫這個套件層變數，Rust 以 `RwLock` 包住。
pub(crate) static RUN_LOG_FILE: LazyLock<RwLock<Option<fd2_formats::vfs::File>>> =
    LazyLock::new(|| RwLock::new(Default::default()));

/// runLogTrace 記錄玩家看得到的錯誤與狀態訊息轉換；同一訊息不重複寫。
///
/// Go：`run_log.go:47`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RunLogTrace {
    pub(crate) load_err: String,
    pub(crate) msg: String,
}

/// Go `log.Printf` 寫到 `runLogFile`。Go 的 log 前綴（主機時間 `LstdFlags|Lmicroseconds`）
/// 不寫：`fd2-game` 不讀主機時間（KNOWN_DIFFERENCES `run-log-no-wall-timestamp`）。
pub fn run_log_printf(line: &str) {
    if let Some(file) = RUN_LOG_FILE.write().unwrap().as_mut() {
        let _ = writeln!(file, "{line}");
    }
}

impl Game {
    /// Go：`run_log.go:51`，`func (g *Game) traceRunLog()`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn trace_run_log(&mut self) {
        if RUN_LOG_FILE.read().unwrap().is_none() {
            return;
        }
        if self.load_err != self.run_log.load_err {
            self.run_log.load_err = self.load_err.clone();
            if !self.load_err.is_empty() {
                run_log_printf(&format!(
                    "frame={} node={} loadErr={}",
                    self.frame,
                    self.run_log_node(),
                    battle::go_quote(&self.load_err)
                ));
            }
        }
        if self.msg != self.run_log.msg {
            self.run_log.msg = self.msg.clone();
            if !self.msg.is_empty() {
                run_log_printf(&format!(
                    "frame={} node={} msg={}",
                    self.frame,
                    self.run_log_node(),
                    battle::go_quote(&self.msg)
                ));
            }
        }
    }

    /// 不顯示在畫面上的行動結果寫進執行紀錄（#341）；每次都寫，不去重。
    ///
    /// Go：`run_log.go`，`func (g *Game) logRunNote(message string)`
    pub(crate) fn log_run_note(&self, message: &str) {
        if RUN_LOG_FILE.read().unwrap().is_none() || message.is_empty() {
            return;
        }
        run_log_printf(&format!(
            "frame={} node={} note={}",
            self.frame,
            self.run_log_node(),
            battle::go_quote(message)
        ));
    }

    /// Go：`run_log.go:69`，`func (g *Game) runLogNode() string`（`r8`：只有寫檔分支用到，
    /// 第一章的重播沒有開 run log；這裡隨 `traceRunLog` 一起移植，簽名不在骨架）。
    fn run_log_node(&self) -> String {
        match &self.camp {
            None => String::from("-"),
            Some(camp) => camp.cur.clone(),
        }
    }
}

#[cfg(test)]
mod run_log_test {
    use super::*;

    #[test]
    fn mobile_save_root_is_private_and_cannot_change_after_startup() {
        let Some(root) =
            f_child_env(module_path!(), "mobile_save_root_is_private_and_cannot_change_after_startup", |_| Vec::new())
        else {
            return;
        };
        let files = root.join("files");
        let assets = files.join("FD2/assets");
        assert!(crate::init_mobile_dirs(&root, &files).is_err());
        for rel in ["manifest.json", "music_catalog.json", "themes/modern/catalog.json", "fonts/cjk.ttc"] {
            let file = assets.join(rel);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, b"test").unwrap();
        }
        assert!(crate::init_mobile_dirs(std::path::Path::new("relative"), &files).is_err());
        crate::init_mobile_dirs(&root, &files).unwrap();
        crate::init_mobile_dirs(&root, &files).unwrap();
        assert!(crate::init_mobile_dirs(&root.join("other"), &files).is_err());
        assert_eq!(std::path::Path::new(&asset_path("assets/manifest.json")), assets.join("manifest.json"));
        assert_eq!(asset_glob("assets/fonts/*.ttc"), [asset_path("assets/fonts/cjk.ttc")]);
        let path = root.join("fd2_re");
        assert!(path.is_dir());
        assert_eq!(std::path::Path::new(&user_data_path("FD2.SAV")), path.join("FD2.SAV"));
    }

    /// 舊檔輪替成 prev、新檔寫啟動行、panic 寫進紀錄、`trace_run_log` 記狀態訊息。重製端測試；Go 沒有
    /// `openRunLog` 的測試。全域 panic hook 只在子行程裡裝。
    #[test]
    fn open_run_log_rotates_and_records_panic() {
        let Some(dir) = f_child_env(module_path!(), "open_run_log_rotates_and_records_panic", |dir| {
            vec![("XDG_DATA_HOME", dir.into()), ("FD2_RUN_LOG", "1".into())]
        }) else {
            return;
        };
        std::fs::create_dir_all(user_data_dir()).unwrap();
        std::fs::write(user_data_path(RUN_LOG_NAME), "old run\n").unwrap();
        open_run_log("9.9.9");
        run_log_printf("display adapter=test");
        assert_eq!(std::fs::read_to_string(user_data_path(RUN_LOG_PREV_NAME)).unwrap(), "old run\n");
        let mut g = Game { msg: "已套用".into(), ..Default::default() };
        g.trace_run_log();
        let _ = std::panic::catch_unwind(|| panic!("測試崩潰"));
        let log = std::fs::read_to_string(user_data_path(RUN_LOG_NAME)).unwrap();
        assert!(log.starts_with("FD2 9.9.9 "), "{log}");
        assert!(log.contains("display adapter=test"), "{log}");
        assert!(log.contains("frame=0 node=- msg=\"已套用\""), "{log}");
        assert!(log.contains("panic: ") && log.contains("測試崩潰"), "{log}");
        let _ = dir;
    }
}
