//! #334 B 片：0x1DB65 死亡演出的 HD 幀與第 23 章凍結來源的測試。
//!
//! Go 對應：`modern_hd_death_test.go` 的 `ScheduleAndAtomicPreflight`（26 幀、圖層累積、壞來源整個演出不啟動）與
//! `RetainsAuxiliarySeedWithoutSteadyWriter`；`modern_hd_death_stage_test.go` 的 `SourceAndReject`（改動任何一項凍結來源就不通過）、
//! `ColdFailureIsAtomic`、`UsesSnapshotSeed`。Go 的 `applyTheme` 階段式準備在 Rust 是 `Game::stage_modern_hd_death`（R6 開關前，`restage_*` 測試）。
//! 夾具是合成的素材加一個站著的單位（`complete_native_map_frame_fixture`）加合成的 HD 主題；第 23 章的整張 HD 舞台底圖（A 片）
//! 以每個像素都不同的合成舞台驗證，原版模式的凍結來源與重組比對（Go 在原版模式也執行）另有測試。

use super::*;
use crate::game::modern_hd_indexed_transition::tests::hd_theme;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;

/// 單位站在 `(0,0)`，原版 FDOTHER 圖格都是 1×1 的合成像素；`map_index` 在合成之後才改（第 23 章的暫存底層要另外的合成狀態）。
fn game(theme: Option<ModernStoryPortraitSet>, map_index: i64) -> Game {
    let (mut assets, field, state) = complete_native_map_frame_fixture();
    assets.palette_dac = (0..256 * 3).map(|n| ((n / 3) >> 2) as u8).collect();
    let dac = assets.palette_dac.clone();
    let mut g = Game {
        native_map_assets: Some(assets),
        native_map_dac: dac,
        m: Some(field),
        st: Some(state),
        sfx: BTreeMap::from([(fdother::NATIVE_CH28_POST_SFX_INDEX, vec![1u8])]),
        ..Default::default()
    };
    if theme.is_some() {
        g.modern_theme_epoch = 1;
    }
    g.modern_story_portraits = theme;
    g.compose_native_map_frame_at_with_palette_cycle(VIRTUAL_CLOCK_ORIGIN, false, true).expect("compose");
    if map_index == 23 {
        g.native_map_assets.as_mut().unwrap().map_index = 23;
        g.native_ch23_state = Some(NativeCh23AdapterState { staging: vec![0; 312 * 192], ..Default::default() });
    }
    g
}

/// 68..79 的 HD 圖格組：每格放大 6 倍的實心色（`native` 是原生圖格的身分）。
fn death_theme(g: &Game) -> ModernStoryPortraitSet {
    let assets = g.native_map_assets.as_ref().unwrap();
    let mut bank = ModernMapOverlayHDResource::default();
    for index in 68..=79 {
        let entry = &assets.command_heal_digits[index as usize];
        let (w, h) = (entry.width * 6, entry.height * 6);
        bank.frames.insert(
            index,
            Rgba { pix: [index as u8, 0, 0, 255].repeat((w * h) as usize), stride: w * 4, rect: rect(0, 0, w, h) },
        );
        bank.native.insert(index, modern_lmi_hd_description(index, entry));
    }
    ModernStoryPortraitSet { map_overlays: Some(bank), ..hd_theme(125) }
}

fn kill(g: &mut Game) -> Result<()> {
    g.start_native_unit_death_present(
        &mut |st: &mut battle::State| {
            st.units[0].hp = 0;
            Ok(())
        },
        None,
    )
}

fn started(theme: Option<ModernStoryPortraitSet>, map_index: i64) -> Game {
    let mut g = game(theme, map_index);
    kill(&mut g).unwrap_or_else(|err| panic!("死亡演出沒有啟動：{}", err.message()));
    g
}

fn hd_game() -> Game {
    let g = game(None, 0);
    let theme = death_theme(&g);
    started(Some(theme), 0)
}

