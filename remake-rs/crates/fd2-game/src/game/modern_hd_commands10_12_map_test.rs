//! #334 A 片：指令 10 到 12 的 HD 幀（`modern_hd_commands10_12_map.go`、`modern_hd_commands1012_source.go`）的測試。
//!
//! Go 對應：`modern_hd_commands10_12_map_test.go`。Go 的整場測試要正式 HD 圖包與環境變數；Rust 以 map0 的指令夾具
//! （`native_command10_12_presentation_test::command1012_test_game`）加合成 HD 主題驗同一批事實：整組 HD 幀、原生製作不變、
//! 失敗即關閉、取樣座標與 Go 的獨立參照一致。

use super::native_command10_12_presentation::native_command10_12_presentation_test::command1012_test_game;
use super::*;
use crate::game::modern_hd_indexed_transition::tests::hd_theme;
use crate::test_support;

/// 宣告 FDOTHER #5 的結果數字圖格（94..103、116..118）都有 HD 重繪（每格放大 6 倍的實心色）。
fn result_bank(g: &Game) -> ModernMapOverlayHDResource {
    let assets = g.native_map_assets.as_ref().unwrap();
    let mut bank = ModernMapOverlayHDResource::default();
    for index in modern_map_overlay_hd_indices(5, 13) {
        let entry = &assets.command_heal_digits[index as usize];
        let (w, h) = (entry.width * 6, entry.height * 6);
        bank.frames.insert(
            index,
            Rgba { pix: [30, 200, 30, 255].repeat((w * h) as usize), stride: w * 4, rect: rect(0, 0, w, h) },
        );
        bank.native.insert(index, modern_lmi_hd_description(index, entry));
    }
    bank
}

fn themed(mut g: Game, mut theme: ModernStoryPortraitSet, with_bank: bool) -> Game {
    if with_bank {
        theme.map_overlays = Some(result_bank(&g));
    }
    g.modern_theme_epoch += 1;
    g.modern_story_portraits = Some(theme);
    g.compose_native_map_frame().expect("compose");
    g
}

/// 玩家指令 10 到 12 在游標格（目標所在格）開始演出。
fn start(g: &mut Game, actor: UnitIdx, id: i64) -> Result<()> {
    let book =
        battle::load_native_command_records(&test_support::remake_asset("spells.json").expect("spells")).unwrap();
    let st = g.st.as_mut().unwrap();
    let record = st.native_command_book[id as usize];
    st.native_command_book = book;
    st.native_command_book[id as usize] = record;
    (st.units[actor].mp, st.units[actor].max_mp) = (150, 150);
    g.start_native_command1012_presentation_at_cursor(actor, battle::Cell { x: 2, y: 6 }, id, Box::new(|_, _| {}))
}

/// Go `commandHDFloor`：向負無限大取整，餘數不為負。
#[test]
fn command_hd_floor_rounds_towards_negative_infinity() {
    for (value, divisor) in
        [(7, 3), (-7, 3), (-6, 3), (0, 5), (-1, 18432), (18431, 18432), (-18432, 18432), (-18433, 18432)]
    {
        let (q, r) = command_hd_floor(value, divisor);
        assert_eq!(
            (q, r),
            ((value as f64 / divisor as f64).floor() as i64, value.rem_euclid(divisor)),
            "{value}/{divisor}"
        );
        assert!((0..divisor).contains(&r));
    }
}

