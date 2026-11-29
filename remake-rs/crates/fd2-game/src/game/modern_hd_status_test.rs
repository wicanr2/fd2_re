//! #331 第一片：單位狀態與道具面板的 HD 呈現測試。
//!
//! 已移植的 Go 測試：`TestModernHDStatusSnapshotMatchesLegacyComposition`、
//! `TestModernHDStatusChurchAndPlayerKeepIndexedTransitions`（`modern_hd_status_text_test.go`）、
//! `TestModernHDPanelRegionsMoveBothTextAndClip`、`TestModernHDStatusTransitionsKeepSnapshotAndIndexedCache`、
//! `TestModernHDItemEveryTransitionPassHasTranslatedText`、`TestModernBattleStatusPreservesUncoveredTextAndFaithfulCache`
//! （`modern_hd_panel_transition_test.go`）、`TestModernHDItemSelectionUsesRawSlotsAndKeepsIndexedCache`、
//! `TestModernHDItemOcclusionKeepsExactlyTheOuterArea`、`TestModernHDItemEmptyAndEquipRollbackKeepSnapshot` 的空面板部分
//! （`modern_hd_item_text_test.go`）、`TestModernHDRowLabelSourcesAndLayout`、`TestModernHDRowLabelFreezeAndAtomicTheme`、
//! `TestModernHDStatusSnapshotKeepsEmptyCommandCache`（`modern_hd_item_row_labels_test.go`）、
//! `TestModernHDItemPanelChromeFreezeAndStaging`（`modern_hd_item_panel_chrome_test.go`）。
//! 未移植：`TestModernHDItemEmptyAndEquipRollbackKeepSnapshot` 的商店裝備部分（`rebuildNativeItemPanelContents` 與
//! 商店裝備面板是 `r8`）。Rust 新增：只開 HD 美術（F2）時原生面板區域加 HD 頭像、HD 介面的預檢。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`）、`FD2_REMAKE_ASSETS` 與系統 Noto CJK，缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;
use crate::test_support::{self, cjk_font_available};

/// Go：`native_item_panel_ui_test.go:13` `nativeItemPanelTestUnit`
pub(crate) fn native_item_panel_test_unit() -> battle::Unit {
    let mut u = battle::Unit::default();
    (u.battle_fig, u.native_identity, u.has_native_identity) = (0, 0, true);
    (u.native_record_byte6, u.has_native_record_byte6) = (1, true);
    (u.native_record_race, u.has_native_record_race) = (1, true);
    (u.native_record_class, u.has_native_record_class) = (1, true);
    (u.lv, u.mv, u.exp, u.dx) = (12, 5, 34.0, 56);
    (u.hp, u.max_hp, u.mp, u.max_mp) = (80, 100, 20, 40);
    (u.ap, u.dp, u.hit, u.ev) = (123, 98, 76, 54);
    u.inventory_slots = vec![0, 0xff, 79, 0xff, 0xff, 0xff, 0xff, 0xff].into();
    u.native_inventory_flags = vec![0x40, 0x80, 0, 0x80, 0x80, 0x80, 0x80, 0x80].into();
    u
}

/// Go `newModernHDStatusGame`：真正的教會素材、一位有指令的單位與一個 640×400 畫面。
pub(crate) fn status_game() -> Option<(Game, Picture, battle::Unit)> {
    if !cjk_font_available() {
        return None;
    }
    test_support::input("FD2_ASSET_PACK", "ui/fdother_005_item_panel/resource.json")?;
    test_support::input("FD2_REMAKE_ASSETS", "data/native_item_effect_rows.json")?;
    let class_ui = load_native_class_ui_assets().expect("loadNativeClassUIAssets")?;
    let mut u = native_item_panel_test_unit();
    (u.native_identity, u.has_native_identity) = (9, true);
    (u.map_selector_key, u.has_map_selector_key) = (9, true);
    u.native_command_mask = [1, 0, 0, 0, 0];
    let g = Game {
        native_ui_palette: class_ui.palette.clone(),
        native_class_ui: Some(class_ui),
        native_church_text_index: 585,
        party_roster: BTreeMap::from([(9, u.clone())]),
        native_command_book: vec![battle::NativeCommandRecord { id: 0, mp_cost: 2, ..Default::default() }],
        ..Default::default()
    };
    Some((g, Picture::new_image(LOGICAL_W, LOGICAL_H), u))
}

/// Go `prepareHDChurchText`：載字型與原生字模對照，開 HD 美術（`hasHD`）與 HD 文字層。
pub(crate) fn prepare_hd_church_text(g: &mut Game) {
    g.font = Some(load_font().expect("maintained image requires Noto CJK"));
    g.native_battle_glyphs = load_native_battle_name_assets().expect("glyphs").1;
    g.modern_story_portraits = Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() });
    g.modern_hd_text = Some(ModernHDTextFrame { font: g.modern_hd_run_font(), ..Default::default() });
}

fn hd_runs(g: &Game) -> Vec<ModernHDTextRun> {
    g.modern_hd_text.as_ref().map(|text| text.runs.to_vec()).unwrap_or_default()
}

fn set_runs(g: &Game, runs: Vec<ModernHDTextRun>) {
    g.modern_hd_text.as_ref().unwrap().runs.replace(runs);
}

fn plain_run(text: &str, clip: Rectangle) -> ModernHDTextRun {
    ModernHDTextRun { text: text.into(), clip, ..Default::default() }
}

fn screen_bounds() -> Rectangle {
    rect(0, 0, LOGICAL_W, LOGICAL_H)
}

