//! 對照 Go `performance_trace_test.go`（三項）加上樣本格式、場景計數、環境變數與 HD 計數來源。

use super::*;
use std::sync::Mutex;
use std::time::Duration;

fn report_path(tag: &str) -> std::path::PathBuf {
    crate::test_support::temp_dir(tag).join("performance.jsonl")
}

fn lines(path: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(path).unwrap().lines().map(str::to_owned).collect()
}

fn parsed(line: &str) -> serde_json::Value {
    serde_json::from_str(line).unwrap()
}

/// 寫進共用緩衝的寫入端：測試不經檔案就能讀到每次 `write_all` 的內容。
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Shared {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// 一定失敗的寫入端（Go 測試把檔案先關掉）。
struct Broken;

impl std::io::Write for Broken {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("disk full"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn snapshot() -> PerformanceSnapshot {
    PerformanceSnapshot::default()
}

/// Go `TestPerformanceTraceWindowsAndExclusiveOutput`：窗口計數、不滿一秒不寫、最後一段補寫、報告檔已存在就失敗。
#[test]
fn windows_and_exclusive_output() {
    let path = report_path("perf-window");
    let start = Instant::now();
    let mut trace = PerformanceTrace::open(&path, start).unwrap();
    let again = PerformanceTrace::open(&path, start);
    assert!(again.err().is_some_and(|err| err.starts_with("效能觀測輸出：")), "已存在的報告檔被接受");
    let now = start + Duration::from_secs(2);
    trace.updates = 120;
    trace.draws = 60;
    trace.finals = 60;
    trace.scenes.insert("physical", 60);
    trace.sample(now, false, snapshot);
    assert_eq!(trace.err, None);
    let first = lines(&path);
    assert_eq!(first.len(), 1);
    let row = parsed(&first[0]);
    assert_eq!(row["interval_seconds"], 2.0);
    assert_eq!(row["updates"], 120);
    assert_eq!(row["draws"], 60);
    assert_eq!(row["final_draws"], 60);
    assert_eq!(row["draw_scenes"]["physical"], 60);
    assert_eq!((trace.updates, trace.draws, trace.finals, trace.scenes.len()), (0, 0, 0, 0), "窗口計數跨段累積");
    trace.sample(now + Duration::from_millis(500), false, || panic!("不滿一秒不取樣"));
    assert_eq!(lines(&path), first, "不滿一秒的窗口提早寫出");
    trace.sample(now + Duration::from_millis(500), true, snapshot);
    let all = lines(&path);
    assert_eq!(all.len(), 2, "最後一段缺");
    let last = parsed(&all[1]);
    assert_eq!(last["final"], true);
    assert_eq!(last["interval_seconds"], 0.5);
    assert_eq!(last["elapsed_seconds"], 2.5);
}

#[cfg(unix)]
#[test]
fn report_file_is_created_exclusively_with_mode_0600() {
    use std::os::unix::fs::PermissionsExt as _;
    let path = report_path("perf-mode");
    let trace = PerformanceTrace::open(&path, Instant::now()).unwrap();
    assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    drop(trace);
    // 已存在的檔案不被截斷：第二次開啟失敗，內容不變。
    std::fs::write(&path, b"keep\n").unwrap();
    assert!(PerformanceTrace::open(&path, Instant::now()).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), b"keep\n");
    // 目錄不存在也回同一個前綴。
    let missing = path.parent().unwrap().join("missing").join("x.jsonl");
    assert!(PerformanceTrace::open(&missing, Instant::now()).is_err_and(|err| err.starts_with("效能觀測輸出：")));
}

/// 一行的位元組與 Go `json.Encoder` 對同一個結構輸出的相同：欄位照宣告順序、整數值的浮點數不帶 `.0`、
/// 省略值為假的 `cpu_profile_finished`、`draw_scenes` 的鍵依位元組排序、尾端一個換行。
#[test]
fn sample_line_matches_go_encoding() {
    let out = Shared::default();
    let start = Instant::now();
    let mut trace = PerformanceTrace::with_writer(Box::new(out.clone()), start);
    for _ in 0..120 {
        trace.after_update(start, snapshot);
    }
    for _ in 0..40 {
        trace.record_draw(PerformanceScene::WorldOrUi);
        trace.record_final_screen();
    }
    for _ in 0..20 {
        trace.record_draw(PerformanceScene::Physical);
        trace.record_final_screen();
    }
    trace.record_draw(PerformanceScene::SplitCommand);
    trace.record_draw(PerformanceScene::CompoundCommand);
    let snap = || PerformanceSnapshot {
        engine: EngineStats { actual_fps: 59.5, actual_tps: 60.0, graphics_library: "Vulkan".into() },
        probe: PerformanceProbe {
            hd_texture_quality: "balanced".into(),
            poster_rendered: 1,
            poster_reused: 2,
            battle_rendered: 3,
            battle_reused: 4,
            battle_raster: [1920, 1200],
            map_rendered: 5,
            map_reused: 6,
            terrain_uploaded: 7,
            terrain_retained: 8,
            map_raster: [1920, 1200],
        },
    };
    trace.after_update(start + Duration::from_millis(2500), snap);
    let text = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
    assert_eq!(
        text,
        concat!(
            r#"{"elapsed_seconds":2.5,"interval_seconds":2.5,"ebiten_actual_fps":59.5,"ebiten_actual_tps":60,"#,
            r#""updates":121,"draws":62,"final_draws":60,"#,
            r#""draw_scenes":{"compound-command":1,"physical":20,"split-command":1,"world-or-ui":40},"final":false,"#,
            r#""battle_gpu_rendered_total":3,"battle_gpu_reused_total":4,"map_gpu_rendered_total":5,"map_gpu_reused_total":6,"#,
            r#""graphics_library":"Vulkan","hd_texture_quality":"balanced","map_raster_size":[1920,1200],"#,
            r#""battle_raster_size":[1920,1200],"poster_background_rendered_total":1,"poster_background_reused_total":2,"#,
            r#""map_terrain_texture_uploads_total":7,"map_terrain_texture_retained_total":8}"#,
            "\n"
        )
    );
}

/// 沒有玩家的零值（Go `openPerformanceTrace(nil, path)`）：品質寫 `unknown`，計數與尺寸為零，場景是空物件。
#[test]
fn empty_window_uses_the_nil_player_zero_values() {
    let out = Shared::default();
    let start = Instant::now();
    let mut trace = PerformanceTrace::with_writer(Box::new(out.clone()), start);
    trace.sample(start + Duration::from_secs(1), false, snapshot);
    let text = String::from_utf8(out.0.lock().unwrap().clone()).unwrap();
    assert_eq!(
        text,
        concat!(
            r#"{"elapsed_seconds":1,"interval_seconds":1,"ebiten_actual_fps":0,"ebiten_actual_tps":0,"updates":0,"draws":0,"#,
            r#""final_draws":0,"draw_scenes":{},"final":false,"battle_gpu_rendered_total":0,"battle_gpu_reused_total":0,"#,
            r#""map_gpu_rendered_total":0,"map_gpu_reused_total":0,"graphics_library":"Unknown","hd_texture_quality":"unknown","#,
            r#""map_raster_size":[0,0],"battle_raster_size":[0,0],"poster_background_rendered_total":0,"#,
            r#""poster_background_reused_total":0,"map_terrain_texture_uploads_total":0,"map_terrain_texture_retained_total":0}"#,
            "\n"
        )
    );
}

/// Go `TestPerformanceTraceBattleReuseCounters`：GPU 的重畫與沿用是累計總數，不換算成每秒速率。
#[test]
fn battle_reuse_counters_come_from_the_game() {
    let mut game = Game::default();
    let mut gpu = ModernHDBattleGPU::default();
    (gpu.rendered, gpu.reused) = (12, 27);
    game.modern_hd_battle_gpu = Some(gpu);
    let out = Shared::default();
    let start = Instant::now();
    let mut trace = PerformanceTrace::with_writer(Box::new(out.clone()), start);
    let probe = game.performance_probe();
    trace.sample(start + Duration::from_secs(1), false, || PerformanceSnapshot { probe, ..Default::default() });
    let row = parsed(String::from_utf8(out.0.lock().unwrap().clone()).unwrap().trim());
    assert_eq!(row["battle_gpu_rendered_total"], 12);
    assert_eq!(row["battle_gpu_reused_total"], 27);
}

#[test]
fn probe_reads_quality_posters_map_and_world_sizes() {
    let mut game = Game { player_hd_quality: HD_TEXTURE_LIGHT, ..Default::default() };
    game.posters.clean_rendered = 4;
    game.posters.clean_reused = 9;
    let mut map = ModernHDMapGPU::default();
    map.rendered = 10;
    map.reused = 20;
    map.terrain_uploaded = 30;
    map.terrain_retained = 40;
    map.world = Some(Arc::new(Picture::new_image(1920, 1200)));
    game.modern_hd_map_gpu = Some(map);
    let probe = game.performance_probe();
    assert_eq!(probe.hd_texture_quality, "light");
    assert_eq!((probe.poster_rendered, probe.poster_reused), (4, 9));
    assert_eq!(
        (probe.map_rendered, probe.map_reused, probe.terrain_uploaded, probe.terrain_retained),
        (10, 20, 30, 40)
    );
    assert_eq!(probe.map_raster, [1920, 1200]);
    // 沒有戰鬥 GPU：計數與尺寸維持零。
    assert_eq!((probe.battle_rendered, probe.battle_reused, probe.battle_raster), (0, 0, [0, 0]));
    assert_eq!(Game::default().performance_probe().hd_texture_quality, "full", "Go 的 hdTextureQuality 零值是 full");
}

/// Go `Draw` 的場景分類：實體戰鬥優先，其次分割指令（24、29），再來複合指令（32 到 35），其餘是 `world-or-ui`。
#[test]
fn scene_classification_follows_go_priority() {
    let mut game = Game::default();
    assert_eq!(game.performance_scene(), PerformanceScene::WorldOrUi);
    game.native_cmd35_presentation = Some(Default::default());
    assert_eq!(game.performance_scene(), PerformanceScene::CompoundCommand);
    game.native_cmd32_presentation = Some(Default::default());
    assert_eq!(game.performance_scene(), PerformanceScene::CompoundCommand);
    game.native_cmd35_presentation = None;
    game.native_cmd32_presentation = None;
    game.native_cmd33_presentation = Some(Default::default());
    assert_eq!(game.performance_scene(), PerformanceScene::CompoundCommand);
    game.native_cmd24_presentation = Some(Default::default());
    assert_eq!(game.performance_scene(), PerformanceScene::SplitCommand, "分割指令先於複合指令");
    game.native_cmd24_presentation = None;
    game.native_cmd29_presentation = Some(Default::default());
    assert_eq!(game.performance_scene(), PerformanceScene::SplitCommand);
    game.atk = Some(Default::default());
    assert_eq!(game.performance_scene(), PerformanceScene::Physical, "實體戰鬥先於一切");
    for (scene, name) in [
        (PerformanceScene::WorldOrUi, "world-or-ui"),
        (PerformanceScene::Physical, "physical"),
        (PerformanceScene::SplitCommand, "split-command"),
        (PerformanceScene::CompoundCommand, "compound-command"),
    ] {
        assert_eq!(scene.name(), name);
    }
}

/// Go `TestPerformanceTraceWriteFailureStopsObservation`：寫入失敗後不再取樣，下一次 `Update` 前回報錯誤，
/// 結束時回第一個寫入錯誤。
#[test]
fn write_failure_stops_observation() {
    let start = Instant::now();
    let mut trace = PerformanceTrace::with_writer(Box::new(Broken), start);
    assert_eq!(trace.pre_update(), Ok(()));
    trace.sample(start + Duration::from_secs(2), false, snapshot);
    assert_eq!(trace.err.as_deref(), Some("disk full"), "失敗的寫入被接受");
    assert!(
        trace.pre_update().is_err_and(|err| err.starts_with("效能觀測寫入：")),
        "寫入失敗沒有在遊戲 Update 之前回報"
    );
    // 之後不再取樣：快照不會被呼叫，錯誤維持第一個。
    trace.sample(start + Duration::from_secs(9), true, || panic!("寫入失敗後不應再取樣"));
    assert_eq!(
        trace.close(start + Duration::from_secs(10), || panic!("寫入失敗後不應再取樣")),
        Err("disk full".into())
    );
}

#[test]
fn non_finite_numbers_are_encoding_errors_and_write_nothing() {
    let out = Shared::default();
    let start = Instant::now();
    let mut trace = PerformanceTrace::with_writer(Box::new(out.clone()), start);
    let nan = || PerformanceSnapshot {
        engine: EngineStats { actual_fps: f64::NAN, ..Default::default() },
        ..Default::default()
    };
    trace.sample(start + Duration::from_secs(1), false, nan);
    assert_eq!(trace.err.as_deref(), Some("json: unsupported value: NaN"));
    assert!(out.0.lock().unwrap().is_empty());
    let mut trace = PerformanceTrace::with_writer(Box::new(out.clone()), start);
    let inf = || PerformanceSnapshot {
        engine: EngineStats { actual_tps: f64::NEG_INFINITY, ..Default::default() },
        ..Default::default()
    };
    trace.sample(start + Duration::from_secs(1), false, inf);
    assert_eq!(trace.err.as_deref(), Some("json: unsupported value: -Inf"));
}

#[test]
fn close_writes_the_final_window_even_when_short() {
    let path = report_path("perf-close");
    let start = Instant::now();
    let mut trace = PerformanceTrace::open(&path, start).unwrap();
    trace.after_update(start + Duration::from_millis(100), || panic!("不滿一秒"));
    trace.record_draw(PerformanceScene::WorldOrUi);
    trace.record_final_screen();
    assert_eq!(trace.close(start + Duration::from_millis(200), snapshot), Ok(()));
    let rows = lines(&path);
    assert_eq!(rows.len(), 1);
    let row = parsed(&rows[0]);
    assert_eq!((row["final"].clone(), row["updates"].clone(), row["draws"].clone()), (true.into(), 1.into(), 1.into()));
    assert_eq!(row["draw_scenes"]["world-or-ui"], 1);
    assert!(row.get("cpu_profile_finished").is_none(), "值為假的 cpu_profile_finished 要省略");
    // 關閉之後再寫要失敗，不能默默丟掉。
    trace.sample(start + Duration::from_secs(5), true, snapshot);
    assert_eq!(trace.err.as_deref(), Some("write: file already closed"));
}

#[test]
fn report_path_comes_from_the_environment_and_cpu_profile_fails_closed_only_with_a_report() {
    let env = |pairs: &'static [(&'static str, &'static str)]| {
        move |name: &str| pairs.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_string())
    };
    assert_eq!(performance_report_path(&env(&[])), Ok(None));
    assert_eq!(performance_report_path(&env(&[("FD2_PERFORMANCE_REPORT", "")])), Ok(None));
    assert_eq!(
        performance_report_path(&env(&[("FD2_PERFORMANCE_REPORT", "/tmp/p.jsonl")])),
        Ok(Some("/tmp/p.jsonl".into()))
    );
    // 空字串等於沒設（Go `os.Getenv(...) != ""`）。沒有報告路徑時 Go 不開效能觀測，pprof 變數都不讀。
    assert_eq!(performance_report_path(&env(&[("FD2_PERFORMANCE_CPU_PROFILE", "")])), Ok(None));
    assert_eq!(performance_report_path(&env(&[("FD2_PERFORMANCE_CPU_PROFILE", "/tmp/cpu.pprof")])), Ok(None));
    assert_eq!(
        performance_report_path(&env(&[
            ("FD2_PERFORMANCE_CPU_PROFILE", "/tmp/cpu.pprof"),
            ("FD2_PERFORMANCE_CPU_PROFILE_SCENE", "world")
        ])),
        Ok(None)
    );
    // 只設剖析場景不會剖析（Go 只用它決定場景，`performance_trace.go:119`）。
    assert_eq!(
        performance_report_path(&env(&[
            ("FD2_PERFORMANCE_REPORT", "/tmp/p.jsonl"),
            ("FD2_PERFORMANCE_CPU_PROFILE_SCENE", "world")
        ])),
        Ok(Some("/tmp/p.jsonl".into()))
    );
    assert_eq!(
        performance_report_path(&env(&[
            ("FD2_PERFORMANCE_REPORT", "/tmp/p.jsonl"),
            ("FD2_PERFORMANCE_CPU_PROFILE", "")
        ])),
        Ok(Some("/tmp/p.jsonl".into()))
    );
    // 報告路徑加 CPU 剖析：Go 會在剖析場景開始剖析，Rust 沒有對應，啟動就拒絕。
    for pairs in [
        &[("FD2_PERFORMANCE_REPORT", "/tmp/p.jsonl"), ("FD2_PERFORMANCE_CPU_PROFILE", "/tmp/cpu.pprof")][..],
        &[
            ("FD2_PERFORMANCE_REPORT", "/tmp/p.jsonl"),
            ("FD2_PERFORMANCE_CPU_PROFILE", "/tmp/cpu.pprof"),
            ("FD2_PERFORMANCE_CPU_PROFILE_SCENE", "world"),
        ][..],
    ] {
        let map: std::collections::BTreeMap<String, String> =
            pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        let err = performance_report_path(&|name| map.get(name).cloned()).unwrap_err();
        assert!(
            err.contains("FD2_PERFORMANCE_CPU_PROFILE") && err.contains("runtime/pprof") && err.contains("拒絕啟動"),
            "{err}"
        );
    }
}
