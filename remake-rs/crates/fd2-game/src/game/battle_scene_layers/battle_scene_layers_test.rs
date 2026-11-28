//! Go 來源：`remake/cmd/fd2/battle_scene_layers_test.go` 與 `atk_animation_test.go` 的三項純函式測試（期望值不改）。

use super::*;

/// Go：`battle_scene_layers_test.go:9` `TestBattleSceneDrawsPedestalRightBeforeOwnFigure`
#[test]
fn test_battle_scene_draws_pedestal_right_before_own_figure() {
    for (name, atk_own, own) in
        [("我方攻擊", true, BATTLE_LAYER_ATTACKER_FIGURE), ("我方被攻擊", false, BATTLE_LAYER_DEFENDER_FIGURE)]
    {
        let order = battle_scene_layer_order(atk_own);
        let mut seen = std::collections::BTreeSet::new();
        for layer in order {
            assert!(seen.insert(layer), "{name}: 圖層 {layer:?} 重複出現：{order:?}");
        }
        assert_eq!(seen.len(), 3, "{name}: 三個圖層沒有各出現一次");
        let pedestal = order.iter().position(|&l| l == BATTLE_LAYER_OWN_PEDESTAL).unwrap();
        let own = order.iter().position(|&l| l == own).unwrap();
        assert_eq!(own, pedestal + 1, "{name}: 台座必須緊接在我方之前");
    }
}

/// Go：`atk_animation_test.go:55` `TestFIGANIFrameAtDisplayTickUsesNativeDelays`
#[test]
fn test_figani_frame_at_display_tick_uses_native_delays() {
    let delays = [1, 2, 1];
    for (tick, expected) in [(0, 0), (1, 0), (2, 1), (3, 1), (4, 1), (5, 1), (6, 2), (7, 2), (8, 0)] {
        assert_eq!(figani_frame_at_display_tick(&delays, 2, tick), Some(expected), "tick {tick}");
    }
    assert_eq!(figani_frame_at_display_tick(&[1, 0], 2, 2), Some(1), "zero delay frame presented once");
}

/// Go：`atk_animation_test.go:91` `TestBattleImpactHPCommitsPostHitValueAtImpactBoundary`
#[test]
fn test_battle_impact_hp_commits_post_hit_value_at_impact_boundary() {
    const IMPACT_START: i64 = 33;
    assert_eq!(battle_impact_hp(IMPACT_START - 1, IMPACT_START, 28, 8), 28, "pre-impact HP");
    assert_eq!(battle_impact_hp(IMPACT_START, IMPACT_START, 28, 8), 8, "impact HP");
    assert_eq!(battle_impact_hp(IMPACT_START + 7, IMPACT_START, 28, 8), 8, "post-impact HP");
}

/// Go：`atk_animation_test.go:104` `TestNativeImpactDisplacementPreserves2939DPhaseAndDirection`
#[test]
fn test_native_impact_displacement_preserves_2939d_phase_and_direction() {
    let want = [(0, 0), (4, 2), (9, 4), (14, 6), (18, 8), (14, 10)];
    for (phase, (dx, dy)) in want.into_iter().enumerate() {
        assert_eq!(native_impact_displacement(phase as i64, false), Some((dx, dy)), "positive phase {phase}");
        assert_eq!(native_impact_displacement(phase as i64, true), Some((-dx, -dy)), "negative phase {phase}");
    }
    for phase in [-1, want.len() as i64] {
        assert_eq!(native_impact_displacement(phase, false), None, "invalid phase {phase}");
    }
}

/// Rust 補充：沒有原生場景的全螢幕攻擊畫面（Go `drawBattleScene` 後半）畫出背景與兩邊 FIGANI，命中期間守方換成
/// 紅色剪影並快取；呈現回報不改流程狀態。
#[test]
fn test_battle_scene_without_native_scene_draws_layers_and_red_silhouette() {
    let figure = |c: ColorRgba| {
        let mut p = Picture::new_image(4, 4);
        p.fill(c);
        Some(Arc::new(p))
    };
    let blue = ColorRgba { r: 0, g: 0, b: 0xff, a: 0xff };
    let mut bg = Picture::new_image(320, 100);
    bg.fill(ColorRgba { r: 0, g: 0x40, b: 0, a: 0xff });
    let mut g = Game {
        bg: Some(Arc::new(bg)),
        figani: BTreeMap::from([(1, vec![figure(blue); 5]), (2, vec![figure(blue)])]),
        figani_delays: BTreeMap::from([(2, vec![1])]),
        fig_meta: BTreeMap::from([(1, vec![[100, 10]; 5]), (2, vec![[20, 20]])]),
        atk: Some(AtkAnim {
            atk_fig: 1,
            def_fig: 2,
            atk_own: true,
            fpt: 2,
            total: 100,
            timer: 100,
            def_hp0: 28,
            def_hp1: 8,
            ..Default::default()
        }),
        ..Default::default()
    };
    let at = |screen: &Picture, x: i64, y: i64| {
        let i = ((y * LOGICAL_W + x) * 4) as usize;
        screen.read_pixels()[i..i + 3].to_vec()
    };
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_battle_scene(&mut screen);
    assert_eq!(at(&screen, 0, 0), [0, 0, 0], "outer border must be black");
    assert_eq!(at(&screen, 10, 150), [0, 0x40, 0], "background at (0,100)");
    assert_eq!(at(&screen, 41, 41), [0, 0, 0xff], "defender figure at its embedded origin");
    assert_eq!(at(&screen, 201, 21), [0, 0, 0xff], "attacker figure at its embedded origin");
    // 命中段（5 幀時起點是第 1 幀 × fpt = 2）：守方換成紅色剪影並往左上位移。
    g.atk.as_mut().unwrap().timer = 100 - 4;
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_battle_scene(&mut screen);
    // 我方攻擊時 phase 5 位移是 (−14,−10)：守方從原生 (20,20) 移到 (6,10)，畫布 (12,20)。
    assert_eq!(at(&screen, 13, 21), [0xbe, 0, 0], "impact silhouette at the displaced origin");
    assert_eq!(
        at(&screen, 41, 41),
        [0, 0, 0],
        "undisplaced defender position must be empty (black border above the background)"
    );
    assert_eq!(g.red_sil.len(), 1, "silhouette cache");
    g.m = Some(MapData { w: 1, h: 1, tile_w: 24, tile_h: 24, cols: 1, tiles: vec![0], ..Default::default() });
    assert_eq!(g.acknowledge_present(), PresentOwner::AttackScene);
    assert!(g.load_err.is_empty(), "{}", g.load_err);
}