/// Go `TestModernHDStatusSnapshotMatchesLegacyComposition`。
#[test]
fn status_snapshot_matches_legacy_composition() {
    let Some((mut g, mut screen, mut u)) = status_game() else { return };
    let (mut d, status, commands) = g.prepare_native_unit_status_data(Some(&u)).expect("status snapshot unavailable");
    let mut base = vec![0u8; 64000];
    battle::render_native_item_panel_resources(
        &separated_asset_path(""),
        &separated_asset_path("portraits"),
        &d.record,
        &mut base,
    )
    .unwrap();
    for command in [false, true] {
        let mut legacy = base.clone();
        let want = if command {
            battle::render_native_command_overlay(&d.assets, &d.command_ids, &g.native_command_book, -1, &mut legacy)
                .unwrap();
            &commands
        } else {
            battle::render_native_item_panel_rows(&d.assets, &d.record, -1, &d.item_rows, &mut legacy).unwrap();
            &status
        };
        assert_eq!(&legacy, want, "legacy panel differs, commands={command}");
    }
    prepare_hd_church_text(&mut g);
    let (record, art) = (d.record.clone(), d.base.clone());
    u.hp = 0;
    u.native_command_mask = [0; 5];
    g.native_command_book[0].mp_cost = 99;
    let palette = g.native_ui_palette.clone();
    for command in [false, true] {
        assert!(
            g.draw_modern_hd_unit_status(&mut screen, &vec![0; 64000], Some(&mut d), command, &palette),
            "HD status composition failed"
        );
        let (mut numbers, mut glyphs) = (0, 0);
        for r in hd_runs(&g) {
            assert!(!rect_empty(&r.clip) && rect_in(r.clip, screen_bounds()), "text escaped the original panel");
            if r.ink_top {
                numbers += 1;
            } else {
                glyphs += 1;
            }
        }
        assert!(
            numbers != 0 && glyphs != 0 && g.font.as_ref().unwrap().indexed_hd.is_none(),
            "missing glyphs/digits or leaked adapter"
        );
        let after = d.compose(&d.assets, command).expect("compose");
        let want = if command { &commands } else { &status };
        assert!(
            &after == want && record == d.record && art == d.base,
            "HD draw or live changes mutated the open snapshot"
        );
    }
}

/// Go `TestModernHDStatusChurchAndPlayerKeepIndexedTransitions`。
#[test]
fn church_and_player_keep_indexed_transitions() {
    let Some((mut g, mut screen, _)) = status_game() else { return };
    prepare_hd_church_text(&mut g);
    assert!(g.begin_native_church_status(9), "church status failed to open");
    let mut opening_has_text = false;
    for n in 0.. {
        if g.native_class_ui_job.is_none() {
            break;
        }
        assert!(n <= 32, "opening did not settle");
        g.draw_native_class_ui_job(&mut screen);
        opening_has_text |= !hd_runs(&g).is_empty();
        g.step_native_class_ui_lifecycle(GameInstant::default());
    }
    assert!(opening_has_text, "opening has no HD text");
    g.draw_native_church_service(&mut screen);
    assert!(!hd_runs(&g).is_empty(), "steady church panel has no HD text");
    let d = g.church_status_data.clone().expect("church snapshot");
    let (status, commands) = {
        let unit = g.party_roster.get(&9).cloned().unwrap();
        let (_, status, commands) = g.prepare_native_unit_status_data(Some(&unit)).expect("player fixture unavailable");
        (status, commands)
    };
    let steady = native_church_panel_frame(&vec![0; 64000], &status, 0).unwrap();
    g.native_player_status = Some(NativePlayerStatusState {
        data: Some(d),
        source: vec![0; 64000],
        status,
        commands,
        steady,
        phase: "status".into(),
        ..Default::default()
    });
    g.draw_native_player_status(&mut screen);
    assert!(!hd_runs(&g).is_empty(), "steady player panel has no HD text");
    g.advance_native_player_status();
    let mut transition_has_text = false;
    for _ in 0..14 {
        g.draw_native_player_status(&mut screen);
        transition_has_text |= !hd_runs(&g).is_empty();
        g.step_native_player_status();
    }
    assert!(transition_has_text, "command transition has no HD text");
    g.draw_native_player_status(&mut screen);
    assert!(g.native_player_status.as_ref().unwrap().phase == "commands" && !hd_runs(&g).is_empty());
    g.return_to_native_status_roster();
    assert!(g.church_status_data.is_none(), "closed church snapshot was retained");
}

/// HD 介面開著、玩家狀態窗穩定：三塊原生區域各加一份外框面板（標 `status`），上半部帶數值層（圖示或標籤與血條）；
/// 外殼圖層含這三塊外框與文字層，玩家狀態窗開著時 `status` 面板不被隱藏（Go `drawModernHDStatusRegions` 與 `DrawFinalScreen`）。
#[test]
fn hd_interface_status_panel_adds_chrome_values_and_layers() {
    let Some((mut g, mut screen, unit)) = status_game() else { return };
    prepare_hd_church_text(&mut g);
    let (data, status, commands) = g.prepare_native_unit_status_data(Some(&unit)).expect("status source");
    let steady = native_church_panel_frame(&vec![0; 64000], &status, 0).unwrap();
    g.native_player_status = Some(NativePlayerStatusState {
        data: Some(data),
        source: vec![0; 64000],
        status,
        commands,
        steady,
        phase: "status".into(),
        ..Default::default()
    });
    g.draw_native_player_status(&mut screen);
    let text = g.modern_hd_text.as_ref().unwrap();
    assert_eq!(text.panels.len(), 3, "三塊原生區域各一份外框");
    assert!(text.panels.iter().all(|panel| panel.status && panel.chrome.is_some()));
    assert!(text.panels[1].values.is_some(), "上半部沒有數值層");
    let layers = g.window_layers();
    assert!(layers.len() >= 4, "外框與文字層沒有進外殼圖層：{}", layers.len());
    // 玩家狀態窗開著時，非 status 的面板（例如對話外框）被隱藏，status 面板留著。
    let kept = layers.len();
    g.modern_hd_text.as_mut().unwrap().panels[0].status = false;
    assert!(g.window_layers().len() < kept, "非 status 面板在玩家狀態窗開著時沒有隱藏");
    // 資料已備好的凍結快取在下一幀沿用同一份，不重做。
    let first = g.native_player_status.as_ref().unwrap().data.as_ref().unwrap().item_chrome.clone().unwrap();
    g.draw_native_player_status(&mut screen);
    let second = g.native_player_status.as_ref().unwrap().data.as_ref().unwrap().item_chrome.clone().unwrap();
    assert!(Arc::ptr_eq(&first, &second), "凍結外框每幀重做");
}

