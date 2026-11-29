//! Go `modern_hd_ordinary_test.go`、`modern_hd_command0_test.go`、`modern_hd_compound_test.go` 中不需要原版素材的部分：一般指令
//! 來源綁定的層序、偏移與失敗即關閉，開場與尾段，複合指令各段，背景與台座的 LUT 比對，畫格庫的取出與放回。

use super::*;

/// `fdother::Frame` 有私有欄位，不能用結構更新語法（同 `modern_hd_battle_scroll_test.rs`）。
macro_rules! build {
    ($t:ty { $($f:ident : $v:expr),* $(,)? }) => {{
        let mut x = <$t>::default();
        ($(x.$f,)*) = ($($v,)*);
        x
    }};
}

fn palette() -> ColorPalette {
    (0..256).map(|i| ColorRgba { r: i as u8, g: (255 - i) as u8, b: ((i * 3) % 256) as u8, a: 255 }).collect()
}

fn fig(x: i64, y: i64, tag: u8) -> figani::Frame {
    figani::Frame {
        x,
        y,
        width: 2,
        height: 2,
        pixels: vec![tag; 4],
        mask: vec![255; 4],
        delay: 2,
        ..Default::default()
    }
}

fn animation(count: usize, tag: u8) -> figani::Animation {
    figani::Animation {
        frames: (0..count).map(|i| fig(10 + i as i64, 20, tag + i as u8)).collect(),
        ..Default::default()
    }
}

fn sources(phase: &str) -> battlepresent::NativeCommandSources {
    battlepresent::NativeCommandSources {
        base: vec![1; 64000],
        phase: phase.into(),
        actor_frame: -1,
        ..Default::default()
    }
}

fn effect_source(frame: i64, x: i64, y: i64) -> battlepresent::NativeCommandEffectSource {
    battlepresent::NativeCommandEffectSource { frame, x, y }
}

fn bind(list: &[battlepresent::NativeCommandSources]) -> Result<Vec<NativeCompoundPresentedFrame>> {
    let (actor, target, effect) = (animation(3, 10), animation(2, 30), animation(4, 50));
    bind_modern_hd_ordinary_sources(list, Some(&actor), 91, &[&target], &[93], Some(&effect), 26, &palette())
}

fn layer_summary(frame: &NativeCompoundPresentedFrame) -> Vec<(String, i64, i64, i64, i64)> {
    frame
        .hd_sources
        .as_ref()
        .unwrap()
        .layers
        .iter()
        .map(|l| (l.archive.clone(), l.resource, l.index, l.dx, l.dy))
        .collect()
}

#[test]
fn ordinary_sources_keep_the_native_layer_order_and_offsets() {
    let mut s = sources("handler");
    s.actor_frame = 1;
    s.actor_offset_x = 5;
    s.target_frame = 1;
    s.target_offset_x = 7;
    s.target_offset_y = 2;
    s.before = vec![effect_source(2, 3, 4)];
    s.after = vec![effect_source(0, -1, 6), effect_source(3, 0, 0)];
    let frames = bind(&[s.clone()]).unwrap();
    assert_eq!(frames.len(), 1);
    assert_eq!((frames[0].hd_phase.as_str(), frames[0].hd_palette.len()), ("handler", 256));
    // 預設：特效（前）、施放者、守方、特效（後）。FIGANI 的 archive 是空字串，資源編號是演出者的 FIGANI 編號。
    assert_eq!(
        layer_summary(&frames[0]),
        [
            ("FDOTHER.DAT".into(), 26, 2, 3, 4),
            (String::new(), 91, 1, 5, 0),
            (String::new(), 93, 1, 7, 2),
            ("FDOTHER.DAT".into(), 26, 0, -1, 6),
            ("FDOTHER.DAT".into(), 26, 3, 0, 0),
        ]
    );
    // 守方先畫（target_before_effects）：守方最前。
    s.target_before_effects = true;
    let order: Vec<i64> = layer_summary(&bind(&[s.clone()]).unwrap()[0]).iter().map(|l| l.1).collect();
    assert_eq!(order, [93, 26, 91, 26, 26]);
    // 省略守方（omit_target）：沒有守方層；沒有施放者畫格（-1）：沒有施放者層。
    let mut s = sources("tail");
    s.omit_target = true;
    s.before = vec![effect_source(1, 0, 0)];
    assert_eq!(layer_summary(&bind(&[s]).unwrap()[0]).len(), 1);
    // 底圖是同一份（複本）：改一格不影響來源。
    let a = sources("x");
    let mut frames = bind(std::slice::from_ref(&a)).unwrap();
    frames[0].hd_sources.as_mut().unwrap().base[0] = 9;
    assert_eq!(a.base[0], 1);
}