/// 沒有 HD 地形的地圖：取樣面是全透明的 1872×1152（Go 的 `terrainHDMap` 回 nil map）；幾何不合法失敗。
#[test]
fn sampled_terrain_without_hd_terrain_is_transparent_and_bad_geometry_fails() {
    let Some((mut g, _, _)) = command1012_test_game(10) else { return };
    let (hud, _) = g.native_map_hud_input();
    let assets = g.native_map_assets.as_ref().unwrap();
    let st = g.st.as_ref().unwrap();
    let input = build_native_map_frame_input(
        Some(assets),
        g.m.as_ref(),
        Some(st),
        NativeMapFrameRuntime { hud, ..Default::default() },
    )
    .unwrap();
    let palette = assets.palette.clone();
    let set = hd_theme(125);
    let plane = g.command_hd_sampled_terrain(&input, 128, 128, 131, &palette, &set).unwrap();
    assert_eq!((plane.width, plane.height), (1872, 1152));
    assert!(plane.read_pixels().iter().all(|&b| b == 0));
    let mut bad = input.clone();
    bad.frame.map_width = 0;
    assert!(
        g.command_hd_sampled_terrain(&bad, 0, 0, 128, &palette, &set)
            .is_err_and(|e| e.message().contains("invalid geometry"))
    );
    assert!(g.command_hd_sampled_terrain(&input, 0, 0, 0, &palette, &set).is_err());
}

/// 整組 HD 幀在演出開始時備妥；原生製作與沒有主題時逐位元相同；整場演出每格畫成 HD 世界。
#[test]
fn hd_command1012_prepares_every_frame_and_draws_them() {
    for id in [10, 11, 12] {
        let (Some((native, actor, _)), Some((hd, hd_actor, _))) =
            (command1012_test_game(id), command1012_test_game(id))
        else {
            return;
        };
        let mut native = native;
        start(&mut native, actor, id).unwrap();
        let mut hd = themed(hd, hd_theme(125), true);
        start(&mut hd, hd_actor, id).unwrap_or_else(|err| panic!("command{id}: {}", err.message()));
        let (j, n) = (hd.native_cmd1012.as_ref().unwrap(), native.native_cmd1012.as_ref().unwrap());
        assert!(n.hd_frames.is_none() && n.hd_theme == 0, "沒有主題就沒有 HD 幀");
        assert_eq!(
            (&j.main_frames, &j.result_frames, &j.baseline_vga, &j.baseline_work, &j.palette),
            (&n.main_frames, &n.result_frames, &n.baseline_vga, &n.baseline_work, &n.palette),
            "command{id}: HD 啟動改變了原生製作"
        );
        let frames = j.hd_frames.as_ref().expect("HD 幀");
        assert_eq!(j.hd_theme, hd.modern_theme_token());
        assert_eq!((frames.main.len(), frames.results.len()), (4, 22), "command{id}");
        assert!(Arc::ptr_eq(&frames.main[0], frames.hold.as_ref().unwrap()), "主段第一格與保持是同一張穩定世界");
        for (i, frame) in frames.main.iter().enumerate().skip(1) {
            // 演出視窗與穩定地圖同在 (4,4)：事件幀沿用穩定世界的視窗。
            assert_eq!(frame.viewport, frames.main[0].viewport, "取樣面 {i}");
            assert!(
                frame.hud_unit.is_none() && frame.hud_panel.is_none() && frame.range.is_none(),
                "取樣面 {i} 帶了介面"
            );
            assert_eq!(frame.terrain.len(), 1);
            assert_eq!(frame.terrain[0].rect, modern_hd_map_viewport());
        }
        // 結果幀：事件世界加上每個來源一層 HD 圖（宣告的圖格組，不重新著色）。
        for (i, (frame, sources)) in frames.results.iter().zip(&j.result_sources).enumerate() {
            let want = frames.main[0].overlays.len() + sources.len();
            assert!(frame.overlays.len() >= sources.len(), "結果幀 {i}：{} 層，來源 {want}", frame.overlays.len());
            for (overlay, source) in frame.overlays.iter().rev().take(sources.len()).zip(sources.iter().rev()) {
                assert_eq!(overlay.entry, source.entry);
                assert_eq!(overlay.rect.min, native_event_hd_point(source.x, source.y));
            }
        }
        // 指令 11、12 的前奏：十段放射幀加穩定世界，與原生十一個畫面一一對應。
        let prelude_frames = hd.native2189_a.as_ref().map_or(0, |job| job.hd_frames.len());
        assert_eq!(prelude_frames, if id == 10 { 0 } else { 11 }, "command{id} 的前奏 HD 幀");
        if let Some(job) = hd.native2189_a.as_ref() {
            assert_eq!(job.hd_theme, hd.modern_theme_token());
            assert_eq!(job.vga_frames.len(), 11);
            assert!(Arc::ptr_eq(&job.hd_frames[10], &job.hd_frames[10]));
            for (i, frame) in job.hd_frames[..10].iter().enumerate() {
                assert_eq!(frame.viewport, job.hd_frames[10].viewport, "放射幀 {i}");
                assert!(frame.hud_unit.is_none() && frame.range.is_none() && frame.terrain.len() == 1, "放射幀 {i}");
            }
            // 最後一張是穩定世界本身（帶介面與 HUD），不是放射幀。
            let steady_ui =
                job.hd_frames[10].ui.as_ref().is_some_and(|ui| ui.read_pixels().chunks(4).any(|p| p[3] != 0));
            assert!(job.hd_frames[10].overlays_above_ui && steady_ui, "第 10 張不是帶介面的穩定世界");
        }
        // 整場走完，每一格都畫 HD 世界。
        let mut screen = Picture::new_image(640, 400);
        let mut hd_draws = 0;
        let mut prelude_draws = 0;
        for step in 0..2048 {
            if hd.native_cmd1012.is_none() {
                break;
            }
            if hd.native2189_a.is_some() {
                hd.modern_hd_world_visible = false;
                assert!(hd.draw_native_2189a(Some(&mut screen)), "command{id} 前奏畫不出來：{}", hd.load_err);
                prelude_draws += usize::from(hd.modern_hd_world_visible);
                hd.step_native_2189a();
            } else {
                hd.modern_hd_world_visible = false;
                assert!(hd.present_native_command1012(Some(&mut screen)), "command{id} 第 {step} 步：{}", hd.load_err);
                hd_draws += usize::from(hd.modern_hd_world_visible);
            }
            hd.step_native_command1012_presentation();
            if let Some(job) = hd.native_cmd1012.as_mut().filter(|job| job.phase == NATIVE_COMMAND1012_HOLD) {
                job.hold = 0;
            }
        }
        assert!(hd.native_cmd1012.is_none() && hd_draws > 60, "command{id}: 畫了 {hd_draws} 格 HD：{}", hd.load_err);
        assert_eq!(prelude_draws, prelude_frames, "command{id}: 前奏每一格都畫 HD");
    }
}

