//! #334 A 片：複合地圖尾段（`modern_hd_compound_map*.go`）的測試。
//!
//! Go 對應：`modern_hd_compound_map_test.go`（`TestModernCompoundMapBindingAtomic`、`TestModernCompoundMapAllSources`）、
//! `modern_hd_item_map_test.go`、`modern_hd_modifier_map_test.go`。Go 的整場測試要整條戰役與 `FD2_HD_COMPOUND_MAP` 閘門；
//! Rust 以第一章 map0 的道具夾具（`native_ai_item_presentation_test::item_fixture`）加合成 HD 主題驗同一批事實：
//! 綁定的長度與原子性、凍結輸入與場景驗證、效果層、遮罩層與傷害混色層、調色盤漸變的混色、畫格準備失敗不發布、原生畫格不變。

use super::native_ai_item_presentation::native_ai_item_presentation_test::{
    item_fixture, item_plan, run_item_presentation,
};
use super::*;
use crate::game::modern_hd_indexed_transition::tests::hd_theme;
use crate::test_support;

fn themed(mut g: Game, theme: ModernStoryPortraitSet) -> Game {
    g.modern_theme_epoch += 1;
    g.modern_story_portraits = Some(theme);
    // 穩定世界要在主題設好之後合成，才會記下 HD 世界與凍結輸入。
    g.compose_native_map_frame().expect("compose");
    g
}

fn type21_game(theme: Option<ModernStoryPortraitSet>) -> Option<Game> {
    let mut g = item_fixture(battle::ENEMY)?;
    {
        let actor = &mut g.st.as_mut().unwrap().units[0];
        actor.inventory_slots = vec![38, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff].into();
        actor.native_inventory_flags = vec![0x40, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80].into();
    }
    g.native_rng_state = 7;
    Some(match theme {
        Some(theme) => themed(g, theme),
        None => g,
    })
}

fn start_item(g: &mut Game) {
    g.execute_native_ai_action(&item_plan(38)).unwrap_or_else(|err| panic!("{} {}", err.message(), g.load_err));
    assert!(g.native_ai_item_presentation.is_some(), "道具演出沒有建立：{}", g.load_err);
}

/// 沒有場景的綁定只做 Go 無條件執行的檢查，不保存畫格來源。
#[test]
fn faithful_bind_checks_run_without_a_scene() {
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 2];
    let good = vec![vec![0u8; 64000]; 2];
    bind_modern_hd_compound_map(&mut frames, None, &good, None, &[], 0, true, "x").unwrap();
    assert!(frames.iter().all(|f| f.hd_map.is_none()), "忠實模式不保存畫格來源");
    for (frames, pixels, what) in [(0, 0, "沒有畫格"), (2, 1, "數量不同")] {
        let mut f = vec![NativeCompoundPresentedFrame::default(); frames];
        let p = vec![vec![0u8; 64000]; pixels];
        assert!(bind_modern_hd_compound_map(&mut f, None, &p, None, &[], 0, true, "x").is_err(), "{what}");
    }
    let mut f = vec![NativeCompoundPresentedFrame::default(); 2];
    let p = vec![vec![0u8; 64000], vec![0u8; 5]];
    assert!(bind_modern_hd_compound_map(&mut f, None, &p, None, &[], 0, true, "x").is_err(), "VGA 長度不對");
    let layers = vec![Vec::new(); 3];
    assert!(
        bind_modern_hd_compound_map(&mut f, None, &good, Some(&layers), &[], 0, true, "x").is_err(),
        "圖層數量不同"
    );
    f[1].hd_sources = Some(ModernHDBattleSources::default());
    assert!(bind_modern_hd_compound_map(&mut f, None, &good, None, &[], 0, true, "x").is_err(), "已綁定戰鬥畫格");
    assert!(bind_modern_hd_compound_map_ramp(&mut f, None, &good, [0; 3]).is_err(), "調色盤漸變要 41 格");
    assert!(
        bind_modern_hd_compound_map_mask_stage(&mut f, None, None, &good[..1], &[], 0, "m").is_err(),
        "遮罩序列要 11 格與兩張像素"
    );
}

/// Go `TestModernCompoundMapBindingAtomic`：長度不對的來源不發布任何畫格。
#[test]
fn binding_is_atomic() {
    let scene = Arc::new(ModernHDCompoundMapScene::default());
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 2];
    let err = bind_modern_hd_compound_map(
        &mut frames,
        Some(&scene),
        &[vec![0u8; 64000], Vec::new()],
        None,
        &[],
        0,
        false,
        "bad",
    );
    assert!(err.is_err() && frames[0].hd_map.is_none() && frames[1].hd_map.is_none(), "畫格來源只發布一半");
}

/// 調色盤漸變：41 格，混色從 1 降到 0，目標色是六位元 DAC 值擴成八位元。
#[test]
fn ramp_binds_mix_and_target() {
    let scene = Arc::new(ModernHDCompoundMapScene::default());
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 41];
    let pixels = vec![vec![0u8; 64000]; 41];
    bind_modern_hd_compound_map_ramp(&mut frames, Some(&scene), &pixels, [63, 0, 32]).unwrap();
    for (i, frame) in frames.iter().enumerate() {
        let s = frame.hd_map.as_ref().unwrap();
        assert_eq!(s.mix, 1.0 - i as f32 / 40.0, "第 {i} 格的混色");
        assert_eq!(s.target, [1.0, 0.0, f32::from((32u8 << 2) | (32u8 >> 4)) / 255.0]);
        assert!(!s.event && frame.hd_phase == "map-ramp" && s.validate().is_ok());
    }
}

/// 遮罩序列：偶數格是交易前的基準畫面，奇數格是交易後的場景加遮罩目標。
#[test]
fn mask_sequence_alternates_scene_and_targets() {
    let (initial, stage) =
        (Arc::new(ModernHDCompoundMapScene::default()), Arc::new(ModernHDCompoundMapScene::default()));
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 11];
    let target = indexedmap::NativeCommandHealTailTarget { record_index: 3, x: 1, y: 2, selector_slot: 0 };
    bind_modern_hd_compound_map_mask_stage(
        &mut frames,
        Some(&initial),
        Some(&stage),
        &[vec![1u8; 64000], vec![2u8; 64000]],
        &[target],
        7,
        "map-mask-1",
    )
    .unwrap();
    for (i, frame) in frames.iter().enumerate() {
        let s = frame.hd_map.as_ref().unwrap();
        let odd = i % 2 == 1;
        assert_eq!(s.event, odd);
        assert_eq!(s.mask_targets.len(), usize::from(odd));
        assert!(Arc::ptr_eq(s.scene.as_ref().unwrap(), if odd { &stage } else { &initial }));
        assert_eq!(s.pixels[0], if odd { 2 } else { 1 });
        assert_eq!((s.mask_index, frame.hd_phase.as_str()), (7, "map-mask-1"));
    }
}