/// 26 幀的原生製作與沒有主題時逐位元相同；圖層與單位依 Go 的累積規則（A 組逐幀累積、B 組每幀一格；A 組保留最後一個可見姿勢）。
#[test]
fn hd_death_prepares_26_frames_and_keeps_the_native_producer() {
    let (hd, native) = (hd_game(), started(None, 0));
    let (j, n) = (hd.native_ch28_post_present.as_ref().unwrap(), native.native_ch28_post_present.as_ref().unwrap());
    assert!(n.hd_frames.is_empty() && n.hd_theme == 0 && n.hd_stage.is_none(), "沒有主題就沒有 HD 幀");
    assert_eq!(
        (&j.work_frames, &j.vga_frames, format!("{:?}", j.state_frames), &j.waits, &j.palette),
        (&n.work_frames, &n.vga_frames, format!("{:?}", n.state_frames), &n.waits, &n.palette),
        "HD 啟動改變了原生製作"
    );
    assert_eq!(j.hd_frames.len(), 26);
    assert_eq!(j.hd_theme, hd.modern_theme_token());
    assert!(!j.hd_targets.is_empty(), "夾具有一個倒下的單位");
    for (i, frame) in j.hd_frames.iter().enumerate() {
        let want = match i {
            13..=18 => (i - 12) * j.hd_targets.len(),
            19..=24 => j.hd_targets.len(),
            _ => 0,
        };
        assert_eq!(frame.overlays.len(), want, "第 {i} 幀的圖層");
        assert!(frame.range.is_none(), "第 {i} 幀帶範圍層");
        if i < 25 {
            assert!(frame.ui.as_ref().unwrap().read_pixels().iter().all(|&b| b == 0), "最後重繪之前不畫介面");
            assert!(frame.hud_unit.is_none() && frame.hud_panel.is_none());
            assert_eq!(frame.viewport, rect(0, 0, 312 * 6, 192 * 6));
        } else {
            assert!(rect_empty(&frame.viewport) || frame.viewport == modern_hd_map_viewport(), "最後一幀回到穩定視窗");
        }
        if (13..19).contains(&i) {
            assert_eq!(frame.units, j.hd_frames[12].units, "A 組拿掉了最後一個可見姿勢");
        }
        if (19..25).contains(&i) {
            assert!(frame.units.len() < j.hd_frames[12].units.len(), "B 組保留了倒下的單位");
        }
        // 背景：前 25 幀是事件複製（從 VGA 零點開始）；最後一幀回到 (4,4)。每個像素都來自 VGA 畫格與色盤。
        let background = frame.background.as_ref().unwrap();
        assert_eq!((background.width, background.height), (320, 200));
        let corner = j.palette[usize::from(j.vga_frames[i][199 * 320 + 319])];
        assert_eq!(background.read_pixels()[(199 * 320 + 319) * 4..][..4], [corner.r, corner.g, corner.b, corner.a]);
    }
    // 圖層的位置是目標原點相對視窗基底的 6 倍；A 組第 `n` 幀累積 68..68+n。
    let target = j.hd_targets[0];
    let stride = fdother::NATIVE_CH28_POST_STRIDE;
    let at = Point {
        x: (target.origin % stride - fdother::NATIVE_CH28_POST_VIEW_BASE % stride) * 6,
        y: (target.origin / stride - fdother::NATIVE_CH28_POST_VIEW_BASE / stride) * 6,
    };
    let first = &j.hd_frames[13].overlays[0];
    assert_eq!((first.entry, first.rect.min), (68, at));
    assert_eq!(j.hd_frames[18].overlays.iter().map(|o| o.entry).collect::<Vec<_>>(), (68..=73).collect::<Vec<_>>());
    assert_eq!(j.hd_frames[19].overlays[0].entry, 74);
    assert_eq!(j.hd_frames[24].overlays[0].entry, 79);
}

/// 壞的 HD 來源讓整個演出不啟動，原生狀態不變（Go `ScheduleAndAtomicPreflight` 的 `image`、`first-image`、`native`、`unit`）。
#[test]
fn a_bad_hd_source_rejects_the_whole_presentation() {
    for damage in ["image", "first-image", "native", "unit", "size"] {
        let mut g = game(None, 0);
        let mut theme = death_theme(&g);
        let bank = theme.map_overlays.as_mut().unwrap();
        match damage {
            "image" => drop(bank.frames.remove(&79)),
            "first-image" => drop(bank.frames.remove(&68)),
            "native" => drop(bank.native.insert(68, ModernLMIHDDescriptor::default())),
            "unit" => theme.map_sprites_hd.clear(),
            _ => bank.frames.get_mut(&70).unwrap().rect = rect(0, 0, 5, 5),
        }
        g.modern_story_portraits = Some(theme);
        g.modern_theme_epoch = 1;
        let (state, work, vga) = (format!("{:?}", g.st), g.native_map_work.clone(), g.native_map_vga.clone());
        assert!(kill(&mut g).is_err(), "{damage}：壞來源啟動了演出");
        assert!(g.native_ch28_post_present.is_none(), "{damage}");
        assert_eq!((format!("{:?}", g.st), &g.native_map_work, &g.native_map_vga), (state, &work, &vga), "{damage}");
    }
}

