//! Go 來源：`remake/cmd/fd2/native_item_panel_ui_test.go` 的傳送物品測試、`native_command23_presentation_test.go`，
//! 以及兩者共用的 `native_unit_present_test.go` 測具。
//!
//! 測具全用合成素材（Go `completeNativeMapFrameFixture`），只讀受版控的 `remake/assets` 資料表。

use super::*;
use crate::game::native_map_frame_input::native_map_frame_input_test::complete_native_map_frame_fixture;
use crate::test_support;

/// 子行程裡跑，設 `FD2_MUTE=1`（Go `t.Setenv("FD2_MUTE", "1")`）。
macro_rules! child {
    ($name:literal) => {
        if f_child_env(module_path!(), $name, |_| vec![("FD2_MUTE", "1".into())]).is_none() {
            return;
        }
    };
}

/// 20×15 合成地圖，三個單位：(0,0)、(5,5)、(6,5)。
///
/// Go：`native_unit_present_test.go:13` `completeNativeUnitPresentGame`
fn complete_native_unit_present_game() -> Game {
    let (mut assets, mut field, mut state) = complete_native_map_frame_fixture();
    (field.w, field.h) = (20, 15);
    field.tiles = vec![0; 20 * 15];
    field.native_tile_blit_modes = vec![0xff; 20 * 15];
    (state.w, state.h) = (field.w, field.h);
    state.native_tile_blit_modes = field.native_tile_blit_modes.clone();
    state
        .materialize_native_map_view_state(battle::NativeMapViewState {
            camera_x: 4,
            camera_y: 3,
            cursor_x: 10,
            cursor_y: 7,
            visible_cursor_x: 6,
            visible_cursor_y: 4,
        })
        .expect("view state");
    for i in 0..2 {
        let mut clone = state.units[0].clone();
        (clone.map_selector_slot, clone.has_map_selector_slot) = (0, false);
        (clone.native_map_presentation, clone.has_native_map_presentation) = (Default::default(), false);
        (clone.x, clone.y) = (5 + i, 5);
        state.append_native_map_selector_batch(vec![clone]).expect("selector batch");
    }
    for (table, lut) in assets.luts.iter_mut().enumerate() {
        for (value, entry) in lut.iter_mut().enumerate() {
            *entry = ((value + table + 1) & 0xff) as u8;
        }
    }
    let mut g = Game {
        native_map_assets: Some(assets),
        m: Some(field),
        st: Some(state),
        cam_x: 4.0 * 24.0,
        cam_y: 3.0 * 24.0,
        // Go 測具沒給時鐘時走 `time.Now`；Rust 的地圖時鐘要有虛擬時間來源。
        shot_path: String::from("relocation-test"),
        virtual_now: VIRTUAL_CLOCK_ORIGIN,
        ..Default::default()
    };
    g.locale_id = String::from("zh-Hant");
    g.locale_catalog = load_official_locale("zh-Hant").expect("locale");
    g.locale_content = load_official_locale_content("zh-Hant").expect("content");
    g.locale_entities = load_official_locale_entities("zh-Hant").expect("entities");
    g.compose_native_map_frame().expect("compose");
    g
}

/// Go：`native_unit_present_test.go:69` `stepNativeUnitPresentNow`
fn step_native_unit_present_now(g: &mut Game) {
    let j = g.native_unit_present.as_mut().unwrap();
    (j.drawn, j.wait) = (true, 0);
    g.step_native_unit_present();
}

fn unit(g: &Game, index: UnitIdx) -> &battle::Unit {
    &g.st.as_ref().unwrap().units[index]
}

fn unit_mut(g: &mut Game, index: UnitIdx) -> &mut battle::Unit {
    &mut g.st.as_mut().unwrap().units[index]
}

fn view_cursor(g: &Game) -> (i64, i64) {
    let view = g.st.as_ref().unwrap().native_map_view_state;
    (view.cursor_x, view.cursor_y)
}

/// 推進傳送的消失與出現兩段，回傳「看過目標在 0xFF」與每一步之後的游標與目標座標。
fn run_relocation_present(
    g: &mut Game,
    target: UnitIdx,
    mut screen: Option<&mut Picture>,
) -> (bool, Vec<((i64, i64), (i64, i64))>) {
    let (mut saw_off_map, mut cursors) = (false, Vec::new());
    for _ in 0..120 {
        if g.native_unit_present.is_none() {
            break;
        }
        if let Some(screen) = screen.as_deref_mut() {
            g.draw_native_unit_present(Some(screen));
        }
        step_native_unit_present_now(g);
        let t = unit(g, target);
        saw_off_map |= t.x == 0xff && t.y == 0xff;
        cursors.push((view_cursor(g), (t.x, t.y)));
    }
    (saw_off_map, cursors)
}