/// 畫格來源封印後被改動就不通過驗證。
#[test]
fn frame_source_validation_detects_changes() {
    let scene = Arc::new(ModernHDCompoundMapScene::default());
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 1];
    bind_modern_hd_compound_map(&mut frames, Some(&scene), &[vec![0u8; 64000]], None, &[], 0, true, "p").unwrap();
    let mut s = frames[0].hd_map.clone().unwrap();
    assert!(s.validate().is_ok());
    s.pixels[7] ^= 1;
    assert!(s.validate().is_err_and(|err| err.message().contains("frame source changed")));
    let mut s = frames[0].hd_map.clone().unwrap();
    s.mix = 0.5;
    assert!(s.validate().is_err());
    let mut s = frames[0].hd_map.clone().unwrap();
    s.scene = None;
    assert!(s.validate().is_err_and(|err| err.message().contains("absent")));
}

/// 沒有主題、或主題沒有 HD 地圖精靈時什麼都不準備（Go `stageModernHDCompoundMap` 的早退）；精靈不是 125 組時失敗。
#[test]
fn stage_is_inert_without_the_hd_world() {
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 2];
    let mut g = Game::default();
    g.stage_modern_hd_compound_map(&mut frames).unwrap();
    g.modern_story_portraits = Some(ModernStoryPortraitSet::default());
    g.stage_modern_hd_compound_map(&mut frames).unwrap();
    g.stage_modern_hd_compound_map(&mut []).unwrap();
    g.modern_story_portraits = Some(hd_theme(3));
    assert!(
        g.stage_modern_hd_compound_map(&mut frames).is_err_and(|err| err.message().contains("incomplete HD world")),
        "精靈組數不是 125"
    );
    assert!(!g.modern_hd_compound_map_wanted() || g.modern_story_portraits.is_some());
}

/// 原版（沒有主題）：道具演出的地圖來源沒有準備好的世界，畫格與有主題時的原生製作逐位元相同。
#[test]
fn native_item_presentation_is_unchanged_by_the_theme() {
    let (Some(mut native), Some(mut hd)) = (type21_game(None), type21_game(Some(hd_theme(125)))) else { return };
    start_item(&mut native);
    start_item(&mut hd);
    let (n, h) =
        (native.native_ai_item_presentation.as_ref().unwrap(), hd.native_ai_item_presentation.as_ref().unwrap());
    // 場景與畫格來源無條件綁定（Go 同；演出途中才開 F2 或換主題時用來重新準備），原版只是沒有準備好的世界。
    assert!(n.frames.iter().all(|f| f.hd_map.as_ref().is_some_and(|s| s.prepared.is_none() && s.theme == 0)));
    assert!(h.frames.iter().all(|f| f.hd_map.as_ref().is_some_and(|s| s.prepared.is_some())), "HD 每格都準備好");
    assert_eq!(n.frames.len(), h.frames.len());
    for (a, b) in n.frames.iter().zip(&h.frames) {
        assert_eq!((a.delay, &a.sound, a.image.as_ref()), (b.delay, &b.sound, b.image.as_ref()), "原生畫格不變");
    }
    assert_eq!(
        (&n.baseline_work, &n.baseline_vga, &n.post_transaction_work, &n.post_vga),
        (&h.baseline_work, &h.baseline_vga, &h.post_transaction_work, &h.post_vga)
    );
}

/// 整場演出走完：每一格畫成 HD 世界（畫面是 1920×1200 的世界圖，不是原生 320×200 放大）、交易照常發布。
#[test]
fn hd_item_presentation_draws_the_prepared_world_to_the_end() {
    let Some(mut g) = type21_game(Some(hd_theme(125))) else { return };
    start_item(&mut g);
    let token = g.modern_theme_token();
    {
        let job = g.native_ai_item_presentation.as_ref().unwrap();
        for (i, frame) in job.frames.iter().enumerate() {
            let s = frame.hd_map.as_ref().unwrap_or_else(|| panic!("第 {i} 格沒有地圖來源"));
            assert_eq!(s.theme, token, "第 {i} 格的主題序號");
            let picture = s.prepared.as_ref().unwrap();
            assert!(picture.overlays_above_ui && picture.background.is_some());
        }
        let phases: Vec<&str> = job.frames.iter().map(|f| f.hd_phase.as_str()).collect();
        let count = |name: &str| phases.iter().filter(|p| **p == name).count();
        assert_eq!(count("item-effect") + count("item-toggle"), job.publish_at as usize, "交易前的畫格");
        assert_eq!(count("item-digits"), job.frames.len() - job.publish_at as usize, "交易後的畫格");
        // 交易前後是兩個不同的場景（交易後的場景帶交易後的原生畫格）。
        let scene = |i: usize| job.frames[i].hd_map.as_ref().unwrap().scene.clone().unwrap();
        assert!(Arc::ptr_eq(&scene(0), &scene(job.publish_at as usize - 1)));
        assert!(!Arc::ptr_eq(&scene(0), &scene(job.publish_at as usize)));
        assert_eq!(scene(job.publish_at as usize).vga, job.post_vga);
        assert_eq!(scene(0).vga, job.baseline_vga);
    }
    run_item_presentation(&mut g, |g, _| {
        assert!(g.load_err.is_empty(), "{}", g.load_err);
    });
    assert!(g.modern_hd_world_visible, "沒有畫出 HD 世界");
    assert!(g.native_ai_item_presentation.is_none(), "演出沒有走完：{}", g.load_err);
}

fn damage_game(theme: Option<ModernStoryPortraitSet>) -> Option<Game> {
    let mut g = item_fixture(battle::ENEMY)?;
    {
        let actor = &mut g.st.as_mut().unwrap().units[0];
        actor.inventory_slots = vec![79, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff].into();
        actor.native_inventory_flags = vec![0x40, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80].into();
    }
    g.native_rng_state = 7;
    Some(match theme {
        Some(theme) => themed(g, theme),
        None => g,
    })
}