/// Go `TestModernHDPanelRegionsMoveBothTextAndClip`。
#[test]
fn panel_regions_move_both_text_and_clip() {
    let cases = [
        (7, rect(40, 20, 60, 36), rect(8, 20, 28, 36), 40.0, 20.0, 8.0, 20.0),
        (7, rect(300, 134, 312, 150), rect(300, 6, 312, 22), 300.0, 134.0, 300.0, 6.0),
        (3, rect(20, 250, 60, 280), rect(20, 346, 60, 376), 20.0, 250.0, 20.0, 346.0),
    ];
    for (frame, clip, want, x, y, want_x, want_y) in cases {
        let regions = native_church_panel_regions(frame).expect("region plan unavailable");
        let source = ModernHDTextRun { text: "moving".into(), x, y, clip, ..Default::default() };
        let runs = modern_hd_panel_region_text(&[source], &regions);
        assert!(
            runs.len() == 1 && runs[0].clip == want && runs[0].x == want_x && runs[0].y == want_y,
            "frame{frame} translation = {:?}, want clip{want:?} at {want_x},{want_y}",
            runs.iter().map(|r| (r.clip, r.x, r.y)).collect::<Vec<_>>()
        );
    }
}

/// Go `TestModernHDStatusTransitionsKeepSnapshotAndIndexedCache`。
#[test]
fn status_transitions_keep_snapshot_and_indexed_cache() {
    for (kind, commands_flag, count) in [
        (NATIVE_STATUS_OPENING, false, 12),
        (NATIVE_STATUS_CLOSING, false, 12),
        (NATIVE_STATUS_CLOSING, true, 12),
        (NATIVE_STATUS_TO_COMMANDS, false, 14),
    ] {
        let Some((mut g, mut screen, unit)) = status_game() else { return };
        prepare_hd_church_text(&mut g);
        let (mut data, status, commands) = g.prepare_native_unit_status_data(Some(&unit)).expect("status source");
        let mut source = vec![0u8; 64000];
        source[0] = 19;
        let snapshot = snapshot_native_status_transition(&source, Some(&data), kind, commands_flag).unwrap();
        let frames: Vec<Vec<u8>> = if kind == NATIVE_STATUS_TO_COMMANDS {
            (0..14)
                .map(|i| {
                    let (panel, step) = if i >= 7 { (&commands, 13 - i) } else { (&status, i) };
                    native_church_bottom_panel_frame(&source, panel, step).unwrap()
                })
                .collect()
        } else {
            let panel = if commands_flag { &commands } else { &status };
            native_church_panel_frames(&source, panel, kind == NATIVE_STATUS_OPENING).unwrap()
        };
        let original = frames.clone();
        for (i, want) in frames.iter().enumerate() {
            let (regions, command) =
                native_status_transition_pass(kind, i as i64, commands_flag).expect("recipe unavailable");
            let panel = snapshot.data.compose(&snapshot.data.assets, command).expect("recipe unavailable");
            let mut frame = snapshot.source.clone();
            for region in &regions {
                copy_native_church_panel_region(&mut frame, &panel, region);
            }
            assert_eq!(&frame, want, "native recipe differs at {i}");
        }
        // The job survives replacement or modification of the live panel owner.
        source[0] = 77;
        data.record[0] ^= 1;
        data.base[0] ^= 1;
        data.command_book[0].mp_cost = 99;
        let called = Arc::new(std::sync::atomic::AtomicI64::new(0));
        let counter = called.clone();
        g.native_class_ui_job = Some(NativeClassUIJob {
            frames: frames.clone(),
            status_text: Some(snapshot.clone()),
            after: Some(Box::new(move |_: &mut Game| {
                counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            })),
            ..Default::default()
        });
        let mut with_text = false;
        for i in 0..count {
            for hd in [true, false, true] {
                g.modern_hd_text = hd.then(|| ModernHDTextFrame { font: g.modern_hd_run_font(), ..Default::default() });
                assert!(g.draw_native_class_ui_job(&mut screen), "draw failed");
                let job = g.native_class_ui_job.as_ref().unwrap();
                assert!(job.drawn && job.frame == i, "draw changed acknowledgement schedule");
                if hd {
                    let runs = hd_runs(&g);
                    with_text |= !runs.is_empty();
                    let (regions, _) = native_status_transition_pass(kind, i, commands_flag).unwrap();
                    for r in &runs {
                        let contained = regions.iter().any(|region| {
                            let bounds = rect(
                                region.dest_x * 2,
                                region.dest_y * 2,
                                (region.dest_x + region.width) * 2,
                                (region.dest_y + region.height) * 2,
                            );
                            region.enabled && rect_in(r.clip, bounds)
                        });
                        assert!(contained, "text escaped destination region");
                    }
                }
                assert!(
                    job.frames[i as usize] == original[i as usize] && g.font.as_ref().unwrap().indexed_hd.is_none(),
                    "indexed cache or font leaked"
                );
            }
            g.step_native_class_ui_lifecycle(GameInstant::default());
        }
        assert!(
            with_text && called.load(std::sync::atomic::Ordering::SeqCst) == 1 && g.native_class_ui_job.is_none(),
            "missing transition text or wrong continuation"
        );
    }
}