/// 0x2219D 與 0x2221B：目標還在原地時游標停在目標上；目標寫成 0xFF 之後，出現段建立時游標已在目的地。
fn assert_relocation_cursors(cursors: &[((i64, i64), (i64, i64))], target: (i64, i64), destination: (i64, i64)) {
    let first_off = cursors.iter().position(|&(_, t)| t == (0xff, 0xff)).expect("target never left the map");
    assert!(
        cursors[..first_off].iter().all(|&(c, _)| c == target),
        "disappear frames left the target focus: {cursors:?}"
    );
    let appear = cursors.iter().position(|&(c, _)| c == destination).expect("destination focus never happened");
    assert!(appear > first_off, "destination focus came before the disappear mutation: {cursors:?}");
    assert!(
        cursors[appear..].iter().all(|&(c, _)| c == destination),
        "appear frames left the destination: {cursors:?}"
    );
}

fn flash_table() -> Option<battle::NativeCommandPaletteFlashTable> {
    let path = test_support::remake_asset("data/native_command_palette_flash.json")?;
    Some(battle::load_native_command_palette_flash_table(&path).expect("flash"))
}

/// 兩名我方：施放者 (0,0)、目標 (1,0)；地形碼全為 2。
///
/// Go：`native_command23_presentation_test.go:10` `nativeCommand23TestGame`
fn command23_test_game() -> Option<(Game, UnitIdx, UnitIdx)> {
    let spells = test_support::remake_asset("spells.json")?;
    let flash = flash_table()?;
    let mut g = complete_native_unit_present_game();
    let st = g.st.as_mut().unwrap();
    st.units.truncate(2);
    for (i, unit) in st.units.iter_mut().enumerate() {
        (unit.camp, unit.on_field) = (battle::OWN, true);
        (unit.native_identity, unit.has_native_identity) = (7 + i as i64, true);
        (unit.native_record_class, unit.has_native_record_class) = (1, true);
        (unit.native_record_race, unit.has_native_record_race) = (1, true);
        (unit.native_record_byte5, unit.has_native_record_byte5) = (0, true);
        (unit.native_record_byte6, unit.has_native_record_byte6) = (0, true);
        unit.inventory_slots = vec![255; 8].into();
        unit.native_inventory_flags = vec![128; 8].into();
        assert!(unit.set_native_map_coordinates_raw(i as i64, 0), "raw map coordinates unavailable");
    }
    (st.units[0].mp, st.units[0].max_mp) = (30, 40);
    st.native_command_book = battle::load_native_command_records(&spells).expect("spells");
    g.native_command_book = st.native_command_book.clone();
    g.native_command_palette_flash = Some(flash);
    let st = g.st.as_mut().unwrap();
    st.native_composition_event_bytes = vec![0; (st.w * st.h) as usize];
    st.native_terrain_move_codes = vec![2; (st.w * st.h) as usize];
    st.materialize_native_map_view_state(battle::NativeMapViewState::default()).expect("view state");
    g.native_map_dac = g.native_map_assets.as_ref().unwrap().palette_dac.clone();
    (g.sel, g.moved, g.cur_x, g.cur_y) = (Some(0), true, 0, 0);
    (g.cam_x, g.cam_y) = (0.0, 0.0);
    g.compose_native_map_frame().expect("compose");
    Some((g, 0, 1))
}

