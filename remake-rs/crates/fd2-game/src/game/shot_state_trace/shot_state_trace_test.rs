//! Go 來源：`remake/cmd/fd2/shot_state_trace_test.go`（11 個測試）。
//!
//! 期望值逐項照 Go。Go 的 `json.Unmarshal` 對應 `serde_json::from_slice`。

use super::*;

/// 寫出旁車檔再讀回成 [`ScreenshotStateTrace`]（Go 每個測試重複的 `WriteFile`／`ReadFile`／`Unmarshal`）。
fn trace_of(g: &Game, name: &str) -> ScreenshotStateTrace {
    let path = crate::test_support::temp_dir(name).join(format!("{name}.json"));
    g.write_shot_state_trace(path.to_str().unwrap()).expect("writeShotStateTrace");
    let raw = std::fs::read(&path).expect("讀回旁車檔");
    serde_json::from_slice(&raw).expect("旁車檔 JSON")
}

fn campaign_of(start: &str, nodes: Vec<(&str, campaign::Node)>) -> Option<campaign::Runner> {
    let c = campaign::Campaign {
        start: start.to_string(),
        nodes: nodes.into_iter().map(|(id, node)| (id.to_string(), node)).collect(),
        ..Default::default()
    };
    Some(campaign::new_runner(&c))
}

/// `battle::Unit`、`battle::State` 與 `ending` 的幾個型別有私有欄位，不能用結構更新語法，這幾個 helper 逐欄設定。
fn unit_with(f: impl FnOnce(&mut battle::Unit)) -> battle::Unit {
    let mut unit = battle::Unit::default();
    f(&mut unit);
    unit
}

fn state_with(f: impl FnOnce(&mut battle::State)) -> battle::State {
    let mut st = battle::State::default();
    f(&mut st);
    st
}

fn tail_with(f: impl FnOnce(&mut ending::MontageTailPlayer)) -> ending::MontageTailPlayer {
    let mut t = ending::MontageTailPlayer::default();
    f(&mut t);
    t
}

fn cycle_with(f: impl FnOnce(&mut ending::MontageCycle)) -> ending::MontageCycle {
    let mut c = ending::MontageCycle::default();
    f(&mut c);
    c
}

fn player_with(f: impl FnOnce(&mut ending::Player)) -> ending::Player {
    let mut p = ending::Player::default();
    f(&mut p);
    p
}

