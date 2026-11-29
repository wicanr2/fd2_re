//! #334 B 片：HD 天空之鑰（0x24336）的測試。
//!
//! Go 對應：`modern_hd_sky_key_test.go` 的 `FullSequenceNativeControl`（整段序列的 HD 幀與原生製作逐項相同）、
//! `ThemeTransactionRejects`（世界被改、圖庫不成對失敗即關閉）與 `FailureAndLegacy`（失敗不外洩地圖交易、沒有圖組的舊主題保持原版）。
//! Go 的 `applyTheme` 階段式準備（換主題時重做幀）是 Rust 的 `Game::stage_modern_hd_sky_key`（R6 開關前，`restage_*` 測試），
//! 主題序號不符的退路另測。
//! 夾具是第 21 戰的第 20 張地圖（原版分離素材包與 FLAME2），HD 圖庫是以原版畫格合成的單色圖（`synthetic_sky_key`）；正式 HD 圖包的版本在
//! `real_art_sky_key_draws_every_phase_with_the_registered_art`。

use super::native_ch20_sky_key_test::{chapter21_battle, recovered_ch20_sky_key_spec};
use super::*;
use crate::game::modern_hd_indexed_transition::tests::hd_theme;
use crate::game::modern_hd_sky_key_assets::tests::synthetic_sky_key;
use crate::game::modern_opening::ModernOpening;
use crate::test_support;
use std::path::Path;

/// 與 `chapter21_child` 相同的子行程環境，但路徑屬於這個模組。
fn child(name: &str) -> bool {
    let need = ["animations/ANI_000/animation.json", "animations/fdother_034_ch20_sky_key/bank.json"];
    if need.iter().any(|rel| test_support::input("FD2_ASSET_PACK", rel).is_none()) {
        return false;
    }
    f_child_env(module_path!(), name, |dir| {
        vec![("FD2_MUTE", "1".into()), ("XDG_DATA_HOME", dir.as_os_str().to_os_string())]
    })
    .is_some()
}

fn native_frames() -> (Vec<fdother::Frame>, afm::Clip) {
    let spec = recovered_ch20_sky_key_spec();
    let frames =
        fdother::load_separated_ch20_sky_key_frames(separated_asset_path("animations/fdother_034_ch20_sky_key"))
            .unwrap();
    (frames, load_native_ch20_sky_key_ani(&spec).unwrap())
}

/// 第 21 戰的戰場，穩定地圖幀已合成；`hd` 為真時掛上合成的 HD 主題與天空之鑰圖庫（`pair` 為假時只掛 FDOTHER #34）。
fn battle(hd: Option<&str>, pair: bool) -> Game {
    let mut g = chapter21_battle();
    let mut clock = VirtualFrameClock::default();
    g.advance_virtual_frame(&mut clock);
    g.compose_native_map_frame().expect("composeNativeMapFrame");
    if let Some(tag) = hd {
        let (frames, clip) = native_frames();
        let mut sky_key = synthetic_sky_key(&test_support::temp_dir(tag), &frames, &clip);
        if !pair {
            sky_key.ani0 = None;
        }
        let mut opening = ModernOpening::default();
        opening.sky_key = sky_key;
        g.modern_opening = Some(opening);
        g.modern_story_portraits = Some(hd_theme(125));
        g.modern_theme_epoch = 1;
    }
    g
}

/// 原生製作的狀態：相位、幀、計時、基準與目前的索引畫面、DAC 與色盤（Go `skyKeyNativeState`）。
fn native_state(g: &Game) -> String {
    let job = g
        .native_ch20_sky_key
        .as_ref()
        .map(|j| format!("{:?}|{}|{}|{:?}|{:?}|{:?}|{:?}", j.phase, j.frame, j.ticks, j.base, j.vga, j.dac, j.palette));
    format!(
        "{job:?}|{:?}|{:?}|{}|{:?}",
        g.native_map_work, g.native_map_vga, g.native_fdother_palette_phase, g.native_map_dac
    )
}