/// 每一幀畫對的 HD 世界；建立之後換了主題序號卻沒有重新準備（沒有走 `stage_modern_hd_jobs`）就畫原生幀。
#[test]
fn draws_the_hd_frames_and_falls_back_after_a_theme_change() {
    let mut g = hd_game();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let frames = g.native_ch28_post_present.as_ref().unwrap().hd_frames.clone();
    for _ in 0..30 {
        if g.native_ch28_post_present.is_none() {
            break;
        }
        assert!(g.draw_native_ch28_post_present(&mut screen), "{}", g.load_err);
        let j = g.native_ch28_post_present.as_ref().unwrap();
        assert!(j.drawn && j.presented_hd && j.presented_frame == j.frame);
        assert_eq!(g.modern_hd_map_presented.as_ref(), Some(&frames[j.frame as usize]), "第 {} 幀", j.frame);
        g.native_ch28_post_present.as_mut().unwrap().wait = 0;
        g.step_native_ch28_post_present();
    }
    assert!(g.native_ch28_post_present.is_none(), "演出沒有走完");
    let mut g = hd_game();
    g.modern_theme_epoch += 1;
    g.modern_hd_world_visible = false;
    assert!(g.draw_native_ch28_post_present(&mut screen) && !g.modern_hd_world_visible);
    assert!(!g.native_ch28_post_present.as_ref().unwrap().presented_hd);
}

/// 原版（沒有主題）：畫格是索引色畫面放大 2 倍，不載入也不準備任何 HD。
#[test]
fn native_draw_is_unchanged_without_a_theme() {
    let mut g = started(None, 0);
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_ch28_post_present(&mut screen));
    let j = g.native_ch28_post_present.as_ref().unwrap();
    assert!(j.drawn && !j.presented_hd && !g.modern_hd_world_visible && j.hd_frames.is_empty());
    let c = j.palette[usize::from(g.native_map_vga[0])];
    assert_eq!(screen.read_pixels()[..4], [c.r, c.g, c.b, 255]);
}

/// 第 23 章（原版模式）：同幀暫存底層、凍結來源已封存，原生 26 幀逐位元可由凍結的輸入重組（Go 在原版模式也執行這個檢查）。
#[test]
fn chapter_23_death_seals_and_revalidates_the_frozen_stage() {
    let g = started(None, 23);
    let j = g.native_ch28_post_present.as_ref().unwrap();
    let source = j.hd_stage.as_ref().expect("第 23 章有凍結的暫存底層");
    assert!(source.sealed && source.signature != [0; 32]);
    assert_eq!(j.hd_huds.len(), 15);
    let inputs = g.rebuild_modern_hd_death_inputs(&j.state_frames, &j.hd_huds).unwrap();
    g.validate_modern_hd_death_stage_source(j, &inputs).expect("原生畫格重組相同");
    // 其他地圖沒有暫存底層，也不做這個檢查。
    let other = started(None, 0);
    assert!(other.native_ch28_post_present.as_ref().unwrap().hd_stage.is_none());
}

/// Go `TestNativeDeathStageColdFailureIsAtomic`：第 23 章沒有同幀暫存底層就不啟動，原生狀態不變。
#[test]
fn chapter_23_without_the_stage_fails_before_any_mutation() {
    let mut g = game(None, 23);
    g.native_ch23_state = None;
    let (state, work, vga) = (format!("{:?}", g.st), g.native_map_work.clone(), g.native_map_vga.clone());
    assert!(kill(&mut g).is_err() && g.native_ch28_post_present.is_none());
    assert_eq!((format!("{:?}", g.st), g.native_map_work, g.native_map_vga), (state, work, vga));
}