/// Go：`native_command23_presentation_test.go:56` `TestNativeCommand23FormalConfirmCancelAndFullPresentation`
#[test]
fn test_native_command23_formal_confirm_cancel_and_full_presentation() {
    child!("test_native_command23_formal_confirm_cancel_and_full_presentation");
    let Some((mut g, actor, target)) = command23_test_game() else { return };
    g.begin_native_command_target_selection(23).unwrap();
    // #340：0x115B6 開頭的第一候選聚焦在收鍵前走完，游標停在隊友；玩家把游標移回施法者才確認。
    finish_cursor_walk(&mut g);
    assert_eq!((g.cur_x, g.cur_y), (unit(&g, target).x, unit(&g, target).y), "0x115B6 focused buf[0]");
    assert!(g.position_screenshot_cursor(unit(&g, actor).x, unit(&g, actor).y), "cursor back to the caster");
    g.confirm();
    assert!(!g.native_item_relocating && unit(&g, actor).mp == 30, "spell23 accepted its caster despite inner radius1");
    (g.cur_x, g.cur_y) = (unit(&g, target).x, unit(&g, target).y);
    g.confirm();
    assert!(
        g.native_command23_relocating
            && g.native_item_relocating
            && !g.native_command0_targeting
            && unit(&g, actor).mp == 30,
        "spell23 did not enter its independent destination stage: {}",
        g.msg
    );
    // Rust 補充：0x1D188 的 [0x51A83]=record[+4]+2 留到目的地選擇器；0x1D221 的 0x4DBFC 清欄位。
    let st = g.st.as_ref().unwrap();
    assert_eq!(st.native_map_range_mode, 2, "0x1D188 selector");
    assert!(st.native_tile_blit_modes.iter().all(|&b| b == 0xff), "0x1D221 0x4DBFC");
    assert!(
        g.cancel_native_item_target_modal() && g.native_command_open && !g.item_open && !g.native_command23_relocating,
        "spell23 destination cancel did not return to command grid"
    );
    // Rust 補充：0x1D3C9 取消時聚焦回施法者，游標離開目標；Go 版沒有聚焦，原測試在這裡直接重新確認。
    assert_eq!((g.cur_x, g.cur_y), (unit(&g, actor).x, unit(&g, actor).y), "0x1D3C9 focus");
    g.begin_native_command_target_selection(23).unwrap();
    // #340：0x115B6 開頭的第一候選聚焦在收鍵前走完。
    finish_cursor_walk(&mut g);
    (g.cur_x, g.cur_y) = (unit(&g, target).x, unit(&g, target).y);
    g.confirm();
    (g.cur_x, g.cur_y) = (unit(&g, actor).x, unit(&g, actor).y);
    g.confirm();
    assert!(
        g.native_modifier_presentation.is_none() && unit(&g, target).x == 1 && unit(&g, actor).mp == 30,
        "spell23 accepted occupied destination"
    );
    (g.cur_x, g.cur_y) = (8, 7);
    g.confirm();
    assert!(
        g.native_modifier_presentation.is_some() && unit(&g, target).x == 1 && unit(&g, actor).mp == 30,
        "spell23 did not preflight complete palette/disappear/appear chain: {}",
        g.msg
    );
    // Rust 補充：0x1D270 聚焦施法者，0x1D3F3 寫 [0x51A83]=0，調色盤前奏的畫面是聚焦施法者後的戰場。
    assert!(
        view_cursor(&g) == (0, 0) && g.st.as_ref().unwrap().native_map_range_mode == 0,
        "spell23 destination confirm did not focus the caster before the palette"
    );
    let mut screen = Picture::new_image(640, 400);
    for _ in 0..20 {
        if g.native_modifier_presentation.is_none() {
            break;
        }
        g.present_native_command_modifier(Some(&mut screen));
        g.step_native_command_modifier_presentation();
    }
    // 0x2219D：[0x51A83]=0，聚焦目標不等待，消失段建在目標聚焦之後。
    assert!(
        g.native_unit_present.is_some() && view_cursor(&g) == (1, 0),
        "spell23 disappear was not built after the target focus"
    );
    let (saw_off_map, cursors) = run_relocation_present(&mut g, target, Some(&mut screen));
    assert_relocation_cursors(&cursors, (1, 0), (8, 7));
    let stages = cursors.len();
    let (a, t) = (unit(&g, actor), unit(&g, target));
    assert!(
        g.native_modifier_presentation.is_none()
            && g.native_unit_present.is_none()
            && stages == 96
            && saw_off_map
            && (t.x, t.y) == (8, 7)
            && a.mp == 10
            && a.acted
            && !g.native_command23_relocating
            && !g.native_item_relocating
            && g.sel.is_none()
            && g.load_err.is_empty(),
        "spell23 incomplete: stages{stages} offmap{saw_off_map} MP{} acted{} target({},{}) error{}",
        a.mp,
        a.acted,
        t.x,
        t.y,
        g.load_err
    );
}

/// 指令 23 第一段確認直接進目的地選擇器（0x1D229..0x1D238），不經 0x1D3F3／0x1D3FF，不評估 HUD anchor。
/// 施放者 (0,6)、目標 (1,6)：可見游標 y>5、x<3，評估就會把 anchor 改成 0xF2。
/// Rust 新增，Go 沒有對應。
#[test]
fn command23_first_stage_confirm_does_not_redraw_hud() {
    let Some((mut g, _, target)) = command23_test_game() else { return };
    let view = |x: i64, y: i64| battle::NativeMapViewState {
        cursor_x: x,
        cursor_y: y,
        visible_cursor_x: x,
        visible_cursor_y: y,
        ..Default::default()
    };
    {
        let st = g.st.as_mut().unwrap();
        for (i, unit) in st.units.iter_mut().enumerate() {
            assert!(unit.set_native_map_coordinates_raw(i as i64, 6), "raw map coordinates unavailable");
        }
        st.materialize_native_map_view_state(view(0, 6)).expect("view state");
        assert!(st.materialize_native_map_hud_state(1, 1, 1));
    }
    g.sync_native_map_view();
    g.compose_native_map_frame().expect("compose");
    g.begin_native_command_target_selection(23).unwrap();
    // #340：0x115B6 開頭的第一候選聚焦在收鍵前走完。
    finish_cursor_walk(&mut g);
    let (x, y) = (unit(&g, target).x, unit(&g, target).y);
    g.st.as_mut().unwrap().materialize_native_map_view_state(view(x, y)).expect("target cursor");
    // 聚焦途中的 0x12CEA 已評估過 HUD；重設成 anchor 1，只檢查確認這一步。
    assert!(g.st.as_mut().unwrap().materialize_native_map_hud_state(1, 1, 1));
    g.sync_native_map_view();
    g.confirm();
    assert!(g.native_command23_relocating, "spell23 did not enter its destination stage: {}", g.msg);
    assert_eq!(g.st.as_ref().unwrap().native_map_hud_state.anchor_x, 1, "0x1D3FF ran at the first-stage confirm");
    // 對照：同一個可見游標若評估，anchor 會變成 0xF2。
    g.redraw_native_map_hud();
    assert_eq!(g.st.as_ref().unwrap().native_map_hud_state.anchor_x, 0xf2);
}

