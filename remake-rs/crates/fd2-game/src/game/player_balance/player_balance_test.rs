//! `player_balance.go` 的測試。Go 來源：`balance_save_test.go` 中測 A 組編輯器的測試；另補重製端測試。
//! `balanceAuditState`（`balance_save_test.go:17`）隨輸入稽核一起移植。

use super::*;

fn editor_game() -> Game {
    let mut g = Game { camp: Some(campaign::Runner::default()), ..Default::default() };
    g.open_balance_editor();
    for _ in 0..3 {
        g.balance_point((400, 264));
    }
    assert_eq!(g.balance_ui.ack, 3);
    g
}

/// Go：`balance_save_test.go:17` `TestBalanceAuditSelectionDoesNotNormalizeOrChangeState`
#[test]
fn test_balance_audit_selection_does_not_normalize_or_change_state() {
    let mut u = battle::Unit::default();
    u.native_command_mask[0] = 1;
    let mut g = Game {
        party_roster: BTreeMap::from([(0, battle::Unit::default()), (9, u)]),
        rng: Some(battle::GoMathRand::new(1995)),
        ..Default::default()
    };
    g.balance_ui =
        BalanceEditor { open: true, ack: 3, tab: 2, person: -1, command: 99, field: -1, ..Default::default() };
    let before = g.balance_ui.clone();
    let state = g.balance_audit_state();
    assert!(
        state["identity"] == AuditValue::Int(9) && state["command_id"] == AuditValue::Int(0),
        "audit did not describe the wrapped selection: {state:?}"
    );
    assert_eq!(state["person_index"], AuditValue::Int(-1), "索引被歸一了");
    assert_eq!(state["ids"], AuditValue::ints([0, 9]));
    assert!(
        before == g.balance_ui && g.balance.is_none() && g.party_roster[&9].native_command_mask[0] == 1,
        "read-only audit changed editor or party state"
    );
    assert_eq!(
        g.rng.as_mut().unwrap().int63(),
        battle::GoMathRand::new(1995).int63(),
        "read-only audit consumed gameplay RNG"
    );
}

/// 重製端新增，Go 沒有對應：沒有任何角色時 `ids` 寫 `null`（Go nil 切片）、選擇與特技都是 -1。
#[test]
fn balance_audit_state_without_party_reports_nil_ids() {
    let g = Game::default();
    let state = g.balance_audit_state();
    assert_eq!(state["ids"], AuditValue::Null);
    assert_eq!((&state["identity"], &state["command_id"]), (&AuditValue::Int(-1), &AuditValue::Int(-1)));
    assert_eq!(state["values"], AuditValue::ints([0, 0, 0, 0, 0]));
}

/// Go：`balance_save_test.go:35` `TestBalanceWarningRequiresThreeSeparateClicksEveryOpening`
#[test]
fn test_balance_warning_requires_three_separate_clicks_every_opening() {
    let mut g = Game { camp: Some(campaign::Runner::default()), ..Default::default() };
    g.open_balance_editor();
    assert!(g.balance_ui.open && g.balance_ui.ack == 0, "warning missing");
    for i in 1..=3 {
        g.balance_point((400, 264));
        assert_eq!(g.balance_ui.ack, i, "warning skipped a step");
    }
    g.balance_ui = BalanceEditor::default();
    g.open_balance_editor();
    assert_eq!(g.balance_ui.ack, 0, "reopen bypassed warning");
}

/// 敵人強度：套用寫進正式設定，恢復回到原版時清成 `None`（Go `g.balance = nil`）。
#[test]
fn balance_enemy_strength_apply_and_reset() {
    let mut g = editor_game();
    g.balance_point((62 + 3 * 130 + 5, 80));
    assert_eq!((g.balance_ui.tab, g.balance_ui.values[0]), (3, 100));
    g.balance_point((440, 185));
    assert_eq!(g.balance_ui.field, 0);
    let input = TickInput { input_chars: vec!['1', '5', '0'], ..Default::default() };
    assert!(g.update_balance_editor(GameInstant(1), &input, true));
    assert_eq!(g.balance_ui.values[0], 150);
    g.balance_point((500, 330));
    assert_eq!(g.balance.as_ref().map(|b| b.enemy_percent), Some(150), "{}", g.balance_ui.message);
    g.balance_point((100, 330));
    assert!(g.balance.is_none(), "恢復原版後應清成 None");
    assert_eq!(g.balance_ui.values[0], 100);
}

/// 數值受欄位上下限夾住；Shift 一次調 10；Esc 關閉且不套用。
#[test]
fn balance_field_limits_and_escape() {
    let mut g = editor_game();
    g.balance_point((62 + 3 * 130 + 5, 80));
    g.balance_point((440, 185));
    let digits = TickInput { input_chars: vec!['9', '9', '9', '9', '9', '9'], ..Default::default() };
    g.update_balance_editor(GameInstant(1), &digits, true);
    assert_eq!((g.balance_ui.values[0], g.balance_ui.input.as_str()), (500, "99999"));
    let down = TickInput { pressed: [Key::ArrowDown].into(), held: [Key::Shift].into(), ..Default::default() };
    g.update_balance_editor(GameInstant(2), &down, true);
    assert_eq!(g.balance_ui.values[0], 490);
    let escape = TickInput { pressed: [Key::Escape].into(), ..Default::default() };
    g.update_balance_editor(GameInstant(3), &escape, true);
    assert!(!g.balance_ui.open && g.balance.is_none());
}

/// 當前能力：改的是戰場上的單位與名冊兩份，不補滿生命。
#[test]
fn balance_current_stats_write_field_unit_and_roster() {
    let mut unit = battle::Unit::default();
    (unit.max_hp, unit.hp, unit.max_mp, unit.ap, unit.dp, unit.dx) = (30, 20, 10, 8, 6, 5);
    unit.has_native_identity = true;
    let mut g = Game {
        camp: Some(campaign::Runner::default()),
        party_roster: [(3, unit.clone())].into(),
        ..Default::default()
    };
    g.open_balance_editor();
    for _ in 0..3 {
        g.balance_point((400, 264));
    }
    assert_eq!(g.balance_ids(), vec![3]);
    assert_eq!(g.balance_ui.values, [30, 10, 8, 6, 5]);
    g.balance_point((550, 145));
    assert_eq!(g.balance_ui.values[0], 31);
    g.balance_point((500, 330));
    let roster = &g.party_roster[&3];
    assert_eq!((roster.max_hp, roster.hp), (31, 20), "{}", g.balance_ui.message);
    assert!(g.balance.is_none(), "只改能力不產生倍率設定");
}

/// 重製端新增（#315），Go 沒有對應：「敵方施法與道具得經驗」預設關；切換後要按套用才生效，恢復原版回到關。
#[test]
fn balance_enemy_action_experience_toggle() {
    let mut g = editor_game();
    g.balance_point((62 + 3 * 130 + 5, 80));
    assert!(!g.balance_ui.draft.as_ref().unwrap().enemy_action_experience);
    g.balance_point((500, 240));
    assert!(g.balance_ui.draft.as_ref().unwrap().enemy_action_experience);
    assert!(g.balance.is_none(), "還沒套用");
    g.balance_point((500, 330));
    assert_eq!(g.balance.as_ref().map(|b| (b.enemy_action_experience, b.enemy_percent)), Some((true, 100)));
    g.balance_point((100, 330));
    assert!(g.balance.is_none(), "恢復原版後應清成 None");
    assert!(!g.balance_ui.draft.as_ref().unwrap().enemy_action_experience);
}