/// Go `TestModernHDDeathStageSourceAndReject`：凍結來源的任何一項被改動，驗證就不通過。
#[test]
fn a_changed_frozen_source_is_rejected() {
    let g = started(None, 23);
    let base = g.native_ch28_post_present.as_ref().unwrap();
    let rebuilt = g.rebuild_modern_hd_death_inputs(&base.state_frames, &base.hd_huds).unwrap();
    assert!(g.validate_modern_hd_death_stage_source(base, &rebuilt).is_ok());
    let mut hit = 0;
    for kind in ["stage", "baseline", "work", "vga", "palette", "target", "wait", "unsealed", "missing"] {
        let mut j = NativeCh28PostPresentJob {
            work_frames: base.work_frames.clone(),
            vga_frames: base.vga_frames.clone(),
            palette: base.palette.clone(),
            waits: base.waits.clone(),
            hd_targets: base.hd_targets.clone(),
            sfx_at: base.sfx_at,
            hd_stage: base.hd_stage.clone(),
            ..Default::default()
        };
        let source = j.hd_stage.as_mut().unwrap();
        match kind {
            "stage" => source.stage.as_mut().unwrap().staging[0] ^= 1,
            "baseline" => source.baseline_work[0] ^= 1,
            "work" => j.work_frames[19][0] ^= 1,
            "vga" => j.vga_frames[13][0] ^= 1,
            "palette" => j.palette[0] = ColorRgba { r: 1, g: 2, b: 3, a: 255 },
            "target" => j.hd_targets[0].origin += 1,
            "wait" => j.waits[0] += 1,
            "unsealed" => source.sealed = false,
            _ => j.hd_stage = None,
        }
        assert!(g.validate_modern_hd_death_stage_source(&j, &rebuilt).is_err(), "{kind}：改動的來源通過驗證");
        hit += 1;
    }
    assert_eq!(hit, 9);
}

/// Go `UsesSnapshotSeed`：第 23 章的 B 組暫存緩衝以同幀暫存底層播種後再合成（不是前一幀殘留的緩衝）。
#[test]
fn chapter_23_overlay_b_uses_the_stage_snapshot_seed() {
    let g = started(None, 23);
    let j = g.native_ch28_post_present.as_ref().unwrap();
    let inputs = g.rebuild_modern_hd_death_inputs(&j.state_frames, &j.hd_huds).unwrap();
    let transition = native_transition_input(&inputs[19]);
    let mut want = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
    let staging = &j.hd_stage.as_ref().unwrap().stage.as_ref().unwrap().staging;
    indexedmap::seed_native_ch23_staging(&mut want, staging).unwrap();
    indexedmap::compose_native_unit_present_terrain_snapshot(&mut want, &transition).unwrap();
    indexedmap::redraw_native_unit_present_objects(&mut want, &transition).unwrap();
    let digits = &g.native_map_assets.as_ref().unwrap().command_heal_digits;
    for target in &j.hd_targets {
        fdother::blit_native_ch28_post_overlay(&digits[74], &mut want, target.origin).unwrap();
    }
    assert_eq!(want, j.work_frames[19], "B 組丟了第 23 章的暫存底層種子");
}

/// 前 25 幀的輸入沒有輔助章節寫入（Go `RetainsAuxiliarySeedWithoutSteadyWriter`）：`modern_hd_death_input` 清掉範圍模式、
/// 選取覆蓋層與輔助表面，最後一幀照原樣。
#[test]
fn death_inputs_drop_the_steady_only_writers_before_the_last_frame() {
    let g = started(None, 0);
    let j = g.native_ch28_post_present.as_ref().unwrap();
    // 這個夾具沒有 HD 需求（沒有主題、不是第 23 章），建立時仍無條件記下 15 個 HUD 輸入（演出途中才開 F2 時重組 26 幀用）；
    // 這裡用預設的 HUD 輸入組，檢查清掉的寫入端。
    assert_eq!(j.hd_huds.len(), 15);
    let huds = vec![indexedmap::NativeMapHUDInput::default(); 15];
    let inputs = g.rebuild_modern_hd_death_inputs(&j.state_frames, &huds).unwrap();
    for (i, input) in inputs.iter().enumerate() {
        if i < 25 {
            assert!(input.frame.range_mode == 0 && input.frame.chapter_aux.is_none(), "第 {i} 幀");
        }
        assert!(input.frame.selection_overlay.is_none());
    }
    assert_eq!(inputs.len(), 26);
    let with_range = build_native_map_frame_input(
        g.native_map_assets.as_ref(),
        g.m.as_ref(),
        Some(&j.state_frames[25]),
        NativeMapFrameRuntime::default(),
    )
    .unwrap();
    assert_eq!(inputs[25].frame.range_mode, with_range.frame.range_mode);
}

