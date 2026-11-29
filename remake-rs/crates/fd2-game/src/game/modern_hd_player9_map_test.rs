//! #334 B 片：玩家指令 9 的 HD 幀測試。
//!
//! Go 對應：`modern_hd_player9_map_test.go` 的 `FrozenInputMatchesSnapshot`、`FrozenInputRejectsDifferentSnapshot`、
//! `FullThemePreflightAndF2Atomic`（HD 幀整組備妥、原生製作不變、來源不符失敗即關閉）。Go 的 `applyTheme` 階段式準備在 Rust 是 `Game::stage_modern_hd_player9`
//! （R6 開關前，`restage_*` 測試）。夾具是第一章 map0 的指令測具（原版分離素材包與 FLAME2，子行程環境與
//! `native_command9_player_presentation_test.rs` 相同）加合成的 HD 主題；正式 HD 圖包的版本在
//! `real_art_player9_draws_every_phase_with_the_registered_art`。

use super::*;
use crate::game::modern_hd_indexed_transition::tests::hd_theme;
use crate::game::native_command9_player_presentation::native_command9_player_presentation_test::player9_test_game;
use crate::test_support;

fn child(name: &str) -> bool {
    if test_support::input("FD2_ASSET_PACK", "surfaces/BG_000/resource.json").is_none() {
        return false;
    }
    f_child_env(module_path!(), name, |_| vec![("FD2_MUTE", "1".into())]).is_some()
}

/// 效果（#6 的 87..113）與結果（#5 的 94..103、116..118）都宣告 HD 重繪：每格放大 6 倍的實心色，身分取自原生圖格。
fn declared_banks(g: &Game) -> (ModernMapOverlayHDResource, ModernMapOverlayHDResource) {
    let assets = g.native_map_assets.as_ref().unwrap();
    let make = |entries: &[fdother::LMI1Entry], resource: i64, count: i64, colour: u8| {
        let mut bank = ModernMapOverlayHDResource::default();
        for index in modern_map_overlay_hd_indices(resource, count) {
            let entry = &entries[index as usize];
            let (w, h) = (entry.width * 6, entry.height * 6);
            bank.frames.insert(
                index,
                Rgba { pix: [colour, 0, 0, 255].repeat((w * h) as usize), stride: w * 4, rect: rect(0, 0, w, h) },
            );
            bank.native.insert(index, modern_lmi_hd_description(index, entry));
        }
        bank
    };
    (make(&assets.command_heal_digits, 5, 13, 100), make(&assets.fdother6, 6, 27, 200))
}

fn theme(g: &Game, declared: bool) -> ModernStoryPortraitSet {
    let mut set = hd_theme(125);
    if declared {
        (set.map_overlays, set.map_effects) = {
            let (overlays, effects) = declared_banks(g);
            (Some(overlays), Some(effects))
        };
    }
    set
}

/// 測具遊戲；`hd` 為 `Some(declared)` 時掛合成的主題（穩定世界在主題設好之後才合成，所以 `compose` 會記下 HD 世界與食譜）。
fn game(hit: bool, hd: Option<bool>) -> Option<(Game, UnitIdx, UnitIdx)> {
    let (mut g, actor, target) = player9_test_game(hit)?;
    if let Some(declared) = hd {
        g.modern_story_portraits = Some(theme(&g, declared));
        g.modern_theme_epoch = 1;
        g.compose_native_map_frame().expect("原生穩定畫格");
    }
    Some((g, actor, target))
}

fn start(g: &mut Game, actor: UnitIdx, target: UnitIdx) -> Result<()> {
    g.start_native_command9_player_presentation(actor, Some(target), Box::new(|_, _| {}))
}