/// Go：`native_command23_presentation_test.go:107` `TestNativeCommand23InsufficientMPOrMissingArtIsAtomic`
#[test]
fn test_native_command23_insufficient_mp_or_missing_art_is_atomic() {
    for missing in [false, true] {
        let Some((mut g, actor, target)) = command23_test_game() else { return };
        g.begin_native_command_target_selection(23).unwrap();
        // #340：0x115B6 開頭的第一候選聚焦在收鍵前走完。
        finish_cursor_walk(&mut g);
        (g.cur_x, g.cur_y) = (unit(&g, target).x, unit(&g, target).y);
        g.confirm();
        if missing {
            g.native_map_assets.as_mut().unwrap().fdother6[0x72].pixels = Vec::new();
        } else {
            unit_mut(&mut g, actor).mp = 19;
        }
        let before_mp = unit(&g, actor).mp;
        (g.cur_x, g.cur_y) = (8, 7);
        g.confirm();
        let (a, t) = (unit(&g, actor), unit(&g, target));
        assert!(
            g.native_modifier_presentation.is_none()
                && g.native_unit_present.is_none()
                && a.mp == before_mp
                && !a.acted
                && (t.x, t.y) == (1, 0)
                && g.native_command23_relocating,
            "rejected spell23 changed transaction state (missing={missing}): {}",
            g.msg
        );
    }
}