/// Go `TestModernHDItemEveryTransitionPassHasTranslatedText`。
#[test]
fn item_every_transition_pass_has_translated_text() {
    let Some((mut g, mut screen, unit)) = status_game() else { return };
    let idx = install_unit(&mut g, unit);
    assert!(g.prepare_native_item_panel(idx), "item panel unavailable");
    prepare_hd_church_text(&mut g);
    let mut text_frames = 0;
    for closing in [false, true] {
        g.item_closing = closing;
        for i in 0..12 {
            g.item_anim_step = i;
            set_runs(&g, Vec::new());
            assert!(g.draw_native_item_panel(&mut screen), "item frame failed");
            if !hd_runs(&g).is_empty() {
                text_frames += 1;
            }
        }
    }
    assert!(text_frames >= 12, "item transition text was limited to stable frame");
}

/// 把單位放進戰場狀態，回它的索引（Go 的 `*battle.Unit` 指標）。
fn install_unit(g: &mut Game, unit: battle::Unit) -> UnitIdx {
    let mut st = battle::State::default();
    st.units.push(unit);
    g.st = Some(st);
    0
}

/// Go `TestModernBattleStatusPreservesUncoveredTextAndFaithfulCache`。
#[test]
fn battle_status_preserves_uncovered_text_and_faithful_cache() {
    let Some((mut g, mut screen, unit)) = status_game() else { return };
    prepare_hd_church_text(&mut g);
    let (data, status, commands) = g.prepare_native_unit_status_data(Some(&unit)).expect("status source");
    g.modern_story_portraits = Some(ModernStoryPortraitSet::default());
    for command in [false, true] {
        let (panel, phase) = if command { (commands.clone(), "commands") } else { (status.clone(), "status") };
        let mut s = NativePlayerStatusState {
            data: Some(data.clone()),
            status: status.clone(),
            commands: commands.clone(),
            steady: panel.clone(),
            phase: phase.into(),
            ..Default::default()
        };
        set_runs(&g, vec![plain_run("outside", rect(0, 0, 80, 10)), plain_run("covered", rect(30, 30, 60, 60))]);
        assert!(g.draw_modern_battle_player_status(&mut screen, &mut s), "modern field status not drawn");
        let runs = hd_runs(&g);
        let (outside, covered) =
            (runs.iter().any(|run| run.text == "outside"), runs.iter().any(|run| run.text == "covered"));
        assert!(
            outside && !covered && s.phase == phase && !s.drawn,
            "field status cleared outside text, changed cache, or advanced lifecycle"
        );
        // No HD adapter or snapshot must still use only the known panel, never
        // reintroduce the faithful map as a whole-frame fallback.
        g.modern_hd_text = None;
        s.data = None;
        assert!(g.draw_modern_battle_player_status(&mut screen, &mut s), "pixel-panel fallback failed");
        g.modern_hd_text = Some(ModernHDTextFrame { font: g.modern_hd_run_font(), ..Default::default() });
    }
    for (kind, count) in [(NATIVE_STATUS_OPENING, 12), (NATIVE_STATUS_CLOSING, 12), (NATIVE_STATUS_TO_COMMANDS, 14)] {
        let text = snapshot_native_status_transition(&vec![0; 64000], Some(&data), kind, false);
        let mut s = NativePlayerStatusState {
            data: Some(data.clone()),
            status: status.clone(),
            commands: commands.clone(),
            text,
            frames: vec![Vec::new(); count],
            phase: "opening".into(),
            ..Default::default()
        };
        for i in 0..count {
            s.frame = i as i64;
            set_runs(&g, vec![plain_run("outside", rect(0, 0, 80, 10))]);
            assert!(g.draw_modern_battle_player_status(&mut screen, &mut s) && s.frame == i as i64 && !s.drawn);
            assert_eq!(hd_runs(&g)[0].text, "outside", "transition replaced full frame text");
        }
    }
    g.modern_story_portraits = None;
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    assert!(
        !g.draw_modern_battle_player_status(&mut screen, &mut NativePlayerStatusState::default()),
        "faithful path was intercepted"
    );
}