#[test]
fn ordinary_sources_rewrite_the_packed_target_and_fail_closed() {
    // 打包著色：守方像素改成 0xb0 起的索引，原可見索引留作色差基底。
    let mut s = sources("target");
    s.packed_target_shader = 0x2b0;
    let frames = bind(&[s.clone()]).unwrap();
    let layer = &frames[0].hd_sources.as_ref().unwrap().layers[0];
    assert_eq!((layer.packed_shader, layer.packed_colours.clone()), (0x2b0, vec![30]));
    assert_eq!(layer.frame.pixels, vec![((30 + 2) & 7) as u8 + 0xb0; 4]);
    let cases: Vec<(&str, battlepresent::NativeCommandSources)> = vec![
        ("short base", battlepresent::NativeCommandSources { base: vec![0; 10], ..sources("x") }),
        ("no phase", sources("")),
        ("actor frame low", battlepresent::NativeCommandSources { actor_frame: -2, ..sources("x") }),
        ("actor frame high", battlepresent::NativeCommandSources { actor_frame: 3, ..sources("x") }),
        ("target index", battlepresent::NativeCommandSources { target_index: 1, ..sources("x") }),
        ("target frame", battlepresent::NativeCommandSources { target_frame: 2, ..sources("x") }),
        ("effect index", battlepresent::NativeCommandSources { before: vec![effect_source(4, 0, 0)], ..sources("x") }),
        ("shader value", battlepresent::NativeCommandSources { packed_target_shader: 0x1b0, ..sources("x") }),
        (
            "omit with before",
            battlepresent::NativeCommandSources { omit_target: true, target_before_effects: true, ..sources("x") },
        ),
        (
            "omit with shader",
            battlepresent::NativeCommandSources { omit_target: true, packed_target_shader: 0x2b0, ..sources("x") },
        ),
    ];
    for (what, bad) in cases {
        assert!(bind(&[bad]).is_err(), "{what}");
    }
    // 輸入不齊：沒有施放者、空的守方清單、守方與編號數量不符、調色盤不是 256 色。
    let (actor, target, effect) = (animation(3, 10), animation(2, 30), animation(4, 50));
    let list = [sources("x")];
    let call =
        |actor: Option<&figani::Animation>, targets: &[&figani::Animation], ids: &[i64], palette: &ColorPalette| {
            bind_modern_hd_ordinary_sources(&list, actor, 91, targets, ids, Some(&effect), 26, palette)
        };
    assert!(call(None, &[&target], &[93], &palette()).is_err());
    assert!(call(Some(&figani::Animation::default()), &[&target], &[93], &palette()).is_err());
    assert!(call(Some(&actor), &[], &[], &palette()).is_err());
    assert!(call(Some(&actor), &[&target], &[], &palette()).is_err());
    assert!(call(Some(&actor), &[&target], &[93], &palette()[..255].to_vec()).is_err());
    assert!(call(Some(&actor), &[&target], &[93], &palette()).is_ok());
}

#[test]
fn command1_and_command5_sources_follow_their_own_layouts() {
    let (actor, target, effect) = (animation(3, 10), animation(2, 30), animation(4, 50));
    let s = battlepresent::NativeCommand1FrameSources {
        base: vec![0; 64000],
        actor_frame: 2,
        target_frame: 1,
        target_offset_x: 35,
        next_target: true,
        before_target: vec![battlepresent::NativeCommand1EffectLayer { frame: 1, x: 4, y: 5 }],
        after_target: vec![battlepresent::NativeCommand1EffectLayer { frame: 3, x: 0, y: 1 }],
    };
    // 指令 1：施放者、特效（前）、守方（下一個目標用第二個動畫）、特效（後）。
    let two = [&target, &target];
    let frames = bind_modern_hd_command1_sources(
        std::slice::from_ref(&s),
        Some(&actor),
        91,
        &two,
        &[93, 95],
        Some(&effect),
        21,
        &palette(),
        "command1-transition",
    )
    .unwrap();
    assert_eq!(frames[0].hd_phase, "command1-transition");
    assert_eq!(
        layer_summary(&frames[0]),
        [
            (String::new(), 91, 2, 0, 0),
            ("FDOTHER.DAT".into(), 21, 1, 4, 5),
            (String::new(), 95, 1, 35, 0),
            ("FDOTHER.DAT".into(), 21, 3, 0, 1),
        ]
    );
    // 下一個目標在只給一個守方動畫時失敗。
    assert!(
        bind_modern_hd_command1_sources(&[s], Some(&actor), 91, &[&target], &[93], Some(&effect), 21, &palette(), "x")
            .is_err()
    );
    // 指令 5：施放者、守方、特效層只有水平位移。
    let rendered = battlepresent::NativeCommand5RenderedFrame {
        sources: battlepresent::NativeCommand5Sources {
            base: vec![0; 64000],
            actor_frame: -1,
            target_index: 0,
            target_frame: 0,
            target_offset_x: 9,
            layers: vec![figani::NativeCommand5Layer { channel: 0, frame: 2, x: 11 }],
            phase: "handler".into(),
        },
        ..Default::default()
    };
    let frames = bind_modern_hd_command5_handler(
        &[rendered],
        Some(&actor),
        91,
        &[&target],
        &[93],
        Some(&effect),
        24,
        &palette(),
    )
    .unwrap();
    assert_eq!(layer_summary(&frames[0]), [(String::new(), 93, 0, 9, 0), ("FDOTHER.DAT".into(), 24, 2, 11, 0)]);
}

fn surface(x: i64, y: i64, w: i64, h: i64, fill: impl Fn(usize) -> u8) -> fdother::Frame {
    build!(fdother::Frame {
        x: x,
        y: y,
        width: w,
        height: h,
        indexed: (0..(w * h) as usize).map(&fill).collect(),
        mask: vec![255; (w * h) as usize]
    })
}

