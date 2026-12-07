//! #332 第二片：治療（指令 13 到 16）HD 幀與放射重新著色的測試。
//!
//! Go 對應：`modern_hd_heal_map_test.go`、`modern_hd_heal_stage_test.go` 等在 Go 側要整條戰役與 `applyTheme`；Rust 以
//! `native_command_target_ui_test.rs` 的指令 13 夾具（`complete_native_map_frame_fixture`，合成的素材與一個站著的單位）加合成
//! HD 主題驗同一批事實：演出開始時整組 HD 幀都備妥、每個階段畫對的幀、原生製作不變、宣告了 HD 圖格組時逐格核對。

use super::*;
use crate::game::modern_hd_indexed_transition::tests::hd_theme;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;

fn record(id: i64, selection_mode: i64, mp_cost: i64, target_code: i64) -> battle::NativeCommandRecord {
    battle::NativeCommandRecord { id, selection_mode, mp_cost, target_code, ..Default::default() }
}

/// 指令 13 在確認前的狀態（同 `test_player_native_command13_runs_cursor_transaction_through_confirm`），但可帶 HD 主題與
/// 效果圖格組。穩定世界在主題設好之後才合成，所以 `compose` 會記下 HD 世界。
fn game(theme: Option<ModernStoryPortraitSet>) -> Game {
    let (mut assets, mut field, mut state) = complete_native_map_frame_fixture();
    // 灰階的 DAC 斜坡與非全 0 的 LUT：放射重新著色與遮罩才看得出顏色。
    assets.palette_dac = (0..256 * 3).map(|n| ((n / 3) >> 2) as u8).collect();
    for lut in &mut assets.luts {
        for (index, value) in lut.iter_mut().enumerate() {
            *value = index as u8;
        }
    }
    let mut book: Vec<battle::NativeCommandRecord> = (0..36).map(|id| record(id, 0, 0, 0)).collect();
    book[13] = battle::NativeCommandRecord { damage: 70, ..record(13, 1, 3, 1) };
    {
        let actor = &mut state.units[0];
        (actor.camp, actor.on_field, actor.hp, actor.max_hp, actor.mp) = (battle::OWN, true, 40, 100, 5);
        (actor.native_record_word42, actor.has_native_record_word42) = (100, true);
    }
    state.native_command_book = book;
    state.native_composition_event_bytes = vec![0; (state.w * state.h) as usize];
    (state.native_tile_blit_modes[0], field.native_tile_blit_modes[0]) = (0, 0);
    state.materialize_native_map_range_mode(3);
    let dac = assets.palette_dac.clone();
    let mut g = Game {
        native_map_assets: Some(assets),
        native_map_dac: dac,
        m: Some(field),
        st: Some(state),
        sel: Some(0),
        native_command0_targeting: true,
        native_command_target_id: 13,
        rng: Some(battle::GoMathRand::new(2)),
        ..Default::default()
    };
    if theme.is_some() {
        g.modern_theme_epoch = 1;
    }
    g.modern_story_portraits = theme;
    g.compose_native_map_frame_at_with_palette_cycle(VIRTUAL_CLOCK_ORIGIN, false, true).expect("compose");
    g
}

fn started(theme: Option<ModernStoryPortraitSet>) -> Game {
    let mut g = game(theme);
    g.confirm();
    assert!(g.native_heal_presentation.is_some(), "command13 did not start: {} {}", g.msg, g.load_err);
    g
}