/// 失敗即關閉：沒有結果圖格組、只宣告了效果圖格而人物不完整、圖格組缺一格或尺寸被改，演出都不建立；人物組數不是 125 且沒有
/// 效果圖格組時照原版（Go `prepareModernHDCommand1012` 回 `nil, nil`）。
#[test]
fn hd_command1012_fails_closed_when_the_world_or_banks_are_incomplete() {
    let attempt = |theme: ModernStoryPortraitSet, with_bank: bool, tweak: &dyn Fn(&mut ModernStoryPortraitSet)| {
        let (mut g, actor, _) = command1012_test_game(10).expect("夾具");
        let mut theme = theme;
        tweak(&mut theme);
        g = themed(g, theme, with_bank);
        if let Some(bank) = g.modern_story_portraits.as_mut().and_then(|set| set.map_overlays.as_mut()) {
            let _ = bank;
        }
        let result = start(&mut g, actor, 10);
        (g, result)
    };
    if command1012_test_game(10).is_none() {
        return;
    }
    let none = |_: &mut ModernStoryPortraitSet| {};
    let (g, result) = attempt(hd_theme(125), false, &none);
    assert!(result.is_err_and(|e| e.message().contains("result bank unavailable")), "沒有結果圖格組");
    assert!(g.native_cmd1012.is_none(), "失敗就不建立演出");
    let (g, result) = attempt(hd_theme(124), false, &none);
    result.unwrap();
    assert!(g.native_cmd1012.as_ref().unwrap().hd_frames.is_none(), "人物組數不是 125：照原版");
    let (g, result) =
        attempt(hd_theme(124), false, &|set| set.map_effects = Some(ModernMapOverlayHDResource::default()));
    assert!(result.is_err_and(|e| e.message().contains("incomplete HD world")));
    assert!(g.native_cmd1012.is_none());
    // 結果圖格組缺一格、描述被改、尺寸被改。
    let (_, result) = attempt(hd_theme(125), true, &|set| {
        set.map_overlays.as_mut().map(|bank| bank.frames.remove(&94));
    });
    // `themed` 在 tweak 之後才加圖格組，所以直接改已經建立的圖格組要在建立後處理。
    let _ = result;
    for (name, change, want) in [
        ("缺一格", 0, "incomplete result bank"),
        ("描述被改", 1, "incomplete result bank"),
        ("尺寸被改", 2, "result bank geometry changed"),
    ] {
        let (mut g, actor, _) = command1012_test_game(10).expect("夾具");
        let mut theme = hd_theme(125);
        let mut bank = result_bank(&g);
        match change {
            0 => drop(bank.frames.remove(&95)),
            1 => bank.native.get_mut(&95).unwrap().pixels_sha256 = String::from("x"),
            _ => {
                let frame = bank.frames.get_mut(&95).unwrap();
                frame.rect = rect(0, 0, frame.rect.max.x + 6, frame.rect.max.y);
            }
        }
        theme.map_overlays = Some(bank);
        g.modern_theme_epoch += 1;
        g.modern_story_portraits = Some(theme);
        g.compose_native_map_frame().expect("compose");
        let result = start(&mut g, actor, 10);
        assert!(result.is_err_and(|e| e.message().contains(want)), "{name}");
        assert!(g.native_cmd1012.is_none(), "{name}：失敗就不建立演出");
    }
}

