//! Go 來源：`remake/cmd/fd2/performance_trace.go`（164 行），與 `main.go:13529` 的 `FD2_PERFORMANCE_REPORT`。
//!
//! 設了 `FD2_PERFORMANCE_REPORT=<路徑>` 時，外殼每累積滿 1 秒（牆鐘）在報告檔追加一行 JSON：這一段的
//! `Update`、`Draw`、`DrawFinalScreen` 次數、各場景的繪製次數與 HD 繪製快取的計數；結束時再補寫最後一段
//! （`final: true`）。只觀測，不影響遊戲的時鐘與狀態。
//!
//! # 與 Go 的對應
//!
//! | Go | Rust |
//! |---|---|
//! | `performanceTrace`、`openPerformanceTrace` | [`PerformanceTrace`]、[`PerformanceTrace::open`] |
//! | `sample` | [`PerformanceTrace::sample`] |
//! | `Update` 開頭的 `p.err` 檢查 | [`PerformanceTrace::pre_update`] |
//! | `Update` 之後的 `updates++` 與 `sample` | [`PerformanceTrace::after_update`] |
//! | `Draw` 的 `draws++` 與場景計數 | [`PerformanceTrace::record_draw`]、[`PerformanceScene`] |
//! | `DrawFinalScreen` 的 `finals++` | [`PerformanceTrace::record_final_screen`] |
//! | `Close` | [`PerformanceTrace::close`] |
//! | `main` 讀的環境變數 | [`performance_report_path`] |
//!
//! 時間由呼叫端傳入（Go 的 `time.Now()`），所以測試可以用固定的時間點。JSON 的欄位順序、型別與寫法
//! （整數值的浮點數寫 `2` 不寫 `2.0`、省略值為假的 `cpu_profile_finished`）照 Go `encoding/json`
//! 以結構宣告順序輸出。報告檔以 `O_WRONLY|O_CREATE|O_EXCL`、權限 `0600` 開啟，已存在就失敗。
//!
//! # KNOWN_DIFFERENCES
//!
//! - `perf-cpu-profile`：`FD2_PERFORMANCE_CPU_PROFILE` 是 Go `runtime/pprof`，Rust 沒有對應（`Cargo.lock` 不能新增
//!   套件）。Go 在設了報告路徑時，第一次進入剖析場景才開始剖析；Rust 在報告路徑與這個變數都設了時，啟動就失敗即關閉
//!   （[`performance_report_path`]）。沒設報告路徑時兩邊都不讀；只設 `FD2_PERFORMANCE_CPU_PROFILE_SCENE` 不剖析。
//!   報告的 `cpu_profile_finished` 因此只會省略。
//! - `perf-terrain-counters`：`map_terrain_texture_uploads_total`、`map_terrain_texture_retained_total` 在 Go 數 GPU
//!   貼圖的建立與保留；Rust 的世界圖在 CPU 合成，沒有逐圖貼圖表，改數背景＋地形層重建與沿用時涉及的不重複地形圖數
//!   （[`ModernHDMapGPU`]）。`map_gpu_reused_total` 是 `compose` 輸入逐項相同的沿用次數，Go 的 `cacheable` 條件
//!   （臨時地形、複合場景、覆蓋層在介面之上、色盤相加、回合橫幅）不同，兩邊的次數不能逐項對照。
//! - `perf-graphics-library`：`graphics_library` 在 Go 是 `ebiten.ReadDebugInfo` 的繪圖庫名稱。Rust 的 CPU 繪製模式
//!   讀不到 Bevy 渲染世界的轉接器資訊，寫 `Unknown`；GPU 繪製模式取 wgpu 的後端名稱（見 `fd2-app` 的 `shell.rs`）。
//! - `perf-close-error`：Go `file.Close()` 的錯誤會被記錄；Rust 以 `File` 的 `Drop` 關閉，關閉時的錯誤看不到。
//!   寫入每次都是一個 `write_all`（沒有緩衝），寫入錯誤照 Go 記下並停止觀測。
//! - `perf-open-error-text`：開檔失敗的訊息沿用 Rust 的作業系統錯誤文字（`File exists (os error 17)`），不是
//!   Go `*PathError` 的 `file exists`；前綴 `效能觀測輸出：` 相同。

use super::*;
use fd2_formats::platform::Instant;
use std::io::Write as _;

/// 一個顯示幀畫的是哪一類場景（Go `Draw` 的 `scene`，`performance_trace.go:127`..`:140`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PerformanceScene {
    /// Go `"world-or-ui"`：預設。
    WorldOrUi,
    /// Go `"physical"`：實體戰鬥（`g.atk != nil`）。
    Physical,
    /// Go `"split-command"`：指令 24 與 29。
    SplitCommand,
    /// Go `"compound-command"`：指令 32 到 35。
    CompoundCommand,
}