/// 指令傷害道具（0x1cd17）：效果格、十格單位混色（`item-blend`）與交易後的數字格。混色格的 HD 人物圖以場景調色盤的八色輪替
/// 重新著色，每個視窗內的目標一層（Go `prepareModernHDItemDamage`）。
#[test]
fn damage_item_binds_blend_frames_with_recoloured_figures() {
    let (Some(mut hd), Some(mut native)) = (damage_game(Some(hd_theme(125))), damage_game(None)) else { return };
    for g in [&mut hd, &mut native] {
        g.execute_native_ai_action(&item_plan(79)).unwrap_or_else(|err| panic!("{} {}", err.message(), g.load_err));
    }
    let (job, control) =
        (hd.native_ai_item_presentation.as_ref().unwrap(), native.native_ai_item_presentation.as_ref().unwrap());
    assert_eq!((job.frames.len(), job.publish_at), (40, 18));
    let blends: Vec<&NativeCompoundPresentedFrame> = job.frames.iter().filter(|f| f.hd_phase == "item-blend").collect();
    assert_eq!(blends.len(), 10, "十格混色");
    let event = job.frames[0].hd_map.as_ref().unwrap().prepared.as_ref().unwrap();
    for (i, frame) in blends.iter().enumerate() {
        let s = frame.hd_map.as_ref().unwrap();
        assert!(s.damage && s.event && s.damage_base == 0x20 && s.mask_targets.is_empty());
        let picture = s.prepared.as_ref().unwrap();
        // 夾具的使用者與目標都在視窗內，所以每個目標一層縮放到矩形的單位圖。
        let figures: Vec<&ModernHDMapOverlayDraw> = picture.overlays.iter().filter(|o| o.entry == -1).collect();
        assert_eq!(figures.len(), s.damage_targets.len(), "第 {i} 格混色的單位層");
        assert!(
            figures
                .iter()
                .all(|o| o.scale_to_rect && o.image.as_ref().is_some_and(|p| (p.width, p.height) == (144, 144)))
        );
        assert_eq!(picture.background, event.background, "混色格沿用交易前的事件世界");
    }
    // 原生畫格不受 HD 影響。
    for (a, b) in job.frames.iter().zip(&control.frames) {
        assert_eq!((a.delay, &a.sound, a.image.as_ref()), (b.delay, &b.sound, b.image.as_ref()));
    }
    // 傷害混色的重建 VGA 不同就失敗，不退回原生畫格。
    let mut tampered = job.frames.clone();
    let s = tampered[job.publish_at as usize - 1].hd_map.as_mut().unwrap();
    s.pixels[0] ^= 1;
    assert!(s.seal().is_ok());
    assert!(
        hd.stage_modern_hd_compound_map(&mut tampered).is_err_and(|e| e.message().contains("reconstruction differs")),
        "原生重建不符要失敗即關閉"
    );
    // 傷害來源被改成不合法的相位或基底時拒收。
    let mut bad = job.frames.clone();
    bad[job.publish_at as usize - 1].hd_map.as_mut().unwrap().damage_blend = 8;
    bad[job.publish_at as usize - 1].hd_map.as_mut().unwrap().seal().unwrap();
    assert!(hd.stage_modern_hd_compound_map(&mut bad).is_err_and(|e| e.message().contains("damage source changed")));
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 9];
    assert!(bind_modern_hd_item_damage(&mut frames, None, &vec![vec![0u8; 64000]; 9], &[], &[0; 10], 0x20).is_err());
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 10];
    assert!(bind_modern_hd_item_damage(&mut frames, None, &vec![vec![0u8; 64000]; 10], &[], &[0; 10], 0x21).is_err());
    // 敵方指令 8 的簡略演出用 0x52006[8]＝0xC8。
    assert!(bind_modern_hd_item_damage(&mut frames, None, &vec![vec![0u8; 64000]; 10], &[], &[0; 10], 0xc8).is_ok());
}

/// 效果層：主題沒有宣告 LMI 圖格組時是原生圖格放大六倍；宣告了就逐項核對來源，改過的來源失敗即關閉。
#[test]
fn declared_lmi_banks_are_checked_and_native_ones_are_scaled() {
    let Some(g) = type21_game(Some(hd_theme(125))) else { return };
    let assets = g.native_map_assets.as_ref().unwrap();
    let entry = assets.fdother6.iter().find(|e| e.pixels.iter().any(|&p| p != 0)).expect("非空效果圖格");
    let index = assets.fdother6.iter().position(|e| std::ptr::eq(e, entry)).unwrap() as i64;
    let layer = indexedmap::NativeCommandTailLayer { resource: 6, entry: index, x: 2, y: 3 };
    let set = hd_theme(125);
    let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&g.native_map_dac).unwrap());
    // 沒有宣告：放大六倍，索引 0 透明。
    let native = g.compound_map_lmi_image(&set, None, &layer, entry, &palette).unwrap();
    assert_eq!((native.width, native.height), (entry.width * 6, entry.height * 6));
    let first = entry.pixels.iter().position(|&p| p != 0).unwrap();
    let (x, y) = ((first as i64 % entry.width) * 6, (first as i64 / entry.width) * 6);
    let c = palette[usize::from(entry.pixels[first])];
    assert_eq!(native.read_pixels()[((y * native.width + x) * 4) as usize..][..4], [c.r, c.g, c.b, c.a]);
    // 宣告：用主題的 HD 圖（色盤沒改時沿用同一份）。
    let (w, h) = (entry.width * 6, entry.height * 6);
    let mut bank = ModernMapOverlayHDResource::default();
    bank.frames
        .insert(index, Rgba { pix: [9, 8, 7, 255].repeat((w * h) as usize), stride: w * 4, rect: rect(0, 0, w, h) });
    bank.native.insert(index, modern_lmi_hd_description(index, entry));
    let hd = g.compound_map_lmi_image(&set, Some(&bank), &layer, entry, &assets.palette).unwrap();
    assert_eq!(hd.read_pixels()[..4], [9, 8, 7, 255]);
    // 尺寸不對、描述被改過、少了圖、只剩描述都失敗。
    let mut wrong_size = bank.clone();
    wrong_size.frames.get_mut(&index).unwrap().rect = rect(0, 0, w - 6, h);
    let mut wrong_source = bank.clone();
    wrong_source.native.get_mut(&index).unwrap().pixels_sha256 = String::from("x");
    let mut no_picture = bank.clone();
    no_picture.frames.clear();
    for (name, bank) in [("尺寸", wrong_size), ("描述", wrong_source), ("沒有圖", no_picture)] {
        assert!(
            g.compound_map_lmi_image(&set, Some(&bank), &layer, entry, &palette)
                .is_err_and(|e| e.message().contains("changed declared LMI source 6:")),
            "{name}"
        );
    }
}