#[test]
fn command_shade_redraws_the_scenery_with_or_without_a_lut() {
    let bg = surface(9, 9, 320, 100, |i| 1 + (i % 100) as u8);
    let tai = surface(9, 9, 40, 20, |_| 7);
    let base = vec![5u8; 64000];
    let plain = modern_hd_command_shade(&base, &bg, &tai, None).unwrap();
    assert_eq!((plain[50 * 320], plain[50 * 320 + 3], plain[157 * 320 + 164], plain[49 * 320]), (1, 4, 7, 5));
    // 位置固定：背景 (0,50)，台座 (164,157)，不受來源畫格原本的座標影響。
    let lut: Vec<u8> = (0..=255u8).map(|v| v.wrapping_add(100)).collect();
    let shaded = modern_hd_command_shade(&base, &bg, &tai, Some(&lut)).unwrap();
    assert_eq!((shaded[50 * 320], shaded[157 * 320 + 164], shaded[49 * 320]), (101, 107, 5));
    assert!(modern_hd_command_shade(&base, &bg, &tai, Some(&lut[..255])).is_err());
}

#[test]
fn command_tail_uses_luts_12_to_14_then_the_plain_scenery_and_advances_the_idle() {
    let bg = surface(0, 0, 320, 100, |_| 2);
    let tai = surface(0, 0, 40, 20, |_| 3);
    let luts: Vec<Vec<u8>> = (0..16).map(|i| vec![i as u8 + 40; 256]).collect();
    let (actor, target) = (animation(1, 10), animation(2, 30));
    let frames = bind_modern_hd_command_tail(
        &vec![0; 64000],
        &bg,
        &tai,
        &luts,
        Some(&actor),
        91,
        Some(&target),
        93,
        0,
        1,
        &palette(),
    )
    .unwrap();
    assert_eq!(frames.len(), 4);
    let at = |frame: &NativeCompoundPresentedFrame, y: usize| frame.hd_sources.as_ref().unwrap().base[y * 320];
    assert_eq!((at(&frames[0], 50), at(&frames[1], 50), at(&frames[2], 50), at(&frames[3], 50)), (52, 53, 54, 2));
    assert!(frames.iter().all(|f| f.hd_phase == "tail"));
    // 待機畫格延遲 2、起點重複 1：第一格換到索引 1，再兩格才換回 0。
    let idle: Vec<i64> = frames.iter().map(|f| f.hd_sources.as_ref().unwrap().layers[1].index).collect();
    assert_eq!(idle, [0, 1, 1, 0]);
    // 輸入不齊就失敗：LUT 太少、索引越界、沒有延遲的待機畫格。
    let call = |luts: &[Vec<u8>], index: i64, delay: i64| {
        let mut target = animation(2, 30);
        target.frames[0].delay = delay;
        bind_modern_hd_command_tail(
            &vec![0; 64000],
            &bg,
            &tai,
            luts,
            Some(&actor),
            91,
            Some(&target),
            93,
            index,
            0,
            &palette(),
        )
    };
    assert!(call(&luts[..14], 0, 2).is_err());
    assert!(call(&luts, 2, 2).is_err());
    assert!(call(&luts, 0, 0).is_err());
    assert!(call(&luts, 0, 2).is_ok());
}