fn node_of(kind: &str) -> campaign::Node {
    campaign::Node { r#type: kind.into(), ..Default::default() }
}

/// Go：`shot_state_trace_test.go:15`
#[test]
fn write_shot_state_trace_records_native_interaction_state() {
    let unit = unit_with(|u| {
        u.x = 8;
        u.y = 17;
        u.hp = 10;
        u.max_hp = 20;
        u.mp = 3;
        u.max_mp = 8;
        u.on_field = true;
        u.native_command_mask = [1, 0, 0, 0, 0];
        u.inventory_slots = battle::NilableVec::from_vec(vec![207, 255]);
        u.native_inventory_flags = battle::NilableVec::from_vec(vec![0, 128]);
    });
    let st = state_with(|st| {
        st.w = 30;
        st.h = 22;
        st.turn = 7;
        st.native_round_counter = 9;
        st.units = vec![unit];
        st.has_native_map_view_state = true;
        st.native_map_view_state = battle::NativeMapViewState {
            camera_x: 1,
            camera_y: 13,
            cursor_x: 8,
            cursor_y: 17,
            visible_cursor_x: 7,
            visible_cursor_y: 4,
        };
    });
    let g = Game {
        frame: 500,
        cur_x: 8,
        cur_y: 17,
        sel: Some(0),
        ring: true,
        native_command_open: true,
        native_command0_targeting: true,
        native_command_target_id: 0,
        native_continue_opening_confirm: true,
        native_system_cursor_overlay: true,
        camp: campaign_of("battle_ch01", vec![("battle_ch01", node_of("battle"))]),
        st: Some(st),
        ..Default::default()
    };
    let got = trace_of(&g, "native_interaction_state");
    let cursor_unit = got.cursor_unit.clone().expect("cursor_unit");
    let ok = got.frame == 500
        && got.campaign_node == "battle_ch01"
        && got.cursor == [8, 17]
        && got.has_selection
        && got.selection == Some([8, 17])
        && got.action_overlay_open
        && got.native_command_open
        && got.native_command_targeting
        && got.native_command_target_id == Some(0)
        && got.battle.is_some()
        && !got.native_item_targeting
        && got.native_item_target_id.is_none()
        && !got.native_item_relocating
        && got.battle.as_ref().and_then(|b| b.native_map_view).is_some_and(|v| v.camera_y == 13)
        && got.native_continue_opening_confirm
        && got.native_continue_cursor_overlay
        && got.dialog_count == 0
        && !got.battle_event_active
        && !got.native_turn_staging_active
        && cursor_unit.on_field
        && cursor_unit.native_command_count == 1
        && cursor_unit.hp == 10
        && cursor_unit.max_hp == 20
        && cursor_unit.mp == 3
        && cursor_unit.max_mp == 8
        && cursor_unit.inventory_slots.len() == 2
        && cursor_unit.inventory_slots[0] == 207
        && cursor_unit.native_inventory_flags.len() == 2
        && cursor_unit.native_inventory_flags[1] == 128;
    assert!(ok, "shot state trace={got:#?}");
}

/// Go：`shot_state_trace_test.go:79`
#[test]
fn write_shot_state_trace_records_battle_units_in_runtime_order() {
    let units = vec![
        unit_with(|u| {
            u.camp = battle::OWN;
            u.x = 3;
            u.y = 4;
            u.hp = 10;
            u.max_hp = 12;
            u.mp = 2;
            u.max_mp = 5;
            u.on_field = true;
        }),
        unit_with(|u| {
            u.camp = battle::ENEMY;
            u.x = 8;
            u.y = 9;
            u.hp = 7;
            u.max_hp = 20;
            u.mp = 1;
            u.max_mp = 3;
            u.acted = true;
            u.on_field = true;
        }),
        unit_with(|u| {
            u.camp = battle::ALLY;
            u.x = 1;
            u.y = 2;
            u.hp = 0;
            u.max_hp = 9;
            u.mp = 0;
            u.max_mp = 4;
            u.on_field = false;
        }),
    ];
    let g = Game {
        st: Some(state_with(|st| {
            st.w = 10;
            st.h = 10;
            st.units = units;
        })),
        ..Default::default()
    };
    let got = trace_of(&g, "battle_units");
    let battle = got.battle.expect("battle");
    assert_eq!(battle.units.len(), 3, "battle unit trace={battle:#?}");
    for (i, want) in [0, 1, 2].into_iter().enumerate() {
        assert_eq!(battle.units[i].index, want, "battle unit {i} index");
    }
    let first = &battle.units[0];
    assert!(
        first.camp == battle::OWN.0
            && first.x == 3
            && first.y == 4
            && first.hp == 10
            && first.max_hp == 12
            && first.mp == 2
            && first.max_mp == 5
            && !first.acted
            && first.on_field,
        "first battle unit={first:?}"
    );
    let enemy = &battle.units[1];
    assert!(
        enemy.camp == battle::ENEMY.0
            && enemy.x == 8
            && enemy.y == 9
            && enemy.hp == 7
            && enemy.max_hp == 20
            && enemy.mp == 1
            && enemy.max_mp == 3
            && enemy.acted
            && enemy.on_field,
        "enemy battle unit={enemy:?}"
    );
    let ally = &battle.units[2];
    assert!(
        ally.camp == battle::ALLY.0 && !ally.on_field && ally.hp == 0 && ally.max_hp == 9,
        "off-field ally={ally:?}"
    );
}

/// Go：`shot_state_trace_test.go:122`
#[test]
fn write_shot_state_trace_records_story_geometry_and_dialogue_identity() {
    let beats = vec![
        campaign::Beat::default(),
        campaign::Beat::default(),
        campaign::Beat::default(),
        campaign::Beat::default(),
        campaign::Beat { op: "dialog".into(), source: "0x32382".into(), ..Default::default() },
    ];
    let g = Game {
        camp: campaign_of("story_ch00_handler", vec![("story_ch00_handler", node_of("cutscene"))]),
        m: Some(MapData { w: 20, h: 60, tile_w: 24, tile_h: 24, ..Default::default() }),
        cam_x: 72.0,
        cam_y: 480.0,
        beat_idx: 4,
        beats,
        story_actors: vec![
            unit_with(|u| {
                u.fig = 48;
                u.x = 7;
                u.y = 5;
                u.dir = 0;
                u.on_field = true;
            }),
            unit_with(|u| {
                u.fig = 0;
                u.x = 8;
                u.y = 21;
                u.off_y = -3.5;
                u.dir = 2;
                u.on_field = true;
            }),
        ],
        dialog: vec![battle::DialogLine {
            speaker: 0,
            upper: Some(false),
            native_dialogue: Some(battle::NativeDialogueLayout {
                source_dat: "FDTXT_033".into(),
                string_index: 0,
                utterance: 0,
                ..Default::default()
            }),
            ..Default::default()
        }],
        ..Default::default()
    };
    let got = trace_of(&g, "story_geometry");
    let story = got.story.clone().expect("story");
    assert!(
        story.camera_pixels == [72, 480]
            && story.camera_grid == [3, 20]
            && story.tile_size == [24, 24]
            && story.beat_index == 4
            && story.beat_op == "dialog"
            && story.beat_source == "0x32382"
            && story.actors.len() == 2
            && story.actors[1].slot == 1
            && story.actors[1].y == 21
            && story.actors[1].offset_y == -3.5,
        "story trace={story:#?}"
    );
    let dialogue = got.dialogue.clone().expect("dialogue");
    assert!(
        dialogue.speaker == 0
            && dialogue.upper == Some(false)
            && dialogue.native
            && dialogue.source_dat == "FDTXT_033"
            && dialogue.string_index == 0
            && dialogue.utterance == 0,
        "dialogue trace={dialogue:?}"
    );
}

/// Go：`shot_state_trace_test.go:178`
#[test]
fn write_shot_state_trace_records_title_selections() {
    let g = Game { frame: 42, title_phase: "loadslots".into(), title_sel: 1, title_slot_sel: 3, ..Default::default() };
    let got = trace_of(&g, "title_selections");
    assert!(
        got.title_phase == "loadslots" && got.title_selection == 1 && got.title_slot_selection == 3,
        "title shot state trace={got:#?}"
    );
}

/// Go：`shot_state_trace_test.go:197`
#[test]
fn write_shot_state_trace_records_persistent_party_without_mutation() {
    let roster = BTreeMap::from([(
        4,
        unit_with(|u| {
            u.name = "索爾".into();
            u.hp = 37;
            u.max_hp = 41;
            u.mp = 9;
            u.max_mp = 13;
            u.inventory = battle::NilableVec::from_vec(vec![0, 132]);
            u.equipped = battle::NilableVec::from_vec(vec![true, false]);
        }),
    )]);
    let g = Game {
        gold: 279,
        msg: "已讀檔(槽位1：town_ch02)".into(),
        party_join_order: vec![4],
        party_roster: roster,
        ..Default::default()
    };
    let got = trace_of(&g, "persistent_party");
    let unit = got.party_roster.get(&4);
    let ok = got.gold == 279
        && got.message == "已讀檔(槽位1：town_ch02)"
        && got.party_join_order == [4]
        && unit.is_some_and(|unit| {
            unit.hp == 37
                && unit.max_hp == 41
                && unit.mp == 9
                && unit.max_mp == 13
                && unit.inventory.len() == 2
                && unit.inventory[0] == 0
                && unit.equipped[0]
        });
    assert!(ok, "persistent shot state trace={got:#?}");
    assert!(
        g.gold == 279
            && g.msg == "已讀檔(槽位1：town_ch02)"
            && g.party_roster[&4].hp == 37
            && g.party_roster[&4].equipped[0],
        "shot trace mutated game"
    );
}

/// Go：`shot_state_trace_test.go:236`
#[test]
fn write_shot_state_trace_records_native_item_modal() {
    for (name, targeting, relocating, want_id) in
        [("first target", true, false, true), ("relocation destination", false, true, false)]
    {
        let g = Game {
            native_item_targeting: targeting,
            native_item_target_id: 0,
            native_item_relocating: relocating,
            ..Default::default()
        };
        let got = trace_of(&g, "native_item_modal");
        assert!(
            got.native_item_targeting == targeting
                && got.native_item_relocating == relocating
                && got.native_item_target_id.is_some() == want_id,
            "{name}: item modal trace={got:#?}"
        );
        if want_id {
            assert_eq!(got.native_item_target_id, Some(0), "{name}: item modal ID");
        }
    }
}

/// Go：`shot_state_trace_test.go:278`
#[test]
fn write_shot_state_trace_records_native_item_panel_selection() {
    let g = Game { item_open: true, item_sel: 2, ..Default::default() };
    let got = trace_of(&g, "native_item_panel_selection");
    assert!(
        got.item_open && got.item_selection == 2 && g.item_sel == 2 && g.item_open,
        "item panel shot state trace={got:#?}"
    );
}

/// Go：`shot_state_trace_test.go:297`
#[test]
fn write_shot_state_trace_records_preparation_stage() {
    let g = Game {
        camp: campaign_of(
            "preparation_ch02",
            vec![
                (
                    "preparation_ch02",
                    campaign::Node { r#type: "preparation".into(), cancel: "town_ch02".into(), ..Default::default() },
                ),
                ("town_ch02", node_of("town")),
            ],
        ),
        prep_selecting: true,
        prep_sel: 2,
        prep_limit: 15,
        prep_ids: vec![0, 9, 4],
        party_deploy: BTreeMap::from([(0, true), (9, true)]),
        ..Default::default()
    };
    let got = trace_of(&g, "preparation_stage");
    let prep = got.preparation.clone().expect("preparation");
    assert!(
        prep.selecting
            && !prep.confirming
            && prep.selection == 2
            && prep.limit == 15
            && prep.candidate_count == 3
            && prep.deployed_count == 2
            && prep.town_backed,
        "preparation trace={prep:?}"
    );
}

/// Go：`shot_state_trace_test.go:329`
#[test]
fn write_shot_state_trace_omits_selection_without_owner() {
    let g = Game {
        cur_x: 8,
        cur_y: 17,
        ring: true,
        native_system_cursor_overlay: true,
        st: Some(state_with(|st| {
            st.w = 24;
            st.h = 24;
        })),
        ..Default::default()
    };
    let got = trace_of(&g, "omits_selection");
    assert!(
        !got.has_selection
            && got.selection.is_none()
            && got.native_continue_cursor_overlay
            && !got.native_command_targeting
            && got.native_command_target_id.is_none()
            && !got.native_item_targeting
            && got.native_item_target_id.is_none()
            && !got.native_item_relocating,
        "empty cursor trace={got:#?}"
    );
}

/// Go：`shot_state_trace_test.go:359`
#[test]
fn write_shot_state_trace_records_stable_church_menu_state() {
    let g = Game {
        camp: campaign_of("church_ch02", vec![("church_ch02", node_of("church"))]),
        church_mode: "menu".into(),
        church_sel: 0,
        native_church_ui_pulse: 2,
        gold: 1000,
        native_church_ui_shot_hold: true,
        ..Default::default()
    };
    let got = trace_of(&g, "stable_church_menu");
    let church = got.church.clone();
    assert!(
        got.campaign_node == "church_ch02"
            && church.as_ref().is_some_and(|c| c.mode == "menu"
                && c.selection == 0
                && c.pulse == 2
                && c.gold == 1000
                && c.shot_hold),
        "church trace={got:#?}"
    );
}

/// Go：`shot_state_trace_test.go:386`
#[test]
fn write_shot_state_trace_preserves_source_bound_ending_gate() {
    let tail_player = tail_with(|t| {
        t.phase = ending::MONTAGE_TAIL_PHASE_OVERLAY;
        t.segment = 7;
        t.entries = vec![ending::MontageTailEntry::default(); 20];
    });
    let g = Game {
        native_ending: Some(NativeEndingPreview {
            campaign_source_bound: true,
            audio_cue_consumed: true,
            montage: Some(cycle_with(|c| {
                c.phase = ending::MONTAGE_PHASE_PORTRAIT;
                c.plan_index = 0;
                c.plans = vec![ending::PartyCyclePlan::default(); 3];
            })),
            player: Some(player_with(|pl| {
                pl.state = ending::PLAYBACK_BLOCKED;
                pl.blocked = Some(ending::Segment {
                    op: "native_finale_montage_opaque".into(),
                    source: "0x2c548".into(),
                    ..Default::default()
                });
            })),
            tail_start_attempted: true,
            tail_player: Some(tail_player),
            review_cycles: 2,
            ..Default::default()
        }),
        ..Default::default()
    };
    let got = trace_of(&g, "source_bound_ending_gate");
    let e = got.native_ending.clone().expect("native_ending");
    assert!(
        e.playback_state == ending::PLAYBACK_BLOCKED.0
            && e.blocked_op == "native_finale_montage_opaque"
            && e.blocked_source == "0x2c548"
            && e.campaign_source_bound
            && e.audio_cue_consumed
            && e.montage_phase == ending::MONTAGE_PHASE_PORTRAIT.0
            && e.montage_plan_index == Some(0)
            && e.montage_plan_count == 3
            && e.tail_start_attempted
            && e.tail_phase == ending::MONTAGE_TAIL_PHASE_OVERLAY.0
            && e.tail_segment == Some(7)
            && e.tail_segment_count == 20
            && !e.tail_ready
            && !e.presenting_terminal
            && !e.review_active
            && e.review_cycles == 2,
        "ending trace={e:#?}"
    );
}

/// Go：`shot_state_trace_test.go:427`
#[test]
fn write_shot_state_trace_preserves_native_ending_dialogue_owner() {
    let playback = ending::NativeDialoguePlayback {
        blocks: vec![ending::NativeDialogueBlockFrames::default(); 5],
        block: 0,
        utterance: 0,
        page: 0,
        phase: ending::NATIVE_DIALOGUE_WAITING,
        ..Default::default()
    };
    let g = Game {
        native_ending: Some(NativeEndingPreview {
            player: Some(player_with(|pl| {
                pl.state = ending::PLAYBACK_BLOCKED;
                pl.blocked = Some(ending::Segment {
                    op: "native_text_branch_opaque".into(),
                    source: "0x2be44".into(),
                    ..Default::default()
                });
            })),
            dialogue: Some(playback),
            ..Default::default()
        }),
        ..Default::default()
    };
    let got = trace_of(&g, "native_ending_dialogue_owner");
    let e = got.native_ending.clone();
    assert!(
        e.as_ref().is_some_and(|e| e.dialogue_phase == "waiting"
            && e.dialogue_block == Some(0)
            && e.dialogue_block_count == 5
            && e.dialogue_utterance == Some(0)
            && e.dialogue_page == Some(0)
            && e.dialogue_waiting),
        "ending dialogue trace={e:#?}"
    );
}

/// Rust 新增：旁車檔的位元組與 Go `json.MarshalIndent(trace, "", "  ")` 加換行相同的幾個關鍵點
/// （欄位順序、`omitempty`、沒有單位的 `units` 寫成 `null`、整數鍵 map、結尾換行）。
#[test]
fn write_shot_state_trace_bytes_follow_go_json_layout() {
    let g = Game {
        frame: 3,
        gold: 7,
        party_join_order: vec![10, 9],
        party_roster: BTreeMap::from([
            (
                9,
                unit_with(|u| {
                    u.name = "九".into();
                }),
            ),
            (
                10,
                unit_with(|u| {
                    u.name = "十".into();
                }),
            ),
        ]),
        st: Some(state_with(|st| {
            st.w = 2;
            st.h = 2;
        })),
        ..Default::default()
    };
    let path = crate::test_support::temp_dir("trace_bytes").join("trace.json");
    g.write_shot_state_trace(path.to_str().unwrap()).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.ends_with("}\n") && !text.ends_with("}\n\n"), "結尾換行");
    assert!(
        text.starts_with(
            "{\n  \"frame\": 3,\n  \"title_selection\": 0,\n  \"title_slot_selection\": 0,\n  \"gold\": 7,\n"
        ),
        "{text}"
    );
    let at = |needle: &str| text.find(needle).unwrap_or_else(|| panic!("缺少 {needle}"));
    // 整數鍵依字串排序："10" 在 "9" 之前。
    assert!(at("\"10\": {") < at("\"9\": {"), "party_roster 鍵順序");
    assert!(at("\"party_join_order\"") < at("\"party_roster\""));
    assert!(at("\"cursor\"") < at("\"battle\""));
    // Go 的 nil 切片寫成 null；已省略的 omitempty 欄位不出現。
    assert!(text.contains("\"units\": null"), "{text}");
    for omitted in
        ["title_phase", "title_cut", "campaign_node", "result", "message", "selection\"", "cursor_unit", "load_error"]
    {
        assert!(!text.contains(&format!("\"{omitted}")), "{omitted} 應省略");
    }
}