/// HD 幀整組備妥（八段調色盤、27 張效果、22 張結果與保持段），原生製作與沒有主題時逐位元相同，
/// 效果與結果幀是事件世界加上 LMI 圖層（有宣告用 HD 圖，沒有宣告用原生像素放大 6 倍）。
#[test]
fn hd_player9_prepares_every_frame_and_keeps_the_native_producer() {
    if !child("hd_player9_prepares_every_frame_and_keeps_the_native_producer") {
        return;
    }
    for hit in [true, false] {
        for declared in [false, true] {
            let (mut hd, actor, target) = game(hit, Some(declared)).unwrap();
            let (mut native, ..) = game(hit, None).unwrap();
            start(&mut hd, actor, target).unwrap_or_else(|err| panic!("{}", err.message()));
            start(&mut native, actor, target).unwrap();
            let (j, n) = (hd.native_cmd9_player.as_ref().unwrap(), native.native_cmd9_player.as_ref().unwrap());
            assert!(n.hd_frames.is_none() && n.hd_theme == 0);
            assert_eq!(
                (&j.palettes, &j.effect_frames, &j.result_frames, &j.baseline_vga, &j.baseline_work),
                (&n.palettes, &n.effect_frames, &n.result_frames, &n.baseline_vga, &n.baseline_work),
                "HD 啟動改變了原生製作"
            );
            let frames = j.hd_frames.as_ref().expect("HD 幀");
            assert_eq!(j.hd_theme, hd.modern_theme_token());
            assert_eq!((frames.palette.len(), frames.effects.len(), frames.results.len()), (8, 27, 22));
            assert_eq!(frames.uses_hd_effects, declared);
            let hold = frames.hold.as_ref().unwrap();
            assert!(hold.overlays_above_ui && hold.overlays.is_empty());
            for frame in &frames.palette {
                assert!(frame.overlays_above_ui && frame.overlays.is_empty());
            }
            let event = modern_player9_event_frame(
                hold,
                &j.baseline_vga,
                &color_palette_from_nrgba(&fdother::vga_palette_from_dac(&hd.native_map_dac).unwrap()),
            );
            for (i, (frame, sources)) in frames.effects.iter().zip(&j.effect_sources).enumerate() {
                assert_eq!(frame.viewport, event.viewport);
                assert_eq!(frame.overlays.len(), sources.len(), "效果 {i}");
                for (layer, source) in frame.overlays.iter().zip(sources) {
                    assert_eq!(
                        (layer.entry, layer.rect.min),
                        (source.entry, Point { x: source.x * 6, y: source.y * 6 })
                    );
                    let size = layer.image.as_ref().unwrap();
                    assert_eq!(layer.rect.max.x - layer.rect.min.x, size.width);
                    // 宣告了 HD 圖用實心色，沒有宣告是原生像素放大（色盤色，有透明格）。
                    assert_eq!(size.read_pixels()[0] == 200 && size.read_pixels()[3] == 255, declared, "效果 {i}");
                }
            }
            for (i, (frame, sources)) in frames.results.iter().zip(&j.result_sources).enumerate() {
                assert_eq!(frame.overlays.len(), sources.len(), "結果 {i}");
            }
        }
    }
}

/// 每一個階段畫對的 HD 幀；演出走完時交易寫回。
#[test]
fn every_phase_draws_its_hd_frame() {
    if !child("every_phase_draws_its_hd_frame") {
        return;
    }
    let (mut g, actor, target) = game(true, Some(true)).unwrap();
    start(&mut g, actor, target).unwrap();
    let frames = g.native_cmd9_player.as_ref().unwrap().hd_frames.clone().unwrap();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut phases = std::collections::BTreeSet::new();
    for steps in 0..400 {
        let Some((phase, frame)) = g.native_cmd9_player.as_ref().map(|j| (j.phase, j.frame)) else { break };
        assert!(g.present_native_command9_player(Some(&mut screen)), "第 {steps} 步繪製失敗：{}", g.load_err);
        let j2 = g.native_cmd9_player.as_ref().unwrap();
        let index = j2.frame as usize;
        let want = match j2.phase {
            NATIVE_COMMAND9_PLAYER_PALETTE => &frames.palette[index],
            NATIVE_COMMAND9_PLAYER_EFFECT => &frames.effects[index],
            NATIVE_COMMAND9_PLAYER_RESULT => &frames.results[index],
            _ => frames.hold.as_ref().unwrap(),
        };
        assert_eq!(g.modern_hd_map_presented.as_ref(), Some(&**want), "階段 {phase:?} 第 {frame} 幀");
        assert!(g.modern_hd_world_visible && j2.drawn);
        phases.insert(j2.phase.0);
        g.step_native_command9_player_presentation();
    }
    assert!(g.native_cmd9_player.is_none() && g.load_err.is_empty(), "演出沒有走完：{}", g.load_err);
    assert_eq!(phases.len(), 4, "{phases:?}");
}