#[test]
fn opening_binds_prelude_actor_and_pulse_frames() {
    let platform = surface(0, 0, 40, 20, |_| 3);
    let base = vec![0u8; 64000];
    let prelude_input = battlepresent::NativeCommandPreludeInput {
        base: &base,
        actor_idle: fig(0, 0, 1),
        first_target_idle: fig(100, 0, 2),
        platform: Some(&platform),
        raw_side: 1,
        mode: 0,
        baseline_dac: &[0u8; 768],
    };
    let dac = vec![10u8; 768];
    let prelude_frames: Vec<battlepresent::NativeCommand24PreludeFrame> = (0..9)
        .map(|i| battlepresent::NativeCommand24PreludeFrame { stage: 8 - i, pixels: vec![0; 64000], dac: dac.clone() })
        .collect();
    let bg = surface(0, 50, 320, 100, |_| 2);
    let (actor_effect, target_idle) = (animation(3, 10), animation(2, 30));
    let lut = vec![9u8; 256];
    let after = vec![4u8; 64000];
    let actor_input = battlepresent::NativeCommand0ActorInput {
        base_before: &base,
        base_after: &after,
        actor_effect: Some(&actor_effect),
        first_target_idle: Some(&target_idle),
        raw_side: 1,
        background: bg,
        platform: platform.clone(),
        lut: &lut,
    };
    let specs = vec![
        battlepresent::NativeCommand0ActorFrame { effect_frame: 0, target_idle_frame: 0, ..Default::default() },
        battlepresent::NativeCommand0ActorFrame {
            effect_frame: 1,
            target_idle_frame: 1,
            publish_mp: true,
            pulse: true,
            ..Default::default()
        },
        battlepresent::NativeCommand0ActorFrame { effect_frame: 2, target_idle_frame: 0, ..Default::default() },
    ];
    let (pal, pulse) = (palette(), palette().into_iter().rev().collect::<Vec<_>>());
    let input = ModernHDCommand0Input {
        prelude: &prelude_input,
        prelude_frames: &prelude_frames,
        actor: &actor_input,
        actor_frames: &specs,
        actor_idle_id: 91,
        actor_effect_id: 92,
        target_idle_id: 93,
        effect_id: 0,
        effect: None,
        schedule: Default::default(),
        bases: &[],
        luts: &[],
        palette: &pal,
        pulse: &pulse,
    };
    let opening = bind_modern_hd_command_opening(&input).unwrap();
    assert_eq!((opening.prelude.len(), opening.actor.len(), opening.pulse.len()), (9, 3, 3));
    // 前奏：階段 8 到 0，減色 stage*6/63，台座在右側（raw_side != 0）所以是 [守方, 台座, 施放者]，兩側位移 stage*10。
    let first = &opening.prelude[0];
    assert_eq!((first.hd_phase.as_str(), first.hd_subtract), ("prelude", 48.0 / 63.0));
    let layers = &first.hd_sources.as_ref().unwrap().layers;
    assert_eq!(
        (layers.len(), layers[0].resource, layers[1].resource, layers[1].dx, layers[2].resource, layers[2].dx),
        (3, 93, -1, 80, 91, 80)
    );
    assert_eq!(opening.prelude[8].hd_subtract, 0.0);
    // 右側（raw_side != 0）時前奏底圖不含台座；左側（0）才把台座畫進底圖。
    assert!(first.hd_sources.as_ref().unwrap().base.iter().all(|&v| v == 0));
    // 施放者：MP 標記之前用前底圖，之後用後底圖（含重畫的背景與台座）；脈衝版只換調色盤。
    let sources_of = |f: &NativeCompoundPresentedFrame| f.hd_sources.clone().unwrap();
    assert_eq!(sources_of(&opening.actor[0]).base, base);
    assert_eq!(sources_of(&opening.actor[1]).base[50 * 320], 9, "LUT 重畫的背景");
    assert_eq!(sources_of(&opening.actor[2]).base[50 * 320], 9, "標記之後一直用後底圖");
    assert_eq!(opening.actor[0].hd_phase, "actor");
    assert_eq!(opening.pulse[0].hd_phase, "actor-pulse");
    assert_eq!(opening.pulse[1].hd_palette, pulse);
    assert_eq!(
        layer_summary(&opening.actor[1]).iter().map(|l| (l.1, l.2)).collect::<Vec<_>>(),
        [(92, 1), (93, 1)].map(|(r, i)| (r, i))
    );
    // 輸入不齊：前奏不是 9 格、模式不對、LUT 長度不對。
    let mut bad = input;
    bad.prelude_frames = &prelude_frames[..8];
    assert!(bind_modern_hd_command_opening(&bad).is_err());
    let wrong_mode = battlepresent::NativeCommandPreludeInput { mode: 1, ..prelude_input.clone() };
    let bad = ModernHDCommand0Input { prelude: &wrong_mode, ..input };
    assert!(bind_modern_hd_command_opening(&bad).is_err());
    let wrong_lut = battlepresent::NativeCommand0ActorInput { lut: &lut[..255], ..actor_input.clone() };
    let bad = ModernHDCommand0Input { actor: &wrong_lut, ..input };
    assert!(bind_modern_hd_command_opening(&bad).is_err());
}

fn schedule_for(command: i64) -> (figani::Animation, figani::NativeCompoundPresentationSchedule) {
    let effect = animation(6, 50);
    let schedule = figani::build_native_compound_presentation_schedule(command, Some(&effect)).unwrap();
    (effect, schedule)
}