/// 整段序列：每一步都有 HD 幀，各階段的幀長相對應，原生製作與沒有主題的對照逐步相同，演出恰好返回一次。
#[test]
fn hd_sky_key_every_step_has_an_hd_frame_and_keeps_the_native_producer() {
    if !child("hd_sky_key_every_step_has_an_hd_frame_and_keeps_the_native_producer") {
        return;
    }
    let (mut hd, mut control) = (battle(Some("sky-key-seq"), true), battle(None, true));
    let spec = recovered_ch20_sky_key_spec();
    let done = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let (a, b) = (done.clone(), done.clone());
    hd.start_native_ch20_sky_key_sequence(
        spec,
        Some(Box::new(move |_| {
            a.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        })),
    )
    .unwrap_or_else(|err| panic!("{}", err.message()));
    control
        .start_native_ch20_sky_key_sequence(
            spec,
            Some(Box::new(move |_| {
                b.fetch_add(100, std::sync::atomic::Ordering::SeqCst);
            })),
        )
        .unwrap();
    let mut counts = BTreeMap::new();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for n in 0..400 {
        let Some(j) = hd.native_ch20_sky_key.as_ref() else { break };
        assert!(control.native_ch20_sky_key.is_some(), "對照提早結束 {n}");
        assert_eq!(native_state(&hd), native_state(&control), "原生製作分歧 {n}（{}）", hd.load_err);
        let frame = j.hd_frame.as_ref().unwrap_or_else(|| panic!("第 {n} 步（phase {:?}）沒有 HD 幀", j.phase));
        assert_eq!(j.hd_theme, hd.modern_theme_token());
        assert!(frame.overlays_above_ui && frame.background.is_some() && frame.ui.is_some());
        match j.phase {
            NATIVE_CH20_SKY_KEY_ANI | NATIVE_CH20_SKY_KEY_FLASH | NATIVE_CH20_SKY_KEY_RESTORE => {
                assert_eq!(frame.viewport, rect(0, 0, 1920, 1200));
                assert!(frame.units.is_empty() && frame.overlays.is_empty());
                assert_eq!(frame.terrain.len(), 1);
                assert_eq!(frame.terrain[0].rect, rect(0, 0, 1920, 1200));
            }
            NATIVE_CH20_SKY_KEY_FIRST_FRAMES | NATIVE_CH20_SKY_KEY_TAIL_FRAMES => {
                // 地板補丁加 FDOTHER #34 的畫格，位置是原生畫格位置的 6 倍。
                assert_eq!(frame.overlays.len(), 2, "phase {:?} 第 {} 格", j.phase, j.frame);
                let (floor, art) = (&frame.overlays[0], &frame.overlays[1]);
                let (d0, d) = (&j.fd_frames[0], &j.fd_frames[j.frame as usize]);
                assert_eq!(floor.rect, rect(d0.x * 6, d0.y * 6, (d0.x + d0.width) * 6, (d0.y + d0.height) * 6));
                assert_eq!(art.rect, rect(d.x * 6, d.y * 6, (d.x + d.width) * 6, (d.y + d.height) * 6));
            }
            _ => assert!(frame.overlays.is_empty()),
        }
        let (phase, frame) = (j.phase, frame.clone());
        if !counts.contains_key(&phase) {
            // 每個階段的第一格走完整的繪製：HD 世界在 `modern_hd_map_presented`，演出承認呈現。
            assert!(hd.draw_native_ch20_sky_key(Some(&mut screen)), "phase {phase:?} 繪製失敗：{}", hd.load_err);
            assert!(hd.modern_hd_world_visible && hd.modern_hd_map_presented.as_ref() == Some(&frame));
        }
        *counts.entry(phase).or_insert(0) += 1;
        let (j, c) = (hd.native_ch20_sky_key.as_mut().unwrap(), control.native_ch20_sky_key.as_mut().unwrap());
        let ticks = j.ticks.max(1);
        (j.drawn, c.drawn) = (true, true);
        for _ in 0..ticks {
            hd.step_native_ch20_sky_key();
            control.step_native_ch20_sky_key();
        }
    }
    assert!(hd.native_ch20_sky_key.is_none() && control.native_ch20_sky_key.is_none(), "{}", hd.load_err);
    assert_eq!(done.load(std::sync::atomic::Ordering::SeqCst), 101, "演出各返回一次");
    assert_eq!(native_state(&hd), native_state(&control));
    let want = [
        (NATIVE_CH20_SKY_KEY_FIRST_FRAMES, 68),
        (NATIVE_CH20_SKY_KEY_ANI, 96),
        (NATIVE_CH20_SKY_KEY_FLASH, 1),
        (NATIVE_CH20_SKY_KEY_RESTORE, 1),
        (NATIVE_CH20_SKY_KEY_TAIL_FRAMES, 32),
    ];
    for (phase, count) in want {
        assert_eq!(counts.get(&phase), Some(&count), "phase {phase:?}");
    }
    assert!(counts.get(&NATIVE_CH20_SKY_KEY_PAN).is_some_and(|&pan| pan >= 1));
}