/// 道具的 HD 圖依調色盤重新著色：沒有改動的顏色沿用原圖，改了的顏色往調色盤的新色推並保留 alpha。
#[test]
fn lmi_recolour_keeps_identity_and_alpha() {
    let Some(g) = type21_game(None) else { return };
    let assets = g.native_map_assets.as_ref().unwrap();
    let base = assets.palette.clone();
    let picture = Arc::new(Picture::from_nrgba(2, 1, &[200, 10, 10, 255, 0, 0, 0, 0]));
    let pixels = [3u8, 3, 0, 0];
    assert!(
        Arc::ptr_eq(&g.colour_modern_hd_map_lmi(&picture, &pixels, &base).unwrap(), &picture),
        "調色盤沒改要沿用原圖"
    );
    let mut changed = base.clone();
    changed[3] = ColorRgba { r: base[3].r ^ 0x40, g: base[3].g, b: base[3].b, a: 255 };
    let out = g.colour_modern_hd_map_lmi(&picture, &pixels, &changed).unwrap();
    assert!(!Arc::ptr_eq(&out, &picture));
    assert_ne!(out.read_pixels()[..3], picture.read_pixels()[..3], "改了的顏色要換");
    assert_eq!(out.read_pixels()[3], 255, "alpha 不變");
    assert_eq!(out.read_pixels()[4..], [0, 0, 0, 0], "透明像素不變");
    assert!(g.colour_modern_hd_map_lmi(&picture, &[0, 0], &changed).is_err_and(|e| e.message().contains("no writes")));
}

fn modifier_game(theme: Option<ModernStoryPortraitSet>) -> Option<Game> {
    let mut g = item_fixture(battle::OWN)?;
    g.native_command_palette_flash = Some(battle::NativeCommandPaletteFlashTable {
        cycles: 4,
        ticks_per_phase: 1,
        entries: vec![[63, 0, 0]; 36],
        ..Default::default()
    });
    g.sfx_command_modifier = vec![0x80; 8];
    g.native_map_dac[..3].copy_from_slice(&[0, 0, 0]);
    g.native_map_vga[0] = 0;
    Some(match theme {
        Some(theme) => themed(g, theme),
        None => g,
    })
}

/// 玩家修飾的八個調色盤相位：只改 DAC 第 0 色，每個不同的第 0 色各準備一張穩定世界（兩種顏色，場景共用），世界的背景
/// 在第 0 色不同時不同；沒有主題時有地圖來源但沒有準備好的世界。
#[test]
fn player_modifier_prepares_one_world_per_palette_zero() {
    let (Some(mut hd), Some(mut native)) = (modifier_game(Some(hd_theme(125))), modifier_game(None)) else { return };
    for g in [&mut hd, &mut native] {
        g.start_native_command_palette_presentation(17, |_| Ok(()), Box::new(|_| Ok(())), Box::new(|_| {}))
            .unwrap_or_else(|err| panic!("{}", err.message()));
    }
    let (job, control) =
        (hd.native_modifier_presentation.as_ref().unwrap(), native.native_modifier_presentation.as_ref().unwrap());
    assert!(
        control.hd_frames.iter().all(|f| f.hd_map.as_ref().is_some_and(|s| s.prepared.is_none() && s.theme == 0)),
        "原版有地圖來源但沒有準備好的世界"
    );
    assert_eq!((&job.palettes, &job.baseline), (&control.palettes, &control.baseline), "原生階段不變");
    assert_eq!(job.hd_frames.len(), 8);
    let scene = |i: usize| job.hd_frames[i].hd_map.as_ref().unwrap().scene.clone().unwrap();
    for i in 0..8 {
        let s = job.hd_frames[i].hd_map.as_ref().unwrap();
        assert!(!s.event && s.prepared.is_some() && job.hd_frames[i].hd_phase == "map-palette");
        assert!(Arc::ptr_eq(&scene(i), &scene(i % 2)), "第 0 色相同的相位共用場景");
        assert_eq!(scene(i).palette, job.palettes[i], "場景帶該相位的調色盤");
    }
    assert!(!Arc::ptr_eq(&scene(0), &scene(1)));
    let (red, black) = (
        job.hd_frames[0].hd_map.as_ref().unwrap().prepared.clone().unwrap(),
        job.hd_frames[1].hd_map.as_ref().unwrap().prepared.clone().unwrap(),
    );
    assert_ne!(red.background, black.background, "第 0 色不同，背景（外圈的原生畫格）不同");
    assert_eq!(job.hd_frames[2].hd_map.as_ref().unwrap().prepared, Some(red));
    // 每個相位畫成 HD 世界。
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for phase in 0..8 {
        assert!(hd.present_native_command_modifier(Some(&mut screen)), "第 {phase} 相位");
        assert!(hd.modern_hd_world_visible);
        hd.step_native_command_modifier_presentation();
    }
    assert!(hd.native_modifier_presentation.is_none());
}

/// 調色盤相位的綁定檢查：第 0 色以外不同、長度不對都失敗。
#[test]
fn modifier_palette_binding_rejects_changes_outside_entry_zero() {
    let Some(g) = modifier_game(None) else { return };
    let base = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&g.native_map_dac).unwrap());
    let mut palettes = vec![base.clone(); 8];
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 8];
    g.bind_modern_hd_modifier_palette(&mut frames, None, &palettes).unwrap();
    palettes[3][5].r ^= 1;
    assert!(
        g.bind_modern_hd_modifier_palette(&mut frames, None, &palettes)
            .is_err_and(|e| e.message().contains("entry zero"))
    );
    palettes[3] = Vec::new();
    assert!(g.bind_modern_hd_modifier_palette(&mut frames, None, &palettes).is_err());
    assert!(g.bind_modern_hd_modifier_palette(&mut frames[..7], None, &vec![base; 8]).is_err(), "要 8 格");
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 5];
    let source = ModernHDModifierSources { effects: vec![vec![0u8; 64000]], ..Default::default() };
    assert!(g.bind_modern_hd_modifier_frames(&mut frames, &source).is_err(), "效果來源數量與畫格數不符");
}

/// 調色盤漸變格：世界圖朝目標色混色，混色 1 時整張都是目標色（保留 alpha）。
#[test]
fn tinted_world_blends_towards_the_target() {
    let Some(mut g) = type21_game(Some(hd_theme(125))) else { return };
    // 夾具的合成不在 HD 繪圖路徑上：快照只記來源，世界在凍結時由快照準備（Go 只在 `modernHDMapComposing` 時準備）。
    let vga = g.native_map_vga.clone();
    let frame = g.freeze_modern_hd_steady_world(&vga).expect("凍結的世界");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_prepared_modern_hd_map_frame_tinted(&mut screen, &frame, Some(([1.0, 0.0, 0.0], 1.0))));
    let world = g.modern_hd_map_gpu.as_ref().unwrap().world.clone().unwrap();
    let opaque = world.read_pixels().as_chunks::<4>().0.iter().filter(|p| p[3] == 255).count();
    assert!(opaque > 1_000_000, "世界圖大多不透明");
    assert!(world.read_pixels().as_chunks::<4>().0.iter().filter(|p| p[3] == 255).all(|p| p[..3] == [255, 0, 0]));
    // 混色後的世界不能當下一幀的快取：不混色再畫一次要回到原本的世界。
    assert!(g.draw_prepared_modern_hd_map_frame(&mut screen, &frame));
    let plain = g.modern_hd_map_gpu.as_ref().unwrap().world.clone().unwrap();
    assert!(plain.read_pixels().as_chunks::<4>().0.iter().any(|p| p[3] == 255 && p[1] != 0), "沒有恢復原本的世界");
}