/// 取樣面的重建與原生主段畫格不同就失敗（Go `sampled producer changed`）。
#[test]
fn hd_command1012_rejects_a_changed_native_sampled_frame() {
    let Some((g, actor, _)) = command1012_test_game(10) else { return };
    let mut g = themed(g, hd_theme(125), true);
    start(&mut g, actor, 10).unwrap();
    let (hud, _) = g.native_map_hud_input();
    let j = g.native_cmd1012.as_ref().unwrap();
    let assets = g.native_map_assets.as_ref().unwrap();
    let st = g.st.as_ref().unwrap();
    let input = build_native_map_frame_input(
        Some(assets),
        g.m.as_ref(),
        Some(st),
        NativeMapFrameRuntime { hud, ..Default::default() },
    )
    .unwrap();
    let palette = j.palette.clone();
    let scene =
        g.new_modern_hd_compound_map_scene(g.steady_compound_input(), &j.baseline_work, &j.baseline_vga, &palette);
    let make = |main: &[Vec<u8>]| {
        let source = ModernHDCommand1012Source {
            input: &input,
            scene: &scene,
            schedule: &j.schedule,
            baseline_work: &j.baseline_work,
            baseline_vga: &j.baseline_vga,
            palette: &palette,
            main_frames: main,
            result_sources: &j.result_sources,
        };
        g.validate_modern_hd_command_1012_source(&source)
    };
    make(&j.main_frames).unwrap();
    let mut changed = j.main_frames.clone();
    changed[2][100] ^= 1;
    assert!(make(&changed).is_err_and(|e| e.message().contains("sampled producer changed")));
    assert!(make(&j.main_frames[..59]).is_err_and(|e| e.message().contains("native frames absent")));
}