/// 正式 HD 圖包與第一章 map0：死亡演出的 26 幀以登錄的 HD 地形與死亡圖格組準備、每一幀都畫得出來；量測準備時間。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_death_draws_every_frame_with_the_registered_art() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, actor, target)) = ordinary_command_test_game() else { return };
    g.sfx.insert(fdother::NATIVE_CH28_POST_SFX_INDEX, vec![1u8]);
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    g.compose_native_map_frame().expect("原生穩定畫格");
    let started = std::time::Instant::now();
    g.start_native_unit_death_present(
        &mut |st: &mut battle::State| {
            st.units[target].hp = 0;
            let _ = actor;
            Ok(())
        },
        None,
    )
    .unwrap_or_else(|err| panic!("{}", err.message()));
    eprintln!("死亡演出 26 幀 HD 的製作時間：{:?}", started.elapsed());
    let j = g.native_ch28_post_present.as_ref().unwrap();
    assert_eq!(j.hd_frames.len(), 26);
    let mut seen = std::collections::HashSet::new();
    let bytes: usize = j
        .hd_frames
        .iter()
        .flat_map(|frame| frame.terrain.iter().map(|t| &t.image).chain(frame.foreground.iter().map(|f| &f.image)))
        .filter(|image| seen.insert(Arc::as_ptr(image)))
        .map(|image| image.pix.len())
        .sum();
    eprintln!("死亡演出不重複的 HD 地形圖格與前景圖 {} 張共 {} MB", seen.len(), bytes >> 20);
    assert!(j.hd_frames.iter().all(|frame| !frame.terrain.is_empty()), "每一幀帶 HD 地形");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for _ in 0..30 {
        if g.native_ch28_post_present.is_none() {
            break;
        }
        let drawn = std::time::Instant::now();
        assert!(g.draw_native_ch28_post_present(&mut screen), "{}", g.load_err);
        eprintln!("第 {} 幀繪製 {:?}", g.native_ch28_post_present.as_ref().unwrap().frame, drawn.elapsed());
        g.native_ch28_post_present.as_mut().unwrap().wait = 0;
        g.step_native_ch28_post_present();
    }
    assert!(g.native_ch28_post_present.is_none());
}

/// 第 24 章（map 23）的原版素材與戰場：與 `chapter21_battle` 同一套做法（既有 JOIN／部署的資料形狀），載入 map23、建 scenario 的戰場，
/// 原生視圖歸零並合成第一張穩定幀（第 23 章的暫存底層由合成建立）。缺分離素材包或原版地圖時回傳 `None`。
fn chapter24_battle() -> Option<Game> {
    crate::test_support::input("FD2_ASSET_PACK", "surfaces/FDOTHER_042/resource.json")?;
    let scenario = battle::load_scenario(&asset_path("assets/scenarios/ch24.json")).expect("LoadScenario ch24");
    let order: Vec<i64> = scenario.party.iter().map(|unit| unit.fig).collect();
    let deploy = order.len().min(16);
    let mut g = Game {
        party_members: order.iter().map(|&id| (id, true)).collect(),
        party_join_order: order.clone(),
        party_deploy: order[1..deploy].iter().map(|&id| (id, true)).collect(),
        ..Default::default()
    };
    crate::game::save::save_test::attach_official_locale(&mut g);
    g.seed_persistent_party_from_load_ch(&order, &scenario.party_units(&[])).expect("seedPersistentPartyFromLoadCH");
    g.load_map("assets/maps/map23").expect("loadMap map23");
    if g.native_map_assets.is_none() {
        crate::test_support::skip("原版地圖素材（FD2_FLAME2_DIR）");
        return None;
    }
    g.reset_battle("assets/maps/map23/map23_units.json", "assets/scenarios/ch24.json");
    assert!(g.load_err.is_empty() && g.st.is_some(), "第24戰初始化 err={:?}", g.load_err);
    g.cur_x = 0;
    g.cur_y = 0;
    let st = g.st.as_mut().unwrap();
    st.materialize_native_map_view_state(battle::NativeMapViewState::default()).expect("view");
    assert!(st.materialize_native_map_hud_state(1, 1, 1) && st.materialize_native_map_range_mode(1));
    let mut clock = VirtualFrameClock::default();
    g.advance_virtual_frame(&mut clock);
    g.compose_native_map_frame().expect("composeNativeMapFrame");
    Some(g)
}