/// Go：`native_item_panel_ui_test.go:443` `TestNativeRelocationUsesSeparateDestinationCursorAndMode6Legality`
#[test]
fn test_native_relocation_uses_separate_destination_cursor_and_mode6_legality() {
    child!("test_native_relocation_uses_separate_destination_cursor_and_mode6_legality");
    let (Some(flash), Some(rows)) = (flash_table(), test_support::remake_asset("data/native_item_effect_rows.json"))
    else {
        return;
    };
    let mut g = complete_native_unit_present_game();
    let (actor, target) = (0, 1);
    let a = unit_mut(&mut g, actor);
    (a.x, a.y, a.on_field, a.camp) = (0, 0, true, battle::OWN);
    (a.native_identity, a.has_native_identity) = (24, true);
    (a.native_record_byte5, a.has_native_record_byte5) = (0, true);
    (a.mp, a.max_mp) = (30, 40);
    (a.inventory, a.equipped) = (vec![101].into(), vec![false].into());
    a.inventory_slots = vec![101, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff].into();
    a.native_inventory_flags = vec![0, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80].into();
    let t = unit_mut(&mut g, target);
    (t.x, t.y, t.on_field, t.camp) = (1, 0, true, battle::OWN);
    assert!(t.set_native_map_coordinates_raw(1, 0), "target raw map coordinates unavailable");
    (t.native_identity, t.has_native_identity) = (1, true);
    (t.native_record_class, t.has_native_record_class) = (1, true);
    (t.native_record_byte5, t.has_native_record_byte5) = (0, true);
    t.inventory_slots = vec![0xff; 8].into();
    t.native_inventory_flags = vec![0x80; 8].into();
    let st = g.st.as_mut().unwrap();
    st.units.truncate(2);
    let mut book: Vec<battle::NativeCommandRecord> = (0..battle::NATIVE_COMMAND_RECORD_COUNT)
        .map(|id| battle::NativeCommandRecord { id, ..Default::default() })
        .collect();
    book[23].mp_cost = 20;
    let cells = (st.w * st.h) as usize;
    st.native_composition_event_bytes = vec![0; cells];
    st.native_terrain_move_codes = vec![2; cells];
    st.native_tile_blit_modes[1] = 0;
    st.materialize_native_map_view_state(battle::NativeMapViewState {
        cursor_x: 1,
        visible_cursor_x: 1,
        ..Default::default()
    })
    .expect("view state");
    g.m.as_mut().unwrap().native_tile_blit_modes[1] = 0;
    (g.sel, g.moved, g.item_open, g.native_command_book) = (Some(actor), true, true, book);
    g.native_map_dac = g.native_map_assets.as_ref().unwrap().palette_dac.clone();
    (g.cam_x, g.cam_y) = (0.0, 0.0);
    g.compose_native_map_frame().expect("compose");
    g.native_command_palette_flash = Some(flash);
    g.native_item_effect_rows = battle::load_native_item_effect_row_prefix(&rows).expect("item rows");

    assert!(matches!(g.begin_native_target_item(0, 101), Ok(true)), "targeting");
    // #340：0x115B6 開頭的第一候選聚焦在收鍵前走完。
    finish_cursor_walk(&mut g);
    let want_first =
        i64::from(g.native_item_effect_rows[(101 * battle::NATIVE_ITEM_EFFECT_ROW_SIZE + 0x12) as usize]) + 2;
    assert_eq!(g.st.as_ref().unwrap().native_map_range_mode, want_first, "type23 first-stage selector");
    assert!(
        matches!(g.apply_native_target_item(target), Ok(false)) && g.native_item_relocating && !g.native_item_targeting,
        "target stage"
    );
    let all_ff = vec![0xffu8; cells];
    let field_reset = |g: &Game| {
        let st = g.st.as_ref().unwrap();
        st.native_map_range_mode == 1 && st.native_tile_blit_modes == all_ff
    };
    assert!(field_reset(&g), "destination stage selector/grid");
    assert!(
        g.cancel_native_item_target_modal()
            && g.item_open
            && !g.native_item_targeting
            && !g.native_item_relocating
            && field_reset(&g),
        "destination cancel did not return to item panel"
    );
    // Rust 補充：0x1BE60 取消時聚焦回使用者 (0,0)；取消前可見游標在 (1,0)。
    let view = g.st.as_ref().unwrap().native_map_view_state;
    assert_eq!(((view.cursor_x, view.cursor_y), (g.cur_x, g.cur_y)), ((0, 0), (0, 0)), "0x1BE60 focus");
    assert!(matches!(g.begin_native_target_item(0, 101), Ok(true)), "retargeting");
    // #340：0x115B6 開頭的第一候選聚焦在收鍵前走完。
    finish_cursor_walk(&mut g);
    assert!(matches!(g.apply_native_target_item(target), Ok(false)) && g.native_item_relocating, "second target stage");
    let destinations = g.native_relocation_destinations();
    assert!(
        destinations.contains(&battle::Cell { x: 2, y: 2 }) && !destinations.contains(&battle::Cell { x: 0, y: 0 }),
        "mode6 destinations={destinations:?}"
    );
    let intro = std::mem::take(&mut g.native_map_assets.as_mut().unwrap().fdother6[0x72].pixels);
    let applied = g.apply_native_relocation_destination(8, 7);
    let (a, t) = (unit(&g, actor), unit(&g, target));
    assert!(
        applied.is_err()
            && g.native_modifier_presentation.is_none()
            && g.native_unit_present.is_none()
            && (t.x, t.y) == (1, 0)
            && a.mp == 30
            && !a.acted,
        "missing renderer crossed atomic boundary: {applied:?}"
    );
    g.native_map_assets.as_mut().unwrap().fdother6[0x72].pixels = intro;
    assert!(matches!(g.apply_native_relocation_destination(8, 7), Ok(true)), "destination applied");
    // Rust 補充（Go 版有調色盤前奏）：0x1BE15..0x1BE28 聚焦使用者；道具 0x20C6F 不經 0x1D6C8（唯一的直接呼叫端是
    // 0x1CFF0），沒有調色盤前奏。
    let (a, t) = (unit(&g, actor), unit(&g, target));
    assert!(
        g.native_modifier_presentation.is_none()
            && g.native_unit_present.is_none()
            && g.native_cursor_walk.is_some()
            && view_cursor(&g) == (0, 0)
            && (t.x, t.y) == (1, 0)
            && a.mp == 30
            && !a.acted,
        "item relocation entered a palette prelude or skipped the user focus"
    );
    // 0x2219D：進來時 [0x51A83]=1，聚焦目標 (1,0) 走一步，之後等滿一個 tick 才建消失段。
    let start = GameInstant(1_000_000_000);
    g.step_native_cursor_walk(start);
    assert!(view_cursor(&g) == (1, 0) && g.native_unit_present.is_none(), "target focus step");
    g.step_native_cursor_walk(start + GoDuration(NATIVE_BIOS_TICK_PERIOD.0 - 1));
    assert!(g.native_unit_present.is_none(), "disappear started before the tick elapsed");
    g.step_native_cursor_walk(start + NATIVE_BIOS_TICK_PERIOD);
    assert!(
        g.native_cursor_walk.is_none() && g.native_unit_present.is_some() && view_cursor(&g) == (1, 0),
        "disappear was not built after the target focus"
    );
    let (saw_off_map, cursors) = run_relocation_present(&mut g, target, None);
    assert_relocation_cursors(&cursors, (1, 0), (8, 7));
    let (a, t) = (unit(&g, actor), unit(&g, target));
    assert!(
        g.native_unit_present.is_none()
            && saw_off_map
            && (t.x, t.y) == (8, 7)
            && a.mp == 10
            && a.inventory[..] == [101]
            && a.acted
            && g.sel.is_none()
            && !g.native_item_relocating
            && field_reset(&g),
        "relocation actor mp={} acted={} target=({},{}) err={}",
        a.mp,
        a.acted,
        t.x,
        t.y,
        g.load_err
    );
}