/// 複合指令的地圖尾段在 HD 主題下的共同檢查：每個階段的畫格都綁了場景並準備好、原生畫格與沒有主題時逐位元相同。
fn check_compound_tail(
    hd: &[NativeCompoundPresentedFrame],
    native: &[NativeCompoundPresentedFrame],
    token: u64,
    phases: &[(&str, usize)],
) {
    // 原版與 HD 綁定的畫格相同（Go 無條件綁定場景；演出途中才開 F2 或換主題時用來重新準備），原版只是沒有準備好的世界。
    let bound = |frames: &[NativeCompoundPresentedFrame]| frames.iter().filter(|f| f.hd_map.is_some()).count();
    assert_eq!(bound(native), bound(hd), "原版與 HD 綁地圖來源的畫格數不同");
    assert!(
        native.iter().filter_map(|f| f.hd_map.as_ref()).all(|s| s.prepared.is_none() && s.theme == 0),
        "原版綁了準備好的世界"
    );
    assert_eq!(hd.len(), native.len());
    for (i, (a, b)) in hd.iter().zip(native).enumerate() {
        assert_eq!(
            (a.delay, &a.sound, a.image.as_ref()),
            (b.delay, &b.sound, b.image.as_ref()),
            "第 {i} 格的原生畫格改變"
        );
    }
    for (phase, want) in phases {
        let count = hd.iter().filter(|f| f.hd_map.is_some() && f.hd_phase == *phase).count();
        if *want == usize::MAX {
            assert!(count > 0, "階段 {phase} 沒有畫格");
        } else {
            assert_eq!(count, *want, "階段 {phase} 的畫格數");
        }
    }
    assert!(hd.iter().all(|f| f.hd_phase.starts_with("map-") == f.hd_map.is_some()), "地圖階段的畫格都綁定，其餘不綁");
    let bound: Vec<&NativeCompoundPresentedFrame> = hd.iter().filter(|f| f.hd_map.is_some()).collect();
    for frame in &bound {
        let s = frame.hd_map.as_ref().unwrap();
        assert!(s.validate().is_ok() && s.theme == token, "{} 沒有準備好", frame.hd_phase);
        let picture = s.prepared.as_ref().unwrap();
        assert!(picture.overlays_above_ui && picture.background.is_some() && picture.ui.is_some());
        // 演出視窗與穩定地圖同在 (4,4)：事件幀沿用穩定世界的視窗，只把窗格外四邊換成原生 VGA。
        assert!(
            rect_empty(&picture.viewport) || picture.viewport == modern_hd_map_viewport(),
            "{}：視窗 {:?}",
            frame.hd_phase,
            picture.viewport
        );
        if s.event {
            let scene = s.scene.as_ref().unwrap();
            let c = scene.palette[usize::from(scene.vga[0])];
            let corner = &picture.background.as_ref().unwrap().read_pixels()[..4];
            assert_eq!(corner, [c.r, c.g, c.b, c.a], "{}：事件幀窗格外取原生 VGA", frame.hd_phase);
        }
    }
}

/// 走到演出結束，每個綁了地圖來源的格子都要畫成 HD 世界。
fn run_compound(
    g: &mut Game,
    mut present: impl FnMut(&mut Game, &mut Picture) -> bool,
    mut step: impl FnMut(&mut Game) -> bool,
) -> usize {
    let mut screen = Picture::new_image(640, 400);
    let mut hd_draws = 0;
    for steps in 0..4000 {
        g.modern_hd_world_visible = false;
        assert!(present(g, &mut screen), "第 {steps} 步畫不出來：{}", g.load_err);
        hd_draws += usize::from(g.modern_hd_world_visible);
        if !step(g) {
            return hd_draws;
        }
    }
    panic!("演出沒有走完");
}

fn child(module: &str, name: &str) -> bool {
    test_support::input("FD2_ASSET_PACK", "surfaces/BG_000/resource.json").is_some()
        && f_child_env(module, name, |_| vec![("FD2_MUTE", "1".into())]).is_some()
}

macro_rules! hd_compound_test {
    ($test:ident, $fixture:path, $start:ident, $job:ident, $present:ident, $step:ident, $phases:expr) => {
        /// 玩家複合指令：地圖尾段每一格綁了場景並準備好、原生畫格不變，整場演出畫完。
        #[test]
        fn $test() {
            if !child(module_path!(), stringify!($test)) {
                return;
            }
            let (Some((hd, actor, target)), Some((mut native, nactor, ntarget))) = ($fixture(), $fixture()) else {
                return;
            };
            let mut hd = themed(hd, hd_theme(125));
            native.$start(nactor, Some(ntarget), Box::new(|_, _| {})).unwrap();
            hd.$start(actor, Some(target), Box::new(|_, _| {})).unwrap_or_else(|e| panic!("{}", e.message()));
            let token = hd.modern_theme_token();
            let (h, n) = (hd.$job.as_ref().unwrap(), native.$job.as_ref().unwrap());
            check_compound_tail(&h.frames, &n.frames, token, &$phases);
            for frame in &mut hd.$job.as_mut().unwrap().frames {
                frame.delay = 1;
            }
            let draws = run_compound(
                &mut hd,
                |g, screen| g.$present(Some(screen)),
                |g| {
                    g.$step();
                    if let Some(j) = g.$job.as_mut().filter(|j| j.holding) {
                        j.hold = 0;
                    }
                    g.$job.is_some()
                },
            );
            assert!(hd.$job.is_none() && hd.load_err.is_empty(), "演出沒有走完：{}", hd.load_err);
            assert!(draws > 40, "只畫了 {draws} 格 HD 世界");
        }
    };
}