#[test]
fn compound_effect_phases_bind_slide_main_and_tail_with_the_palette_mix() {
    let (effect, schedule) = schedule_for(32);
    let dac: Vec<u8> = (0..768).map(|i| (i % 64) as u8).collect();
    let base = vec![0u8; 64000];
    let blank = |n: i64| vec![NativeCompoundPresentedFrame::default(); n as usize];
    // 滑入：效果第 0 格，位移隨序號遞減 `step_x * (count-1-index)`。
    let mut slide = blank(schedule.effect_slide_frames);
    bind_modern_hd_compound_frames(&mut slide, &base, Some(&effect), &schedule, "slide", &dac).unwrap();
    assert_eq!(slide[0].hd_phase, "effect-slide");
    assert_eq!(layer_summary(&slide[0])[0].3, 30 * 8);
    assert_eq!(layer_summary(&slide[8])[0].3, 0);
    assert_eq!(slide[0].hd_resource, schedule.effect_resource);
    // 主段：指令 32 不疊第一格，只畫第 index+1 格；指令 33 與 34 先疊第 0 格。
    let mut main = blank(schedule.main_frame_count);
    bind_modern_hd_compound_frames(&mut main, &base, Some(&effect), &schedule, "main", &dac).unwrap();
    assert_eq!(layer_summary(&main[2]).iter().map(|l| l.2).collect::<Vec<_>>(), [3]);
    let (effect33, schedule33) = schedule_for(33);
    let mut main33 = blank(schedule33.main_frame_count);
    bind_modern_hd_compound_frames(&mut main33, &base, Some(&effect33), &schedule33, "main", &dac).unwrap();
    assert_eq!(layer_summary(&main33[2]).iter().map(|l| l.2).collect::<Vec<_>>(), [0, 3]);
    // 尾段：最後兩格交替，調色盤往指令色混合：delta = 40 - 4*index，混合 = 1 - delta/40，目標色 = 6 位元擴成 8 位元。
    let mut tail = blank(schedule.tail_frames);
    bind_modern_hd_compound_frames(&mut tail, &base, Some(&effect), &schedule, "tail", &dac).unwrap();
    assert_eq!(layer_summary(&tail[0])[0].2, 4);
    assert_eq!(layer_summary(&tail[1])[0].2, 5);
    assert_eq!(tail[0].hd_mix, 0.0);
    assert!((tail[5].hd_mix - 0.5).abs() < 1e-6);
    let raw = schedule.palette_rgb;
    assert!(
        (tail[0].hd_target[0] - (((i64::from(raw[0]) << 2) | (i64::from(raw[0]) >> 4)) as f32 / 255.0)).abs() < 1e-6
    );
    // 階段長度與排程不符、效果不足兩格、排程被改過都失敗。
    for (what, frames, e, s, phase) in [
        ("count", blank(3), &effect, schedule, "slide"),
        ("phase", blank(9), &effect, schedule, "other"),
        (
            "schedule",
            blank(9),
            &effect,
            figani::NativeCompoundPresentationSchedule { main_delay_ticks: 9, ..schedule },
            "slide",
        ),
        ("effect", blank(9), &animation(1, 50), schedule, "slide"),
    ] {
        let mut frames = frames;
        assert!(bind_modern_hd_compound_frames(&mut frames, &base, Some(e), &s, phase, &dac).is_err(), "{what}");
    }
}

#[test]
fn compound_prelude_actor_and_slide_check_their_contracts() {
    let (_, schedule) = schedule_for(32);
    let base = vec![0u8; 64000];
    let dac = vec![20u8; 768];
    let platform = surface(0, 0, 40, 20, |_| 3);
    let input = |raw_side: u8, mode: u8| battlepresent::NativeCommandPreludeInput {
        base: Box::leak(vec![0u8; 64000].into_boxed_slice()),
        actor_idle: fig(0, 0, 1),
        platform: (raw_side != 0).then_some(Box::leak(Box::new(platform.clone()))),
        raw_side,
        mode,
        baseline_dac: &[],
        ..Default::default()
    };
    let prelude: Vec<battlepresent::NativeCommand24PreludeFrame> = (0..9)
        .map(|i| battlepresent::NativeCommand24PreludeFrame { stage: 8 - i, pixels: vec![], dac: dac.clone() })
        .collect();
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 9];
    bind_modern_hd_compound_prelude(&mut frames, &prelude, &input(1, 1), 91).unwrap();
    let layers = &frames[0].hd_sources.as_ref().unwrap().layers;
    assert_eq!((layers.len(), layers[0].resource, layers[0].dx, layers[1].resource, layers[1].dx), (2, -1, 80, 91, 80));
    assert_eq!(frames[0].hd_subtract, 48.0 / 63.0);
    // 左側不放台座，施放者往左（負位移）。
    bind_modern_hd_compound_prelude(&mut frames, &prelude, &input(0, 1), 91).unwrap();
    let layers = &frames[0].hd_sources.as_ref().unwrap().layers;
    assert_eq!((layers.len(), layers[0].dx), (1, -80));
    for (what, count, mode) in [("count", 8usize, 1u8), ("mode", 9, 0)] {
        let mut frames = vec![NativeCompoundPresentedFrame::default(); count];
        assert!(bind_modern_hd_compound_prelude(&mut frames, &prelude, &input(1, mode), 91).is_err(), "{what}");
    }
    let mut wrong_stage = prelude.clone();
    wrong_stage[3].stage = 9;
    assert!(
        bind_modern_hd_compound_prelude(
            &mut vec![NativeCompoundPresentedFrame::default(); 9],
            &wrong_stage,
            &input(1, 1),
            91
        )
        .is_err()
    );
    // 施放者：依側別決定守方在前或在後；索引越界失敗。
    let (actor, target) = (animation(3, 10), animation(2, 30));
    let presents = vec![
        battlepresent::NativeCompoundActorPresent { pixels: vec![], actor_index: 2, target_index: 1 },
        battlepresent::NativeCompoundActorPresent { pixels: vec![], actor_index: 0, target_index: 0 },
    ];
    let mut frames = vec![NativeCompoundPresentedFrame::default(); 2];
    bind_modern_hd_compound_actor(&mut frames, &presents, &base, Some(&actor), Some(&target), 0, 92, 93, &dac).unwrap();
    assert_eq!(layer_summary(&frames[0]).iter().map(|l| (l.1, l.2)).collect::<Vec<_>>(), [(93, 1), (92, 2)]);
    bind_modern_hd_compound_actor(&mut frames, &presents, &base, Some(&actor), Some(&target), 1, 92, 93, &dac).unwrap();
    assert_eq!(layer_summary(&frames[0]).iter().map(|l| (l.1, l.2)).collect::<Vec<_>>(), [(92, 2), (93, 1)]);
    let mut oob = presents.clone();
    oob[0].actor_index = 3;
    assert!(
        bind_modern_hd_compound_actor(&mut frames, &oob, &base, Some(&actor), Some(&target), 0, 92, 93, &dac).is_err()
    );
    assert!(
        bind_modern_hd_compound_actor(&mut frames[..1], &presents, &base, Some(&actor), Some(&target), 0, 92, 93, &dac)
            .is_err()
    );
    // 滑入：八格，每格右移 20。
    let mut slide = vec![NativeCompoundPresentedFrame::default(); 8];
    bind_modern_hd_compound_actor_slide(&mut slide, &base, &actor.frames[0], 92, &schedule, &dac).unwrap();
    assert_eq!((layer_summary(&slide[0])[0].3, layer_summary(&slide[7])[0].3), (0, 140));
    assert_eq!(slide[3].hd_phase, "actor-slide");
    assert!(
        bind_modern_hd_compound_actor_slide(&mut slide[..7], &base, &actor.frames[0], 92, &schedule, &dac).is_err()
    );
}