impl PerformanceScene {
    /// 報告 `draw_scenes` 的鍵。
    pub fn name(self) -> &'static str {
        match self {
            PerformanceScene::WorldOrUi => "world-or-ui",
            PerformanceScene::Physical => "physical",
            PerformanceScene::SplitCommand => "split-command",
            PerformanceScene::CompoundCommand => "compound-command",
        }
    }
}

/// 從遊戲狀態讀到的計數（Go `sample` 內讀 `modernHDPresentation` 與 `Game` 的那一段，`performance_trace.go:55`..`:73`）。
/// 預設值對應 Go 沒有播放器（`player == nil`）時的零值，繪圖品質寫 `unknown`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerformanceProbe {
    /// `hd_texture_quality`：`full`、`balanced`、`light`。
    pub hd_texture_quality: String,
    pub poster_rendered: u64,
    pub poster_reused: u64,
    pub battle_rendered: u64,
    pub battle_reused: u64,
    /// `battle_raster_size`：HD 戰鬥世界圖的寬高，沒有世界圖時 `[0, 0]`。
    pub battle_raster: [i64; 2],
    pub map_rendered: u64,
    pub map_reused: u64,
    pub terrain_uploaded: u64,
    pub terrain_retained: u64,
    /// `map_raster_size`：HD 地圖世界圖的寬高，沒有世界圖時 `[0, 0]`。
    pub map_raster: [i64; 2],
}

impl Default for PerformanceProbe {
    fn default() -> Self {
        PerformanceProbe {
            hd_texture_quality: "unknown".to_string(),
            poster_rendered: 0,
            poster_reused: 0,
            battle_rendered: 0,
            battle_reused: 0,
            battle_raster: [0, 0],
            map_rendered: 0,
            map_reused: 0,
            terrain_uploaded: 0,
            terrain_retained: 0,
            map_raster: [0, 0],
        }
    }
}

/// 外殼提供的引擎統計（Go `ebiten.ActualFPS()`、`ebiten.ActualTPS()`、`ebiten.ReadDebugInfo`）。
#[derive(Debug, Clone, PartialEq)]
pub struct EngineStats {
    pub actual_fps: f64,
    pub actual_tps: f64,
    pub graphics_library: String,
}

impl Default for EngineStats {
    fn default() -> Self {
        EngineStats { actual_fps: 0.0, actual_tps: 0.0, graphics_library: "Unknown".to_string() }
    }
}

/// 一次取樣要寫的全部外部資料。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PerformanceSnapshot {
    pub engine: EngineStats,
    pub probe: PerformanceProbe,
}

impl Game {
    /// Go `performanceTrace.sample` 內讀遊戲狀態的部分（`performance_trace.go:55`..`:73`）。
    ///
    /// 世界圖的寬高：Go `world.Bounds().Dx()`／`Dy()`，沒有世界圖時維持 `[2]int{}`。
    pub fn performance_probe(&self) -> PerformanceProbe {
        let size = |world: Option<&Arc<Picture>>| world.map_or([0, 0], |picture| [picture.width, picture.height]);
        let mut probe = PerformanceProbe {
            hd_texture_quality: self.player_hd_quality.name(),
            poster_rendered: self.posters.clean_rendered,
            poster_reused: self.posters.clean_reused,
            ..Default::default()
        };
        if let Some(gpu) = &self.modern_hd_battle_gpu {
            probe.battle_rendered = gpu.rendered;
            probe.battle_reused = gpu.reused;
            probe.battle_raster = size(gpu.world.as_ref());
        }
        if let Some(gpu) = &self.modern_hd_map_gpu {
            probe.map_rendered = gpu.rendered;
            probe.map_reused = gpu.reused;
            probe.terrain_uploaded = gpu.terrain_uploaded;
            probe.terrain_retained = gpu.terrain_retained;
            probe.map_raster = size(gpu.world.as_ref());
        }
        probe
    }

    /// Go `performanceTrace.Draw` 在畫完之後判斷的場景（`performance_trace.go:127`..`:140`）。
    pub fn performance_scene(&self) -> PerformanceScene {
        if self.atk.is_some() {
            PerformanceScene::Physical
        } else if self.native_cmd24_presentation.is_some() || self.native_cmd29_presentation.is_some() {
            PerformanceScene::SplitCommand
        } else if self.native_cmd32_presentation.is_some()
            || self.native_cmd33_presentation.is_some()
            || self.native_cmd34_presentation.is_some()
            || self.native_cmd35_presentation.is_some()
        {
            PerformanceScene::CompoundCommand
        } else {
            PerformanceScene::WorldOrUi
        }
    }
}

