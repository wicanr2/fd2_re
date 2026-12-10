//! HD 主題載入量測與真實 HD 包的覆蓋檢查。只在 FD2_RUST_HD_LOAD_MEASURE=1 時執行，
//! 每項用獨立程序跑，VmHWM 才只反映這一項。需要 FD2_MODERN_THEME_PACK 指向正式 HD 包；
//! 入口 tools/rust_hd_load_measure.sh。

use std::path::{Path, PathBuf};
use std::time::Instant;

use super::*;

fn proc_status_kib(key: &str) -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with(key))
                .and_then(|l| l.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
        })
        .unwrap_or(0)
}

fn report(label: &str, start: Instant) {
    eprintln!(
        "[measure] {label}: {:.3}s rss={}MiB hwm={}MiB",
        start.elapsed().as_secs_f64(),
        proc_status_kib("VmRSS:") / 1024,
        proc_status_kib("VmHWM:") / 1024
    );
}

fn enabled() -> bool {
    std::env::var_os("FD2_RUST_HD_LOAD_MEASURE").is_some_and(|v| v == "1")
}

fn paths() -> (PathBuf, PathBuf) {
    let catalog = PathBuf::from(asset_path("assets/themes/modern/catalog.json"));
    let root = PathBuf::from(std::env::var_os("FD2_MODERN_THEME_PACK").expect("FD2_MODERN_THEME_PACK"));
    (catalog, root)
}

#[test]
fn measure_theme_load_phases() {
    if !enabled() {
        return;
    }
    let (catalog, root) = paths();
    report("baseline", Instant::now());
    let all = Instant::now();
    let mut set = ModernStoryPortraitSet::default();
    let t = Instant::now();
    set.load_story_portraits(&catalog, &root).unwrap();
    report("story_portraits", t);
    let t = Instant::now();
    set.load_map_art(&catalog, &root).unwrap();
    report("map_art", t);
    let t = Instant::now();
    set.load_facility_art(&catalog, &root).unwrap();
    report("facility_art", t);
    let t = Instant::now();
    set.load_ui_icon_art(&catalog, &root).unwrap();
    report("ui_icon_art", t);
    let t = Instant::now();
    set.load_battle_art(&catalog, &root).unwrap();
    report("battle_art", t);
    let t = Instant::now();
    set.load_map_overlay_art(&catalog, &root).unwrap();
    report("map_overlay_art", t);
    let t = Instant::now();
    let opening = ModernOpening::load(&catalog, &root, Path::new(&separated_asset_path(""))).unwrap();
    report("opening", t);
    report("total", all);
    assert!(opening.is_some());
}

#[test]
fn measure_theme_load_whole() {
    if !enabled() {
        return;
    }
    let t = Instant::now();
    let art = load_theme_art().unwrap();
    report("load_theme_art", t);
    drop(art);
    report("after_drop", t);
}

/// #320、#343：正式章節對白用到的每個說話者（含戰場單位自己的戰鬥圖），在真實 HD 包裡都要有 80 與 480 兩份頭像；
/// 缺一號，HD 美術下那句對白就回「modern portrait for speaker N is unavailable」。
/// 說話者清單取自 `tools/fd2_dialogue_speaker_inventory.py` 的盤點。
#[test]
fn hd_story_portraits_cover_dialogue_speaker_inventory() {
    if !enabled() {
        return;
    }
    let (catalog, root) = paths();
    let inventory =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../docs/data/fd2-dialogue-speaker-inventory-20261211.json");
    let doc: serde_json::Value = serde_json::from_slice(&std::fs::read(&inventory).unwrap()).unwrap();
    let speakers: Vec<i64> =
        doc["speakers"].as_array().unwrap().iter().map(|s| s["speaker"].as_i64().unwrap()).collect();
    assert!(!speakers.is_empty());
    let mut set = ModernStoryPortraitSet::default();
    set.load_story_portraits(&catalog, &root).unwrap();
    let missing: Vec<i64> = speakers
        .iter()
        .copied()
        .filter(|s| set.portraits.get(s).is_none_or(|p| p.image.is_none() || p.hd_image.is_none()))
        .collect();
    assert!(missing.is_empty(), "缺 HD 頭像的說話者：{missing:?}");
    eprintln!("[measure] portrait_coverage: {} speakers", speakers.len());
}