/// Go `TestModernHDItemSelectionUsesRawSlotsAndKeepsIndexedCache`。
#[test]
fn item_selection_uses_raw_slots_and_keeps_indexed_cache() {
    let Some((mut g, mut screen, unit)) = status_game() else { return };
    let idx = install_unit(&mut g, unit);
    assert!(g.prepare_native_item_panel(idx), "item panel unavailable");
    let mut legacy = vec![0u8; 64000];
    battle::render_native_item_panel_resources(
        &separated_asset_path(""),
        &separated_asset_path("portraits"),
        &g.native_item_panel_record,
        &mut legacy,
    )
    .unwrap();
    assert_eq!(legacy, g.native_item_panel_base, "legacy base changed");
    prepare_hd_church_text(&mut g);
    g.item_anim_step = 11;
    for (selection, raw) in [0i64, 2].into_iter().enumerate() {
        g.item_sel = selection as i64;
        assert!(g.refresh_native_item_panel(idx));
        assert_eq!(
            g.native_item_panel_text.as_ref().unwrap().selected_raw_slot,
            raw,
            "compact {selection} did not select raw {raw}"
        );
        let panel = g.native_item_panel.clone().unwrap();
        let indexed = g.native_item_panel_base.clone();
        let art = g.native_item_panel_text.as_ref().unwrap().data.base.clone();
        set_runs(&g, vec![plain_run("outside", rect(0, 0, 8, 8)), plain_run("covered", rect(30, 250, 60, 280))]);
        assert!(g.draw_native_item_panel(&mut screen), "HD panel not drawn");
        let runs = hd_runs(&g);
        assert!(runs.iter().all(|r| r.text != "covered"), "covered text leaked through the item panel");
        let outside = runs.iter().any(|r| r.text == "outside");
        let selected_color = modern_hd_native_text_color(&g.native_ui_palette, 201);
        let selected = runs.iter().any(|r| r.color == selected_color);
        assert!(
            outside
                && selected
                && runs.len() > 1
                && Arc::ptr_eq(&panel, g.native_item_panel.as_ref().unwrap())
                && indexed == g.native_item_panel_base
                && art == g.native_item_panel_text.as_ref().unwrap().data.base
                && g.font.as_ref().unwrap().indexed_hd.is_none(),
            "missing selection/outer text or HD mutated the indexed snapshot"
        );
    }
    set_runs(&g, Vec::new());
    g.item_anim_step = 0;
    assert!(g.draw_native_item_panel(&mut screen) && hd_runs(&g).is_empty(), "HD text leaked into indexed opening");
    g.clear_native_item_panel();
    assert!(g.native_item_panel_text.is_none(), "closed snapshot retained");
}

/// Go `TestModernHDItemEmptyAndEquipRollbackKeepSnapshot` 的空面板部分：沒有物品的面板發布「沒有選取」的快照，
/// 狀態文字仍在。商店裝備的回滾部分屬 `r8`（`rebuildNativeItemPanelContents`）。
#[test]
fn item_empty_panel_publishes_an_unselected_snapshot_with_status_text() {
    let Some((mut g, mut screen, mut unit)) = status_game() else { return };
    unit.inventory_slots = vec![0xff; 8].into();
    unit.native_inventory_flags = vec![0x80; 8].into();
    let idx = install_unit(&mut g, unit);
    assert!(g.prepare_native_item_panel_mode(idx, true), "empty panel not prepared");
    assert_eq!(
        g.native_item_panel_text.as_ref().unwrap().selected_raw_slot,
        -1,
        "empty panel did not publish an unselected snapshot"
    );
    prepare_hd_church_text(&mut g);
    g.item_anim_step = 11;
    assert!(g.draw_native_item_panel(&mut screen) && !hd_runs(&g).is_empty(), "empty panel lost status text");
}

/// Go `TestModernHDItemOcclusionKeepsExactlyTheOuterArea`。
#[test]
fn item_occlusion_keeps_exactly_the_outer_area() {
    let covered = rect(20, 30, 80, 70);
    let mut g = Game { modern_hd_text: Some(ModernHDTextFrame::default()), ..Default::default() };
    set_runs(&g, vec![plain_run("same", rect(0, 0, 100, 100))]);
    g.clear_modern_hd_text_region(covered);
    let runs = hd_runs(&g);
    let mut area = 0;
    for (i, r) in runs.iter().enumerate() {
        assert!(rect_empty(&rect_intersect(r.clip, covered)) && r.text == "same", "opaque region or text changed");
        area += rect_dx(&r.clip) * rect_dy(&r.clip);
        for other in &runs[..i] {
            assert!(rect_empty(&rect_intersect(r.clip, other.clip)), "outer text would be rendered twice");
        }
    }
    assert_eq!(area, 10000 - 60 * 40, "outer text area was lost");
}

/// 只開 HD 美術（F2）：沒有 HD 文字層，面板區域畫原生像素，外加 HD 頭像（Rust 新增，對應 Go 的
/// `drawModernBattlePlayerStatus` 與 `addModernHDPanelPortrait`）。
#[test]
fn art_only_status_and_item_panels_draw_native_pixels_and_add_the_hd_portrait() {
    let Some((mut g, mut screen, unit)) = status_game() else { return };
    let hd_head = Arc::new(Picture::from_nrgba(480, 480, &[200, 30, 40, 255].repeat(480 * 480)));
    let mut set = ModernStoryPortraitSet { has_hd: true, ..Default::default() };
    set.portraits.insert(0, ModernStoryPortraitFrame { image: None, hd_image: Some(hd_head) });
    g.modern_story_portraits = Some(set);
    art_only(&mut g);
    let idx = install_unit(&mut g, unit.clone());
    // 道具面板：十二格中每一格的三個區塊各有頭像裁切，完整面板時整張 80×80。
    assert!(g.prepare_native_item_panel(idx));
    g.item_anim_step = 11;
    g.modern_hd_panel_portraits.clear();
    assert!(g.draw_native_item_panel(&mut screen));
    assert!(g.modern_hd_text.is_none());
    assert_eq!(g.modern_hd_panel_portraits.len(), 1, "完整面板應有一張面板頭像");
    let overlay = &g.modern_hd_panel_portraits[0];
    assert_eq!(overlay.rect, rect(16, 20, 176, 180));
    assert!(overlay.portrait.as_ref().is_some_and(|p| p.hd_image.is_some()) && !overlay.mirror_x);
    // 圖層：完整頭像不裁切（`clip == rect`）。
    let layers = g.window_layers();
    assert!(layers.iter().any(|layer| layer.rect == overlay.rect), "面板頭像沒有進外殼圖層");
    // 開啟動畫中途：頭像裁切跟著 memmove 目的地，只畫可見部分。
    g.item_anim_step = 5;
    g.modern_hd_panel_portraits.clear();
    assert!(g.draw_native_item_panel(&mut screen));
    for overlay in &g.modern_hd_panel_portraits {
        assert!(rect_in(overlay.clip, overlay.rect) || !rect_empty(&rect_intersect(overlay.clip, overlay.rect)));
    }
    // 戰場狀態面板：只開 HD 美術時原生面板以 2 倍畫在 HD 世界上，頭像同樣疊上。
    g.clear_native_item_panel();
    let (data, status, commands) = g.prepare_native_unit_status_data(Some(&unit)).expect("status source");
    let steady = native_church_panel_frame(&vec![0; 64000], &status, 0).unwrap();
    g.native_player_status = Some(NativePlayerStatusState {
        data: Some(data),
        source: vec![0; 64000],
        status,
        commands,
        steady,
        phase: "status".into(),
        ..Default::default()
    });
    g.modern_hd_panel_portraits.clear();
    g.draw_native_player_status(&mut screen);
    assert!(g.native_player_status.as_ref().unwrap().drawn);
    assert_eq!(g.modern_hd_panel_portraits.len(), 1, "戰場狀態面板應有 HD 頭像");
    assert!(g.modern_hd_text.is_none(), "只開 HD 美術不該有 HD 文字層");
    // 原版模式（沒有主題、介面原版）：沒有頭像、沒有 HD 路徑。
    g.modern_story_portraits = None;
    g.modern_hd_panel_portraits.clear();
    g.native_player_status.as_mut().unwrap().drawn = false;
    g.draw_native_player_status(&mut screen);
    assert!(g.modern_hd_panel_portraits.is_empty());
    assert!(g.native_player_status.as_ref().unwrap().drawn);
}

