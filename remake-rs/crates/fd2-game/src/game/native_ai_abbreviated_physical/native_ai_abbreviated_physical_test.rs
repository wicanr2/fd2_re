//! #335 敵方物理簡略演出的測試。規格見 56「2026-12-07 #335 敵方物理簡略演出」。Rust 新增，Go 沒有對應。

use super::*;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;

const BAR_PIXEL_BASE: u8 = 0x80;

fn test_assets() -> NativeAIAbbreviatedPhysicalAssets {
    let bar_cells = (0x17..=0x1e)
        .map(|i| (i, fdother::RawCell { width: 1, height: 5, pixels: vec![BAR_PIXEL_BASE + i as u8; 5] }))
        .collect();
    let sounds = (0..SOUND_COUNT).map(|i| (i, vec![i as u8 + 1])).collect();
    NativeAIAbbreviatedPhysicalAssets { bar_cells, sounds }
}

/// 夾具：守方（索引 0）在 (4,4)、攻方（索引 1）在 (5,4)，鏡頭 (0,0)。單位圖素全是 3，FDOTHER #6 的
/// cell i 是 1×1、像素 i。
fn two_unit_game() -> Game {
    let (a, m, mut st) = complete_native_map_frame_fixture();
    let mut enemy = st.units[0].clone();
    enemy.camp = battle::ENEMY;
    st.append_native_map_selector_batch(vec![enemy]).expect("selector batch");
    for (i, x) in [(0, 4), (1, 5)] {
        let u = &mut st.units[i];
        (u.on_field, u.hp, u.max_hp) = (true, 5, 10);
        assert!(u.set_map_placement(x, 4, 0));
    }
    let mut g = Game { native_map_assets: Some(a), m: Some(m), st: Some(st), cur_x: 4, cur_y: 4, ..Default::default() };
    g.st.as_mut().unwrap().native_map_range_mode = 0;
    g.compose_native_map_frame_at_with_palette_cycle(GameInstant(100_000_000_000), false, true).expect("compose");
    g
}

fn strike(missed: bool, crit: bool, status: bool, defender_hp: i64) -> battle::NativePhysicalStrike {
    battle::NativePhysicalStrike {
        roll: battle::NativePhysicalRollResult { missed, crit, status, ..Default::default() },
        damage: 0,
        defender_hp,
    }
}

fn vga_at(frame: &[u8], x: i64, y: i64) -> u8 {
    frame[(y * VGA_PITCH + x) as usize]
}

fn program_for(
    g: &Game,
    result: &battle::NativePhysicalAttackResult,
    eligible: bool,
) -> NativeAIAbbreviatedPhysicalProgram {
    let (hud, ok) = {
        let mut probe = Game {
            native_map_assets: g.native_map_assets.clone(),
            m: g.m.clone(),
            st: g.st.clone(),
            cur_x: g.cur_x,
            cur_y: g.cur_y,
            ..Default::default()
        };
        probe.native_map_hud_input()
    };
    assert!(ok, "HUD input");
    let plan = AbbreviatedPlan {
        actor: 1,
        target: 0,
        eligible,
        actor_effect: 3,
        target_effect: eligible.then_some(0),
        result,
        hud,
        aux_phase: 0,
    };
    g.build_native_ai_abbreviated_physical_program(&plan, &test_assets()).expect("program")
}

#[test]
fn hit_sequence_table_follows_off_61955() {
    let expect = [
        0x619a9, 0x619a9, 0x619a9, 0x619b6, 0x619c3, 0x619d0, 0x619e1, 0x619f2, 0x619e1, 0x619a9, 0x619b6, 0x619d0,
        0x619a9, 0x619e1, 0x619f2, 0x619e1, 0x619e1, 0x619b6, 0x619a9, 0x619e1, 0x619e1,
    ];
    let by_addr = |addr| match addr {
        0x619a9 => SEQUENCE_619A9,
        0x619b6 => SEQUENCE_619B6,
        0x619c3 => SEQUENCE_619C3,
        0x619d0 => SEQUENCE_619D0,
        0x619e1 => SEQUENCE_619E1,
        _ => SEQUENCE_619F2,
    };
    for (i, addr) in expect.into_iter().enumerate() {
        assert_eq!(native_abbreviated_hit_sequence(i as u8), Some(by_addr(addr)), "index {i}");
    }
    assert_eq!(native_abbreviated_hit_sequence(21), None);
    // 每組序列的長度位元組與內容一致：格數 + 2×格數。
    for seq in [SEQUENCE_619A9, SEQUENCE_619B6, SEQUENCE_619C3, SEQUENCE_619D0, SEQUENCE_619E1, SEQUENCE_619F2] {
        assert_eq!(seq.len(), 1 + 2 * seq[0] as usize);
    }
}