/// 沒有主題、或主題沒有這組圖庫（舊主題）：沒有 HD 幀，畫原生畫格，與原版相同。
#[test]
fn without_a_theme_or_the_sky_key_art_the_native_frames_play() {
    if !child("without_a_theme_or_the_sky_key_art_the_native_frames_play") {
        return;
    }
    let spec = recovered_ch20_sky_key_spec();
    let mut plain = battle(None, true);
    let mut legacy = battle(None, true);
    legacy.modern_story_portraits = Some(hd_theme(125));
    legacy.modern_theme_epoch = 1;
    for g in [&mut plain, &mut legacy] {
        g.start_native_ch20_sky_key_sequence(spec, None).unwrap();
        let j = g.native_ch20_sky_key.as_ref().unwrap();
        // 世界與 Go 一樣無條件凍結（演出途中才開 F2 時要用），沒有圖庫就沒有 HD 幀。
        assert!(j.hd_frame.is_none() && j.hd_world.is_some(), "沒有圖庫就沒有 HD 幀，世界照樣凍結");
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        assert!(g.draw_native_ch20_sky_key(Some(&mut screen)) && !g.modern_hd_world_visible);
    }
    assert_eq!(native_state(&plain), native_state(&legacy));
}

/// 圖庫不成對（只有 FDOTHER #34）：演出預檢失敗，地圖交易沒有任何外洩（Go `ThemeTransactionRejects` 的 `partial`）。
#[test]
fn a_partial_sky_key_pair_fails_before_any_mutation() {
    if !child("a_partial_sky_key_pair_fails_before_any_mutation") {
        return;
    }
    let mut g = battle(Some("sky-key-partial"), false);
    let before = native_state(&g);
    let (camera, cursor) = ((g.cam_x, g.cam_y), (g.cur_x, g.cur_y));
    let err = g.start_native_ch20_sky_key_sequence(recovered_ch20_sky_key_spec(), None).unwrap_err();
    assert!(err.message().contains("incomplete animation or HD world"), "{}", err.message());
    assert!(g.native_ch20_sky_key.is_none() && native_state(&g) == before);
    assert_eq!(((g.cam_x, g.cam_y), (g.cur_x, g.cur_y)), (camera, cursor));
    // 圖庫成對但沒有完整的 HD 地圖人物：同樣失敗。
    let mut g = battle(Some("sky-key-world"), true);
    g.modern_story_portraits = Some(hd_theme(124));
    assert!(g.start_native_ch20_sky_key_sequence(recovered_ch20_sky_key_spec(), None).is_err());
    assert!(g.native_ch20_sky_key.is_none());
}