// ---- 列標籤、外框與暫換 ----

/// Go `itemPanelValuesTestSource`：真正的面板素材、全零底圖與一份有血條的紀錄。
fn panel_source() -> Option<(NativeUnitStatusData, ColorPalette, Font)> {
    if !cjk_font_available() {
        return None;
    }
    test_support::input("FD2_ASSET_PACK", "ui/fdother_005_item_panel/resource.json")?;
    test_support::input("FD2_REMAKE_ASSETS", "data/native_item_effect_rows.json")?;
    let ui = load_native_class_ui_assets().expect("loadNativeClassUIAssets")?;
    let assets = battle::load_native_item_panel_data_assets(&separated_asset_path("")).expect("面板素材");
    let mut d = NativeUnitStatusData { base: vec![0; 64000], assets, ..Default::default() };
    battle::render_native_item_panel_base_resources(
        &separated_asset_path(""),
        &separated_asset_path("portraits"),
        0,
        &mut d.base,
    )
    .unwrap();
    d.record = vec![0; 80];
    for (at, value) in [(64, 50u16), (66, 100), (68, 25), (70, 50)] {
        d.record[at..at + 2].copy_from_slice(&value.to_le_bytes());
    }
    Some((d, ui.palette, load_font()?))
}

/// Go `realHDRowLabelItems`：每種列標籤（+AP、+DP、+HP、+MP）各一件真的道具。
fn real_row_label_items(rows: &[u8]) -> [u8; 4] {
    let size = battle::NATIVE_ITEM_EFFECT_ROW_SIZE as usize;
    let mut ids = [0usize; 4];
    for id in 1..rows.len() / size {
        let r = &rows[id * size..];
        let kind = match () {
            _ if r[0] < 0x15 => 0,
            _ if r[0] < 0x20 => 1,
            _ if r[0] == 0x20 && r[13] == 5 => 2,
            _ if r[0] == 0x20 && r[13] == 11 => 3,
            _ => continue,
        };
        if ids[kind] == 0 {
            ids[kind] = id;
        }
    }
    assert!(ids.iter().all(|&id| id != 0), "real item row kind unavailable {ids:?}");
    ids.map(|id| id as u8)
}

/// Go `mixedHDRowLabelData`。
fn mixed_row_label_data(source: &NativeUnitStatusData) -> NativeUnitStatusData {
    let mut d = source.clone();
    (d.item_chrome, d.item_values, d.row_labels, d.item_icons) = (None, None, None, None);
    d.item_rows = battle::load_native_item_effect_row_prefix(&asset_path("assets/data/native_item_effect_rows.json"))
        .expect("effect rows");
    let ids = real_row_label_items(&d.item_rows);
    for i in 0..8 {
        // Equip only the first weapon and armor, never consumables.
        let flag = if i < 2 { 0x40 } else { 0 };
        (d.record[10 + 2 * i], d.record[11 + 2 * i]) = (flag, ids[i % 4]);
    }
    d.command_book = battle::load_native_command_records(&asset_path("assets/spells.json")).expect("command records");
    d.command_ids = (0..12).collect();
    d
}