#[test]
fn panel_position_follows_0x1ec2a() {
    // 姿勢 < 2：上方有空間往上 18、右側有空間往右 28。
    assert_eq!(native_abbreviated_panel_position(5, 4, 0, 0, 1), (152, 78));
    // 姿勢 < 2：鏡頭第一列改往下 5；右緣放不下改往左 86。
    assert_eq!(native_abbreviated_panel_position(9, 0, 0, 0, 0), (134, 5));
    // 姿勢 >= 2：下方放得下往下 22、左側有空間往左 88。
    assert_eq!(native_abbreviated_panel_position(4, 4, 0, 0, 3), (12, 118));
    // 姿勢 >= 2：底列 y+37>199 改往下 5；左緣放不下改往右 28。
    assert_eq!(native_abbreviated_panel_position(1, 7, 0, 0, 2), (56, 173));
    // 鏡頭偏移。
    assert_eq!(native_abbreviated_panel_position(6, 5, 1, 1, 1), (152, 78));
}

#[test]
fn bar_columns_follow_0x1e739() {
    let zero = native_abbreviated_bar_cells(0);
    assert_eq!(zero.len(), 70);
    assert!(zero[..69].iter().all(|&c| c == 0x1d) && zero[69] == 0x1e);
    let one = native_abbreviated_bar_cells(1);
    assert_eq!(one.len(), 71);
    assert_eq!((one[0], one[1], one[2], one[70]), (0x17, 0x19, 0x1d, 0x1e));
    let mid = native_abbreviated_bar_cells(35);
    assert_eq!(mid.len(), 71);
    assert_eq!(mid[0], 0x17);
    assert!(mid[1..35].iter().all(|&c| c == 0x18));
    assert_eq!((mid[35], mid[36], mid[69], mid[70]), (0x19, 0x1d, 0x1d, 0x1e));
    let full = native_abbreviated_bar_cells(70);
    assert_eq!(full.len(), 71);
    assert_eq!((full[0], full[69], full[70]), (0x17, 0x18, 0x19));
    assert_eq!(native_abbreviated_unit_bar_len(10, 10), Some(70));
    assert_eq!(native_abbreviated_unit_bar_len(5, 10), Some(35));
    assert_eq!(native_abbreviated_unit_bar_len(0, 10), None);
}

#[test]
fn assets_validate_requires_bar_cells_and_six_samples() {
    assert!(test_assets().validate().is_ok());
    let mut a = test_assets();
    a.bar_cells.remove(&0x1b);
    assert!(a.validate().is_err());
    let mut a = test_assets();
    a.bar_cells.insert(0x17, fdother::RawCell { width: 2, height: 5, pixels: vec![0; 10] });
    assert!(a.validate().is_err());
    let mut a = test_assets();
    a.sounds.remove(&5);
    assert!(a.validate().is_err());
}