/// 觀測器（Go `performanceTrace`）。
pub struct PerformanceTrace {
    /// Go `file`；關閉後是 `None`。
    out: Option<Box<dyn std::io::Write + Send>>,
    /// Go `started`、`previous`。
    started: Instant,
    previous: Instant,
    /// Go `updates`、`draws`、`finals`：目前這一段的計數，每寫一行就歸零。
    updates: i64,
    draws: i64,
    finals: i64,
    /// Go `scenes`：鍵依位元組排序，與 Go `encoding/json` 寫 map 的順序相同。
    scenes: BTreeMap<&'static str, i64>,
    /// Go `err`：第一個寫入錯誤；有值之後不再取樣，下一次 `Update` 前回報。
    err: Option<String>,
}

/// Go `main` 的 `os.Getenv("FD2_PERFORMANCE_REPORT")`（`main.go:13529`）與兩個 pprof 變數。
///
/// - `FD2_PERFORMANCE_REPORT` 空或沒設回 `None`：Go 沒有開效能觀測，兩個 pprof 變數都不讀。
/// - 報告路徑與 `FD2_PERFORMANCE_CPU_PROFILE` 都非空時回錯誤（KNOWN_DIFFERENCES `perf-cpu-profile`）：Go 會在第一次
///   進入剖析場景時開始 CPU 剖析（`performance_trace.go:119`～`127`），Rust 沒有對應，啟動時就拒絕。只設
///   `FD2_PERFORMANCE_CPU_PROFILE_SCENE` 不剖析（Go 只用它決定場景），照常回報告路徑。
pub fn performance_report_path(get: &dyn Fn(&str) -> Option<String>) -> std::result::Result<Option<String>, String> {
    let Some(path) = get("FD2_PERFORMANCE_REPORT").filter(|path| !path.is_empty()) else {
        return Ok(None);
    };
    if get("FD2_PERFORMANCE_CPU_PROFILE").is_some_and(|value| !value.is_empty()) {
        return Err("FD2_PERFORMANCE_CPU_PROFILE 需要 Go 的 runtime/pprof，Rust 版沒有對應（不新增套件），拒絕啟動。\
             請取消這個變數，或改用外部取樣工具（例如 perf）。FD2_PERFORMANCE_REPORT 的報告不受影響。"
            .to_string());
    }
    Ok(Some(path))
}