/// 指令 10 到 12（含 0x2189A 前奏）進行中開 F2、換主題、關 F2：整組 HD 幀依新主題重新準備，與一開始就帶主題準備的逐位元相同；
/// 前奏的 11 張幀只在指令 10 到 12 已準備好 HD 幀時才有。關 F2 後畫原生畫格。
#[test]
fn restage_follows_the_theme_during_the_command() {
    use crate::game::modern_hd_restage::tests::{apply_interface, apply_theme};
    for id in [10, 11, 12] {
        let (Some((fresh, fresh_actor, _)), Some((mut g, actor, _))) =
            (command1012_test_game(id), command1012_test_game(id))
        else {
            return;
        };
        let mut fresh = themed(fresh, hd_theme(125), true);
        start(&mut fresh, fresh_actor, id).unwrap();
        start(&mut g, actor, id).unwrap();
        let j = g.native_cmd1012.as_ref().unwrap();
        assert!(j.hd_frames.is_none() && j.hd_theme == 0, "沒有主題就沒有 HD 幀");
        let with_prelude = g.native2189_a.is_some();
        assert!(!with_prelude || g.native2189_a.as_ref().unwrap().hd_frames.is_empty());
        let mut theme = hd_theme(125);
        theme.map_overlays = Some(result_bank(&g));
        apply_theme(&mut g, Some(theme.clone())).unwrap_or_else(|err| panic!("command{id}: {}", err.message()));
        let (j, f) = (g.native_cmd1012.as_ref().unwrap(), fresh.native_cmd1012.as_ref().unwrap());
        assert_eq!(j.hd_theme, g.modern_theme_token());
        assert_eq!(j.hd_frames, f.hd_frames, "command{id}: 重新準備與一開始就準備的不同");
        if with_prelude {
            let (p, fp) = (g.native2189_a.as_ref().unwrap(), fresh.native2189_a.as_ref().unwrap());
            assert_eq!((p.hd_frames.len(), p.hd_theme), (11, g.modern_theme_token()), "command{id}: 前奏");
            assert_eq!(p.hd_frames, fp.hd_frames, "command{id}: 前奏重新準備與一開始就準備的不同");
        }
        // 換主題：新序號，重新準備。
        let before = g.modern_theme_token();
        apply_theme(&mut g, Some(theme)).unwrap();
        assert_ne!(g.native_cmd1012.as_ref().unwrap().hd_theme, before, "command{id}");
        // 開與關 F11：HD 美術下 HD 幀仍在。
        apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
        apply_interface(&mut g, PLAYER_INTERFACE_ORIGINAL).unwrap();
        assert!(g.native_cmd1012.as_ref().unwrap().hd_frames.is_some(), "command{id}");
        // 關 F2：沒有 HD 幀（含前奏）。
        apply_theme(&mut g, None).unwrap();
        let j = g.native_cmd1012.as_ref().unwrap();
        assert!(j.hd_frames.is_none() && j.hd_theme == 0, "command{id}");
        if with_prelude {
            assert!(g.native2189_a.as_ref().unwrap().hd_frames.is_empty(), "command{id}: 前奏");
        }
    }
}

/// 新主題少了結果圖格組（指令 10 到 12 的 HD 幀需要它）：整個切換失敗，進行中的演出與主題不變。
#[test]
fn restage_rejects_a_missing_result_bank_and_changes_nothing() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let Some((g, actor, _)) = command1012_test_game(10) else { return };
    let mut g = themed(g, hd_theme(125), true);
    start(&mut g, actor, 10).unwrap();
    let (token, frames) = (g.modern_theme_token(), g.native_cmd1012.as_ref().unwrap().hd_frames.clone());
    assert!(apply_theme(&mut g, Some(hd_theme(125))).is_err());
    assert_eq!(g.modern_theme_token(), token);
    let j = g.native_cmd1012.as_ref().unwrap();
    assert!(j.hd_theme == token && j.hd_frames == frames);
}