/// 主攻一擊命中暴擊（5→2），反擊一擊未命中：開框、血條、閃色、剪影、音效與反擊重繪的順序與時間。
#[test]
fn program_main_hit_and_counter_miss() {
    let g = two_unit_game();
    let result = battle::NativePhysicalAttackResult {
        attack_strikes: vec![strike(false, true, false, 2)],
        counter: Some(battle::AttackResult::default()),
        counter_strikes: vec![strike(true, false, false, 5)],
        ..Default::default()
    };
    let program = program_for(&g, &result, true);
    // 250（開框）+20（0x134E4）+80（暴擊閃色）+480（B 序列 6 格）+176（35→14 共 22 步）
    // +480（A 序列 6 格）+8（35→35 一步）+20（收尾）。
    assert_eq!(program.total_ms, 1514);
    let sounds: Vec<i64> = program.steps.iter().flat_map(|s| s.sounds.iter().copied()).collect();
    assert_eq!(sounds, vec![3, 3, 3, 4]);
    let starts: Vec<i64> = program.steps.iter().map(|s| s.start_ms).collect();
    assert!(starts.windows(2).all(|w| w[0] <= w[1]));
    let frame = |step: usize| &program.frames[program.steps[step].frame];
    // 步驟 0 是 0x11CAC(0) 之後的畫面；步驟 1..10 是開框 cell 0x27..0x30，守方框 (12,118)、攻方框 (152,78)。
    assert_eq!(frame(0), &g.native_map_vga);
    for i in 0..10 {
        assert_eq!(program.steps[1 + i].start_ms, 25 * i as i64);
        assert_eq!(vga_at(frame(1 + i), 12, 118), 0x27 + i as u8, "target panel cell {i}");
        assert_eq!(vga_at(frame(1 + i), 152, 78), 0x27 + i as u8, "actor panel cell {i}");
    }
    // 步驟 11：0x1E7F6 兩條血條（HP 5/10 → 長度 35），框位 +(7,6)。
    let bars = frame(11);
    assert_eq!(program.steps[11].start_ms, 250);
    assert_eq!(vga_at(bars, 19, 124), BAR_PIXEL_BASE + 0x17);
    assert_eq!(vga_at(bars, 19 + 34, 128), BAR_PIXEL_BASE + 0x18);
    assert_eq!(vga_at(bars, 19 + 35, 124), BAR_PIXEL_BASE + 0x19);
    assert_eq!(vga_at(bars, 19 + 70, 124), BAR_PIXEL_BASE + 0x1e);
    assert_eq!(vga_at(bars, 159, 84), BAR_PIXEL_BASE + 0x17);
    // 步驟 12..14：暴擊閃色（基準 0 加 63），20／40／20 毫秒。
    let dac = |step: usize| &program.dacs[program.steps[step].dac];
    assert_eq!(program.steps[12].start_ms, 270);
    assert!(dac(12).iter().all(|&v| v == 63));
    assert!(dac(13).iter().all(|&v| v == 0));
    assert!(dac(14).iter().all(|&v| v == 63));
    assert_eq!((program.steps[13].start_ms, program.steps[14].start_ms), (290, 330));
    // 步驟 15：命中第 0 格，目標以剪影色 0x40 重畫（VGA (100,94) 起），特效 cell 6 畫在 (100,96)。
    assert!(dac(15).iter().all(|&v| v == 0));
    assert_eq!(program.steps[15].start_ms, 350);
    assert_eq!(vga_at(frame(15), 101, 94), SILHOUETTE_INDEX);
    assert_eq!(vga_at(frame(15), 100, 96), 6);
    // 第 1 格以模式 0 畫回原像素 3。
    assert_eq!(vga_at(frame(16), 101, 94), 3);
    assert_eq!(vga_at(frame(16), 100, 96), 7);
    // 第 6 格之後血條從 35 一步一步減到 14。
    let first_bar = 15 + 6;
    assert_eq!(program.steps[first_bar].start_ms, 350 + 480);
    assert_eq!(vga_at(frame(first_bar), 19 + 35, 124), BAR_PIXEL_BASE + 0x19);
    let last_bar = first_bar + 21;
    assert_eq!(vga_at(frame(last_bar), 19 + 14, 124), BAR_PIXEL_BASE + 0x19);
    assert_eq!(vga_at(frame(last_bar), 19 + 15, 124), BAR_PIXEL_BASE + 0x1d);
    // 反擊前 0x1E611：兩個框位留 cell 0x30，守方血條是擊後長度 14，攻方仍是 35。
    let mid = last_bar + 1;
    assert_eq!(program.steps[mid].start_ms, 350 + 480 + 176);
    assert_eq!(vga_at(frame(mid), 12, 118), 0x30);
    assert_eq!(vga_at(frame(mid), 152, 78), 0x30);
    assert_eq!(vga_at(frame(mid), 19 + 14, 124), BAR_PIXEL_BASE + 0x19);
    assert_eq!(vga_at(frame(mid), 159 + 35, 84), BAR_PIXEL_BASE + 0x19);
    // 反擊未命中：不畫剪影，A 序列第 1 格的特效 cell 1 畫在攻方 (124,96)，音效改 4。
    assert_eq!(vga_at(frame(mid + 1), 125, 94), 3);
    assert_eq!(vga_at(frame(mid + 2), 124, 96), 1);
    assert_eq!(program.steps[mid + 2].sounds, vec![4]);
    // 最後是收尾 delay(20)。
    let last = program.steps.last().unwrap();
    assert_eq!(last.start_ms, 1494);
}