/// Go `TestModernHDRowLabelSourcesAndLayout`。
#[test]
fn row_label_sources_and_layout() {
    let Some((base, palette, mut font)) = panel_source() else { return };
    let mut d = mixed_row_label_data(&base);
    let art = prepare_modern_hd_item_row_labels(&d.source(), &palette, Some(&mut font), None).unwrap();
    for (mode, pic) in [art.items.as_ref(), art.commands.as_ref()].into_iter().enumerate() {
        let pic = pic.expect("missing full bottom artwork");
        assert_eq!(pic.picture.bounds(), rect(0, 0, 1860, 594), "missing full bottom artwork {mode}");
        let count = if mode == 1 { 12 } else { 8 };
        let fields: Vec<Rectangle> = (0..count)
            .map(|i| {
                let (x, y, width) = if mode == 1 {
                    (68 + 100 * (i / 4), 108 + 22 * (i % 4), 20)
                } else {
                    (110 + 150 * (i / 4), 107 + 22 * (i % 4), 21)
                };
                rect(x, y, x + width, y + 8)
            })
            .collect();
        let pixels = pic.picture.read_pixels();
        for y in 0..594i64 {
            for x in 0..1860i64 {
                let (px, py) = (x / 6 + 5, y / 6 + 94);
                let inside = fields.iter().any(|f| px >= f.min.x && px < f.max.x && py >= f.min.y && py < f.max.y);
                assert_eq!(
                    (pixels[((y * 1860 + x) * 4 + 3) as usize] != 0),
                    inside,
                    "row labels escape source geometry {mode} ({px},{py})"
                );
            }
        }
    }
    // Raw inventory holes compact only the display, not the stored slots.
    for slot in [0usize, 2, 3, 5, 6] {
        d.record[10 + 2 * slot] = 0x80;
    }
    d.command_ids.clear();
    let art = prepare_modern_hd_item_row_labels(&d.source(), &palette, Some(&mut font), None).unwrap();
    assert!(art.commands.is_none() && art.items.is_some(), "compacted row source");
    let opaque =
        art.items.as_ref().unwrap().picture.read_pixels().as_chunks::<4>().0.iter().filter(|p| p[3] == 255).count();
    assert_eq!(opaque, 3 * 21 * 8 * 36, "raw holes did not compact to exactly three labels");
    for i in 0..8 {
        d.record[10 + 2 * i] = 0x80;
    }
    let art = prepare_modern_hd_item_row_labels(&d.source(), &palette, Some(&mut font), None).unwrap();
    assert!(art.items.is_none() && art.commands.is_none(), "empty panel retains prior row labels");
}

/// Go `TestModernHDRowLabelFreezeAndAtomicTheme`。
#[test]
fn row_label_freeze_and_atomic_theme() {
    let Some((base, palette, mut font)) = panel_source() else { return };
    let mut d = mixed_row_label_data(&base);
    let art = prepare_modern_hd_item_row_labels(&d.source(), &palette, Some(&mut font), None).unwrap();
    d.row_labels = Some(art.clone());
    d.record[11] += 1;
    assert!(
        prepare_modern_hd_item_row_labels(&d.source(), &palette, Some(&mut font), d.row_labels.as_ref()).is_err(),
        "changed row source accepted"
    );
    d.record[11] -= 1;
    let got = prepare_modern_hd_item_row_labels(&d.source(), &palette, Some(&mut font), d.row_labels.as_ref()).unwrap();
    assert!(Arc::ptr_eq(&got, &art), "restored frozen row source");
    // 一個壞的擁有者讓整個暫換失敗：好的擁有者沒有半發布。
    let mut bad = d.clone();
    bad.record = Vec::new();
    let mut g = Game {
        font: Some(font.clone()),
        native_ui_palette: palette.clone(),
        native_item_panel_text: Some(NativeItemPanelTextData { data: d.clone(), selected_raw_slot: -1 }),
        native_player_status: Some(NativePlayerStatusState { data: Some(bad), ..Default::default() }),
        ..Default::default()
    };
    let set = ModernStoryPortraitSet { has_hd: true, ..Default::default() };
    assert!(g.stage_modern_hd_item_panels(Some(&set)).is_err(), "failed theme partly published row art");
    let kept = &g.native_item_panel_text.as_ref().unwrap().data;
    assert!(kept.row_labels.as_ref().is_some_and(|rows| Arc::ptr_eq(rows, &art)) && kept.item_values.is_none());
    for kind in ["shape", "record", "book", "overflow", "palette"] {
        let (base, palette, mut font) = panel_source().unwrap();
        let mut d = mixed_row_label_data(&base);
        let mut colors = palette.clone();
        match kind {
            "shape" => {
                let cells = d.assets.raw_cells.as_mut().unwrap();
                cells.get_mut(&92).unwrap().width += 1;
            }
            "record" => d.record.truncate(79),
            "book" => d.command_book.clear(),
            "overflow" => d.command_ids.push(12),
            _ => colors[73] = ColorRgba::default(),
        }
        assert!(
            prepare_modern_hd_item_row_labels(&d.source(), &colors, Some(&mut font), None).is_err(),
            "invalid row source accepted {kind}"
        );
    }
}

/// Go `TestModernHDStatusSnapshotKeepsEmptyCommandCache`。
#[test]
fn status_snapshot_keeps_empty_command_cache() {
    for empty_book in [false, true] {
        let Some((base, palette, font)) = panel_source() else { return };
        let mut d = mixed_row_label_data(&base);
        d.command_ids = battle::Unit::default().native_command_ids();
        if empty_book {
            d.command_book = Vec::new();
        }
        let mut g = Game {
            font: Some(font),
            native_ui_palette: palette.clone(),
            modern_story_portraits: Some(ModernStoryPortraitSet { has_hd: true, ..Default::default() }),
            ..Default::default()
        };
        assert!(g.preflight_modern_hd_item_panel(&mut d, &palette), "empty command panel preflight {}", g.load_err);
        let cached = d.row_labels.clone().expect("preflight rows");
        let mut transition =
            snapshot_native_status_transition(&vec![0; 64000], Some(&d), NATIVE_STATUS_OPENING, false).unwrap();
        g.modern_hd_text = Some(ModernHDTextFrame::default());
        assert!(
            g.ensure_modern_hd_item_panel_chrome(&mut transition.data, &palette),
            "unchanged empty command snapshot rejected {}",
            g.load_err
        );
        assert!(
            transition.data.row_labels.as_ref().is_some_and(|rows| Arc::ptr_eq(rows, &cached))
                && cached.commands.is_none()
                && transition.data.command_ids.is_empty(),
            "snapshot changed empty commands or discarded frozen art"
        );
        g.native_player_status = Some(NativePlayerStatusState {
            data: Some(d.clone()),
            text: Some(transition.clone()),
            ..Default::default()
        });
        let set = ModernStoryPortraitSet { has_hd: true, ..Default::default() };
        let staged = g.stage_modern_hd_item_panels(Some(&set)).expect("theme staging rejected empty command owner");
        assert!(staged.len() >= 2);
        staged.publish(&mut g);
        let after = g.native_player_status.as_ref().unwrap().text.as_ref().unwrap();
        assert!(
            after.data.row_labels.as_ref().is_some_and(|rows| Arc::ptr_eq(rows, &cached)),
            "theme staging replaced unchanged row cache"
        );
    }
}