/// 凍結的世界被改（Go `ThemeTransactionRejects` 的 `world`、`FailureAndLegacy` 的 late）：該步失敗，地圖交易整個還原。
#[test]
fn a_changed_frozen_world_fails_closed_and_restores_the_map() {
    if !child("a_changed_frozen_world_fails_closed_and_restores_the_map") {
        return;
    }
    let mut g = battle(Some("sky-key-late"), true);
    let before = native_state(&g);
    let continued = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = continued.clone();
    g.start_native_ch20_sky_key_sequence(
        recovered_ch20_sky_key_spec(),
        Some(Box::new(move |_| {
            counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        })),
    )
    .unwrap();
    while g.native_ch20_sky_key.as_ref().unwrap().phase == NATIVE_CH20_SKY_KEY_PAN {
        g.native_ch20_sky_key.as_mut().unwrap().drawn = true;
        g.step_native_ch20_sky_key();
    }
    let j = g.native_ch20_sky_key.as_mut().unwrap();
    j.hd_world.as_mut().expect("凍結的世界").work[0] ^= 1;
    j.drawn = true;
    for _ in 0..10 {
        if g.native_ch20_sky_key.is_none() {
            break;
        }
        g.step_native_ch20_sky_key();
    }
    assert!(g.load_err.contains("frozen world changed"), "{}", g.load_err);
    assert!(g.native_ch20_sky_key.is_none() && continued.load(std::sync::atomic::Ordering::SeqCst) == 0);
    assert_eq!(native_state(&g), before, "失敗外洩了地圖交易");
}