/// Rust 補充：Go `main.go:5896..5917` 缺原版面板時的後備清單。上下鍵在 0..7 之間移動，Enter 只顯示訊息，
/// 不使用物品也不動道具欄；TTF 繪製沒有字型時不畫。
#[test]
fn test_fallback_item_list_moves_within_eight_cells_and_never_uses_items() {
    if test_support::remake_asset("locales/zh-Hant/pack.json").is_none() {
        return;
    }
    let mut unit = battle::Unit::default();
    (unit.camp, unit.on_field) = (battle::OWN, true);
    *unit.inventory = vec![0x20];
    let mut st = battle::State::default();
    st.units.push(unit);
    let mut g = Game { st: Some(st), sel: Some(0), item_open: true, ..Default::default() };
    crate::game::save::save_test::attach_official_locale(&mut g);
    let press = |g: &mut Game, key: Key| g.tick_input = TickInput { pressed: [key].into(), ..Default::default() };
    press(&mut g, Key::ArrowUp);
    assert!(g.native_item_panel_input(false, false) && g.item_sel == 0, "moved above the first cell");
    for _ in 0..10 {
        press(&mut g, Key::ArrowDown);
        g.native_item_panel_input(false, false);
    }
    assert_eq!(g.item_sel, 7, "fallback list must stop at the eighth cell");
    g.tick_input = TickInput::default();
    g.native_item_panel_input(true, false);
    let (empty, _) = g.locale_message("battle.item.empty_slot", &[]);
    assert_eq!(g.msg, empty);
    g.item_sel = 0;
    g.native_item_panel_input(true, false);
    let (unverified, _) = g.locale_message("battle.item.effect_unverified", &[localization::FormatArg::Int(0x20)]);
    assert!(g.msg == unverified && g.msg.contains("20h"), "msg={:?}", g.msg);
    assert!(g.item_open && *g.st.as_ref().unwrap().units[0].inventory == [0x20], "fallback mutated the inventory");
    let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
    g.draw_item_menu(&mut screen);
}

// ---- 戰場道具子環（0x1BBDC，#338）----

/// 道具子環測具：沿用指令 23 的兩名相鄰我方（(0,0) 行動者、(1,0) 隊友），補上物品重算表、職業相容表、
/// 原版物品列與一組 1×1 的環圖格。
fn item_subring_test_game() -> Option<(Game, UnitIdx, UnitIdx)> {
    let (mut g, actor, target) = command23_test_game()?;
    let item_json = test_support::remake_asset("data/item.json")?;
    let class_equip = test_support::remake_asset("data/class_equip_types.json")?;
    let rows = test_support::remake_asset("data/native_item_effect_rows.json")?;
    (g.shop_item_types, g.shop_equip_types) =
        campaign::load_shop_eligibility(&item_json, &class_equip).expect("shop eligibility");
    g.shop_item_stats = campaign::load_item_stats(&item_json).expect("item stats");
    g.native_item_effect_rows = battle::load_native_item_effect_row_prefix(&rows).expect("item rows");
    g.native_action_cells = vec![Some(Arc::new(Picture::new_image(1, 1))); NATIVE_ACTION_OVERLAY_CELL_COUNT as usize];
    (g.sel, g.moved) = (Some(actor), true);
    Some((g, actor, target))
}

fn give_items(g: &mut Game, unit: UnitIdx, items: &[i64]) {
    for &item in items {
        assert!(unit_mut(g, unit).add_inventory_item(item, false), "inventory full");
    }
}

fn settle_ring(g: &mut Game) {
    while g.action_overlay_blocks_input() {
        g.mark_action_overlay_drawn();
        g.step_action_overlay_lifecycle();
    }
}

fn press_ring(g: &mut Game, key: Key) {
    g.tick_input = Default::default();
    g.tick_input.pressed.insert(key);
    assert!(g.ring_input(), "ring input ignored {key:?}");
    g.tick_input = Default::default();
    settle_ring(g);
}

#[test]
fn item_subring_tables_follow_0x1bbdc() {
    let Some((mut g, actor, target)) = item_subring_test_game() else { return };
    give_items(&mut g, actor, &[0]);
    g.open_native_item_subring();
    let state = g.native_item_subring.expect("subring");
    assert_eq!(state.direction_state, [8, 9, 10, 11], "0x51F05");
    assert_eq!(state.availability, [0, 0, 0, 0], "adjacent ally keeps give available");
    assert!(g.ring && g.ring_sel == 0, "0x173E7 first available direction");
    assert_eq!(g.native_action_overlay_state(), state, "drawing and input use the subring tables");
    // 隊友不相鄰：0x1BC58 把第 1 格設成不可用。
    settle_ring(&mut g);
    g.begin_action_overlay_close(None);
    settle_ring(&mut g);
    assert!(unit_mut(&mut g, target).set_native_map_coordinates_raw(5, 0), "move ally");
    g.open_native_item_subring();
    assert_eq!(g.native_item_subring.expect("subring").availability, [0, 1, 0, 0], "0x1BC58");
}

#[test]
fn item_subring_with_empty_inventory_reopens_command_ring() {
    let Some((mut g, _, _)) = item_subring_test_game() else { return };
    g.open_native_item_subring();
    assert!(g.native_item_subring.is_none(), "0x1B8A6==0 returns -1 before the subring");
    assert!(g.ring, "0x18D8C reopened the command ring");
    assert_eq!(g.native_action_overlay_state().direction_state, [0, 1, 2, 3], "command ring tables");
}

