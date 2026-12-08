//! 移植自 `remake/internal/battle/native_attack_target_test.go`。

use super::*;

fn enemy_at(x: i64) -> Unit {
    Unit { camp: ENEMY, x, y: 0, hp: 10, max_hp: 10, on_field: true, ..Default::default() }
}

/// Go：`TestNativeAttackCandidatesAppliesInnerRadiusMarker`
#[test]
fn native_attack_candidates_applies_inner_radius_marker() {
    let units = vec![enemy_at(0), enemy_at(1), enemy_at(2)];
    let got = native_attack_candidates(5, 1, Cell { x: 0, y: 0 }, 3, 2, 0, &[0; 5], &units);
    assert!(matches!(&got, Ok(t) if t.len() == 1 && t[0] == 2), "inner-radius candidates={got:?}, want only slot2");
}

/// Go：`TestNativeAttackCandidatesCrossSkipsInnerRadius`
#[test]
fn native_attack_candidates_cross_skips_inner_radius() {
    let units = vec![enemy_at(0), enemy_at(1)];
    let got = native_attack_candidates(3, 1, Cell { x: 0, y: 0 }, 0x11, 99, 0, &[0; 3], &units);
    assert!(matches!(&got, Ok(t) if t.len() == 2), "cross candidates={got:?}, want both cells");
}

/// Go：`TestNativeAttackCandidatesRejectsNegativeInnerRadius`
#[test]
fn native_attack_candidates_rejects_negative_inner_radius() {
    assert!(
        native_attack_candidates(1, 1, Cell::default(), 1, -1, 0, &[0], &[]).is_err(),
        "negative inner radius unexpectedly accepted"
    );
}

/// R8 新增：`0x14940..0x149EB` 依記錄順序取欄位不是 0xFF、+5 bit0 為 0、+6 符合代碼的單位。
#[test]
fn native_field_target_candidates_follow_record_order_and_field() {
    let mut units = vec![enemy_at(3), enemy_at(1), enemy_at(2), enemy_at(4)];
    units.push(Unit { camp: OWN, x: 0, y: 0, hp: 10, max_hp: 10, on_field: true, ..Default::default() });
    units[2].on_field = false;
    let field = [0xff, 1, 0, 0, 0xff];
    let got = native_field_target_candidates(5, 1, &field, 0, &units).unwrap();
    assert_eq!(got, vec![0, 1], "record order, skip dead/off-field slot2 and 0xFF cell of slot3");
    let field = [0, 0xff, 0xff, 0xff, 0xff];
    assert_eq!(native_field_target_candidates(5, 1, &field, 3, &units).unwrap(), vec![4], "code 3 is own");
    assert!(native_field_target_candidates(5, 1, &field[..4], 0, &units).is_err(), "short field");
}