/// Go `TestModernHDItemPanelChromeFreezeAndStaging`。
#[test]
fn chrome_freeze_and_staging() {
    let Some((mut d, palette, _)) = panel_source() else { return };
    let chrome = prepare_modern_hd_item_panel_chrome(&d.source(), &palette, None).unwrap();
    d.item_chrome = Some(chrome.clone());
    let check = |d: &NativeUnitStatusData| {
        assert!(
            prepare_modern_hd_item_panel_chrome(&d.source(), &palette, d.item_chrome.as_ref()).is_err()
                && d.item_chrome.as_ref().is_some_and(|c| Arc::ptr_eq(c, &chrome)),
            "changed source accepted or replaced frozen owner"
        );
    };
    d.base[0] ^= 1;
    check(&d);
    d.base[0] ^= 1;
    let cells = d.assets.raw_cells.as_mut().unwrap();
    let original = cells.get(&13).cloned().unwrap();
    cells.get_mut(&13).unwrap().pixels[0] ^= 1;
    check(&d);
    d.assets.raw_cells.as_mut().unwrap().insert(13, original);
    let height = d.assets.item_panel_bottom.height;
    d.assets.item_panel_bottom.height = 102;
    check(&d);
    d.assets.item_panel_bottom.height = height;
    let restored = prepare_modern_hd_item_panel_chrome(&d.source(), &palette, d.item_chrome.as_ref()).unwrap();
    assert!(Arc::ptr_eq(&restored, &chrome), "restored source");
    let mut bad = d.clone();
    bad.base = Vec::new();
    let mut g = Game {
        native_item_panel_text: Some(NativeItemPanelTextData { data: d.clone(), selected_raw_slot: -1 }),
        native_ui_palette: palette.clone(),
        native_player_status: Some(NativePlayerStatusState { data: Some(bad), ..Default::default() }),
        ..Default::default()
    };
    let set = ModernStoryPortraitSet { has_hd: true, ..Default::default() };
    assert!(g.stage_modern_hd_item_panels(Some(&set)).is_err(), "failed theme preflight partly published");
    assert!(
        g.native_item_panel_text.as_ref().unwrap().data.item_chrome.as_ref().is_some_and(|c| Arc::ptr_eq(c, &chrome))
    );
    assert!(g.stage_modern_hd_item_panels(None).is_ok(), "pixel mode blocked");
    g.native_player_status = None;
    g.native_item_panel_text.as_mut().unwrap().data.item_chrome = None;
    let staged = g.stage_modern_hd_item_panels(Some(&set)).expect("staging");
    assert!(g.native_item_panel_text.as_ref().unwrap().data.item_chrome.is_none(), "staging published early");
    staged.publish(&mut g);
    assert!(g.native_item_panel_text.as_ref().unwrap().data.item_chrome.is_some(), "staging did not publish");
    for broken in [
        NativeUnitStatusData::default(),
        NativeUnitStatusData { base: vec![0; 20], ..Default::default() },
        NativeUnitStatusData {
            base: vec![0; 64000],
            assets: battle::NativeItemPanelDataAssets { raw_cells: Some(BTreeMap::new()), ..Default::default() },
            ..Default::default()
        },
    ] {
        assert!(
            prepare_modern_hd_item_panel_chrome(&broken.source(), &palette, None).is_err(),
            "missing source accepted"
        );
    }
}

/// HD 介面開著的預檢（`preflightModernHDItemPanel`）：介面不是 HD 時什麼都不做，是 HD 時備齊四個快取，失敗回 false。
#[test]
fn hd_interface_preflight_prepares_the_frozen_caches() {
    let Some((base, palette, font)) = panel_source() else { return };
    let mut d = mixed_row_label_data(&base);
    let mut g = Game { font: Some(font), native_ui_palette: palette.clone(), ..Default::default() };
    g.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
    assert!(g.preflight_modern_hd_item_panel(&mut d, &palette));
    assert!(d.item_chrome.is_none() && d.item_values.is_none(), "原版介面不備 HD 快取");
    g.interface_mode = PLAYER_INTERFACE_HD.into();
    assert!(g.preflight_modern_hd_item_panel(&mut d, &palette), "{}", g.load_err);
    assert!(d.item_chrome.is_some() && d.item_values.is_some() && d.row_labels.is_some(), "HD 介面沒有備齊快取");
    // 外框快取在來源被換掉後失敗即關閉，並寫 `loadErr`。
    d.base[0] ^= 1;
    assert!(!g.preflight_modern_hd_item_panel(&mut d, &palette));
    assert!(g.load_err.contains("changed frozen source"), "{}", g.load_err);
}