/// 真實的第 24 章（map 23）：原版模式的死亡演出照 Go 凍結第 23 章暫存底層、封存摘要並以原生重組比對 26 幀（Go 在原版模式也執行，
/// 失敗就整個預檢失敗）。這個測試讓原版模式的新檢查在真實素材上跑過一次。
#[test]
fn real_chapter_24_death_passes_the_frozen_stage_checks_in_faithful_mode() {
    if crate::test_support::input("FD2_ASSET_PACK", "surfaces/FDOTHER_042/resource.json").is_none() {
        return;
    }
    if f_child_env(module_path!(), "real_chapter_24_death_passes_the_frozen_stage_checks_in_faithful_mode", |dir| {
        vec![("FD2_MUTE", "1".into()), ("XDG_DATA_HOME", dir.as_os_str().to_os_string())]
    })
    .is_none()
    {
        return;
    }
    let Some(mut g) = chapter24_battle() else { return };
    assert_eq!(g.native_map_assets.as_ref().map(|a| a.map_index), Some(23));
    assert!(g.native_ch23_state.is_some(), "合成建立第 23 章暫存底層");
    let victim = g.st.as_ref().unwrap().units.iter().position(|u| u.on_field && u.hp > 0).expect("場上有單位");
    g.start_native_unit_death_present(
        &mut |st: &mut battle::State| {
            st.units[victim].hp = 0;
            Ok(())
        },
        None,
    )
    .unwrap_or_else(|err| panic!("第 24 章死亡演出預檢失敗：{}", err.message()));
    let j = g.native_ch28_post_present.as_ref().unwrap();
    let source = j.hd_stage.as_ref().expect("第 23 章帶凍結的暫存底層");
    assert!(source.sealed && source.signature != [0; 32] && j.vga_frames.len() == 26);
    eprintln!("第 24 章死亡演出：目標 {} 個，凍結來源已封存並通過重組比對", j.hd_targets.len());
}

/// 合成的第 23 章舞台：原生索引面與夾具的暫存底層（全 0）相同，HD 重繪是純色。
fn flat_stage() -> Arc<ModernMapStageHD> {
    let native = figani::Frame {
        width: 312,
        height: 192,
        pixels: vec![0; 312 * 192],
        mask: vec![255; 312 * 192],
        ..Default::default()
    };
    let mut image = Picture::new_image(1872, 1152);
    for p in image.pixels_mut().as_chunks_mut::<4>().0 {
        *p = [30, 120, 60, 255];
    }
    Arc::new(ModernMapStageHD { native, image: Arc::new(image), colours: vec![0], hash: String::from("h") })
}

/// 第 23 章：每一幀的種子先播暫存底層，整張 HD 舞台底圖畫在地形之下，單位圖依調色盤重新著色；主題沒有舞台底圖時照 Go 不畫（地形
/// 圖格照畫）；暫存底層與舞台底圖的列旋轉對不上時整個演出不啟動。
#[test]
fn chapter_23_draws_the_stage_art_under_every_frame() {
    let g = game(None, 0);
    let mut theme = death_theme(&g);
    theme.map_stages.insert(42, flat_stage());
    let g = started(Some(theme), 23);
    let j = g.native_ch28_post_present.as_ref().unwrap();
    assert_eq!(j.hd_frames.len(), 26);
    for (i, frame) in j.hd_frames.iter().enumerate() {
        assert!(frame.stage_art, "第 {i} 幀沒有舞台底圖");
        let stage = &frame.terrain[0];
        assert_eq!((stage.image.width, stage.image.height), (1872, 1152), "第 {i} 幀");
        assert!(frame.units.iter().all(|unit| unit.colour_image.is_some()), "第 {i} 幀的單位圖沒有依調色盤著色");
    }
    // 前 25 幀的視窗上移 24 個 HD 像素，舞台底圖跟著移。
    assert_eq!(j.hd_frames[0].terrain[0].rect, rect_add(modern_hd_map_viewport(), Point { x: -24, y: -24 }));
    assert_eq!(j.hd_frames[25].terrain[0].rect, modern_hd_map_viewport());
    // 主題沒有舞台底圖：照 Go 不畫舞台底圖（Go 的 `prepareModernHDMapStage` 回 nil），單位圖仍依調色盤重新著色。
    let g = game(None, 0);
    let g = started(Some(death_theme(&g)), 23);
    let j = g.native_ch28_post_present.as_ref().unwrap();
    assert_eq!(j.hd_frames.len(), 26);
    assert!(j.hd_frames.iter().all(|frame| !frame.stage_art && frame.units.iter().all(|u| u.colour_image.is_some())));
    // 列旋轉對不上：整個演出不啟動，原生狀態不變。
    let g = game(None, 0);
    let mut theme = death_theme(&g);
    let mut wrong = (*flat_stage()).clone();
    wrong.native.pixels[0] = 7;
    theme.map_stages.insert(42, Arc::new(wrong));
    let mut g = game(Some(theme), 23);
    let (state, work, vga) = (format!("{:?}", g.st), g.native_map_work.clone(), g.native_map_vga.clone());
    assert!(kill(&mut g).is_err_and(|e| e.message().contains("indexed row rotation changed")));
    assert!(g.native_ch28_post_present.is_none());
    assert_eq!((format!("{:?}", g.st), &g.native_map_work, &g.native_map_vga), (state, &work, &vga));
}