/// 同一組合成 HD 圖格：宣告 FDOTHER #6 的 57..63 與 #5 的 105..114 都有 HD 重繪（每格放大 6 倍的實心色）。
fn declared_banks(g: &Game) -> (ModernMapOverlayHDResource, ModernMapOverlayHDResource) {
    let assets = g.native_map_assets.as_ref().unwrap();
    let make = |entries: &[fdother::LMI1Entry], range: std::ops::RangeInclusive<i64>, colour: u8| {
        let mut bank = ModernMapOverlayHDResource::default();
        for index in range {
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
    (make(&assets.fdother6, 57..=63, 200), make(&assets.command_heal_digits, 105..=114, 100))
}

fn run_to_end(g: &mut Game, screen: &mut Picture, mut seen: impl FnMut(&Game, &Picture)) {
    for _ in 0..4000 {
        if g.native_heal_presentation.is_none() {
            return;
        }
        // `Draw` 每幀畫一次並承認呈現；保持段的 step 不看 `drawn`，畫格段要等它。
        g.present_native_command_heal(Some(screen));
        assert!(g.native_heal_presentation.is_some(), "演出中止：{}", g.load_err);
        seen(g, screen);
        g.step_native_command_heal_presentation();
    }
    panic!("演出沒有走完");
}

/// 演出開始時整組 HD 幀都備妥，原生製作與沒有主題時逐位元相同。
#[test]
fn hd_start_prepares_every_frame_and_keeps_the_native_producer() {
    let (hd, native) = (started(Some(hd_theme(125))), started(None));
    let (j, n) = (hd.native_heal_presentation.as_ref().unwrap(), native.native_heal_presentation.as_ref().unwrap());
    assert!(n.hd_frames.is_none() && n.hd_theme == 0, "沒有主題就沒有 HD 幀");
    assert_eq!(
        (&j.front_frames, &j.effect_frames, &j.mask_frame, &j.digit_frames, &j.baseline_vga, &j.post_vga, &j.palette),
        (&n.front_frames, &n.effect_frames, &n.mask_frame, &n.digit_frames, &n.baseline_vga, &n.post_vga, &n.palette),
        "HD 啟動改變了原生製作"
    );
    let frames = j.hd_frames.as_ref().expect("HD 幀");
    assert_eq!(j.hd_theme, hd.modern_theme_token());
    assert_eq!(frames.front.len(), 16);
    assert_eq!(frames.effects.len(), j.effect_frames.len());
    assert_eq!(frames.digits.len(), j.digit_frames.len());
    let (steady, event, mask, post) = (
        frames.steady.as_ref().unwrap(),
        frames.event.as_ref().unwrap(),
        frames.mask.as_ref().unwrap(),
        frames.steady_post.as_ref().unwrap(),
    );
    // 靜止世界帶 UI 與覆蓋層在介面之上；事件幀沿用穩定世界的視窗（演出視窗與穩定地圖同在 (4,4)）。
    assert!(steady.overlays_above_ui && post.overlays_above_ui);
    assert_eq!(event.viewport, steady.viewport);
    for (i, frame) in frames.front.iter().enumerate() {
        assert!(frame.hud_unit.is_none() && frame.hud_panel.is_none() && frame.range.is_none(), "放射幀 {i} 帶了介面");
        assert!(frame.overlays_above_ui && frame.units.is_empty());
        assert!(!frame.foreground.is_empty(), "放射幀 {i} 沒有重新著色的單位");
    }
    // 效果與數字幀是事件世界加上 LMI 圖層；遮罩幀每個視窗內的目標一層（缺 HD 圖格組時是原生像素放大）。
    for (i, frame) in frames.effects.iter().enumerate() {
        assert!(frame.overlays.len() > event.overlays.len(), "效果幀 {i} 沒有圖層");
        assert_eq!(frame.viewport, event.viewport);
    }
    assert!(frames.digits.iter().all(|frame| frame.overlays.len() >= post.overlays.len()));
    assert_eq!(mask.overlays.len(), event.overlays.len() + 1, "夾具有一個視窗內的目標");
    let patch = mask.overlays.last().unwrap();
    assert!(patch.scale_to_rect && patch.entry == -1);
    // 遮罩色取調色盤的 `mask_index`，沿用單位圖的 alpha。
    let picture = patch.image.as_ref().unwrap();
    let ink = j.palette[usize::from(j.tail_schedule.mask_index as u8)];
    assert_eq!(picture.read_pixels()[..4], [ink.r, ink.g, ink.b, 255]);
    assert_ne!((&hd.native_map_work, &hd.native_map_vga), (&Vec::new(), &Vec::new()));
}

/// 每個階段畫對的 HD 幀；演出走完時呼叫延續，原生緩衝是交易後的畫面。
#[test]
fn every_phase_draws_its_hd_frame_and_the_presentation_completes() {
    let mut g = started(Some(hd_theme(125)));
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut phases = std::collections::BTreeSet::new();
    let frames = g.native_heal_presentation.as_ref().unwrap().hd_frames.clone().unwrap();
    run_to_end(&mut g, &mut screen, |g, _| {
        let (job, presented) =
            (g.native_heal_presentation.as_ref().unwrap(), g.modern_hd_map_presented.as_ref().unwrap());
        assert!(job.drawn && g.modern_hd_world_visible && g.load_err.is_empty(), "{}", g.load_err);
        let index = job.frame as usize;
        let want = match job.phase {
            NATIVE_COMMAND_HEAL_FRAMES | NATIVE_COMMAND_HEAL_MID_HOLD => &frames.front[index],
            NATIVE_COMMAND_HEAL_EFFECT_FRAMES => &frames.effects[index],
            NATIVE_COMMAND_HEAL_MASK_FRAMES if job.frame % 2 == 1 => frames.mask.as_ref().unwrap(),
            NATIVE_COMMAND_HEAL_MASK_FRAMES => frames.event.as_ref().unwrap(),
            NATIVE_COMMAND_HEAL_DIGIT_FRAMES => &frames.digits[index],
            NATIVE_COMMAND_HEAL_DIGIT_HOLD => frames.steady_post.as_ref().unwrap(),
            _ => frames.steady.as_ref().unwrap(),
        };
        assert_eq!(*presented, **want, "階段 {:?} 第 {} 幀", job.phase, job.frame);
        phases.insert(job.phase);
    });
    // 七個階段都走過（含兩段保持）。
    assert_eq!(phases.len(), 7, "{phases:?}");
    let st = g.st.as_ref().unwrap();
    assert_eq!((st.units[0].hp, st.units[0].mp), (100, 2), "交易寫回");
}

/// 原版（沒有主題）：畫格與 ACK 與沒有 HD 程式碼時相同，是索引色畫面放大 2 倍。
#[test]
fn native_present_is_unchanged_without_a_theme() {
    let mut g = started(None);
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.present_native_command_heal(Some(&mut screen));
    let job = g.native_heal_presentation.as_ref().unwrap();
    assert!(job.drawn && !g.modern_hd_world_visible);
    let c = job.palette[usize::from(job.front_frames[0][0])];
    let at = 0;
    assert_eq!(screen.read_pixels()[at..at + 4], [c.r, c.g, c.b, 255]);
}

/// 建立之後換了主題序號卻沒有重新準備（沒有走 `stage_modern_hd_jobs`）：退回原生索引畫格，演出照常往下走。
#[test]
fn a_theme_change_falls_back_to_the_native_frames() {
    let mut g = started(Some(hd_theme(125)));
    g.modern_theme_epoch += 1;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.modern_hd_world_visible = false;
    g.present_native_command_heal(Some(&mut screen));
    assert!(g.native_heal_presentation.as_ref().unwrap().drawn && !g.modern_hd_world_visible);
}

/// 缺那一幀：失敗即關閉（清掉工作並記錄錯誤）。
#[test]
fn a_missing_hd_frame_fails_closed() {
    let mut g = started(Some(hd_theme(125)));
    g.native_heal_presentation.as_mut().unwrap().hd_frames.as_mut().unwrap().front.clear();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.present_native_command_heal(Some(&mut screen));
    assert!(g.native_heal_presentation.is_none());
    assert_eq!(g.load_err, "回復指令演出畫面無效");
}

/// 只有部分 HD 人物：沒有宣告 HD 圖格組時照原版（Go `prepareModernHDHeal` 回 `nil, nil`），宣告了就失敗即關閉（演出不啟動）；
/// 只有頭像的主題照原版。
#[test]
fn partial_hd_world_stays_native_unless_banks_are_declared() {
    let g = started(Some(hd_theme(124)));
    assert!(g.native_heal_presentation.as_ref().unwrap().hd_frames.is_none(), "沒有 HD 世界就沒有 HD 幀");
    let probe = game(None);
    let (effects, digits) = declared_banks(&probe);
    let mut theme = hd_theme(124);
    (theme.map_effects, theme.map_overlays) = (Some(effects), Some(digits));
    let mut g = game(Some(theme));
    g.confirm();
    assert!(g.native_heal_presentation.is_none(), "宣告了效果圖格組卻沒有完整 HD 世界，不該啟動演出");
    let portrait_only = started(Some(ModernStoryPortraitSet::default()));
    assert!(portrait_only.native_heal_presentation.as_ref().unwrap().hd_frames.is_none());
}

/// 宣告了 HD 圖格組：逐格核對來源與尺寸，圖層用 HD 圖；缺一半、來源改變或尺寸不對失敗即關閉。
#[test]
fn declared_hd_banks_are_bound_and_validated() {
    let probe = game(None);
    let (effects, digits) = declared_banks(&probe);
    let with = |effects: Option<ModernMapOverlayHDResource>, digits: Option<ModernMapOverlayHDResource>| {
        let mut theme = hd_theme(125);
        (theme.map_effects, theme.map_overlays) = (effects, digits);
        theme
    };
    // 兩組都宣告：演出啟動，效果幀的圖層是 HD 圖（6×6 的實心色），不是原生像素放大。
    let g = started(Some(with(Some(effects.clone()), Some(digits.clone()))));
    let frames = g.native_heal_presentation.as_ref().unwrap().hd_frames.as_ref().unwrap();
    let layer = frames.effects[0].overlays.last().unwrap();
    assert_eq!(layer.image.as_ref().unwrap().read_pixels()[..4], [200, 0, 0, 255]);
    let digit = frames.digits[0].overlays.last().unwrap();
    assert_eq!(digit.image.as_ref().unwrap().read_pixels()[..4], [100, 0, 0, 255]);
    // 缺一組、少一格、來源改變、尺寸不對：演出不啟動。
    let mut missing = effects.clone();
    missing.frames.remove(&60);
    missing.native.remove(&60);
    let mut changed = effects.clone();
    changed.native.get_mut(&58).unwrap().pixels_sha256 = "0".repeat(64);
    let mut resized = digits.clone();
    resized.frames.get_mut(&105).unwrap().rect = rect(0, 0, 5, 6);
    for (label, theme) in [
        ("缺一組", with(Some(effects.clone()), None)),
        ("少一格", with(Some(missing), Some(digits.clone()))),
        ("來源改變", with(Some(changed), Some(digits.clone()))),
        ("尺寸不對", with(Some(effects.clone()), Some(resized))),
    ] {
        let mut g = game(Some(theme));
        g.confirm();
        assert!(g.native_heal_presentation.is_none(), "{label}: 不該啟動演出");
    }
    // 驗證函式本身的回傳。
    let (mut theme, g) = (hd_theme(125), game(None));
    assert!(!g.validate_heal_hd_banks(&theme).unwrap());
    (theme.map_effects, theme.map_overlays) = (Some(effects), Some(digits));
    assert!(g.validate_heal_hd_banks(&theme).unwrap());
    assert!(!has_heal_hd_bank(None, 57, 63));
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh`）加第一章 map0 的原版素材：治療演出的 HD 前段（HD 地形重新著色）、效果、遮罩與
/// 數字都畫得出來。另需原版 FLAME2 與分離素材包。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_heal_draws_every_phase_with_the_registered_terrain() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, actor, _)) = ordinary_command_test_game() else { return };
    let spells = crate::test_support::remake_asset("spells.json").expect("spells");
    let st = g.st.as_mut().unwrap();
    st.native_command_book = battle::load_native_command_records(&spells).expect("book");
    (st.units[actor].mp, st.units[actor].max_mp, st.units[actor].hp, st.units[actor].max_hp) = (200, 200, 20, 100);
    g.modern_story_portraits = Some(real_theme_set());
    g.modern_theme_epoch = 1;
    g.compose_native_map_frame().expect("原生穩定畫格");
    let started = std::time::Instant::now();
    let id = 13;
    g.start_native_command_heal_presentation(id, actor, Some(actor), None, Box::new(|_, _| {}))
        .unwrap_or_else(|err| panic!("{}", err.message()));
    eprintln!("治療 HD 幀的製作時間：{:?}", started.elapsed());
    let frames = g.native_heal_presentation.as_ref().unwrap().hd_frames.clone().expect("HD 幀");
    let mut seen = std::collections::HashSet::new();
    let bytes: usize = frames
        .front
        .iter()
        .flat_map(|frame| frame.terrain.iter().map(|t| &t.image).chain(frame.foreground.iter().map(|f| &f.image)))
        .filter(|image| seen.insert(Arc::as_ptr(image)))
        .map(|image| image.pix.len())
        .sum();
    eprintln!("治療前段 16 張放射幀不重複的圖格與前景圖 {} 張共 {} MB", seen.len(), bytes >> 20);
    assert_eq!(frames.front.len(), 16);
    assert!(frames.front.iter().all(|frame| !frame.terrain.is_empty()), "放射幀帶 HD 地形");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    run_to_end(&mut g, &mut screen, |g, _| {
        assert!(g.modern_hd_world_visible && g.load_err.is_empty(), "{}", g.load_err);
    });
}

/// 兩組治療幀逐組逐張相同（錯了指出是哪一組的哪一張）。
fn same_frames(a: &ModernHDHealFrames, b: &ModernHDHealFrames) {
    for (name, x, y) in
        [("front", &a.front, &b.front), ("effects", &a.effects, &b.effects), ("digits", &a.digits, &b.digits)]
    {
        assert_eq!(x.len(), y.len(), "{name} 張數");
        for (i, (p, q)) in x.iter().zip(y).enumerate() {
            crate::game::modern_hd_restage::tests::assert_same_frame(p, q, &format!("{name}[{i}]"));
        }
    }
    for (name, x, y) in [
        ("steady", &a.steady, &b.steady),
        ("event", &a.event, &b.event),
        ("mask", &a.mask, &b.mask),
        ("steady_post", &a.steady_post, &b.steady_post),
    ] {
        assert_eq!(x.is_some(), y.is_some(), "{name} 有無");
        if let (Some(p), Some(q)) = (x, y) {
            crate::game::modern_hd_restage::tests::assert_same_frame(p, q, name);
        }
    }
}

/// 演出進行中開 F2、換主題、關 F2、開與關 F11：整組 HD 幀（前段、效果、遮罩、數字與兩張靜止世界）依新主題重新準備，
/// 與一開始就帶主題準備的相同（包含靜止世界）；之後走完演出。
#[test]
fn restage_follows_the_theme_and_the_interface_during_the_heal() {
    use crate::game::modern_hd_restage::tests::{apply_interface, apply_theme};
    let fresh = started(Some(hd_theme(125)));
    let mut g = started(None);
    assert!(g.native_heal_presentation.as_ref().unwrap().hd_frames.is_none());
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    let j = g.native_heal_presentation.as_ref().unwrap();
    assert_eq!(j.hd_theme, g.modern_theme_token());
    same_frames(
        j.hd_frames.as_ref().unwrap(),
        fresh.native_heal_presentation.as_ref().unwrap().hd_frames.as_ref().unwrap(),
    );
    // 換主題：新序號，重新準備。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    assert_ne!(g.native_heal_presentation.as_ref().unwrap().hd_theme, before);
    // 開與關 F11：HD 美術下整組幀仍在。
    apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
    assert!(g.native_heal_presentation.as_ref().unwrap().hd_frames.is_some());
    apply_interface(&mut g, PLAYER_INTERFACE_ORIGINAL).unwrap();
    // 關 F2：沒有 HD 幀，走原生畫格走完。
    apply_theme(&mut g, None).unwrap();
    let j = g.native_heal_presentation.as_ref().unwrap();
    assert!(j.hd_frames.is_none() && j.hd_theme == 0);
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    run_to_end(&mut g, &mut screen, |g, _| assert!(!g.modern_hd_world_visible, "關掉 F2 後還在畫 HD 世界"));
    // 再開 F2 走完整個演出：每個階段畫新主題的幀。
    let mut g = started(None);
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    let mut seen = 0;
    run_to_end(&mut g, &mut screen, |g, _| seen += usize::from(g.modern_hd_world_visible));
    assert!(seen > 0, "演出沒有畫過 HD 世界");
}

/// 新主題只有部分 HD 人物：整個切換失敗，進行中的治療與主題都沒有改變。
#[test]
fn restage_rejects_a_partial_world_and_changes_nothing() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let mut g = started(Some(hd_theme(125)));
    let (token, first) = (g.modern_theme_token(), g.native_heal_presentation.as_ref().unwrap().hd_frames.clone());
    // 主題宣告了效果圖格但只有部分 HD 人物：失敗。
    let mut partial = hd_theme(100);
    let (effects, _) = declared_banks(&g);
    partial.map_effects = Some(effects);
    assert!(apply_theme(&mut g, Some(partial)).is_err());
    assert_eq!(g.modern_theme_token(), token);
    let j = g.native_heal_presentation.as_ref().unwrap();
    assert!(j.hd_theme == token && j.hd_frames == first);
}

/// 正式 HD 圖包加 map0 的真實地形：治療在原版建立，演出途中開 F2 時整組 HD 幀（前段 16 張放射幀的 HD 地形、效果、遮罩、數字、
/// 兩張靜止世界）依新主題重新準備；量測切換的時間，之後走完整場演出。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_heal_restages_when_the_theme_switches() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::modern_hd_restage::tests::apply_theme;
    use crate::game::native_command_target_ui::native_command_target_ui_test::ordinary_command_test_game;
    let Some((mut g, actor, _)) = ordinary_command_test_game() else { return };
    let spells = crate::test_support::remake_asset("spells.json").expect("spells");
    let st = g.st.as_mut().unwrap();
    st.native_command_book = battle::load_native_command_records(&spells).expect("book");
    (st.units[actor].mp, st.units[actor].max_mp, st.units[actor].hp, st.units[actor].max_hp) = (200, 200, 20, 100);
    g.compose_native_map_frame().expect("原生穩定畫格");
    let started = std::time::Instant::now();
    g.start_native_command_heal_presentation(13, actor, Some(actor), None, Box::new(|_, _| {}))
        .unwrap_or_else(|err| panic!("{}", err.message()));
    eprintln!("原版建立治療演出：{:?}", started.elapsed());
    assert!(g.native_heal_presentation.as_ref().unwrap().hd_frames.is_none());
    let theme = real_theme_set();
    let started = std::time::Instant::now();
    apply_theme(&mut g, Some(theme.clone())).unwrap_or_else(|err| panic!("{}", err.message()));
    eprintln!("治療演出途中開 F2，整組 HD 幀重新準備：{:?}", started.elapsed());
    let frames = g.native_heal_presentation.as_ref().unwrap().hd_frames.clone().expect("HD 幀");
    assert_eq!(frames.front.len(), 16);
    assert!(frames.front.iter().all(|frame| !frame.terrain.is_empty()), "放射幀帶 HD 地形");
    let started = std::time::Instant::now();
    apply_theme(&mut g, Some(theme)).unwrap();
    eprintln!("治療演出途中換主題，整組 HD 幀重新準備：{:?}", started.elapsed());
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    run_to_end(&mut g, &mut screen, |g, _| {
        assert!(g.modern_hd_world_visible && g.load_err.is_empty(), "{}", g.load_err);
    });
}