/// 背景與台座的原生 base：背景在 (0,50)，台座在 (164,157)，可套 LUT。
fn scenery_base(bg: &fdother::Frame, tai: &fdother::Frame, lut: Option<&[u8]>) -> Vec<u8> {
    modern_hd_command_shade(&vec![0u8; 64000], bg, tai, lut).unwrap()
}

#[test]
fn ordinary_scenery_matches_the_exact_native_lut_variant_and_rebuilds_the_base() {
    let bg = surface(0, 50, 320, 100, |i| 1 + (i % 200) as u8);
    let tai = surface(164, 157, 40, 20, |i| 1 + (i % 50) as u8);
    let mut luts: Vec<Vec<u8>> = vec![Vec::new(); 16];
    luts[11] = (0..=255u8).map(|v| v.wrapping_add(3)).collect();
    luts[13] = (0..=255u8).map(|v| v.wrapping_add(11)).collect();
    let make = |base: Vec<u8>, phase: &str| NativeCompoundPresentedFrame {
        hd_sources: Some(ModernHDBattleSources { base, ..Default::default() }),
        hd_phase: phase.into(),
        ..Default::default()
    };
    let mut bank = ModernHDOrdinaryFrames {
        opening: Some(Default::default()),
        handler: vec![
            make(scenery_base(&bg, &tai, None), "handler"),
            make(scenery_base(&bg, &tai, Some(&luts[11])), "handler"),
            make(scenery_base(&bg, &tai, Some(&luts[13])), "handler"),
        ],
        ..Default::default()
    };
    bind_modern_hd_ordinary_scenery(&mut bank, &bg, 4, &tai, 7, &palette(), &luts).unwrap();
    for (frame, lut) in bank.handler.iter().zip([None, Some(11), Some(13)]) {
        let sources = frame.hd_sources.as_ref().unwrap();
        let archives: Vec<(&str, i64)> =
            sources.base_scenery.iter().map(|s| (s.archive.as_str(), s.resource)).collect();
        assert_eq!(archives, [("BG.DAT", 4), ("TAI.DAT", 7)]);
        assert_eq!(sources.base_scenery[0].surface_lut.as_ref().map(|l| l.index), lut);
        // 台座區域在乾淨底圖裡清零（只還原由 memset 供應的台座底層）。
        assert_eq!(sources.base[160 * 320 + 170], 0);
        // 重建核對：用原生畫格（套 LUT）重畫回去等於原本的 base。
        let mut rebuilt = sources.base.clone();
        for s in sources.base_scenery.iter().filter(|s| s.panel_text.is_none()) {
            modern_battle_surface_native_frame(s).unwrap().blit_at(&mut rebuilt, 320).unwrap();
        }
        assert_eq!(rebuilt, scenery_base(&bg, &tai, lut.map(|i| luts[i as usize].as_slice())));
    }
    // 不是任何原生變體的 base：失敗，錯誤訊息帶階段名稱，而且整批都不改（先驗證完才發布）。
    let mut odd = scenery_base(&bg, &tai, None);
    odd[50 * 320 + 5] ^= 0x55;
    let mut bank = ModernHDOrdinaryFrames {
        opening: Some(Default::default()),
        handler: vec![make(scenery_base(&bg, &tai, None), "handler"), make(odd, "handler")],
        ..Default::default()
    };
    let err = bind_modern_hd_ordinary_scenery(&mut bank, &bg, 4, &tai, 7, &palette(), &luts).unwrap_err();
    assert!(
        err.message().starts_with("handler: ") && err.message().contains("does not match a native LUT variant"),
        "{err}"
    );
    assert!(bank.handler[0].hd_sources.as_ref().unwrap().base_scenery.is_empty());
    // 前奏的移動台座：台座層沒有資源，綁成 TAI 後只剩 BG 一層底圖場景。
    let moving = {
        let mut f = make(scenery_base(&bg, &tai, None), "prelude");
        f.hd_sources.as_mut().unwrap().layers = vec![ModernHDBattleSource {
            resource: -1,
            fill: -1,
            frame: modern_battle_platform_source(&tai, 7).unwrap().frame,
            dx: 30,
            ..Default::default()
        }];
        f
    };
    let mut bank = ModernHDOrdinaryFrames {
        opening: Some(ModernHDCommand0Frames { prelude: vec![moving], ..Default::default() }),
        ..Default::default()
    };
    bind_modern_hd_ordinary_scenery(&mut bank, &bg, 4, &tai, 7, &palette(), &luts).unwrap();
    let sources = bank.opening.as_ref().unwrap().prelude[0].hd_sources.as_ref().unwrap();
    assert_eq!(sources.base_scenery.len(), 1);
    assert_eq!(
        (sources.layers[0].archive.as_str(), sources.layers[0].resource, sources.layers[0].dx),
        ("TAI.DAT", 7, 30)
    );
    // 台座層出現在非前奏階段：失敗。
    let mut stray = make(scenery_base(&bg, &tai, None), "handler");
    stray.hd_sources.as_mut().unwrap().layers =
        vec![ModernHDBattleSource { resource: -1, fill: -1, ..Default::default() }];
    let mut bank =
        ModernHDOrdinaryFrames { opening: Some(Default::default()), handler: vec![stray], ..Default::default() };
    assert!(bind_modern_hd_ordinary_scenery(&mut bank, &bg, 4, &tai, 7, &palette(), &luts).is_err());
    // 背景幾何不是原生三種尺寸：什麼都不綁。
    let narrow = surface(0, 50, 100, 100, |_| 1);
    let mut bank = ModernHDOrdinaryFrames {
        opening: Some(Default::default()),
        handler: vec![make(vec![0; 64000], "handler")],
        ..Default::default()
    };
    bind_modern_hd_ordinary_scenery(&mut bank, &narrow, 4, &tai, 7, &palette(), &luts).unwrap();
    assert!(bank.handler[0].hd_sources.as_ref().unwrap().base_scenery.is_empty());
}