/// 舊主題（只有人物頭像，沒有完整的 HD 地圖人物）：沒有 HD 幀，演出照原版；主題宣告了效果圖格卻沒有完整人物是錯誤。
#[test]
fn legacy_portrait_only_themes_keep_the_native_frames_and_declared_banks_need_the_world() {
    if !child("legacy_portrait_only_themes_keep_the_native_frames_and_declared_banks_need_the_world") {
        return;
    }
    let (mut g, actor, target) = game(true, None).unwrap();
    g.modern_story_portraits = Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() });
    g.modern_theme_epoch = 1;
    start(&mut g, actor, target).unwrap();
    assert!(g.native_cmd9_player.as_ref().unwrap().hd_frames.is_none());
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.present_native_command9_player(Some(&mut screen)) && !g.modern_hd_world_visible);
    // 宣告了效果與結果圖格，但 HD 地圖人物不完整。
    let (mut g, actor, target) = game(true, None).unwrap();
    let mut set = theme(&g, true);
    set.map_sprites_hd.clear();
    g.modern_story_portraits = Some(set);
    g.modern_theme_epoch = 1;
    let (work, vga) = (g.native_map_work.clone(), g.native_map_vga.clone());
    assert!(start(&mut g, actor, target).is_err() && g.native_cmd9_player.is_none());
    assert_eq!((g.native_map_work, g.native_map_vga), (work, vga));
}

/// 壞的 HD 來源讓整個演出不啟動（Go `FullThemePreflightAndF2Atomic`）：只宣告了一半、少一格、尺寸不對、原生身分不符。
#[test]
fn a_bad_hd_source_rejects_the_presentation_atomically() {
    if !child("a_bad_hd_source_rejects_the_presentation_atomically") {
        return;
    }
    for damage in ["no-effects", "no-results", "missing-entry", "size", "native", "no-world-cell"] {
        let (mut g, actor, target) = game(true, None).unwrap();
        let mut set = theme(&g, true);
        match damage {
            "no-effects" => set.map_effects = None,
            "no-results" => drop(set.map_overlays.as_mut().unwrap().frames.remove(&94)),
            "missing-entry" => drop(set.map_effects.as_mut().unwrap().frames.remove(&113)),
            "size" => set.map_effects.as_mut().unwrap().frames.get_mut(&87).unwrap().rect = rect(0, 0, 3, 3),
            "native" => drop(set.map_overlays.as_mut().unwrap().native.insert(95, ModernLMIHDDescriptor::default())),
            _ => drop(set.map_effects.as_mut().unwrap().native.remove(&100)),
        }
        g.modern_story_portraits = Some(set);
        g.modern_theme_epoch = 1;
        g.compose_native_map_frame().expect("原生穩定畫格");
        let (state, work, vga, rng) =
            (format!("{:?}", g.st), g.native_map_work.clone(), g.native_map_vga.clone(), g.native_rng_state);
        assert!(start(&mut g, actor, target).is_err(), "{damage}：壞來源啟動了演出");
        assert!(g.native_cmd9_player.is_none(), "{damage}");
        assert_eq!(
            (format!("{:?}", g.st), g.native_map_work, g.native_map_vga, g.native_rng_state),
            (state, work, vga, rng)
        );
    }
}

/// 凍結的輸入必須合成出目前的原生畫格（Go `FrozenInputMatchesSnapshot`／`RejectsDifferentSnapshot`）：改動 VGA 就失敗，
/// 沒有穩定世界的輸入時照 Go 退回重算 HUD 輸入。
#[test]
fn the_frozen_input_must_compose_the_current_native_frame() {
    if !child("the_frozen_input_must_compose_the_current_native_frame") {
        return;
    }
    let (mut g, ..) = game(true, Some(false)).unwrap();
    let frozen = g.freeze_native_command9_map_input().expect("凍結");
    let steady = g.steady_input().expect("穩定合成記下了輸入").expect("凍結的輸入");
    assert!(Arc::ptr_eq(&frozen, &steady), "凍結的是穩定合成記下的那一份");
    // 合成只寫視窗內的像素（外圈四個原生像素是上一次的畫面），所以改視窗內的一格。
    let inside = 10 * 320 + 10;
    g.native_map_vga[inside] ^= 1;
    let err = g.freeze_native_command9_map_input().unwrap_err();
    assert!(err.message().contains("typed input differs from frozen VGA snapshot"), "{}", err.message());
    g.native_map_vga[inside] ^= 1;
    // 沒有穩定世界的輸入（Go 的 `nativeMapFrameSource == nil`）：重算 HUD 輸入，仍須合成出相同的畫格。
    g.native_map_hd_steady = None;
    g.freeze_native_command9_map_input().expect("退回重算");
}

