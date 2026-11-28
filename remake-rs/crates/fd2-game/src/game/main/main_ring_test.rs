//! Go 來源：`remake/cmd/fd2/native_action_overlay_test.go` 中指令環錨點與位移的四項測試（期望值不改），以及地圖單位
//! 後備畫法的 Rust 補充測試。

use super::*;

/// Go：`native_action_overlay_test.go:39` `TestNativeActionOffsetXYMatchesFinalOpenFrame`
#[test]
fn test_native_action_offset_xy_matches_final_open_frame() {
    let offsets = fdother::action_overlay_frame_offsets(3, false).unwrap();
    let want = [(0, -18), (-24, 2), (24, 2), (0, 22)];
    for (direction, offset) in offsets.into_iter().enumerate() {
        assert_eq!(native_action_offset_xy(offset), want[direction], "direction {direction} offset={offset:#x}");
    }
}

/// Go：`native_action_overlay_test.go:149` `TestNativeActionOverlayAnchorUsesPresentationScale`。
/// Go 的單位不在 `st.Units` 裡；Rust 的單位是索引，放進名單第 0 筆。
#[test]
fn test_native_action_overlay_anchor_uses_presentation_scale() {
    let mut unit = battle::Unit::default();
    (unit.x, unit.y) = (8, 16);
    let mut st = battle::State::default();
    st.units.push(unit);
    st.has_native_map_view_state = true;
    (st.native_map_view_state.cursor_x, st.native_map_view_state.cursor_y) = (8, 16);
    let mut g = Game {
        m: Some(MapData { tile_w: 24, tile_h: 24, ..Default::default() }),
        cam_x: 24.0,
        cam_y: 312.0,
        native_map_assets: Some(Default::default()),
        st: Some(st),
        ring: true,
        ..Default::default()
    };
    assert_eq!(g.action_overlay_anchor(Some(0)), (336.0, 144.0, 2.0), "native anchor");
    g.native_map_assets = None;
    assert_eq!(g.action_overlay_anchor(Some(0)), (168.0, 72.0, 1.0), "normalized anchor");
}

/// Go：`native_action_overlay_test.go:172` `TestSystemActionOverlayFallbackAnchorsToActiveCursor`
#[test]
fn test_system_action_overlay_fallback_anchors_to_active_cursor() {
    let g = Game {
        m: Some(MapData { tile_w: 24, tile_h: 24, ..Default::default() }),
        cur_x: 9,
        cur_y: 7,
        cam_x: 48.0,
        cam_y: 72.0,
        native_system_cursor_overlay: true,
        ..Default::default()
    };
    assert_eq!(g.action_overlay_anchor(None), (168.0, 96.0, 1.0));
}

/// Go：`native_action_overlay_test.go:187` `TestActionOverlayAnchorIsChapterIndependent`
#[test]
fn test_action_overlay_anchor_is_chapter_independent() {
    for (name, cursor_x, cursor_y, camera_x, camera_y, want_x, want_y) in [
        ("early-map0", 8, 17, 1, 13, 336.0, 192.0),
        ("middle-map25", 14, 54, 9, 49, 240.0, 240.0),
        ("late-map28", 21, 20, 16, 16, 240.0, 192.0),
    ] {
        let mut st = battle::State::default();
        (st.w, st.h, st.has_native_map_view_state) = (80, 80, true);
        st.native_map_view_state = battle::NativeMapViewState {
            camera_x,
            camera_y,
            cursor_x,
            cursor_y,
            visible_cursor_x: cursor_x - camera_x,
            visible_cursor_y: cursor_y - camera_y,
        };
        let g = Game {
            m: Some(MapData { w: 80, h: 80, tile_w: 24, tile_h: 24, ..Default::default() }),
            cam_x: (camera_x * 24) as f64,
            cam_y: (camera_y * 24) as f64,
            native_map_assets: Some(Default::default()),
            st: Some(st),
            ring: true,
            native_system_cursor_overlay: true,
            ..Default::default()
        };
        assert_eq!(g.action_overlay_anchor(None), (want_x, want_y, 2.0), "{name}");
    }
}

/// Rust 補充：沒有 sprite 時的單位後備色塊（Go `drawUnit`／`campColor`）與重製端後備指令環（Go `drawRing` 後半）。
#[test]
fn test_unit_fallback_block_and_fallback_ring() {
    let mut unit = battle::Unit::default();
    (unit.camp, unit.hp, unit.max_hp, unit.on_field) = (battle::ENEMY, 5, 10, true);
    let mut screen = Picture::new_image(48, 48);
    draw_unit(&mut screen, 0.0, 0.0, 24.0, 24.0, camp_color(unit.camp), &unit);
    let px = |s: &Picture, x: i64, y: i64| s.read_pixels()[((y * 48 + x) * 4) as usize..][..3].to_vec();
    assert_eq!(px(&screen, 10, 10), [0xe0, 0x40, 0x40], "enemy block colour");
    assert_eq!(px(&screen, 3, 0), [0x30, 0xff, 0x30], "HP bar above the block");
    assert_eq!(px(&screen, 13, 0), [0, 0, 0], "HP bar stops at half width");
    assert_eq!(camp_color(battle::OWN), ColorRgba { r: 0x40, g: 0x80, b: 0xff, a: 0xff });
    assert_eq!(camp_color(battle::ALLY), ColorRgba { r: 0x40, g: 0xc0, b: 0x40, a: 0xff });

    let mut icon = Picture::new_image(28, 26);
    icon.fill(ColorRgba { r: 0x10, g: 0x20, b: 0x30, a: 0xff });
    let icon = Some(Arc::new(icon));
    let mut st = battle::State::default();
    (unit.camp, unit.x, unit.y) = (battle::OWN, 5, 5);
    st.units.push(unit);
    let mut g = Game {
        m: Some(MapData { w: 20, h: 20, tile_w: 24, tile_h: 24, ..Default::default() }),
        st: Some(st),
        sel: Some(0),
        ring: true,
        ring_icons: [icon.clone(), icon.clone(), icon.clone(), icon],
        ring_sel: 2,
        // 展開中：`mark_action_overlay_drawn` 只在開合期間承認呈現。
        action_overlay_phase: String::from(ACTION_OVERLAY_OPENING),
        ..Default::default()
    };
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_ring(&mut screen);
    let at = |s: &Picture, x: i64, y: i64| s.read_pixels()[((y * LOGICAL_W + x) * 4) as usize..][..3].to_vec();
    // 上方圖示：(120+12−28, 120−52−6) = (104, 62)；右方選中圖示外圍有橘黃框。
    assert_eq!(at(&screen, 110, 70), [0x10, 0x20, 0x30], "up icon");
    // 右方圖示左側 3 像素寬的選中框在 x=147..149。
    assert_eq!(at(&screen, 150 - 2, 106), [0xff, 0xa8, 0x20], "selected right icon border");
    assert!(g.action_overlay_drawn, "fallback ring must acknowledge the present");
}