impl PerformanceTrace {
    /// Go `openPerformanceTrace`（`performance_trace.go:29`）：`O_WRONLY|O_CREATE|O_EXCL`、權限 `0600`，已存在就失敗。
    /// 錯誤訊息前綴 `效能觀測輸出：`。`now` 是 Go `time.Now()`，同時當作 `started` 與 `previous`。
    pub fn open(path: &std::path::Path, now: Instant) -> std::result::Result<PerformanceTrace, String> {
        let mut options = fd2_formats::vfs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            options.mode(0o600);
        }
        match options.open(path) {
            Ok(file) => Ok(PerformanceTrace::with_writer(Box::new(file), now)),
            Err(err) => Err(format!("效能觀測輸出：open {}: {err}", path.display())),
        }
    }

    /// 測試用的建構子：寫到任意的 `Write`（例如一定失敗的寫入端）。
    pub(crate) fn with_writer(out: Box<dyn std::io::Write + Send>, now: Instant) -> PerformanceTrace {
        PerformanceTrace {
            out: Some(out),
            started: now,
            previous: now,
            updates: 0,
            draws: 0,
            finals: 0,
            scenes: BTreeMap::new(),
            err: None,
        }
    }

    /// Go `Update` 開頭（`performance_trace.go:107`）：之前的寫入失敗就回 `效能觀測寫入：…`，外殼不再執行遊戲的 `Update`。
    pub fn pre_update(&self) -> std::result::Result<(), String> {
        match &self.err {
            Some(err) => Err(format!("效能觀測寫入：{err}")),
            None => Ok(()),
        }
    }

    /// Go `Update` 在遊戲 `Update` 之後（`performance_trace.go:111`..`:112`）：`updates++`，再以 `now` 取樣。
    /// `snapshot` 只在這次真的要寫一行時才呼叫。遊戲 `Update` 回錯誤或要求結束時，Go 同樣先計數、取樣才回傳。
    pub fn after_update(&mut self, now: Instant, snapshot: impl FnOnce() -> PerformanceSnapshot) {
        self.updates += 1;
        self.sample(now, false, snapshot);
    }

    /// Go `Draw` 在畫完之後（`performance_trace.go:141`..`:143`）：`draws++`，這個場景加一。
    pub fn record_draw(&mut self, scene: PerformanceScene) {
        self.draws += 1;
        *self.scenes.entry(scene.name()).or_insert(0) += 1;
    }

    /// Go `DrawFinalScreen`（`performance_trace.go:145`）：`finals++`。
    pub fn record_final_screen(&mut self) {
        self.finals += 1;
    }

    /// Go `sample`（`performance_trace.go:39`）。
    ///
    /// 不是最後一段而距上一行不滿 1 秒，或之前已有寫入錯誤時什麼都不做。寫一行之後，`previous` 移到 `now`，
    /// 三個計數與場景計數歸零。編碼或寫入失敗時記下錯誤，計數照樣歸零（Go 在 `Encode` 之後無條件歸零）。
    pub(crate) fn sample(&mut self, now: Instant, final_: bool, snapshot: impl FnOnce() -> PerformanceSnapshot) {
        let interval = now.saturating_duration_since(self.previous).as_secs_f64();
        if !final_ && interval < 1.0 || self.err.is_some() {
            return;
        }
        let PerformanceSnapshot { engine, probe } = snapshot();
        let elapsed = now.saturating_duration_since(self.started).as_secs_f64();
        self.err = self.write_row(elapsed, interval, final_, &engine, &probe);
        self.previous = now;
        self.updates = 0;
        self.draws = 0;
        self.finals = 0;
        self.scenes.clear();
    }

    /// 組一行（欄位順序、名稱與型別照 Go 的匿名結構與 JSON 標籤）並寫出。回傳錯誤文字。
    fn write_row(
        &mut self,
        elapsed: f64,
        interval: f64,
        final_: bool,
        engine: &EngineStats,
        probe: &PerformanceProbe,
    ) -> Option<String> {
        // Go `encoding/json` 遇到 NaN 與無限大回 `json: unsupported value: …`，整列不寫。
        for value in [elapsed, interval, engine.actual_fps, engine.actual_tps] {
            if !value.is_finite() {
                let text = if value.is_nan() {
                    "NaN"
                } else if value > 0.0 {
                    "+Inf"
                } else {
                    "-Inf"
                };
                return Some(format!("json: unsupported value: {text}"));
            }
        }
        let size = |s: [i64; 2]| AuditValue::ints(s);
        let count = |n: u64| AuditValue::Int(n as i64);
        let scenes = self.scenes.iter().map(|(name, n)| (*name, AuditValue::Int(*n))).collect::<AuditRow>();
        let mut fields = vec![
            ("elapsed_seconds", AuditValue::Float(elapsed)),
            ("interval_seconds", AuditValue::Float(interval)),
            ("ebiten_actual_fps", AuditValue::Float(engine.actual_fps)),
            ("ebiten_actual_tps", AuditValue::Float(engine.actual_tps)),
            ("updates", AuditValue::Int(self.updates)),
            ("draws", AuditValue::Int(self.draws)),
            ("final_draws", AuditValue::Int(self.finals)),
            ("draw_scenes", AuditValue::Map(scenes)),
            ("final", AuditValue::Bool(final_)),
        ];
        // `cpu_profile_finished,omitempty`：Rust 沒有 CPU 剖析（`perf-cpu-profile`），恆為假而省略。
        fields.extend([
            ("battle_gpu_rendered_total", count(probe.battle_rendered)),
            ("battle_gpu_reused_total", count(probe.battle_reused)),
            ("map_gpu_rendered_total", count(probe.map_rendered)),
            ("map_gpu_reused_total", count(probe.map_reused)),
            ("graphics_library", AuditValue::Str(engine.graphics_library.clone())),
            ("hd_texture_quality", AuditValue::Str(probe.hd_texture_quality.clone())),
            ("map_raster_size", size(probe.map_raster)),
            ("battle_raster_size", size(probe.battle_raster)),
            ("poster_background_rendered_total", count(probe.poster_rendered)),
            ("poster_background_reused_total", count(probe.poster_reused)),
            ("map_terrain_texture_uploads_total", count(probe.terrain_uploaded)),
            ("map_terrain_texture_retained_total", count(probe.terrain_retained)),
        ]);
        let mut line = String::new();
        if !AuditValue::Struct(fields).write_json(&mut line) {
            return Some("json: unsupported value".to_string());
        }
        line.push('\n');
        match self.out.as_mut() {
            Some(out) => out.write_all(line.as_bytes()).err().map(|err| err.to_string()),
            None => Some("write: file already closed".to_string()),
        }
    }

    /// Go `Close`（`performance_trace.go:150`）：補寫最後一段（`final: true`），關閉檔案。回傳第一個寫入錯誤。
    pub fn close(
        &mut self,
        now: Instant,
        snapshot: impl FnOnce() -> PerformanceSnapshot,
    ) -> std::result::Result<(), String> {
        self.sample(now, true, snapshot);
        self.out = None;
        match self.err.clone() {
            Some(err) => Err(err),
            None => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "performance_trace/performance_trace_test.rs"]
mod performance_trace_test;