#[test]
fn compound_scenery_binds_bg_and_platform_per_frame_and_checks_the_rebuilt_base() {
    let bg = surface(0, 50, 320, 100, |i| 1 + (i % 200) as u8);
    let tai = surface(164, 157, 40, 20, |_| 9);
    let native_base = scenery_base(&bg, &tai, None);
    let frame = |phase: &str| NativeCompoundPresentedFrame {
        hd_sources: Some(ModernHDBattleSources { base: native_base.clone(), ..Default::default() }),
        hd_phase: phase.into(),
        ..Default::default()
    };
    let mut frames = vec![frame("actor"), NativeCompoundPresentedFrame::default(), frame("effect-main")];
    bind_modern_hd_compound_scenery(&mut frames, &bg, 5, Some(&tai), None).unwrap();
    for index in [0, 2] {
        let sources = frames[index].hd_sources.as_ref().unwrap();
        let names: Vec<(&str, i64)> = sources.base_scenery.iter().map(|s| (s.archive.as_str(), s.resource)).collect();
        assert_eq!(names, [("BG.DAT", 5), ("TAI.DAT", 5)]);
    }
    assert!(frames[1].hd_sources.is_none());
    // 底圖與重建不符：整批都不改。
    let mut odd = native_base.clone();
    odd[50 * 320] ^= 1;
    let mut frames = vec![
        frame("actor"),
        NativeCompoundPresentedFrame {
            hd_sources: Some(ModernHDBattleSources { base: odd, ..Default::default() }),
            ..frame("actor")
        },
    ];
    assert!(bind_modern_hd_compound_scenery(&mut frames, &bg, 5, Some(&tai), None).is_err());
    assert!(frames[0].hd_sources.as_ref().unwrap().base_scenery.is_empty());
    // 前奏格：只綁背景；沒資源、沒填色的台座層（原生畫格）綁成 TAI。
    let platform_layer = ModernHDBattleSource {
        resource: -1,
        fill: -1,
        frame: modern_battle_platform_source(&tai, 5).unwrap().frame,
        ..Default::default()
    };
    let mut prelude = frame("prelude");
    prelude.hd_sources.as_mut().unwrap().layers = vec![platform_layer];
    let mut frames = vec![prelude];
    bind_modern_hd_compound_scenery(&mut frames, &bg, 5, Some(&tai), None).unwrap();
    let sources = frames[0].hd_sources.as_ref().unwrap();
    assert_eq!(
        (sources.base_scenery.len(), sources.layers[0].archive.as_str(), sources.layers[0].resource),
        (1, "TAI.DAT", 5)
    );
    // 背景尺寸不對時什麼都不綁，也不是錯誤。
    let narrow = surface(0, 50, 100, 100, |_| 1);
    let mut frames = vec![frame("actor")];
    bind_modern_hd_compound_scenery(&mut frames, &narrow, 5, None, None).unwrap();
    assert!(frames[0].hd_sources.as_ref().unwrap().base_scenery.is_empty());
}