/// 建立之後換了主題序號卻沒有重新準備（沒有走 `stage_modern_hd_jobs`）：這一格畫原生幀，下一步以新的主題重新準備。
#[test]
fn a_theme_change_draws_the_native_frame_and_the_next_step_prepares_again() {
    if !child("a_theme_change_draws_the_native_frame_and_the_next_step_prepares_again") {
        return;
    }
    let mut g = battle(Some("sky-key-switch"), true);
    g.start_native_ch20_sky_key_sequence(recovered_ch20_sky_key_spec(), None).unwrap();
    while g.native_ch20_sky_key.as_ref().unwrap().phase != NATIVE_CH20_SKY_KEY_FIRST_FRAMES {
        g.native_ch20_sky_key.as_mut().unwrap().drawn = true;
        g.step_native_ch20_sky_key();
    }
    g.modern_theme_epoch += 1;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.modern_hd_world_visible = false;
    assert!(g.draw_native_ch20_sky_key(Some(&mut screen)) && !g.modern_hd_world_visible);
    let j = g.native_ch20_sky_key.as_mut().unwrap();
    (j.drawn, j.ticks) = (true, 1);
    g.step_native_ch20_sky_key();
    let j = g.native_ch20_sky_key.as_ref().unwrap();
    assert_eq!(j.hd_theme, g.modern_theme_token());
    assert!(j.hd_frame.is_some(), "下一步沒有以新主題準備 HD 幀：{}", g.load_err);
    // 主題關掉：沒有 HD 幀，畫原生畫格。
    g.modern_story_portraits = None;
    g.native_ch20_sky_key.as_mut().unwrap().drawn = true;
    g.native_ch20_sky_key.as_mut().unwrap().ticks = 1;
    g.step_native_ch20_sky_key();
    assert!(
        g.native_ch20_sky_key.as_ref().unwrap().hd_frame.is_none() && g.draw_native_ch20_sky_key(Some(&mut screen))
    );
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh`）：第 21 戰的天空之鑰整段序列，每一步都以登錄的圖庫與 HD 地圖美術準備，
/// 每個階段畫第一格；量測每步的準備時間與整段時間。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_sky_key_draws_every_phase_with_the_registered_art() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    let env = |name: &str| std::path::PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("缺少 {name}")));
    let (catalog, pack) = (env("FD2_TEST_OPENING_CATALOG"), env("FD2_TEST_OPENING_PACK"));
    if test_support::input("FD2_ASSET_PACK", "animations/ANI_000/animation.json").is_none() {
        return;
    }
    let mut g = battle(None, true);
    g.modern_opening =
        ModernOpening::load(&catalog, &pack, Path::new(&separated_asset_path(""))).expect("開場與天空之鑰圖庫");
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    let started = std::time::Instant::now();
    g.start_native_ch20_sky_key_sequence(recovered_ch20_sky_key_spec(), None)
        .unwrap_or_else(|err| panic!("{}", err.message()));
    eprintln!("天空之鑰預檢與第一步的 HD 幀：{:?}", started.elapsed());
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let (mut phases, mut slowest, mut total) = (BTreeMap::new(), std::time::Duration::ZERO, std::time::Duration::ZERO);
    for n in 0..400 {
        let Some(j) = g.native_ch20_sky_key.as_ref() else { break };
        let phase = j.phase;
        assert!(j.hd_frame.is_some(), "第 {n} 步（phase {phase:?}）沒有 HD 幀：{}", g.load_err);
        if phases.insert(phase, ()).is_none() {
            assert!(g.draw_native_ch20_sky_key(Some(&mut screen)), "phase {phase:?} 繪製失敗：{}", g.load_err);
        }
        let j = g.native_ch20_sky_key.as_mut().unwrap();
        (j.drawn, j.ticks) = (true, 1);
        let step = std::time::Instant::now();
        g.step_native_ch20_sky_key();
        let took = step.elapsed();
        (slowest, total) = (slowest.max(took), total + took);
        assert!(g.load_err.is_empty(), "第 {n} 步失敗：{}", g.load_err);
    }
    assert!(g.native_ch20_sky_key.is_none(), "{}", g.load_err);
    assert_eq!(phases.len(), 6, "{phases:?}");
    eprintln!("天空之鑰整段序列每步準備：合計 {total:?}，最慢一步 {slowest:?}");
}

/// 天空之鑰在原版建立（沒有 HD 美術），進行中開 F2、換主題、關 F2：目前這一步的 HD 幀以凍結的世界重新準備（含圖庫檔案的重新核對），
/// 下一次繪製畫新主題的 HD 幀；關 F2 後沒有 HD 幀、畫原生畫格。
#[test]
fn restage_follows_the_theme_during_the_sequence() {
    use crate::game::modern_hd_restage::tests::{apply_interface, apply_theme};
    if !child("restage_follows_the_theme_during_the_sequence") {
        return;
    }
    let mut g = battle(Some("sky-key-restage"), true);
    g.modern_story_portraits = None;
    g.modern_theme_epoch = 0;
    g.start_native_ch20_sky_key_sequence(recovered_ch20_sky_key_spec(), None).unwrap();
    let j = g.native_ch20_sky_key.as_ref().unwrap();
    assert!(j.hd_frame.is_none() && j.hd_world.is_some(), "原版建立時沒有 HD 幀，但世界照樣凍結");
    while g.native_ch20_sky_key.as_ref().unwrap().phase != NATIVE_CH20_SKY_KEY_FIRST_FRAMES {
        g.native_ch20_sky_key.as_mut().unwrap().drawn = true;
        g.step_native_ch20_sky_key();
    }
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_ch20_sky_key(Some(&mut screen)) && !g.modern_hd_world_visible);
    // 開 F2：這一步的 HD 幀以新主題準備。
    apply_theme(&mut g, Some(hd_theme(125))).unwrap_or_else(|err| panic!("{}", err.message()));
    let j = g.native_ch20_sky_key.as_ref().unwrap();
    assert!(j.hd_frame.is_some() && j.hd_theme == g.modern_theme_token(), "{}", g.load_err);
    g.native_ch20_sky_key.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_ch20_sky_key(Some(&mut screen)) && g.modern_hd_world_visible, "{}", g.load_err);
    // 換主題：新序號，仍有 HD 幀。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    let j = g.native_ch20_sky_key.as_ref().unwrap();
    assert!(j.hd_theme != before && j.hd_frame.is_some());
    // 開與關 F11：HD 美術下 HD 幀仍在。
    apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
    apply_interface(&mut g, PLAYER_INTERFACE_ORIGINAL).unwrap();
    assert!(g.native_ch20_sky_key.as_ref().unwrap().hd_frame.is_some());
    // 關 F2：沒有 HD 幀，畫原生畫格。
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_ch20_sky_key.as_ref().unwrap().hd_frame.is_none());
    g.modern_hd_world_visible = false;
    g.native_ch20_sky_key.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_ch20_sky_key(Some(&mut screen)) && !g.modern_hd_world_visible);
}