/// 演出進行中開 F2、換主題、關 F2、開與關 F11：26 張 HD 幀依新主題重新準備，與一開始就帶主題準備的逐位元相同；之後每一幀畫
/// 對的世界；關 F2 後畫原生畫格。
#[test]
fn restage_follows_the_theme_and_the_interface_during_the_death() {
    use crate::game::modern_hd_restage::tests::{apply_interface, apply_theme};
    let theme = death_theme(&game(None, 0));
    let fresh = started(Some(theme.clone()), 0);
    let mut g = started(None, 0);
    assert!(g.native_ch28_post_present.as_ref().unwrap().hd_frames.is_empty());
    apply_theme(&mut g, Some(theme.clone())).unwrap();
    let j = g.native_ch28_post_present.as_ref().unwrap();
    assert_eq!((j.hd_frames.len(), j.hd_theme), (26, g.modern_theme_token()));
    assert_eq!(j.hd_frames, fresh.native_ch28_post_present.as_ref().unwrap().hd_frames, "重新準備與一開始就準備的不同");
    // 換主題：新序號，仍是 26 幀。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(theme.clone())).unwrap();
    let j = g.native_ch28_post_present.as_ref().unwrap();
    assert!(j.hd_theme != before && j.hd_theme == g.modern_theme_token() && j.hd_frames.len() == 26);
    // 開與關 F11：幀不含介面，重新準備後不變。
    let frames = j.hd_frames.clone();
    apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
    apply_interface(&mut g, PLAYER_INTERFACE_ORIGINAL).unwrap();
    assert_eq!(g.native_ch28_post_present.as_ref().unwrap().hd_frames, frames);
    // 走完整個演出：每一幀畫新主題的 HD 世界。
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for _ in 0..30 {
        if g.native_ch28_post_present.is_none() {
            break;
        }
        assert!(g.draw_native_ch28_post_present(&mut screen), "{}", g.load_err);
        let j = g.native_ch28_post_present.as_ref().unwrap();
        assert!(j.presented_hd, "第 {} 幀沒有畫 HD 世界", j.frame);
        g.native_ch28_post_present.as_mut().unwrap().wait = 0;
        g.step_native_ch28_post_present();
    }
    assert!(g.native_ch28_post_present.is_none(), "演出沒有走完");
    // 關 F2：沒有 HD 幀，畫原生畫格。
    let mut g = started(Some(theme), 0);
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_ch28_post_present.as_ref().unwrap().hd_frames.is_empty());
    g.modern_hd_world_visible = false;
    assert!(g.draw_native_ch28_post_present(&mut screen) && !g.modern_hd_world_visible);
}

/// 新主題沒有死亡圖格組：HD 幀清空（Go 的 `hasModernHDDeathBank(set)` 為假）；主題宣告不全時整個切換失敗。
#[test]
fn restage_without_the_death_bank_keeps_the_native_frames_and_a_bad_bank_rejects() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let mut g = started(None, 0);
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    let j = g.native_ch28_post_present.as_ref().unwrap();
    assert!(j.hd_frames.is_empty() && j.hd_theme == g.modern_theme_token(), "沒有死亡圖格組也準備了幀");
    let mut bad = death_theme(&game(None, 0));
    bad.map_overlays.as_mut().unwrap().frames.remove(&70);
    let token = g.modern_theme_token();
    assert!(apply_theme(&mut g, Some(bad)).is_err());
    assert_eq!(g.modern_theme_token(), token, "失敗的切換改了主題");
}
