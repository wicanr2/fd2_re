//! `native_death_audit.go` 的測試。Go 來源：`native_death_audit_test.go`；另補重製端測試（`unit_death_presented_hd`、
//! `unit_death_targets` 在忠實模式也寫）。

use super::*;

fn phase_of(g: &Game) -> AuditValue {
    let mut result = AuditRow::new();
    g.record_native_death_audit_state(&mut result);
    result["unit_death_phase"].clone()
}

/// Go：`native_death_audit_test.go:9` `TestNativeDeathAuditUsesDrawWitnessInsteadOfNextOwnerFrame`
#[test]
fn test_native_death_audit_uses_draw_witness_instead_of_next_owner_frame() {
    let job = NativeCh28PostPresentJob {
        frame: 19,
        presented_frame: 15,
        presented_hd: true,
        drawn: false,
        ..Default::default()
    };
    let overlay = ModernHDMapOverlayDraw { entry: 70, rect: rect(300, 400, 546, 640), ..Default::default() };
    let presented =
        ModernHDMapFrame { viewport: rect(0, 0, 1872, 1152), overlays: vec![overlay], ..Default::default() };
    let mut g =
        Game { native_ch28_post_present: Some(job), modern_hd_map_presented: Some(presented), ..Default::default() };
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
    assert_eq!(result["unit_death_viewport"], AuditValue::ints([0, 0, 1872, 1152]));
    assert_eq!(
        result["unit_death_layers"],
        AuditValue::Array(vec![AuditValue::Struct(vec![
            ("entry", 70.into()),
            ("rect", AuditValue::ints([300, 400, 546, 640]))
        ])])
    );
    assert_eq!(result["unit_death_presented_hd"], AuditValue::Bool(true));
    g.native_ch28_post_present.as_mut().unwrap().presented_hd = false;
    let mut result = AuditRow::new();
    g.record_native_death_audit_state(&mut result);
    assert!(!result.contains_key("unit_death_layers"), "faithful frame reported stale HD sources");
    assert!(!result.contains_key("unit_death_viewport"), "faithful frame reported a stale viewport");
    assert_eq!(result["unit_death_presented_hd"], AuditValue::Bool(false), "忠實模式也寫 presented_hd");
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
            "unit_death_presented_hd",
            "unit_death_scene",
            "unit_death_targets"
        ]
    );
    assert_eq!(result["unit_death_kind"], AuditValue::from("action"));
    assert_eq!(result["unit_death_drawn"], AuditValue::Bool(true));
    assert_eq!(result["unit_death_presented_hd"], AuditValue::Bool(false));
    assert_eq!(result["unit_death_targets"], AuditValue::Null, "沒有目標時 Go 的 nil 切片寫 null");
}

/// `unit_death_targets` 是 Go `[]battle.NativeCh28PostOverlayTarget`（沒有 json 標籤）：鍵 `Slot`、`Origin` 依宣告順序，
/// 在忠實模式（`presentedHD` 為假）也寫。
#[test]
fn native_death_audit_writes_targets_in_faithful_mode() {
    let targets = vec![
        battle::NativeCh28PostOverlayTarget { slot: 2, origin: 7 },
        battle::NativeCh28PostOverlayTarget { slot: 5, origin: 11 },
    ];
    let g = Game {
        native_ch28_post_present: Some(NativeCh28PostPresentJob {
            hd_targets: targets,
            presented_frame: -1,
            ..Default::default()
        }),
        ..Default::default()
    };
    let mut result = AuditRow::new();
    g.record_native_death_audit_state(&mut result);
    let mut line = String::new();
    assert!(result["unit_death_targets"].write_json(&mut line));
    assert_eq!(line, r#"[{"Slot":2,"Origin":7},{"Slot":5,"Origin":11}]"#);
    assert!(!result.contains_key("unit_death_viewport"));
}