hd_compound_test!(
    hd_command32_binds_and_draws_the_map_tail,
    super::native_command32_presentation::native_command32_presentation_test::command32_test_game,
    start_native_command32_presentation,
    native_cmd32_presentation,
    present_native_command32,
    step_native_command32_presentation,
    [("map-ramp", 41), ("map-effect", usize::MAX), ("map-toggle", usize::MAX), ("map-digits", usize::MAX)]
);
hd_compound_test!(
    hd_command33_binds_and_draws_the_map_tail,
    super::native_command33_presentation::native_command33_presentation_test::command33_test_game,
    start_native_command33_presentation,
    native_cmd33_presentation,
    present_native_command33,
    step_native_command33_presentation,
    [("map-ramp", 41), ("map-effect", usize::MAX), ("map-mask", 11), ("map-digits", usize::MAX)]
);
hd_compound_test!(
    hd_command34_binds_and_draws_three_map_stages,
    super::native_command34_presentation::native_command34_presentation_test::command34_test_game,
    start_native_command34_presentation,
    native_cmd34_presentation,
    present_native_command34,
    step_native_command34_presentation,
    [
        ("map-ramp", 41),
        ("map-effect-0", usize::MAX),
        ("map-effect-1", usize::MAX),
        ("map-effect-2", usize::MAX),
        ("map-mask-0", 11),
        ("map-mask-1", 11),
        ("map-mask-2", 11),
        ("map-digits-0", usize::MAX),
        ("map-digits-1", usize::MAX),
        ("map-digits-2", usize::MAX)
    ]
);
hd_compound_test!(
    hd_command35_binds_and_draws_three_map_stages,
    super::native_command35_presentation::native_command35_presentation_test::command35_test_game,
    start_native_command35_presentation,
    native_cmd35_presentation,
    present_native_command35,
    step_native_command35_presentation,
    [
        ("map-ramp", 41),
        ("map-effect-0", usize::MAX),
        ("map-effect-1", usize::MAX),
        ("map-effect-2", usize::MAX),
        ("map-mask-0", 11),
        ("map-mask-1", 11),
        ("map-mask-2", 11),
        ("map-digits-0", usize::MAX),
        ("map-digits-1", usize::MAX),
        ("map-digits-2", usize::MAX)
    ]
);

/// 不重複的圖（以位址辨認）的位元組數：世界以 `Arc` 共用圖，記憶體只算一次。
fn unique_bytes<'a>(frames: impl IntoIterator<Item = &'a ModernHDMapFrame>) -> (usize, usize) {
    let mut seen = std::collections::HashSet::new();
    let mut bytes = 0;
    for frame in frames {
        let pictures = frame
            .terrain
            .iter()
            .map(|t| &t.image)
            .chain(frame.overlays.iter().filter_map(|o| o.image.as_ref()))
            .chain(frame.foreground.iter().map(|f| &f.image))
            .chain(frame.background.iter().chain(frame.ui.iter()).chain(frame.range.iter()));
        for picture in pictures {
            if seen.insert(Arc::as_ptr(picture)) {
                bytes += picture.read_pixels().len();
            }
        }
    }
    (seen.len(), bytes)
}

/// 正式 HD 圖包（`tools/rust_r6_facility.sh`）加第一章 map0 的原版素材：敵方道具演出的交易前後世界帶註冊的 HD 地形，整場畫完。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_item_presentation_draws_the_registered_terrain() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    for (name, build) in
        [("type21", type21_game as fn(Option<ModernStoryPortraitSet>) -> Option<Game>), ("type24", damage_game)]
    {
        let Some(mut g) = build(None) else { return };
        g.modern_theme_epoch += 1;
        g.modern_story_portraits = Some(real_theme_set());
        g.compose_native_map_frame().expect("原生穩定畫格");
        let started = std::time::Instant::now();
        g.execute_native_ai_action(&item_plan(if name == "type21" { 38 } else { 79 }))
            .unwrap_or_else(|err| panic!("{name}: {} {}", err.message(), g.load_err));
        eprintln!("{name} 道具演出 HD 世界的製作時間：{:?}", started.elapsed());
        let job = g.native_ai_item_presentation.as_ref().unwrap();
        let worlds = job.frames.iter().filter_map(|f| f.hd_map.as_ref()?.prepared.as_deref());
        let (count, bytes) = unique_bytes(worlds.clone());
        eprintln!("{name}：{} 格世界，不重複的圖 {count} 張共 {} MB", job.frames.len(), bytes >> 20);
        assert!(job.frames.iter().all(|f| f.hd_map.as_ref().is_some_and(|s| s.prepared.is_some())), "{name}");
        assert!(worlds.clone().all(|world| !world.terrain.is_empty()), "{name}：世界帶 HD 地形");
        let frame_started = std::time::Instant::now();
        run_item_presentation(&mut g, |g, _| assert!(g.load_err.is_empty(), "{}", g.load_err));
        eprintln!("{name} 整場畫完（含單步）：{:?}", frame_started.elapsed());
        assert!(g.native_ai_item_presentation.is_none() && g.modern_hd_world_visible, "{name}");
    }
}

/// 正式 HD 圖包：玩家修飾八個調色盤相位的世界（兩種第 0 色，各準備一張穩定世界）。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_player_modifier_prepares_one_world_per_palette_zero() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    let Some(mut g) = modifier_game(None) else { return };
    g.modern_theme_epoch += 1;
    g.modern_story_portraits = Some(real_theme_set());
    g.compose_native_map_frame().expect("原生穩定畫格");
    let started = std::time::Instant::now();
    g.start_native_command_palette_presentation(17, |_| Ok(()), Box::new(|_| Ok(())), Box::new(|_| {}))
        .unwrap_or_else(|err| panic!("{}", err.message()));
    eprintln!("修飾八相位世界的製作時間：{:?}", started.elapsed());
    let job = g.native_modifier_presentation.as_ref().unwrap();
    let worlds = job.hd_frames.iter().filter_map(|f| f.hd_map.as_ref()?.prepared.as_deref());
    let (count, bytes) = unique_bytes(worlds.clone());
    eprintln!("不重複的圖 {count} 張共 {} MB", bytes >> 20);
    assert_eq!(worlds.clone().count(), 8);
    assert!(worlds.clone().all(|world| !world.terrain.is_empty()), "世界帶 HD 地形");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    for phase in 0..8 {
        assert!(g.present_native_command_modifier(Some(&mut screen)), "第 {phase} 相位：{}", g.load_err);
        assert!(g.modern_hd_world_visible);
        g.step_native_command_modifier_presentation();
    }
}