#[test]
fn item_subring_escape_reopens_command_ring_at_first_available() {
    let Some((mut g, actor, _)) = item_subring_test_game() else { return };
    give_items(&mut g, actor, &[0]);
    g.open_native_item_subring();
    settle_ring(&mut g);
    press_ring(&mut g, Key::ArrowDown);
    assert_eq!(g.ring_sel, 3, "subring direction input");
    press_ring(&mut g, Key::Escape);
    assert!(g.native_item_subring.is_none() && g.ring, "ESC returns to the command ring");
    let first = fdother::action_overlay_initial_direction(g.action_overlay_availability());
    assert_ne!(first, 3, "fixture must make the subring selection differ from the first available direction");
    assert_eq!(g.ring_sel, first, "0x18D8C re-entry runs 0x173E7");
}

#[test]
fn item_give_moves_item_to_adjacent_ally_and_sets_handoff() {
    let Some((mut g, actor, target)) = item_subring_test_game() else { return };
    give_items(&mut g, actor, &[0, 88]);
    // 負控制：選對象時 ESC（對象 -1）什麼都不改。
    g.native_item_give = Some(NativeItemGive { slot: 0, target: None });
    g.apply_native_item_give(None);
    assert_eq!(unit(&g, actor).inventory, vec![0, 88]);
    assert!(!g.native_item_handoff && g.native_item_subring.is_some(), "cancel reopens the subring");
    g.native_item_subring = None;
    g.native_item_give = Some(NativeItemGive { slot: 0, target: None });
    g.apply_native_item_give(Some(target));
    assert_eq!(unit(&g, actor).inventory, vec![88], "0x1B8E7 removed the given slot");
    assert_eq!(unit(&g, target).inventory, vec![0], "0x1BB8C inserted into the first free cell");
    assert_eq!(unit(&g, target).native_inventory_flags[0], 0, "inserted unequipped");
    assert!(g.native_item_handoff, "0x1BFA7");
    assert!(g.native_item_subring.is_some(), "subring reopens while items remain");
}

#[test]
fn item_give_to_full_ally_opens_exchange_and_swaps() {
    let Some((mut g, actor, target)) = item_subring_test_game() else { return };
    give_items(&mut g, actor, &[0, 88]);
    give_items(&mut g, target, &[1, 2, 3, 4, 5, 89, 90, 91]);
    g.native_item_give = Some(NativeItemGive { slot: 1, target: None });
    g.apply_native_item_give(Some(target));
    assert_eq!(g.native_item_panel_action, NativeItemPanelAction::Exchange, "0x1BF5A opens the ally panel");
    assert_eq!(g.native_item_give, Some(NativeItemGive { slot: 1, target: Some(target) }));
    assert!(!g.native_item_handoff, "nothing moved before the exchange is confirmed");
    g.item_open = false;
    g.apply_native_item_exchange(2);
    assert_eq!(unit(&g, actor).inventory, vec![0, 3], "actor: remove slot 1, append ally's slot 2");
    assert_eq!(unit(&g, target).inventory, vec![1, 2, 4, 5, 89, 90, 91, 88], "ally: remove slot 2, append 88");
    assert!(g.native_item_handoff, "0x1BFA7");
}

#[test]
fn item_handoff_escape_ends_action_without_undoing_move() {
    for handoff in [false, true] {
        let Some((mut g, actor, _)) = item_subring_test_game() else { return };
        (g.sel_orig_x, g.sel_orig_y) = (0, 1);
        g.native_item_handoff = handoff;
        g.begin_battle_action_overlay();
        settle_ring(&mut g);
        press_ring(&mut g, Key::Escape);
        let u = unit(&g, actor);
        if handoff {
            assert!(u.acted && (u.x, u.y) == (0, 0), "0x18ADB: 0x13512 in place");
        } else {
            assert!(!u.acted && (u.x, u.y) == (0, 1), "ESC without handoff undoes the move");
        }
    }
}

#[test]
fn item_equip_requires_class_compatibility() {
    let Some((mut g, actor, _)) = item_subring_test_game() else { return };
    give_items(&mut g, actor, &[20, 0]);
    g.item_sel = 0;
    g.apply_native_item_equip(actor).expect("incompatible");
    assert_eq!(unit(&g, actor).native_inventory_flags[..2], [0, 0], "0x1C1C3 rejects type 3 for class 1");
    g.item_sel = 1;
    g.apply_native_item_equip(actor).expect("compatible");
    assert_eq!(unit(&g, actor).native_inventory_flags[..2], [0, 0x40], "0x1C142 equips type 1");
    assert!(unit(&g, actor).equipped[1], "compact projection");
}

#[test]
fn item_drop_returns_to_command_ring_after_last_item() {
    let Some((mut g, actor, _)) = item_subring_test_game() else { return };
    give_items(&mut g, actor, &[0, 88]);
    g.apply_native_item_drop(0);
    assert_eq!(unit(&g, actor).inventory, vec![88], "0x1B8E7");
    assert!(g.native_item_subring.is_some(), "items remain: subring reopens");
    g.native_item_subring = None;
    g.begin_action_overlay_close(None);
    settle_ring(&mut g);
    g.apply_native_item_drop(0);
    assert!(unit(&g, actor).inventory.is_empty());
    assert!(g.native_item_subring.is_none() && g.ring, "0x1B8A6==0: command ring reopens");
}