/// 不能反擊時只畫守方框與血條；狀態特效先閃 (1,0x20,0)；擊倒時血條減到長度 1 後停。
#[test]
fn program_without_counter_flashes_status_and_stops_at_zero() {
    let g = two_unit_game();
    let result = battle::NativePhysicalAttackResult {
        attack_strikes: vec![strike(false, false, true, 0)],
        ..Default::default()
    };
    let program = program_for(&g, &result, false);
    let frame = |step: usize| &program.frames[program.steps[step].frame];
    // 守方姿勢 0（不可反擊不轉向）：框位 (128,78)；攻方框不畫。
    let target_panel = native_abbreviated_panel_position(4, 4, 0, 0, 0);
    assert_eq!(target_panel, (128, 78));
    assert_eq!(vga_at(frame(10), 128, 78), 0x30);
    assert_eq!(vga_at(frame(10), 152, 78), vga_at(&g.native_map_vga, 152, 78));
    let dac = |step: usize| &program.dacs[program.steps[step].dac];
    assert!(dac(12).chunks(3).all(|c| c == STATUS_FLASH_RGB));
    assert!(dac(13).iter().all(|&v| v == 0));
    assert!(dac(14).chunks(3).all(|c| c == STATUS_FLASH_RGB));
    // 35 → 1：35 步。250+20+80+480+280+20。
    assert_eq!(program.total_ms, 1130);
}

#[test]
fn program_fails_closed_outside_view_or_on_bad_effect() {
    let mut g = two_unit_game();
    let result = battle::NativePhysicalAttackResult {
        attack_strikes: vec![strike(true, false, false, 5)],
        ..Default::default()
    };
    // 鏡頭外：攻方移到 x=13。
    let st = g.st.as_mut().unwrap();
    assert!(st.units[1].set_map_placement(13, 4, 0));
    let (hud, _) = g.native_map_hud_input();
    let plan = AbbreviatedPlan {
        actor: 1,
        target: 0,
        eligible: false,
        actor_effect: 3,
        target_effect: None,
        result: &result,
        hud,
        aux_phase: 0,
    };
    assert!(g.build_native_ai_abbreviated_physical_program(&plan, &test_assets()).is_err());
    // 序列索引超出 0..20。
    let g = two_unit_game();
    let (hud, _) = {
        let mut probe = two_unit_game();
        probe.native_map_hud_input()
    };
    let plan = AbbreviatedPlan { actor_effect: 21, hud, ..plan };
    assert!(g.build_native_ai_abbreviated_physical_program(&plan, &test_assets()).is_err());
}

/// 開始前的檢查失敗時，戰場、亂數、姿勢與範圍旗標都不變。
#[test]
fn presentation_match_ignores_growth_but_not_strikes() {
    let base = battle::NativePhysicalAttackResult {
        attack_strikes: vec![strike(false, false, false, 3)],
        counter: Some(battle::AttackResult::default()),
        counter_strikes: vec![strike(true, false, false, 7)],
        rng_state: 100,
        ..Default::default()
    };
    // 成長擲骰（0x1E292）在兩段交鋒之後：升級內容與之後的 RNG 不同，畫面相同。
    let mut grown = base.clone();
    grown.attack.level_ups = vec![battle::LevelUpEvent { new_lv: 4, ap_gain: 2, ..Default::default() }];
    grown.counter_level_ups = vec![battle::LevelUpEvent { new_lv: 5, ..Default::default() }];
    grown.rng_state = 200;
    assert!(native_abbreviated_presentation_matches(&base, &grown));
    let mut other = base.clone();
    other.attack_strikes[0].defender_hp = 2;
    assert!(!native_abbreviated_presentation_matches(&base, &other));
    let mut other = base.clone();
    other.counter_strikes.push(strike(false, true, false, 5));
    assert!(!native_abbreviated_presentation_matches(&base, &other));
    let mut other = base.clone();
    other.counter = None;
    assert!(!native_abbreviated_presentation_matches(&base, &other));
}

#[test]
fn begin_fails_closed_before_the_transaction() {
    let mut g = two_unit_game();
    g.rng = Some(battle::GoMathRand::new(1));
    g.native_ai_abbreviated_physical_assets = Some(Arc::new(test_assets()));
    let before = g.st.clone().unwrap();
    let rng_before = g.native_rng_state;
    // 戰鬥演出開啟時不走簡略鏈。
    let err = g.begin_native_ai_abbreviated_physical(1, 0, Box::new(|_| {})).unwrap_err();
    assert!(err.message().contains("enabled"), "{}", err.message());
    // 關閉演出、攻方沒有裝備武器。
    g.native_system_options =
        Some(fdother::NativeSystemOptions { raw_53af9: 1, ..fdother::default_native_system_options() });
    let err = g.begin_native_ai_abbreviated_physical(1, 0, Box::new(|_| {})).unwrap_err();
    assert!(err.message().contains("weapon"), "{}", err.message());
    let st = g.st.as_ref().unwrap();
    assert_eq!(st.units.len(), before.units.len());
    for (a, b) in st.units.iter().zip(&before.units) {
        assert_eq!((a.hp, a.dir, a.native_map_presentation), (b.hp, b.dir, b.native_map_presentation));
    }
    assert_eq!(st.native_map_range_mode, before.native_map_range_mode);
    assert_eq!(g.native_rng_state, rng_before);
    assert!(g.native_ai_abbreviated_physical.is_none());
}

