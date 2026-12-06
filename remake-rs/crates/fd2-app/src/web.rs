//! 網頁版入口（R7，wasm32-unknown-unknown；docs/goal/119）。
//!
//! 啟動順序（`tools/build_rust_wasm.sh` 產生的 `index.html`）：
//!
//! 1. 網頁抓 `assets.pak`（`tools/build_asset_pak.py` 的格式，路徑前綴 `assets/` 與 `pack/`），設到全域 `fd2Pak`
//!    （`Uint8Array`）。
//! 2. 載入 wasm；`bin/fd2` 的 `main` 呼叫 [`start`]。
//! 3. [`start`] 解析資產包索引（`fd2_formats::vfs`），再進入與桌面相同的 Bevy 外殼 [`crate::shell::run`]。
//!
//! 網頁讀得到的狀態：全域 `fd2Progress`（`{phase, node, frame, battle, cursor}`）與失敗時的 `fd2Error`。`phase` 是
//! 標題階段（`"menu"` 是標題選單），`node` 是戰役節點，`battle` 是戰場快照的阻擋原因（空字串代表戰鬥中可操作），
//! `cursor` 是地圖游標格 `[x, y]`。這兩個變數只給網頁與驗證腳本看，不影響遊戲行為。
//!
//! 驗證用的讀取探針：網頁把路徑放進全域 `fd2Probe`（字串），[`poll_probe`] 在下一個遊戲幀經 `fd2_formats::vfs::read`
//! 讀它（走資產包與 localStorage 兩層，與遊戲讀檔同一條路），結果放進全域 `fd2ProbeResult`
//! （`{path, ok, len, sha256, error}`）。只讀，不改任何檔案。

use std::cell::RefCell;

use js_sys::{Object, Reflect};
use sha2::{Digest, Sha256};
use wasm_bindgen::JsValue;

/// 網頁設定失敗訊息的全域變數名稱。
pub const ERROR_GLOBAL: &str = "fd2Error";
/// 網頁讀取遊戲進度的全域變數名稱。
pub const PROGRESS_GLOBAL: &str = "fd2Progress";
/// 驗證用讀取探針：請求路徑與結果的全域變數名稱。
pub const PROBE_GLOBAL: &str = "fd2Probe";
pub const PROBE_RESULT_GLOBAL: &str = "fd2ProbeResult";

/// 寫到瀏覽器主控台（一般訊息）。
pub fn log(message: &str) {
    web_sys::console::log_1(&JsValue::from_str(message));
}

/// 寫到瀏覽器主控台（錯誤），並記進全域 `fd2Error`。
pub fn error(message: &str) {
    web_sys::console::error_1(&JsValue::from_str(message));
    let _ = Reflect::set(&js_sys::global(), &JsValue::from_str(ERROR_GLOBAL), &JsValue::from_str(message));
}

/// 網頁版入口。資產包缺少或損壞時失敗即關閉：寫主控台與 `fd2Error`，不進遊戲。
pub fn start() {
    match fd2_formats::vfs::install_js_pak() {
        Ok(count) => log(&format!("fd2：資產包 {count} 個檔案")),
        Err(err) => {
            error(&format!("fd2：資產包載入失敗：{err}"));
            return;
        }
    }
    if let bevy::app::AppExit::Error(code) = crate::shell::run() {
        error(&format!("fd2：外殼結束，結束碼 {code}"));
    }
}

/// `fd2Progress` 上次發布的內容（遊戲幀數除外）。
type ProgressKey = (String, String, &'static str, (i64, i64));

thread_local! {
    static LAST_PROGRESS: RefCell<Option<ProgressKey>> = const { RefCell::new(None) };
}

/// 把標題階段、戰役節點、遊戲幀數、戰場阻擋原因與游標格放進全域 `fd2Progress`。幀數以外的欄位改變時立刻更新，
/// 其餘每 30 個遊戲幀更新一次。
pub fn publish_progress(phase: &str, node: &str, frame: i64, battle: &'static str, cursor: (i64, i64)) {
    let changed = LAST_PROGRESS.with(|last| {
        let mut last = last.borrow_mut();
        let changed = last.as_ref().is_none_or(|l| l.0 != phase || l.1 != node || l.2 != battle || l.3 != cursor);
        if changed {
            *last = Some((phase.to_string(), node.to_string(), battle, cursor));
        }
        changed
    });
    if !changed && frame % 30 != 0 {
        return;
    }
    let object = Object::new();
    let _ = Reflect::set(&object, &JsValue::from_str("phase"), &JsValue::from_str(phase));
    let _ = Reflect::set(&object, &JsValue::from_str("node"), &JsValue::from_str(node));
    let _ = Reflect::set(&object, &JsValue::from_str("frame"), &JsValue::from_f64(frame as f64));
    let _ = Reflect::set(&object, &JsValue::from_str("battle"), &JsValue::from_str(battle));
    let xy = js_sys::Array::of2(&JsValue::from_f64(cursor.0 as f64), &JsValue::from_f64(cursor.1 as f64));
    let _ = Reflect::set(&object, &JsValue::from_str("cursor"), &xy);
    let _ = Reflect::set(&js_sys::global(), &JsValue::from_str(PROGRESS_GLOBAL), &object);
}

thread_local! {
    static LAST_PROBE: RefCell<String> = const { RefCell::new(String::new()) };
}

/// 驗證用讀取探針（見模組文件）：`fd2Probe` 是新的非空字串時讀一次，把結果寫進 `fd2ProbeResult`。
pub fn poll_probe() {
    let global = js_sys::global();
    let Some(path) = Reflect::get(&global, &JsValue::from_str(PROBE_GLOBAL)).ok().and_then(|v| v.as_string()) else {
        return;
    };
    let fresh = LAST_PROBE.with(|last| {
        let mut last = last.borrow_mut();
        let fresh = !path.is_empty() && *last != path;
        if fresh {
            last.clone_from(&path);
        }
        fresh
    });
    if !fresh {
        return;
    }
    let result = Object::new();
    let set = |key: &str, value: JsValue| {
        let _ = Reflect::set(&result, &JsValue::from_str(key), &value);
    };
    set("path", JsValue::from_str(&path));
    match fd2_formats::vfs::read(&path) {
        Ok(bytes) => {
            set("ok", JsValue::TRUE);
            set("len", JsValue::from_f64(bytes.len() as f64));
            let digest = Sha256::digest(&bytes);
            set("sha256", JsValue::from_str(&digest.iter().map(|b| format!("{b:02x}")).collect::<String>()));
        }
        Err(err) => {
            set("ok", JsValue::FALSE);
            set("error", JsValue::from_str(&err.to_string()));
        }
    }
    let _ = Reflect::set(&global, &JsValue::from_str(PROBE_RESULT_GLOBAL), &result);
}