// ---- 選目標開頭聚焦第一個候選與 Z 輪替（0x115B6，#340）----

/// 把逐格聚焦跑完：每一步之後若在等 tick 就把時間推過一個 tick。
fn finish_cursor_walk(g: &mut Game) {
    let mut now = GameInstant(1_000_000_000);
    for _ in 0..64 {
        if g.native_cursor_walk.is_none() {
            return;
        }
        g.step_native_cursor_walk(now);
        now = now + NATIVE_BIOS_TICK_PERIOD;
    }
    panic!("cursor walk did not finish");
}

/// 道具子環測具再加一名我方在 (0,1)，讓行動者旁邊有兩個交付候選；全部單位補上 +7。
fn focus_test_game() -> Option<(Game, UnitIdx, UnitIdx, UnitIdx)> {
    let (mut g, actor, right) = item_subring_test_game()?;
    let st = g.st.as_mut().unwrap();
    let mut below = st.units[right].clone();
    assert!(below.set_native_map_coordinates_raw(0, 1), "raw map coordinates unavailable");
    st.units.push(below);
    for unit in st.units.iter_mut() {
        (unit.battle_fig, unit.has_battle_fig) = (1, true);
    }
    Some((g, actor, right, 2))
}

#[test]
fn give_target_focuses_first_candidate_and_z_cycles() {
    let Some((mut g, actor, right, below)) = focus_test_game() else { return };
    give_items(&mut g, actor, &[0]);
    g.native_item_give = Some(NativeItemGive { slot: 0, target: None });
    g.begin_native_item_give_targeting();
    let candidates = g.native_target_candidates.clone().expect("0x14818 buf");
    assert_eq!(candidates.owner, NativeTargetOwner::Give);
    assert_eq!(candidates.units, vec![right, below], "record order; inner radius 1 drops the actor");
    finish_cursor_walk(&mut g);
    assert_eq!(view_cursor(&g), (1, 0), "0x115F6..0x1161C focuses buf[0]");
    assert!(g.cycle_native_target_candidate(), "Z consumed");
    finish_cursor_walk(&mut g);
    assert_eq!(view_cursor(&g), (0, 1), "0x11779: index 1");
    assert!(g.cycle_native_target_candidate(), "Z consumed");
    finish_cursor_walk(&mut g);
    assert_eq!(view_cursor(&g), (1, 0), "0x1177E: wraps to 0");
    // +7 是 0x79 的候選：索引照樣前進，游標不動。
    unit_mut(&mut g, below).battle_fig = 0x79;
    assert!(g.cycle_native_target_candidate());
    assert!(g.native_cursor_walk.is_none() && view_cursor(&g) == (1, 0), "0x11612 skips 0x12D7B");
    assert_eq!(g.native_target_candidates.as_ref().unwrap().index, 1);
    // 選擇器已經不是交付時，Z 不輪替這份清單。
    g.native_item_give_targeting = false;
    g.native_item_subring = Some(fdother::native_item_action_overlay_state(false));
    assert!(!g.cycle_native_target_candidate(), "stale list must not cycle");
}

#[test]
fn command_target_focus_follows_record_byte3() {
    let Some((mut g, actor, right, _)) = focus_test_game() else { return };
    // 指令 23：+3 不是 0，0x1D1DA 以 +6（3，我方）聚焦；內圈 1 排除施法者。
    g.begin_native_command_target_selection(23).unwrap();
    let candidates = g.native_target_candidates.clone().expect("0x1D1DA buf");
    assert_eq!((candidates.owner, candidates.units[0]), (NativeTargetOwner::Command, right));
    assert!(!candidates.units.contains(&actor));
    finish_cursor_walk(&mut g);
    assert_eq!((g.cur_x, g.cur_y), (1, 0), "cursor follows the visible cursor");
    // 目的地選擇（模式 6）沒有候選清單。
    g.confirm();
    assert!(g.native_item_relocating, "destination stage");
    assert!(!g.cycle_native_target_candidate(), "0x1D238 mode 6 does not cycle");
    // +3 為 0 的指令走 0x1D3AC，數量 0，不聚焦。合成一筆以施法者為中心、半徑 1、代碼 3（我方）的記錄，
    // 讓欄位裡確實有兩名隊友：聚焦被錯接時這裡會有候選。
    g.cancel_native_item_target_modal();
    finish_cursor_walk(&mut g);
    assert_eq!(view_cursor(&g), (0, 0), "0x1D3C9 focus back to the caster");
    let record = &mut g.st.as_mut().unwrap().native_command_book[1];
    (record.selection_mode, record.effect_mode, record.target_code) = (0, 1, 3);
    g.begin_native_command_target_selection(1).expect("self-centred command field");
    let st = g.st.as_ref().unwrap();
    let field = battle::native_field_target_candidates(st.w, st.h, &st.native_tile_blit_modes, 3, &st.units).unwrap();
    assert!(field.len() >= 2, "fixture field must contain allies: {field:?}");
    assert!(g.native_target_candidates.is_none() && g.native_cursor_walk.is_none(), "0x1D3AC count 0");
    assert_eq!(view_cursor(&g), (0, 0));
}