/// 工作以 60 Hz tick 推進，畫過才推進；同一 tick 內略過的步驟音效照序發出；結束時套最後畫面並執行續行。
#[test]
fn job_advances_by_drawn_ticks_and_runs_after() {
    let frame = |v: u8| vec![v; VGA_SIZE as usize];
    let dac = vec![0u8; 768];
    let program = NativeAIAbbreviatedPhysicalProgram {
        frames: vec![frame(1), frame(2), frame(3)],
        dacs: vec![dac.clone()],
        steps: vec![
            NativeAIAbbreviatedPhysicalStep { frame: 0, dac: 0, start_ms: 0, sounds: vec![] },
            NativeAIAbbreviatedPhysicalStep { frame: 1, dac: 0, start_ms: 8, sounds: vec![1] },
            NativeAIAbbreviatedPhysicalStep { frame: 2, dac: 0, start_ms: 10, sounds: vec![2] },
        ],
        total_ms: 50,
        ..Default::default()
    };
    let mut job = NativeAIAbbreviatedPhysicalJob {
        program,
        sounds: (0..6).map(|i| (i, vec![i as u8 + 1])).collect(),
        ..Default::default()
    };
    assert_eq!(job.end_tick(), 3);
    job.advance_to(0);
    assert_eq!(job.step, 2, "8 ms 與 10 ms 都落在 tick 0");
    assert_eq!(job.take_sounds(), vec![vec![2], vec![3]]);
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let mut g = Game {
        native_ai_abbreviated_physical: Some(NativeAIAbbreviatedPhysicalJob {
            after: Some(Box::new(move |_| done_tx.send(()).unwrap())),
            ..job
        }),
        ..Default::default()
    };
    // 沒畫過不推進。
    g.step_native_ai_abbreviated_physical();
    assert_eq!(g.native_ai_abbreviated_physical.as_ref().unwrap().tick, 0);
    for _ in 0..2 {
        assert!(g.acknowledge_native_ai_abbreviated_physical());
        g.step_native_ai_abbreviated_physical();
    }
    assert_eq!(g.native_ai_abbreviated_physical.as_ref().unwrap().tick, 2);
    assert!(g.acknowledge_native_ai_abbreviated_physical());
    g.step_native_ai_abbreviated_physical();
    assert!(g.native_ai_abbreviated_physical.is_none());
    assert!(done_rx.try_recv().is_ok());
    assert_eq!(g.native_map_vga, frame(3));
    assert_eq!(g.native_map_dac, dac);
}

#[test]
fn acknowledge_rejects_incomplete_frames() {
    let mut g = two_unit_game();
    g.ai_busy = true;
    g.native_ai_abbreviated_physical = Some(NativeAIAbbreviatedPhysicalJob {
        program: NativeAIAbbreviatedPhysicalProgram {
            frames: vec![vec![0; 100]],
            dacs: vec![vec![0; 768]],
            steps: vec![NativeAIAbbreviatedPhysicalStep::default()],
            ..Default::default()
        },
        ..Default::default()
    });
    assert!(!g.acknowledge_native_ai_abbreviated_physical());
    assert_eq!(g.acknowledge_present(), PresentOwner::NativeAIAbbreviatedPhysical);
    assert!(g.native_ai_abbreviated_physical.is_none());
    assert!(!g.load_err.is_empty() && !g.ai_busy);
}

/// 正式素材包：FDOTHER #5 raw cell 23..30 是 1×5，FDOTHER #64 有 6 個非空子樣本。素材包不在時略過。
#[test]
fn original_pack_assets_load() {
    if crate::test_support::input("FD2_ASSET_PACK", "sfx/FDOTHER_064/resource.json").is_none() {
        return;
    }
    let assets = load_native_ai_abbreviated_physical_assets().expect("簡略鏈素材");
    assert_eq!(assets.bar_cells.len(), 8);
    assert_eq!(assets.sounds.len(), SOUND_COUNT as usize);
}
