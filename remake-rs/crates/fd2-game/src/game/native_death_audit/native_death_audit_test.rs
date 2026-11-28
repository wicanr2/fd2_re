//! `native_death_audit.go` 的測試。Go 來源：`native_death_audit_test.go`；另補重製端測試。
//! HD 部分（`unit_death_viewport`、`unit_death_layers`、`presentedHD` 為真的分支）沒有對應狀態，屬 R6。

use super::*;

fn phase_of(g: &Game) -> AuditValue {
    let mut result = AuditRow::new();
    g.record_native_death_audit_state(&mut result);
    result["unit_death_phase"].clone()
}

/// Go：`native_death_audit_test.go:9` `TestNativeDeathAuditUsesDrawWitnessInsteadOfNextOwnerFrame`
///
/// Go 的 HD 斷言（`unit_death_viewport`、`unit_death_layers`）不移植；這裡改驗 Rust 不寫這兩個欄位。
#[test]
fn test_native_death_audit_uses_draw_witness_instead_of_next_owner_frame() {
    let job = NativeCh28PostPresentJob {
        frame: 19,
        presented_frame: 15,
        presented_hd: true,
        drawn: false,
        ..Default::default()
    };
    let mut g = Game { native_ch28_post_present: Some(job), ..Default::default() };
    let mut result = AuditRow::new();
    g.record_native_death_audit_state(&mut result);
    let job = g.native_ch28_post_present.as_ref().unwrap();
    assert!(
        result["unit_death_phase"] == AuditValue::from("overlay_a")
            && result["unit_death_frame"] == AuditValue::Int(19)
            && result["unit_death_presented_frame"] == AuditValue::Int(15)
            && (job.frame, job.presented_frame, job.presented_hd, job.drawn) == (19, 15, true, false),
        "audit guessed the presented phase from the next owner frame or changed its owner: {result:?}"
    );
    assert!(!result.contains_key("unit_death_viewport") && !result.contains_key("unit_death_layers"), "HD 欄位不寫");
    g.native_ch28_post_present.as_mut().unwrap().presented_hd = false;
    let mut result = AuditRow::new();
    g.record_native_death_audit_state(&mut result);
    assert!(!result.contains_key("unit_death_layers"), "faithful frame reported stale HD sources");
    g.native_ch28_post_present.as_mut().unwrap().presented_frame = -1;
    assert_eq!(phase_of(&g), AuditValue::from("pending"), "unpresented owner claimed a Draw");
    g.native_ch28_post_present = None;
    let mut result = AuditRow::new();
    g.record_native_death_audit_state(&mut result);
    assert!(
        result.get("unit_death_scene") == Some(&AuditValue::Bool(false)) && result.len() == 1,
        "inactive owner retained witness fields: {result:?}"
    );
}

/// 重製端新增，Go 沒有對應：`presentedFrame` 的階段分界（0..13 pose、13..19 overlay_a、19..25 overlay_b、
/// 25 steady，其餘 pending），以及有 owner 時寫出的全部非 HD 欄位。
#[test]
fn native_death_audit_phase_boundaries_and_fields() {
    let mut g = Game {
        native_ch28_post_present: Some(NativeCh28PostPresentJob {
            kind: "action".into(),
            frame: 7,
            drawn: true,
            ..Default::default()
        }),
        ..Default::default()
    };
    for (frame, want) in [
        (-1, "pending"),
        (0, "pose"),
        (12, "pose"),
        (13, "overlay_a"),
        (18, "overlay_a"),
        (19, "overlay_b"),
        (24, "overlay_b"),
        (25, "steady"),
        (26, "pending"),
    ] {
        g.native_ch28_post_present.as_mut().unwrap().presented_frame = frame;
        assert_eq!(phase_of(&g), AuditValue::from(want), "presented_frame={frame}");
    }
    let mut result = AuditRow::new();
    g.record_native_death_audit_state(&mut result);
    let keys: Vec<&str> = result.keys().copied().collect();
    assert_eq!(
        keys,
        [
            "unit_death_drawn",
            "unit_death_frame",
            "unit_death_kind",
            "unit_death_owner",
            "unit_death_phase",
            "unit_death_presented_frame",
            "unit_death_scene"
        ]
    );
    assert_eq!(result["unit_death_kind"], AuditValue::from("action"));
    assert_eq!(result["unit_death_drawn"], AuditValue::Bool(true));
}