/// 第 23 章：場景持有暫存底層，八段調色盤、保持段與每一格都在地形之下畫整張 HD 舞台底圖，單位圖依調色盤重新著色；
/// 舞台底圖與暫存面的列旋轉對不上時整個演出不啟動。
#[test]
fn chapter_23_draws_the_stage_art_under_every_frame() {
    use crate::game::modern_hd_map_stage::tests::real_native_stage;
    if !child("chapter_23_draws_the_stage_art_under_every_frame") {
        return;
    }
    let stage = real_native_stage().expect("子行程有原版分離素材包，讀得到 FDOTHER #42");
    let (mut g, actor, target) = player9_test_game(true).unwrap();
    let mut set = theme(&g, true);
    set.map_stages.insert(42, stage);
    g.native_map_assets.as_mut().unwrap().map_index = 23;
    g.modern_story_portraits = Some(set);
    g.modern_theme_epoch = 1;
    g.compose_native_map_frame().expect("第 23 章的穩定畫格");
    assert!(g.native_ch23_state.is_some() && g.steady_input().is_some_and(|input| input.is_ok()));
    start(&mut g, actor, target).unwrap_or_else(|err| panic!("{}", err.message()));
    let job = g.native_cmd9_player.as_ref().unwrap();
    let frames = job.hd_frames.as_ref().expect("HD 幀");
    for (i, frame) in frames.palette.iter().chain(std::iter::once(frames.hold.as_ref().unwrap())).enumerate() {
        assert!(frame.stage_art, "第 {i} 張穩定世界沒有舞台底圖");
        assert_eq!((frame.terrain[0].image.width, frame.terrain[0].image.height), (1872, 1152));
        assert!(frame.units.iter().all(|unit| unit.colour_image.is_some()), "第 {i} 張的單位圖沒有重新著色");
    }
    // 效果與結果幀由保持段轉成事件幀，舞台底圖跟著視窗上移 24 個 HD 像素。
    for frame in frames.effects.iter().chain(&frames.results) {
        assert!(
            frame.stage_art && frame.terrain[0].rect == rect_add(modern_hd_map_viewport(), Point { x: -24, y: -24 })
        );
    }
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for steps in 0..400 {
        if g.native_cmd9_player.is_none() {
            break;
        }
        assert!(g.present_native_command9_player(Some(&mut screen)), "第 {steps} 步：{}", g.load_err);
        g.step_native_command9_player_presentation();
    }
    assert!(g.native_cmd9_player.is_none() && g.load_err.is_empty(), "{}", g.load_err);
    // 列旋轉對不上：演出不啟動。
    let (mut g, actor, target) = player9_test_game(true).unwrap();
    let mut set = theme(&g, true);
    let mut wrong = (*real_native_stage().unwrap()).clone();
    wrong.native.pixels[0] ^= 1;
    set.map_stages.insert(42, Arc::new(wrong));
    g.native_map_assets.as_mut().unwrap().map_index = 23;
    g.modern_story_portraits = Some(set);
    g.modern_theme_epoch = 1;
    g.compose_native_map_frame().expect("第 23 章的穩定畫格");
    assert!(start(&mut g, actor, target).is_err_and(|e| e.message().contains("indexed row rotation changed")));
    assert!(g.native_cmd9_player.is_none());
}