/// 正式 HD 圖包：指令 33 的地圖尾段（調色盤漸變、效果、遮罩與數字）整場畫成 HD 世界。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_command33_map_tail_draws_the_registered_terrain() {
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    use crate::game::native_command33_presentation::native_command33_presentation_test::command33_test_game;
    if !child(module_path!(), "real_art_command33_map_tail_draws_the_registered_terrain") {
        return;
    }
    let Some((mut g, actor, target)) = command33_test_game() else { return };
    g.modern_theme_epoch += 1;
    g.modern_story_portraits = Some(real_theme_set());
    g.compose_native_map_frame().expect("原生穩定畫格");
    let started = std::time::Instant::now();
    g.start_native_command33_presentation(actor, Some(target), Box::new(|_, _| {}))
        .unwrap_or_else(|err| panic!("{}", err.message()));
    eprintln!("指令 33 地圖尾段的製作時間（含戰鬥段）：{:?}", started.elapsed());
    let job = g.native_cmd33_presentation.as_ref().unwrap();
    let worlds = job.frames.iter().filter_map(|f| f.hd_map.as_ref()?.prepared.as_deref());
    let (count, bytes) = unique_bytes(worlds.clone());
    eprintln!("地圖尾段 {} 格，不重複的圖 {count} 張共 {} MB", worlds.clone().count(), bytes >> 20);
    assert!(worlds.clone().count() > 80 && worlds.clone().all(|world| !world.terrain.is_empty()));
    for frame in &mut g.native_cmd33_presentation.as_mut().unwrap().frames {
        frame.delay = 1;
    }
    let draws = run_compound(
        &mut g,
        |g, screen| g.present_native_command33(Some(screen)),
        |g| {
            g.step_native_command33_presentation();
            if let Some(j) = g.native_cmd33_presentation.as_mut().filter(|j| j.holding) {
                j.hold = 0;
            }
            g.native_cmd33_presentation.is_some()
        },
    );
    assert!(g.native_cmd33_presentation.is_none() && g.load_err.is_empty() && draws > 80, "{draws}：{}", g.load_err);
}

/// 正式 HD 圖包：指令 10、11、12 的取樣面用登錄的 HD 地形重新取樣，結果數字用 B 片載入器載入的登錄圖格（不再自備合成的結果層），
/// 前奏（11、12）與整場演出都畫得出來。
#[test]
#[ignore = "需要正式 HD 圖包，由 tools/rust_r6_facility.sh 執行"]
fn real_art_command1012_samples_the_registered_terrain() {
    use super::native_command10_12_presentation::native_command10_12_presentation_test::command1012_test_game;
    use crate::game::modern_hd_facility_test_support::real_theme_set;
    if !child(module_path!(), "real_art_command1012_samples_the_registered_terrain") {
        return;
    }
    for id in [10, 11, 12] {
        let Some((mut g, actor, _)) = command1012_test_game(id) else { return };
        let theme = real_theme_set();
        let bank = theme.map_overlays.as_ref().expect("正式圖包登錄了結果圖格");
        assert!(modern_map_overlay_hd_indices(5, 13).iter().all(|index| bank.frames.contains_key(index)));
        g.modern_theme_epoch += 1;
        g.modern_story_portraits = Some(theme);
        g.compose_native_map_frame().expect("原生穩定畫格");
        let book =
            battle::load_native_command_records(&test_support::remake_asset("spells.json").expect("spells")).unwrap();
        let st = g.st.as_mut().unwrap();
        let record = st.native_command_book[id as usize];
        st.native_command_book = book;
        st.native_command_book[id as usize] = record;
        (st.units[actor].mp, st.units[actor].max_mp) = (150, 150);
        let started = std::time::Instant::now();
        g.start_native_command1012_presentation_at_cursor(actor, battle::Cell { x: 2, y: 6 }, id, Box::new(|_, _| {}))
            .unwrap_or_else(|err| panic!("指令 {id}：{}", err.message()));
        eprintln!("指令 {id} HD 幀的製作時間：{:?}", started.elapsed());
        let frames = g.native_cmd1012.as_ref().unwrap().hd_frames.clone().expect("HD 幀");
        let (count, bytes) = unique_bytes(frames.main.iter().map(|f| &**f).chain(frames.results.iter().map(|f| &**f)));
        eprintln!("指令 {id}：不重複的圖 {count} 張共 {} MB", bytes >> 20);
        assert_eq!(frames.results.len(), 22, "指令 {id} 的結果幀");
        assert!(
            frames.results.iter().any(|frame| frame.overlays.iter().any(|layer| layer.image.is_some())),
            "結果幀帶登錄的數字圖"
        );
        for (i, frame) in frames.main.iter().enumerate().skip(1) {
            let plane = &frame.terrain[0].image;
            assert!(plane.read_pixels().as_chunks::<4>().0.iter().any(|p| p[3] == 255), "取樣面 {i} 沒有取到 HD 地形");
        }
        let mut screen = Picture::new_image(640, 400);
        for step in 0..2048 {
            if g.native_cmd1012.is_none() {
                break;
            }
            if g.native2189_a.is_some() {
                assert!(g.draw_native_2189a(Some(&mut screen)), "前奏：{}", g.load_err);
                g.step_native_2189a();
            } else {
                assert!(g.present_native_command1012(Some(&mut screen)), "第 {step} 步：{}", g.load_err);
            }
            g.step_native_command1012_presentation();
            if let Some(job) = g.native_cmd1012.as_mut().filter(|job| job.phase == NATIVE_COMMAND1012_HOLD) {
                job.hold = 0;
            }
        }
        assert!(g.native_cmd1012.is_none() && g.load_err.is_empty(), "指令 {id}：{}", g.load_err);
    }
}

/// 第 23 章迴圈每次 draw 的 HD 世界（`prepareModernHDCh23`）：沒有主題或沒有 HD 地圖精靈時沒有；精靈不是 125 組失敗；其餘取剛
/// 合成的穩定世界。繪製時準備它的主題是目前的主題才畫 HD，否則畫原生畫格。
#[test]
fn ch23_loop_world_follows_the_steady_compose_and_the_theme() {
    let Some(native) = type21_game(None) else { return };
    assert!(native.prepare_modern_hd_ch23().unwrap().is_none(), "沒有主題");
    let Some(mut g) = type21_game(Some(hd_theme(125))) else { return };
    let world = g.prepare_modern_hd_ch23().unwrap().expect("HD 世界");
    assert!(world.overlays_above_ui && world.background.is_some());
    let token = g.modern_theme_token();
    let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&g.native_map_dac).unwrap());
    g.native_ch23_loop = Some(NativeCh23LoopJob {
        hd_frame: Some(world),
        hd_theme: token,
        palette: palette.clone(),
        ..Default::default()
    });
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.modern_hd_world_visible = false;
    assert!(g.draw_native_ch23_loop(Some(&mut screen)) && g.modern_hd_world_visible);
    assert!(g.native_ch23_loop.as_ref().unwrap().drawn);
    // 建立之後換了主題序號卻沒有重新準備（沒有走 `stage_modern_hd_jobs`）：退回原生畫格。
    g.modern_theme_epoch += 1;
    g.modern_hd_world_visible = false;
    g.native_ch23_loop.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_ch23_loop(Some(&mut screen)) && !g.modern_hd_world_visible);
    // 精靈不是 125 組：失敗即關閉。
    g.modern_story_portraits = Some(hd_theme(124));
    assert!(g.prepare_modern_hd_ch23().is_err_and(|e| e.message().contains("incomplete HD world")));
    g.modern_story_portraits = Some(ModernStoryPortraitSet::default());
    assert!(g.prepare_modern_hd_ch23().unwrap().is_none(), "沒有 HD 地圖精靈");
}

