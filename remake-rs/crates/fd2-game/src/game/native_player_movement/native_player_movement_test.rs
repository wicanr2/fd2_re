//! R8 新增，沒有 Go 對應：物理攻擊選目標取消時 0x18FA4 的游標回位。

use super::*;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;

/// 13×8 地圖、鏡頭不動。攻擊者在 (5,6)，選攻擊時游標也在 (5,6)；選目標時游標移到 (2,4)。
fn attack_cancel_game(range_mode: i64) -> Game {
    let (assets, field, mut state) = complete_native_map_frame_fixture();
    {
        let actor = &mut state.units[0];
        assert!(actor.set_map_placement(5, 6, 0));
        (actor.camp, actor.on_field) = (battle::OWN, true);
    }
    let view = |x: i64, y: i64| battle::NativeMapViewState {
        cursor_x: x,
        cursor_y: y,
        visible_cursor_x: x,
        visible_cursor_y: y,
        ..Default::default()
    };
    state.materialize_native_map_view_state(view(5, 6)).expect("view state");
    assert!(state.materialize_native_map_hud_state(1, 1, 1));
    assert!(state.materialize_native_map_range_mode(range_mode));
    let mut g = Game {
        native_map_assets: Some(assets),
        m: Some(field),
        st: Some(state),
        sel: Some(0),
        moved: true,
        virtual_now: VIRTUAL_CLOCK_ORIGIN,
        ..Default::default()
    };
    g.sync_native_map_view();
    g.begin_player_attack_targeting();
    assert_eq!(g.native_attack_saved_cursor, Some((0, battle::Cell { x: 5, y: 6 })), "0x18F2F 存游標");
    g.st.as_mut().unwrap().materialize_native_map_view_state(view(2, 4)).expect("targeting cursor");
    g.sync_native_map_view();
    g
}

fn cursor(g: &Game) -> (i64, i64) {
    let view = g.st.as_ref().unwrap().native_map_view_state;
    (view.cursor_x, view.cursor_y)
}

/// [0x51A83]=1：0x12CEA 先 X 後 Y 一步一格，每一步之後（含最後一步）等滿一個 BIOS tick，走完才重開指令環。
#[test]
fn attack_cancel_walks_cursor_back_one_tick_per_step() {
    let mut g = attack_cancel_game(1);
    assert!(g.return_player_attack_target_to_ring());
    assert!(g.native_attack_cancel_return.is_some() && !g.ring, "回位走完前不開環");
    let start = GameInstant(1_000_000_000);
    let tick = NATIVE_BIOS_TICK_PERIOD;
    let path = [(3, 4), (4, 4), (5, 4), (5, 5), (5, 6)];
    let mut now = start;
    for (index, want) in path.iter().enumerate() {
        g.step_native_attack_cancel_return(now);
        assert_eq!(cursor(&g), *want, "第 {index} 步");
        assert_eq!((g.cur_x, g.cur_y), *want, "第 {index} 步同步游標");
        assert!(g.native_attack_cancel_return.is_some() && !g.ring, "第 {index} 步之後還在等 tick");
        g.step_native_attack_cancel_return(now + GoDuration(tick.0 - 1));
        assert_eq!(cursor(&g), *want, "第 {index} 步未滿一個 tick 不能走");
        now = now + tick;
    }
    g.step_native_attack_cancel_return(now);
    assert!(g.native_attack_cancel_return.is_none() && g.ring, "最後一個 tick 等完才開環");
    assert_eq!(cursor(&g), (5, 6));
}

/// [0x51A83]=0：0x12CEA 不等待，同一次 update 走完並開環。
#[test]
fn attack_cancel_without_wait_finishes_in_one_update() {
    let mut g = attack_cancel_game(0);
    assert!(g.return_player_attack_target_to_ring());
    g.step_native_attack_cancel_return(GameInstant(1_000_000_000));
    assert!(g.native_attack_cancel_return.is_none() && g.ring);
    assert_eq!(cursor(&g), (5, 6));
}
