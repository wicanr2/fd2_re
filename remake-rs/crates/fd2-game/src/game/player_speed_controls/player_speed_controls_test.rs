//! `player_speed_controls.go` 與 `player_battle_speed.go` 的選單操作。Go 的選單測試走 `modernHDPresentation`（R6 外殼），
//! 這裡以同樣的座標補重製端測試。

use super::*;

fn game() -> Game {
    Game { camp: Some(campaign::Runner::default()), player_speed: 1, ..Default::default() }
}

fn click(x: i64, y: i64) -> TickInput {
    TickInput { cursor: (x, y), mouse_left_just_pressed: true, ..Default::default() }
}

/// 戰鬥動畫速度只在戰鬥演出中生效；選「跟隨」回到遊戲速度。
#[test]
fn speed_menu_sets_general_and_battle_speed() {
    if f_child_env(module_path!(), "speed_menu_sets_general_and_battle_speed", |dir| {
        vec![("XDG_DATA_HOME", dir.into())]
    })
    .is_none()
    {
        return;
    }
    let mut g = game();
    g.speed_menu_open = true;
    assert!(g.update_speed_menu(&click(440, 60), true));
    assert_eq!(g.player_speed, 2);
    assert!(g.update_speed_menu(&click(590, 90), true));
    assert_eq!(g.player_battle_speed, 4);
    assert_eq!(g.effective_player_speed(), 2, "沒有戰鬥演出時用遊戲速度");
    g.atk = Some(AtkAnim::default());
    assert_eq!(g.effective_player_speed(), 4);
    assert_eq!(load_settings().battle_animation_speed, 4);
    assert!(g.update_speed_menu(&click(380, 90), true));
    assert_eq!(g.effective_player_speed(), 2, "跟隨遊戲速度");
    assert!(g.update_speed_menu(&click(400, 150), true));
    assert!(!g.speed_menu_open);
}

/// 點選單外收合並吃掉這一幀；點在工具列那一列交還工具列；Esc 收合。
#[test]
fn speed_menu_outside_toolbar_and_escape() {
    let mut g = game();
    g.speed_menu_open = true;
    assert!(g.update_speed_menu(&click(100, 300), true));
    assert!(!g.speed_menu_open);
    g.speed_menu_open = true;
    assert!(!g.update_speed_menu(&click(100, 10), true));
    assert!(!g.speed_menu_open);
    g.speed_menu_open = true;
    assert!(g.update_speed_menu(&TickInput { pressed: [Key::Escape].into(), ..Default::default() }, true));
    assert!(!g.speed_menu_open);
}