fn bank_with(count: usize) -> ModernHDOrdinaryFrames {
    let mk = |tag: i64| NativeCompoundPresentedFrame { hd_phase: format!("f{tag}"), ..Default::default() };
    ModernHDOrdinaryFrames {
        opening: Some(ModernHDCommand0Frames {
            prelude: (0..count as i64).map(mk).collect(),
            actor: (10..10 + count as i64).map(mk).collect(),
            pulse: (20..20 + count as i64).map(mk).collect(),
            ..Default::default()
        }),
        handler: (30..30 + count as i64).map(mk).collect(),
        tail: (40..40 + count as i64).map(mk).collect(),
    }
}

#[test]
fn bank_groups_follow_the_go_source_frame_order() {
    let mut bank = bank_with(2);
    let phases: Vec<String> = bank.source_frames().iter().map(|f| f.hd_phase.clone()).collect();
    assert_eq!(phases, ["f0", "f1", "f10", "f11", "f20", "f21", "f30", "f31", "f40", "f41"]);
    assert_eq!(bank.source_frames_mut().len(), 10);
    assert_eq!(bank.group_mut(ModernHDGroup::Pulse).unwrap()[1].hd_phase, "f21");
    // 沒有開場時 Go 回 nil：沒有任何畫格，群組也取不到。
    let mut empty = ModernHDOrdinaryFrames { handler: bank.handler.clone(), ..Default::default() };
    assert!(empty.source_frames().is_empty() && empty.source_frames_mut().is_empty());
    assert!(empty.group_mut(ModernHDGroup::Prelude).is_none());
    assert!(empty.group_mut(ModernHDGroup::Handler).is_some());
}

#[test]
fn job_frame_slots_follow_the_phase_the_pulse_flag_and_the_bank() {
    let specs = vec![
        battlepresent::NativeCommand0ActorFrame::default(),
        battlepresent::NativeCommand0ActorFrame { pulse: true, ..Default::default() },
    ];
    let job = |phase: NativeCommand2PresentationPhase, frame: i64, pulse_black: bool| NativeCommand2PresentationJob {
        hd: Some(bank_with(3)),
        actor_specs: specs.clone(),
        phase,
        frame,
        pulse_black,
        ..Default::default()
    };
    assert_eq!(job(NATIVE_COMMAND2_PRELUDE, 2, false).modern_frame_slot(), Some((ModernHDGroup::Prelude, 2)));
    assert_eq!(job(NATIVE_COMMAND2_ACTOR, 0, false).modern_frame_slot(), Some((ModernHDGroup::Actor, 0)));
    assert_eq!(job(NATIVE_COMMAND2_ACTOR, 1, false).modern_frame_slot(), Some((ModernHDGroup::Pulse, 1)));
    assert_eq!(job(NATIVE_COMMAND2_ACTOR, 1, true).modern_frame_slot(), Some((ModernHDGroup::Actor, 1)));
    assert_eq!(job(NATIVE_COMMAND2_TARGETS, 1, false).modern_frame_slot(), Some((ModernHDGroup::Handler, 1)));
    assert_eq!(job(NATIVE_COMMAND2_TAIL, 0, false).modern_frame_slot(), Some((ModernHDGroup::Tail, 0)));
    assert_eq!(job(NATIVE_COMMAND2_TAIL, -1, false).modern_frame_slot(), None);
    // 沒有畫格庫或沒有開場：沒有 HD 畫格。
    assert_eq!(NativeCommand2PresentationJob::default().modern_frame_slot(), None);
    let no_opening = NativeCommand2PresentationJob { hd: Some(Default::default()), ..Default::default() };
    assert_eq!(no_opening.modern_frame_slot(), None);
    // 指令 6 沒有尾段階段：未知階段回 None。
    let six = NativeCommand6PresentationJob {
        hd: Some(bank_with(1)),
        phase: NativeCommand6PresentationPhase(7),
        ..Default::default()
    };
    assert_eq!(six.modern_frame_slot(), None);
}

#[test]
fn the_job_frame_is_taken_out_for_drawing_and_put_back() {
    // 沒有 HD 設定（忠實模式）：畫格原樣留在工作裡，什麼都不畫。
    let mut game = Game {
        interface_mode: PLAYER_INTERFACE_ORIGINAL.into(),
        native_cmd2_presentation: Some(NativeCommand2PresentationJob {
            hd: Some(bank_with(2)),
            phase: NATIVE_COMMAND2_TARGETS,
            frame: 1,
            ..Default::default()
        }),
        ..Default::default()
    };
    let mut screen = Picture::new_image(640, 400);
    let drawn = game.draw_modern_hd_job_frame(Some(&mut screen), |g| g.native_cmd2_presentation.as_mut()).unwrap();
    assert!(!drawn);
    let job = game.native_cmd2_presentation.as_ref().unwrap();
    assert_eq!(job.hd.as_ref().unwrap().handler[1].hd_phase, "f31", "畫格要放回原位");
    // 越界的畫格序號：沒有 HD 畫格，回 false。
    game.native_cmd2_presentation.as_mut().unwrap().frame = 9;
    assert!(!game.draw_modern_hd_job_frame(Some(&mut screen), |g| g.native_cmd2_presentation.as_mut()).unwrap());
    // 沒有工作：回 false。
    game.native_cmd2_presentation = None;
    assert!(!game.draw_modern_hd_job_frame(Some(&mut screen), |g| g.native_cmd2_presentation.as_mut()).unwrap());
}