/// 第 23 章迴圈進行中開 F2、換主題、關 F2：這一次 draw 的 HD 世界以最近一次穩定合成的來源快照重新準備（Go
/// `stageModernHDCh23`），下一次繪製畫新主題的世界；關 F2 後沒有 HD 世界、畫原生畫格；精靈不是 125 組整個切換失敗。
#[test]
fn restage_follows_the_theme_during_the_ch23_loop() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let (Some(mut g), Some(fresh)) = (type21_game(None), type21_game(Some(hd_theme(125)))) else { return };
    let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&g.native_map_dac).unwrap());
    g.native_ch23_loop = Some(NativeCh23LoopJob { palette, ..Default::default() });
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    assert!(g.draw_native_ch23_loop(Some(&mut screen)) && !g.modern_hd_world_visible);
    apply_theme(&mut g, Some(hd_theme(125))).unwrap_or_else(|err| panic!("{}", err.message()));
    let j = g.native_ch23_loop.as_ref().unwrap();
    assert!(j.hd_frame.is_some() && j.hd_theme == g.modern_theme_token());
    let want = fresh.prepare_modern_hd_ch23().unwrap().expect("HD 世界");
    crate::game::modern_hd_restage::tests::assert_same_frame(j.hd_frame.as_ref().unwrap(), &want, "第 23 章迴圈的世界");
    g.native_ch23_loop.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_ch23_loop(Some(&mut screen)) && g.modern_hd_world_visible);
    // 換主題：新序號。
    let before = g.modern_theme_token();
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    assert_ne!(g.native_ch23_loop.as_ref().unwrap().hd_theme, before);
    // 精靈不是 125 組：整個切換失敗，迴圈與主題不變。
    let token = g.modern_theme_token();
    assert!(apply_theme(&mut g, Some(hd_theme(124))).is_err());
    assert_eq!(g.modern_theme_token(), token);
    // 關 F2：沒有 HD 世界，畫原生畫格。
    apply_theme(&mut g, None).unwrap();
    assert!(g.native_ch23_loop.as_ref().unwrap().hd_frame.is_none());
    g.modern_hd_world_visible = false;
    g.native_ch23_loop.as_mut().unwrap().drawn = false;
    assert!(g.draw_native_ch23_loop(Some(&mut screen)) && !g.modern_hd_world_visible);
}

/// 道具演出進行中開 F2、換主題、關 F2、開與關 F11：每一格的 HD 世界依新主題重新準備，與一開始就帶主題準備的逐位元相同；
/// 之後整場畫完；關 F2 後畫原生畫格。
#[test]
fn restage_follows_the_theme_and_the_interface_during_the_item_presentation() {
    use crate::game::modern_hd_restage::tests::{apply_interface, apply_theme};
    let (Some(mut fresh), Some(mut g)) = (type21_game(Some(hd_theme(125))), type21_game(None)) else { return };
    start_item(&mut fresh);
    start_item(&mut g);
    let prepared = |g: &Game| -> Vec<Option<Arc<ModernHDMapFrame>>> {
        g.native_ai_item_presentation
            .as_ref()
            .unwrap()
            .frames
            .iter()
            .map(|f| f.hd_map.as_ref().and_then(|s| s.prepared.clone()))
            .collect()
    };
    assert!(prepared(&g).iter().all(Option::is_none), "原版沒有準備好的世界");
    // 開 F2。
    apply_theme(&mut g, Some(hd_theme(125))).unwrap_or_else(|err| panic!("{}", err.message()));
    let token = g.modern_theme_token();
    assert!(
        g.native_ai_item_presentation
            .as_ref()
            .unwrap()
            .frames
            .iter()
            .all(|f| f.hd_map.as_ref().is_some_and(|s| s.theme == token && s.prepared.is_some()))
    );
    assert_eq!(prepared(&g), prepared(&fresh), "重新準備與一開始就準備的不同");
    // 換主題：新序號，仍是 HD 世界。
    apply_theme(&mut g, Some(hd_theme(125))).unwrap();
    let token = g.modern_theme_token();
    assert!(
        g.native_ai_item_presentation
            .as_ref()
            .unwrap()
            .frames
            .iter()
            .all(|f| f.hd_map.as_ref().unwrap().theme == token)
    );
    // 開與關 F11：HD 美術下世界不含介面，重新準備後不變。
    let before = prepared(&g);
    apply_interface(&mut g, PLAYER_INTERFACE_HD).unwrap();
    apply_interface(&mut g, PLAYER_INTERFACE_ORIGINAL).unwrap();
    assert_eq!(prepared(&g), before);
    // 整場畫完。
    run_item_presentation(&mut g, |g, _| assert!(g.load_err.is_empty(), "{}", g.load_err));
    assert!(g.modern_hd_world_visible, "重新準備後沒有畫出 HD 世界");
    // 關 F2：原生畫格（世界的主題序號不符）。
    let Some(mut off) = type21_game(Some(hd_theme(125))) else { return };
    start_item(&mut off);
    apply_theme(&mut off, None).unwrap();
    off.modern_hd_world_visible = false;
    run_item_presentation(&mut off, |g, _| assert!(g.load_err.is_empty(), "{}", g.load_err));
    assert!(!off.modern_hd_world_visible, "關掉 F2 後還在畫 HD 世界");
}

/// 新主題只有部分 HD 人物：整個切換失敗，進行中的道具演出與主題都沒有改變。
#[test]
fn restage_rejects_a_partial_world_and_changes_nothing() {
    use crate::game::modern_hd_restage::tests::apply_theme;
    let Some(mut g) = type21_game(Some(hd_theme(125))) else { return };
    start_item(&mut g);
    let token = g.modern_theme_token();
    let before: Vec<_> = g
        .native_ai_item_presentation
        .as_ref()
        .unwrap()
        .frames
        .iter()
        .map(|f| f.hd_map.as_ref().unwrap().prepared.clone())
        .collect();
    assert!(apply_theme(&mut g, Some(hd_theme(100))).is_err());
    assert_eq!(g.modern_theme_token(), token);
    let after: Vec<_> = g
        .native_ai_item_presentation
        .as_ref()
        .unwrap()
        .frames
        .iter()
        .map(|f| f.hd_map.as_ref().unwrap().prepared.clone())
        .collect();
    assert_eq!(before, after);
}