/// 建立之後換了主題序號卻沒有重新準備（沒有走 `stage_modern_hd_jobs`）：退回原生畫格。
#[test]
fn a_theme_change_falls_back_to_the_native_frames() {
    if !child("a_theme_change_falls_back_to_the_native_frames") {
        return;
    }
    let (mut g, actor, target) = game(true, Some(false)).unwrap();
    start(&mut g, actor, target).unwrap();
    g.modern_theme_epoch += 1;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.modern_hd_world_visible = false;
    assert!(g.present_native_command9_player(Some(&mut screen)));
    assert!(g.native_cmd9_player.as_ref().unwrap().drawn && !g.modern_hd_world_visible);
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh`）與第一章 map0：玩家指令 9 以登錄的 HD 地形與效果、結果圖格準備整組幀，
/// 每個階段都畫得出來；量測準備時間。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_player9_draws_every_phase_with_the_registered_art() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    for hit in [true, false] {
        let Some((mut g, actor, target)) = player9_test_game(hit) else { return };
        g.modern_story_portraits = Some(real_theme_set());
        g.modern_theme_epoch = 1;
        g.compose_native_map_frame().expect("原生穩定畫格");
        let started = std::time::Instant::now();
        start(&mut g, actor, target).unwrap_or_else(|err| panic!("{}", err.message()));
        eprintln!("玩家指令 9（hit={hit}）HD 幀的製作時間：{:?}", started.elapsed());
        let frames = g.native_cmd9_player.as_ref().unwrap().hd_frames.clone().expect("HD 幀");
        assert!(frames.uses_hd_effects, "正式主題宣告了效果與結果圖格");
        assert!(frames.palette.iter().all(|f| !f.terrain.is_empty()), "調色盤幀帶 HD 地形");
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        for steps in 0..400 {
            if g.native_cmd9_player.is_none() {
                break;
            }
            assert!(g.present_native_command9_player(Some(&mut screen)), "第 {steps} 步：{}", g.load_err);
            g.step_native_command9_player_presentation();
        }
        assert!(g.native_cmd9_player.is_none() && g.load_err.is_empty(), "{}", g.load_err);
    }
}

/// 玩家指令 9 進行中開 F2、換主題、關 F2：整組 HD 幀（八段調色盤、效果、結果、保持）依新主題重新準備，與一開始就帶主題準備的
/// 相同；關 F2 後畫原生畫格。
#[test]
fn restage_follows_the_theme_and_the_interface_during_the_presentation() {
    use crate::game::modern_hd_restage::tests::{apply_interface, apply_theme};
    if !child("restage_follows_the_theme_and_the_interface_during_the_presentation") {
        return;
    }
    let (mut fresh, fresh_actor, fresh_target) = game(true, Some(true)).unwrap();
    start(&mut fresh, fresh_actor, fresh_target).unwrap();
    let (mut g, actor, target) = game(true, None).unwrap();
    start(&mut g, actor, target).unwrap();
    assert!(g.native_cmd9_player.as_ref().unwrap().hd_frames.is_none());
    let declared = theme(&g, true);
    apply_theme(&mut g, Some(declared.clone())).unwrap();
    let j = g.native_cmd9_player.as_ref().unwrap();
    assert_eq!(j.hd_theme, g.modern_theme_token());
    assert_eq!(j.hd_frames, fresh.native_cmd9_player.as_ref().unwrap().hd_frames, "重新準備與一開始就準備的不同");
    // 每個階段畫新主題的 HD 幀。
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for phase in [NATIVE_COMMAND9_PLAYER_PALETTE, NATIVE_COMMAND9_PLAYER_EFFECT, NATIVE_COMMAND9_PLAYER_RESULT] {
        let j = g.native_cmd9_player.as_mut().unwrap();
        (j.phase, j.frame, j.drawn) = (phase, 3, false);
        g.modern_hd_world_visible = false;
        assert!(g.present_native_command9_player(Some(&mut screen)));
        assert!(g.modern_hd_world_visible, "階段 {phase:?} 沒有畫 HD 世界");
    }
    // 換主題：新序號，重新準備。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(declared)).unwrap();
    assert_ne!(g.native_cmd9_player.as_ref().unwrap().hd_theme, before);
    apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
    apply_interface(&mut g, PLAYER_INTERFACE_ORIGINAL).unwrap();
    assert!(g.native_cmd9_player.as_ref().unwrap().hd_frames.is_some());
    // 關 F2：沒有 HD 幀，畫原生畫格。
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_cmd9_player.as_ref().unwrap().hd_frames.is_none());
    g.modern_hd_world_visible = false;
    g.native_cmd9_player.as_mut().unwrap().drawn = false;
    assert!(g.present_native_command9_player(Some(&mut screen)) && !g.modern_hd_world_visible);
}

/// 原版建立的演出，新主題宣告不全（沒有完整人物卻宣告了效果）：整個切換失敗，演出與主題不變。
#[test]
fn restage_rejects_a_bad_theme_and_changes_nothing() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    if !child("restage_rejects_a_bad_theme_and_changes_nothing") {
        return;
    }
    let (mut g, actor, target) = game(true, Some(true)).unwrap();
    start(&mut g, actor, target).unwrap();
    let (token, frames) = (g.modern_theme_token(), g.native_cmd9_player.as_ref().unwrap().hd_frames.clone());
    let mut bad = theme(&g, true);
    bad.map_effects.as_mut().unwrap().frames.remove(&113);
    assert!(apply_theme(&mut g, Some(bad)).is_err());
    assert_eq!(g.modern_theme_token(), token);
    let j = g.native_cmd9_player.as_ref().unwrap();
    assert!(j.hd_theme == token && j.hd_frames == frames);
}
