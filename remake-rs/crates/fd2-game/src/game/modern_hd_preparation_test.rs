//! #330 第三片：整備的 HD 美術（F2，`modernStoryPortraits`；`modernHDText` 為 nil）。
//!
//! 已移植（CPU，不依賴 HD 文字層）：
//! - Go `modern_hd_preparation_transition_test.go` 的 `TestModernHDPreparationTransitionRecipesMatchNativeFrames`
//!   （重播配方與原生畫格相同；HD 文字的繪圖分段不移植）、`TestModernHDPreparationWholeJobMatchesNativeFrames`、
//!   `TestModernHDPreparationTransitionInvalidRecipeKeepsNativeJob` 的 F2 版本、
//!   `TestModernHDPreparationBackgroundFrozenSourceAndFallback` 的 F2 部分（凍結來源與失敗即關閉）。
//! - Go `modern_hd_preparation_roster_test.go` 的 `verifyPreparationRosterCPU` 的計畫部分（HD 人物位置與變暗）。
//! - Go `modern_hd_preparation_dialogue_test.go` 的 `TestNativePreparationPortraitLayoutUsesOriginalBlit` 與頭像疊層
//!   （`verifyPreparationDialogueCPU` 的 HD75 頭像與裁切）。
//!
//! HD 文字層與 HD 介面（人數與狀態面板、金框游標、對話框外框與按鈕、`modernTownTextOutsideWrites`）的測試在
//! `modern_hd_preparation_hd_test.rs`；全部 `*GPU` 測試與截圖收據未移植。
//!
//! 需要原版素材包（`FD2_ASSET_PACK`），缺檔時略過。

use super::*;
use crate::game::modern_hd_facility_test_support::*;

pub(super) fn art_set() -> ModernStoryPortraitSet {
    let mut set = facility_set([20, 60, 100]);
    set.map_sprites_hd.insert(50, (0..4).map(|_| Some(cursor_sprite())).collect());
    set
}

/// 能通過 `native_item_panel_record_for_unit` 的隊員（整備名冊要畫狀態面板）。
pub(super) fn prep_unit(key: i64) -> battle::Unit {
    let mut unit = battle::Unit::default();
    (unit.map_selector_key, unit.has_map_selector_key) = (key, true);
    (unit.has_native_record_byte6, unit.has_native_record_race, unit.has_native_record_class) = (true, true, true);
    unit.has_native_record_byte8 = true;
    unit.inventory_slots = vec![0; 8].into();
    unit.native_inventory_flags = vec![0x80; 8].into();
    unit
}

pub(super) fn opaque_cells(screen: &Picture) -> Vec<bool> {
    (0..64000).map(|i| screen.pix[(((i / 320 * 2) * 640 + (i % 320) * 2) * 4 + 3) as usize] == 255).collect()
}

pub(super) fn finish_job(game: &mut Game) {
    for _ in 0..64 {
        let Some(job) = game.native_class_ui_job.as_mut() else {
            return;
        };
        job.drawn = true;
        game.step_native_class_ui_lifecycle(GameInstant(0));
    }
    panic!("整備轉場沒有結束");
}

/// 來自城鎮的整備（選項 2、脈動 3、圖示組 50）：成員 7（隊首）、8、9；名冊是 8 與 9，8 已選為出戰。
pub(super) fn town_prep_game(variant: i64, set: Option<ModernStoryPortraitSet>) -> Option<Game> {
    let mut game = town_game(variant, set, 50)?;
    (game.camp_sel, game.native_town_ui_pulse) = (2, 3);
    game.capture_native_town_caller();
    assert!(game.prep_town_source.is_some() && game.prep_prompt_source.len() == 64000, "城鎮來源擷取失敗");
    let nodes = BTreeMap::from([
        (
            "town".to_string(),
            campaign::Node { r#type: "town".into(), native_town_variant: Some(variant), ..Default::default() },
        ),
        (
            "prep".to_string(),
            campaign::Node {
                r#type: "preparation".into(),
                cancel: "town".into(),
                party_limit: 15,
                ..Default::default()
            },
        ),
    ]);
    game.camp = Some(campaign::new_runner(&campaign::Campaign { start: "town".into(), nodes, ..Default::default() }));
    game.camp.as_mut().unwrap().cur = "prep".into();
    game.party_join_order = vec![7, 8, 9];
    game.party_roster = BTreeMap::from([(7, prep_unit(50)), (8, prep_unit(50)), (9, prep_unit(50))]);
    game.native_preparation_ui = Some(load_native_preparation_ui_assets().expect("整備素材").unwrap());
    let node = game.camp.as_ref().unwrap().node().cloned();
    game.setup_preparation(node.as_ref());
    finish_job(&mut game);
    assert_eq!(game.prep_ids, vec![8, 9]);
    game.prep_selecting = true;
    game.party_deploy = BTreeMap::from([(8, true)]);
    Some(game)
}

/// 單獨的整備（黑底、沒有城鎮來源）：只畫確認對話框。
pub(super) fn standalone_prep_game(set: Option<ModernStoryPortraitSet>) -> Option<Game> {
    let mut game = town_prep_game(0, None)?;
    let nodes = BTreeMap::from([(
        "prep".to_string(),
        campaign::Node { r#type: "preparation".into(), party_limit: 15, ..Default::default() },
    )]);
    game.camp = Some(campaign::new_runner(&campaign::Campaign { start: "prep".into(), nodes, ..Default::default() }));
    game.modern_story_portraits = set;
    let node = game.camp.as_ref().unwrap().node().cloned();
    game.setup_preparation(node.as_ref());
    finish_job(&mut game);
    assert!(game.prep_town_source.is_none() && *game.prep_prompt_source == vec![0u8; 64000]);
    Some(game)
}

pub(super) fn begin(game: &mut Game, kind: &str, closing: bool) {
    let after: Option<Box<dyn FnOnce(&mut Game) + Send>> = closing.then(|| Box::new(|_: &mut Game| {}) as _);
    match (kind, closing) {
        ("required", _) => game.begin_native_preparation_required(after).unwrap(),
        ("confirmation", _) => game.begin_native_preparation_confirmation(after).unwrap(),
        (_, true) => assert!(game.begin_native_preparation_prompt_closing(after)),
        (_, false) => assert!(game.begin_native_preparation_prompt_opening()),
    }
}

/// Go：`TestNativePreparationPortraitLayoutUsesOriginalBlit`：75 號頭像的雜湊、版面與原生對話框的鏡像貼法。
#[test]
fn preparation_portrait_layout_uses_the_original_blit() {
    if crate::test_support::input("FD2_ASSET_PACK", "ui/fdother_010_town_label/resource.json").is_none() {
        return;
    }
    let ui = load_native_preparation_ui_assets().expect("整備素材").unwrap();
    assert!(preparation_portrait75_matches(Some(&ui)), "canonical DATO75 index fingerprint differs");
    assert!(!preparation_portrait75_matches(None));
    let (layout, mirror) = campaign::native_preparation_portrait_layout(&ui.portrait).unwrap();
    assert!(mirror && layout == rect(8, 115, 88, 195), "portrait layout changed: {layout:?} {mirror}");
    let frame =
        campaign::compose_native_preparation_confirmation_dialogue(&[0u8; 64000], &ui.dialogue, &ui.portrait).unwrap();
    for y in 0..80 {
        for x in 0..80 {
            let at = ((layout.min.y + y) * 320 + layout.min.x + x) as usize;
            assert_eq!(
                frame[at],
                ui.portrait.pixels[(y * 80 + 79 - x) as usize],
                "native portrait projection ({x},{y})"
            );
        }
    }
    let mut bad = ui.portrait.clone();
    bad.width -= 1;
    assert!(campaign::native_preparation_portrait_layout(&bad).is_err(), "invalid portrait shape accepted");
    let mut wrong = ui.clone();
    wrong.portrait.pixels[0] ^= 1;
    assert!(!preparation_portrait75_matches(Some(&wrong)));
}

/// Go：`TestModernHDPreparationTransitionRecipesMatchNativeFrames` 與 `...WholeJobMatchesNativeFrames`
/// 的配方部分：每一格的重播配方與原生畫格逐位元組相同，live 狀態改動不影響已建立的工作。
#[test]
fn transition_recipes_match_native_frames() {
    for kind in ["record", "departure", "confirmation", "required"] {
        for closing in [false, true] {
            let Some(mut game) = standalone_prep_game(None) else { return };
            if kind == "departure" {
                let nodes = BTreeMap::from([(
                    "prep".to_string(),
                    campaign::Node { r#type: "preparation".into(), cancel: "town".into(), ..Default::default() },
                )]);
                game.camp = Some(campaign::new_runner(&campaign::Campaign {
                    start: "prep".into(),
                    nodes,
                    ..Default::default()
                }));
            }
            if kind == "required" {
                game.prep_required_missing = Some(1);
            }
            begin(&mut game, kind, closing);
            let job = game.native_class_ui_job.as_ref().expect("轉場工作");
            let d = job.preparation_text.clone().expect("重播配方");
            let font = d.assets.status.font.clone();
            let name = format!("{kind} closing={closing}");

            // 問句階段（`compose`）：落在 [start, start+4) 的畫格與原生畫格相同，其餘不是問句階段。
            // 必要角色提示的收合畫格刻意不含問句（Go 的測試同樣略過），只由整個工作的重播驗證。
            for (i, frame) in job.frames.iter().enumerate().filter(|_| !(kind == "required" && closing)) {
                let composed = d.compose(i as i64, font.as_ref());
                let active = (i as i64) >= d.start
                    && (i as i64) < d.start + 4
                    && (d.kind != NATIVE_PREPARATION_REQUIRED_QUESTION || i as i64 == d.start);
                assert_eq!(composed.is_some(), active, "{name} frame {i}");
                if let Some(composed) = composed {
                    assert_eq!(&composed, frame, "{name} frame {i}");
                }
            }
            // 整個工作（`composeFrame`）：每一格、收合工作的還原畫面都與原生畫格相同；超出範圍或底圖不是整張都拒收。
            for (i, frame) in job.frames.iter().enumerate() {
                assert_eq!(
                    d.compose_frame(i as i64, &d.source, font.as_ref()).as_ref(),
                    Some(frame),
                    "{name} whole {i}"
                );
            }
            if closing {
                let restore = d.compose_frame(job.frames.len() as i64, &d.source, font.as_ref());
                assert_eq!(restore.as_ref(), Some(&job.restore), "{name} restore");
            }
            for index in [-1, job.frames.len() as i64 + 1] {
                assert!(d.compose_frame(index, &d.source, font.as_ref()).is_none(), "{name} index {index}");
            }
            assert!(d.compose_frame(0, &d.source[..63999], font.as_ref()).is_none(), "{name} short source");

            // live 狀態改動不影響已建立的配方。
            let before: Vec<_> =
                (0..job.frames.len() as i64).map(|i| d.compose_frame(i, &d.source, font.as_ref())).collect();
            Arc::make_mut(&mut game.prep_prompt_source)[0] ^= 255;
            game.prep_required_missing = None;
            let after: Vec<_> =
                (0..job.frames.len() as i64).map(|i| d.compose_frame(i, &d.source, font.as_ref())).collect();
            assert_eq!(before, after, "{name} 配方跟著 live 狀態變了");
        }
    }
}

/// 確認與必要角色提示的工作也帶配方（Go `native_preparation_ui.go:279`、`:294`、`:399`、`:424`）。
#[test]
fn every_preparation_transition_job_carries_its_recipe() {
    for (kind, closing, start, count) in [
        ("record", false, 6, 10),
        ("record", true, 0, 9),
        ("confirmation", false, 6, 10),
        ("confirmation", true, 0, 9),
        ("required", false, 6, 7),
        ("required", true, 0, 5),
    ] {
        let Some(mut game) = standalone_prep_game(None) else { return };
        if kind == "required" {
            game.prep_required_missing = Some(1);
        }
        begin(&mut game, kind, closing);
        let job = game.native_class_ui_job.as_ref().unwrap();
        let d = job.preparation_text.as_ref().unwrap_or_else(|| panic!("{kind} closing={closing} 沒有配方"));
        assert_eq!((d.start, d.closing, job.frames.len()), (start, closing, count), "{kind} closing={closing}");
        assert_eq!(d.kind == NATIVE_PREPARATION_REQUIRED_QUESTION, kind == "required");
        assert_eq!(d.kind == NATIVE_PREPARATION_CONFIRM_QUESTION, kind == "confirmation");
    }
}

/// 原版模式：城鎮來源的整備畫面與轉場都是原版畫格，沒有 HD 場景、頭像或名冊疊層。
#[test]
fn original_mode_preparation_is_native() {
    let Some(mut game) = town_prep_game(2, None) else { return };
    let mut screen = Picture::new_image(640, 400);
    assert!(game.draw_native_preparation(&mut screen));
    let (frame, ok) = game.compose_native_preparation_stable_frame();
    assert!(ok);
    let mut want = Picture::new_image(640, 400);
    game.present_native_class_frame(&mut want, &frame);
    assert_eq!(screen, want);
    assert!(game.modern_hd_scene.is_none() && game.preparation_roster_hd.is_none() && game.modern_hd_overlay.is_none());
    assert!(game.window_layers().is_empty() && game.window_portrait().is_none());
    // 轉場：每一格都是原生畫格。
    game.prep_selecting = false;
    begin(&mut game, "record", false);
    for index in 0..10 {
        game.native_class_ui_job.as_mut().unwrap().frame = index;
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_class_ui_job(&mut screen));
        let frame = game.native_class_ui_job.as_ref().unwrap().frames[index as usize].clone();
        let mut want = Picture::new_image(640, 400);
        game.present_native_class_frame(&mut want, &frame);
        assert_eq!(screen, want, "frame {index}");
        assert!(game.modern_hd_scene.is_none() && game.modern_hd_overlay.is_none());
    }
}

/// F2：整備名冊疊在城鎮 HD 場景上，名冊人物換成 HD 人物（出戰者原色、其餘變暗），原生畫格不畫名冊人物。
#[test]
fn f2_roster_draws_hd_units_over_the_town_scene() {
    for variant in 0..3 {
        let set = art_set();
        let Some(mut game) = town_prep_game(variant, Some(set.clone())) else { return };
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_preparation(&mut screen));

        let overlay = game.modern_hd_scene.as_ref().unwrap_or_else(|| panic!("variant {variant} 沒有場景"));
        assert!(Arc::ptr_eq(overlay.scene.as_ref().unwrap(), &set.facility_scenes[&[11, 61, 62][variant as usize]]));
        assert_eq!((overlay.source, overlay.dest), (rect(0, 0, 312 * 6, 192 * 6), Point { x: 8, y: 8 }));
        assert!(overlay.departure.is_none());
        let cursor = overlay.cursor.expect("城鎮游標跟凍結來源");
        assert_eq!((cursor.group, cursor.frame), (50, 1));

        // 原生畫格：名冊人物不畫（HD 人物在上層），游標照畫；前景遮罩是兩種底圖填色下的相同像素。
        let source = game.prep_prompt_source.clone();
        let town = game.prep_town_source.clone().unwrap();
        let mut layers: [Vec<u8>; 2] = Default::default();
        for (layer, fill) in layers.iter_mut().zip([0u8, 255]) {
            let (background, ok) = town.compose(Some(fill), false, town.font.as_ref());
            assert!(ok);
            let (composed, ok) = game.compose_native_preparation_on_parts(&background, false, true);
            assert!(ok);
            *layer = composed;
        }
        let want: Vec<bool> = layers[0].iter().zip(&layers[1]).map(|(a, b)| a == b).collect();
        assert_eq!(opaque_cells(&screen), want, "variant {variant} 前景遮罩");
        let (with_units, ok) = game.compose_native_preparation_on_parts(&source, true, true);
        let (without_units, ok2) = game.compose_native_preparation_on_parts(&source, false, true);
        assert!(ok && ok2 && with_units != without_units, "名冊人物沒有從原生畫格拿掉");
        assert_eq!(game.prep_prompt_source, source, "暫時換底圖沒有還原");

        // 名冊計畫：兩位成員，依位置與出戰狀態。
        let plan = game.preparation_roster_hd.as_ref().expect("名冊計畫");
        assert_eq!(plan.units.len(), 2);
        for (i, (unit, id)) in plan.units.iter().zip([8, 9]).enumerate() {
            let selected = game.party_deploy.get(&id).copied().unwrap_or(false);
            let (x, y) = fdother::native_preparation_roster_position(i as i64, selected, false).unwrap();
            assert_eq!(unit.rect, rect(x * 6, y * 6, (x + 24) * 6, (y + 24) * 6), "variant {variant} member {id}");
            assert_eq!((unit.group, unit.palette_band), (50, !selected));
        }
        let layers = game.window_layers();
        let above: Vec<_> = layers.iter().filter(|l| l.band == WindowLayerBand::BelowPortrait).collect();
        assert_eq!(above.len(), 2, "variant {variant}");
        assert_eq!(layers.iter().filter(|l| l.band == WindowLayerBand::BelowGame).count(), 2, "場景加城鎮游標");
        for (layer, unit) in above.iter().zip(&plan.units) {
            let (x, y) = (unit.rect.min.x / 3, unit.rect.min.y / 3);
            assert_eq!(layer.rect, rect(x, y, x + 48, y + 48));
            assert_eq!(layer.source, None);
        }
        // 出戰者原圖，沒出戰的乘 (0.55, 0.55, 0.6, 1)。
        let original = &plan.pictures[0];
        assert!(Arc::ptr_eq(&above[0].image, original), "出戰者不變暗");
        assert!(!Arc::ptr_eq(&above[1].image, &plan.pictures[1]));
        let (src, dst) = (&plan.pictures[1].pix[..4], &above[1].image.pix[..4]);
        assert_eq!(dst[0], (f32::from(src[0]) * 0.55).round() as u8);
        assert_eq!(dst[1], (f32::from(src[1]) * 0.55).round() as u8);
        assert_eq!(dst[2], (f32::from(src[2]) * 0.6).round() as u8);
        assert_eq!(dst[3], src[3]);
        // 變暗的圖有快取：下一次取同一張。
        assert!(Arc::ptr_eq(
            &game.window_layers().iter().filter(|l| l.band == WindowLayerBand::BelowPortrait).nth(1).unwrap().image,
            &above[1].image
        ));
    }
}

/// F2：隱藏條件與主題被換掉時不貼 HD 人物（Go `drawModernHDPreparationRoster` 的 `return` 條件）。
#[test]
fn roster_layers_hide_with_the_native_ui_state() {
    let Some(mut game) = town_prep_game(2, Some(art_set())) else { return };
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    let above = |g: &Game| g.window_layers().iter().filter(|l| l.band == WindowLayerBand::BelowPortrait).count();
    assert_eq!(above(&game), 2);
    for hide in ["confirm", "slots", "job", "transient", "status", "unselecting", "help", "white", "fade-out"] {
        let mut hidden = Game { ..Default::default() };
        std::mem::swap(&mut hidden, &mut game);
        match hide {
            "confirm" => hidden.prep_confirm = true,
            "slots" => hidden.prep_record_slots = true,
            "job" => hidden.native_class_ui_job = Some(NativeClassUIJob::default()),
            "transient" => hidden.transient_ui = true,
            "status" => hidden.native_player_status = Some(Default::default()),
            "unselecting" => hidden.prep_selecting = false,
            "help" => hidden.help_visible = true,
            "white" => hidden.native_full_dac_white = true,
            _ => hidden.fade = Some(StoryFade { out: true, t: 4, total: 4, ..Default::default() }),
        }
        let count = hidden.window_layers().iter().filter(|l| l.band == WindowLayerBand::BelowPortrait).count();
        assert_eq!(count, if hide == "fade-out" { 2 } else { 0 }, "{hide}");
        if hide == "fade-out" {
            assert!(hidden.window_layers().iter().all(|l| l.band == WindowLayerBand::BelowGame || l.brightness == 0.0));
        }
        std::mem::swap(&mut hidden, &mut game);
        match hide {
            "confirm" => game.prep_confirm = false,
            "slots" => game.prep_record_slots = false,
            "job" => game.native_class_ui_job = None,
            "transient" => game.transient_ui = false,
            "status" => game.native_player_status = None,
            "unselecting" => game.prep_selecting = true,
            "help" => game.help_visible = false,
            "white" => game.native_full_dac_white = false,
            _ => game.fade = None,
        }
    }
    // 主題換掉（人物圖不是計畫取用的那一張）：不貼。
    game.modern_story_portraits
        .as_mut()
        .unwrap()
        .map_sprites_hd
        .insert(50, (0..4).map(|_| Some(cursor_sprite())).collect());
    assert_eq!(above(&game), 0);
}

/// 失敗即關閉：人物圖缺或尺寸不對、來源或描述不符時畫原版整備畫面，不留 HD 場景與疊層。
#[test]
fn faults_fail_closed_to_the_native_preparation_frame() {
    for fault in ["missing-descriptor", "source-mismatch", "missing-hd", "geometry", "no-theme"] {
        let Some(mut game) = town_prep_game(2, Some(art_set())) else { return };
        match fault {
            "missing-descriptor" => game.prep_town_source = None,
            "source-mismatch" => Arc::make_mut(&mut game.prep_prompt_source)[0] ^= 255,
            "missing-hd" => {
                game.modern_story_portraits.as_mut().unwrap().map_sprites_hd.remove(&50);
            }
            "geometry" => {
                game.modern_story_portraits
                    .as_mut()
                    .unwrap()
                    .map_sprites_hd
                    .insert(50, vec![None, Some(flat_picture(72, 72, [1, 2, 3]))]);
            }
            _ => game.modern_story_portraits = None,
        }
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_preparation(&mut screen), "{fault}");
        assert!(game.modern_hd_scene.is_none() && game.load_err.is_empty(), "{fault}：{}", game.load_err);
        let (frame, ok) = game.compose_native_preparation_stable_frame();
        assert!(ok, "{fault}：原生畫格消失");
        if fault == "missing-hd" || fault == "geometry" || fault == "no-theme" {
            // 沒有 HD 人物：名冊計畫拒收，原生畫格照畫名冊人物。
            assert!(game.preparation_roster_hd.is_none() && game.window_layers().is_empty(), "{fault}");
            let mut want = Picture::new_image(640, 400);
            game.present_native_class_frame(&mut want, &frame);
            assert_eq!(screen, want, "{fault}");
        }
    }
    // 單獨的整備（黑底）不是城鎮：沒有場景。
    let Some(mut game) = standalone_prep_game(Some(art_set())) else { return };
    game.prep_selecting = true;
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    assert!(game.modern_hd_scene.is_none(), "黑色來源不能當城鎮");
}

/// F2：城鎮來源的整備轉場每一格疊在城鎮 HD 場景上，前景遮罩取自重播配方，不推進轉場、不改原生畫格快取。
#[test]
fn f2_transition_frames_use_the_town_scene() {
    for (kind, closing) in
        [("record", false), ("record", true), ("confirmation", false), ("confirmation", true), ("required", false)]
    {
        let set = art_set();
        let Some(mut game) = town_prep_game(2, Some(set.clone())) else { return };
        game.prep_selecting = false;
        if kind == "required" {
            game.prep_required_missing = Some(1);
        }
        begin(&mut game, kind, closing);
        let frames_before = game.native_class_ui_job.as_ref().unwrap().frames.clone();
        let total = frames_before.len() as i64 + i64::from(closing);
        for index in 0..total {
            {
                let job = game.native_class_ui_job.as_mut().unwrap();
                (job.frame, job.drawn) = (index, false);
            }
            game.modern_hd_scene = None;
            let mut screen = Picture::new_image(640, 400);
            assert!(game.draw_native_class_ui_job(&mut screen), "{kind} closing={closing} frame {index}");
            let job = game.native_class_ui_job.as_ref().unwrap();
            assert!(job.drawn && job.frame == index, "繪圖不得推進轉場");
            let overlay = game
                .modern_hd_scene
                .as_ref()
                .unwrap_or_else(|| panic!("{kind} closing={closing} frame {index} 沒有場景"));
            assert!(Arc::ptr_eq(overlay.scene.as_ref().unwrap(), &set.facility_scenes[&62]));
            // 前景遮罩：重播配方在兩種城鎮底圖填色下的相同像素；每個可見像素是原生畫格的像素。
            let d = job.preparation_text.clone().unwrap();
            let font = d.assets.status.font.clone();
            let town = d.town.clone().expect("凍結的城鎮來源");
            let mut layers: [Vec<u8>; 2] = Default::default();
            for (layer, fill) in layers.iter_mut().zip([0u8, 255]) {
                let (background, ok) = town.compose(Some(fill), false, town.font.as_ref());
                assert!(ok);
                *layer = d.compose_frame(index, &background, font.as_ref()).expect("配方");
            }
            let want: Vec<bool> = layers[0].iter().zip(&layers[1]).map(|(a, b)| a == b).collect();
            let cells = opaque_cells(&screen);
            assert_eq!(cells, want, "{kind} closing={closing} frame {index}");
            let native = if (index as usize) < job.frames.len() { &job.frames[index as usize] } else { &job.restore };
            let palette = game.native_class_ui.as_ref().unwrap().palette.clone();
            for (i, &opaque) in cells.iter().enumerate() {
                if opaque {
                    let c = palette[usize::from(native[i])];
                    let at = ((i / 320 * 2) * 640 + (i % 320) * 2) * 4;
                    assert_eq!(screen.pix[at..at + 4], [c.r, c.g, c.b, 255], "{kind} frame {index} cell {i}");
                }
            }
        }
        assert_eq!(game.native_class_ui_job.as_ref().unwrap().frames, frames_before, "HD 改了原生畫格快取");
    }
}

/// Go：`TestModernHDPreparationTransitionInvalidRecipeKeepsNativeJob` 的 F2 版本：配方無效時畫原生畫格並照常確認。
#[test]
fn invalid_recipe_keeps_the_native_job() {
    let Some(mut game) = town_prep_game(2, Some(art_set())) else { return };
    game.prep_selecting = false;
    begin(&mut game, "record", false);
    {
        let job = game.native_class_ui_job.as_mut().unwrap();
        job.frame = 6;
        job.preparation_text.as_mut().unwrap().kind = NativePreparationQuestionKind(255);
    }
    let mut screen = Picture::new_image(640, 400);
    assert!(!game.draw_modern_hd_preparation_transition(&mut screen));
    assert!(game.draw_native_class_ui_job(&mut screen));
    let job = game.native_class_ui_job.as_ref().unwrap();
    assert!(job.drawn && job.frame == 6 && game.modern_hd_scene.is_none());
    let mut want = Picture::new_image(640, 400);
    let frame = job.frames[6].clone();
    game.present_native_class_frame(&mut want, &frame);
    assert_eq!(screen, want);
}

/// F2：確認與必要角色提示換 HD 頭像（75 號）：位置跟轉場的位移、裁切在對話框範圍內；沒有的狀態不畫。
#[test]
fn f2_dialogue_shows_the_hd_portrait_with_the_native_shift_and_clip() {
    let mut set = art_set();
    let head = flat_picture(480, 480, [200, 30, 30]);
    set.portraits.insert(
        75,
        ModernStoryPortraitFrame { image: Some(flat_picture(80, 80, [1, 1, 1])), hd_image: Some(head.clone()) },
    );
    let Some(mut game) = town_prep_game(2, Some(set)) else { return };
    game.prep_selecting = false;
    begin(&mut game, "record", false);
    let (layout, mirror) = {
        let ui = game.native_preparation_ui.as_ref().unwrap();
        assert!(preparation_portrait75_matches(Some(ui)), "75 號頭像雜湊");
        campaign::native_preparation_portrait_layout(&ui.portrait).unwrap()
    };
    let job_frames = game.native_class_ui_job.as_ref().unwrap().frames.len();
    for index in 0..job_frames as i64 {
        game.native_class_ui_job.as_mut().unwrap().frame = index;
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_class_ui_job(&mut screen));
        let shift = if index < 6 { (5 - index) * 13 } else { 0 };
        let region = rect_intersect(rect(5, 112 + shift, 315, 198 + shift), rect(0, 0, 320, 200));
        let full = rect(layout.min.x * 2, (layout.min.y + shift) * 2, layout.max.x * 2, (layout.max.y + shift) * 2);
        let clip = rect(region.min.x * 2, region.min.y * 2, region.max.x * 2, region.max.y * 2);
        let overlay = game.modern_hd_overlay.as_ref().expect("頭像疊層");
        assert_eq!((overlay.rect, overlay.clip, overlay.mirror_x), (full, clip, mirror), "frame {index}");
        match game.window_portrait() {
            Some(portrait) => {
                let clipped = rect_intersect(full, clip);
                assert_eq!(portrait.rect, clipped, "frame {index}");
                assert_eq!(portrait.mirror_x, mirror);
                // 圖內取同比例的子範圍。
                let (dx, dy) = (full.max.x - full.min.x, full.max.y - full.min.y);
                assert_eq!(portrait.image.width, (clipped.max.x - clipped.min.x) * 480 / dx);
                assert_eq!(portrait.image.height, (clipped.max.y - clipped.min.y) * 480 / dy);
            }
            None => assert!(rect_empty(&rect_intersect(full, clip)), "frame {index}：頭像在範圍內卻沒有疊層"),
        }
    }
    // 最後一格（開完）頭像整張在範圍內，原圖不裁。
    game.native_class_ui_job.as_mut().unwrap().frame = job_frames as i64 - 1;
    assert!(game.draw_native_class_ui_job(&mut Picture::new_image(640, 400)));
    let portrait = game.window_portrait().expect("頭像");
    assert!(Arc::ptr_eq(&portrait.image, &head));
    assert_eq!(portrait.rect, game.modern_hd_overlay.as_ref().unwrap().rect);

    // 沒有頭像或雜湊不符：不畫。
    game.modern_story_portraits.as_mut().unwrap().portraits.remove(&75);
    assert!(game.draw_native_class_ui_job(&mut Picture::new_image(640, 400)));
    assert!(game.modern_hd_overlay.is_none());
}

/// F2：單獨的整備（黑底）的確認與必要角色提示也換 HD 頭像；名冊選人階段沒有頭像。
#[test]
fn f2_standalone_prompt_has_the_hd_portrait_and_roster_does_not() {
    let mut set = art_set();
    set.portraits.insert(
        75,
        ModernStoryPortraitFrame {
            image: Some(flat_picture(80, 80, [1, 1, 1])),
            hd_image: Some(flat_picture(480, 480, [9, 9, 9])),
        },
    );
    let Some(mut game) = standalone_prep_game(Some(set)) else { return };
    // 提示階段（沒有選人、確認或記錄槽）：穩定畫面帶頭像。
    assert!(game.native_preparation_prompt_active() && game.native_class_ui_job.is_none());
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    assert!(game.modern_hd_scene.is_none(), "黑色來源沒有城鎮場景");
    assert!(game.modern_hd_overlay.is_some() && game.window_portrait().is_some());
    // 確認階段：頭像在；必要角色提示沒有按鈕但有頭像。
    game.prep_confirm = true;
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    assert!(game.modern_hd_overlay.is_some());
    game.prep_confirm = false;
    game.prep_required_missing = Some(1);
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    assert!(game.modern_hd_overlay.is_some());
    // 名冊選人階段：沒有對話框、沒有頭像。
    game.prep_required_missing = None;
    game.prep_selecting = true;
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    assert!(game.modern_hd_overlay.is_none(), "名冊階段沒有對話框頭像");
    // 原版模式沒有疊層。
    game.prep_selecting = false;
    game.modern_story_portraits = None;
    assert!(game.draw_native_preparation(&mut Picture::new_image(640, 400)));
    assert!(game.modern_hd_overlay.is_none());
}

/// `window_portrait` 的 `clip`（Go `drawModernHDOverlay`）：取與 `rect` 的交集、圖內同比例的子範圍、水平鏡像時左右對調。
#[test]
fn window_portrait_applies_the_overlay_clip_like_go() {
    // 480×480 的圖：每個像素的紅色是 x 的低 8 位，綠色是 y 的低 8 位，方便對照裁切位置。
    let mut pix = Vec::with_capacity(480 * 480 * 4);
    for y in 0..480u32 {
        for x in 0..480u32 {
            pix.extend_from_slice(&[(x % 256) as u8, (y % 256) as u8, 7, 255]);
        }
    }
    let image = Arc::new(Picture::from_nrgba(480, 480, &pix));
    let frame = ModernStoryPortraitFrame { image: None, hd_image: Some(image.clone()) };
    let overlay = |clip: Rectangle, mirror_x: bool| ModernHDOverlay {
        portrait: Some(frame.clone()),
        rect: rect(100, 100, 260, 260),
        clip,
        mirror_x,
    };
    let game_with = |o: ModernHDOverlay| Game { modern_hd_overlay: Some(o), ..Default::default() };
    // 沒有裁切：原圖。
    let portrait = game_with(overlay(Rectangle::default(), false)).window_portrait().unwrap();
    assert!(Arc::ptr_eq(&portrait.image, &image) && portrait.rect == rect(100, 100, 260, 260));
    // 裁切蓋住整個 rect：原圖。
    let portrait = game_with(overlay(rect(0, 0, 640, 400), false)).window_portrait().unwrap();
    assert!(Arc::ptr_eq(&portrait.image, &image));
    // 上半部：rect 取交集，圖取同比例子範圍（480 / 160 = 3 倍）。
    let portrait = game_with(overlay(rect(100, 100, 260, 180), false)).window_portrait().unwrap();
    assert_eq!((portrait.rect, portrait.image.width, portrait.image.height), (rect(100, 100, 260, 180), 480, 240));
    assert_eq!(&portrait.image.pix[..4], &pix[..4]);
    let last = (239 * 480 + 479) * 4;
    assert_eq!(&portrait.image.pix[last as usize..last as usize + 4], &pix[last as usize..last as usize + 4]);
    // 左側 40 像素，不鏡像：取圖左側；鏡像：取圖右側（Go `left, right = dx-right, dx-left`）。
    let plain = game_with(overlay(rect(100, 100, 140, 260), false)).window_portrait().unwrap();
    assert_eq!((plain.image.width, plain.rect, plain.mirror_x), (120, rect(100, 100, 140, 260), false));
    assert_eq!(plain.image.pix[0], 0);
    let mirrored = game_with(overlay(rect(100, 100, 140, 260), true)).window_portrait().unwrap();
    assert_eq!((mirrored.image.width, mirrored.rect, mirrored.mirror_x), (120, rect(100, 100, 140, 260), true));
    assert_eq!(mirrored.image.pix[0], (360 % 256) as u8, "鏡像時取圖的右側");
    // 交集是空的：不畫。
    assert!(game_with(overlay(rect(300, 300, 400, 400), false)).window_portrait().is_none());
}

/// 正式 HD 圖包：三座城鎮的整備名冊（HD 人物）與轉場每一格疊在真實城鎮場景上。
#[test]
#[ignore = "正式私人素材由 tools/rust_r6_facility.sh 安排"]
fn real_art_preparation_draws_over_the_town_scenes() {
    let set = real_theme_set();
    for variant in 0..3 {
        let mut game = town_prep_game(variant, Some(set.clone())).expect("原版整備素材（FD2_ASSET_PACK）");
        let mut screen = Picture::new_image(640, 400);
        assert!(game.draw_native_preparation(&mut screen));
        let scene = &set.facility_scenes[&[11, 61, 62][variant as usize]];
        let overlay = game.modern_hd_scene.as_ref().expect("城鎮場景");
        assert!(Arc::ptr_eq(&overlay.scene.as_ref().unwrap().image, &scene.image));
        let members = game.preparation_roster_hd.as_ref().expect("名冊計畫").units.len();
        assert_eq!(members, 2, "variant {variant}");
        let layers = game.window_layers();
        let above = layers.iter().filter(|l| l.band == WindowLayerBand::BelowPortrait).count();
        assert_eq!(above, 2, "variant {variant}");
        let transparent = opaque_cells(&screen).iter().filter(|&&o| !o).count();
        // 整備的狀態與名冊面板蓋住大半個畫面，場景只從原城鎮視窗未被蓋住的地方透出來。
        assert!(transparent > 0, "variant {variant}：場景沒有透出來");
        // 轉場：每一格都以場景為底。
        game.prep_selecting = false;
        begin(&mut game, "record", false);
        let count = game.native_class_ui_job.as_ref().unwrap().frames.len() as i64;
        for index in 0..count {
            game.native_class_ui_job.as_mut().unwrap().frame = index;
            game.modern_hd_scene = None;
            assert!(game.draw_native_class_ui_job(&mut Picture::new_image(640, 400)));
            assert!(game.modern_hd_scene.is_some(), "variant {variant} frame {index}");
        }
        println!("整備 {variant}：名冊 {members} 位 HD 人物、轉場 {count} 格，場景透明 {transparent} 格");
    }
}

// ---- #330 第四片：整備的 HD 文字擷取（`beginModernHDPreparationText`） ----

/// 單獨的整備在 HD 文字層下：擷取接上、畫格照原生畫、擷取的文字列併進文字層，畫完狀態資產與字型全部換回。
#[test]
fn hd_text_standalone_preparation_captures_text_and_restores_the_assets() {
    if !crate::test_support::cjk_font_available() {
        return;
    }
    let Some(mut game) = standalone_prep_game(None) else { return };
    game.font = Some(load_font().expect("load_font"));
    game.native_battle_glyphs = load_native_battle_name_assets().expect("glyphs").1;
    game.modern_hd_text = Some(ModernHDTextFrame { font: game.modern_hd_run_font(), ..Default::default() });
    let ui_before = game.native_preparation_ui.clone().unwrap();
    let class_font_before = format!("{:?}", game.native_class_ui.as_ref().unwrap().font);
    let roster_digits: Vec<bool> =
        ui_before.roster.as_ref().unwrap().quota_digits.iter().map(|d| d.has_blit_callback()).collect();
    assert!(roster_digits.iter().all(|&b| !b));

    // `begin_modern_hd_preparation_text`：狀態字型換成呈現器、名冊數字換成佔位字模、字型的擷取指到同一份。
    let banks = |game: &Game| {
        let roster = game.native_preparation_ui.as_ref().unwrap().roster.as_ref().unwrap();
        (roster.units.sprites.as_ptr(), roster.cursor.sprites.as_ptr())
    };
    let original_banks = banks(&game);
    let (capture, restore) = game.begin_modern_hd_preparation_text();
    assert_eq!(banks(&game), original_banks);
    let capture = capture.expect("擷取");
    let ui = game.native_preparation_ui.as_ref().unwrap();
    assert!(ui.roster.as_ref().unwrap().quota_digits.iter().all(|d| d.has_blit_callback()));
    assert!(ui.roster.as_ref().unwrap().remaining_digits.iter().all(|d| d.has_blit_callback()));
    assert!(game.font.as_ref().unwrap().indexed_hd.as_ref().unwrap().same(&capture));
    restore.unwrap()(&mut game);
    assert_eq!(banks(&game), original_banks);
    assert!(game.font.as_ref().unwrap().indexed_hd.is_none());
    let ui = game.native_preparation_ui.as_ref().unwrap();
    assert!(ui.roster.as_ref().unwrap().quota_digits.iter().all(|d| !d.has_blit_callback()));
    assert_eq!(format!("{:?}", game.native_class_ui.as_ref().unwrap().font), class_font_before);

    // 沒有整備素材時不擷取。
    let saved = game.native_preparation_ui.take();
    let (none, restore) = game.begin_modern_hd_preparation_text();
    assert!(none.is_none());
    restore.unwrap()(&mut game);
    game.native_preparation_ui = saved;
}

/// 整備提示底圖以 `Arc` 共用（`town-source-prompt-copy`）：每幀取一份參照給繪圖函式，不複製 64000 位元組；暫時換底圖
/// （Go `composeNativePreparationOnParts` 的 `defer` 還原）結束後放回的是同一份。
#[test]
fn prompt_source_is_shared_by_reference_and_restored_by_identity() {
    let mut game = Game { prep_prompt_source: Arc::new(vec![3u8; 64000]), ..Default::default() };
    let shared = game.prep_prompt_source.clone();
    assert!(Arc::ptr_eq(&shared, &game.prep_prompt_source), "複製參照而不是複製內容");
    assert_eq!(Arc::strong_count(&shared), 2);
    // 沒有整備素材時合成失敗，但換入與還原照樣發生。
    let (frame, ok) = game.compose_native_preparation_on_parts(&[9u8; 64000], true, true);
    assert!(!ok && frame.is_empty());
    assert!(Arc::ptr_eq(&shared, &game.prep_prompt_source), "還原的不是原來那一份");
    assert_eq!(Arc::strong_count(&shared), 2, "換入的暫存底圖沒有釋放");
    // 長度不對（Go `len(source) != 320*200`）直接失敗，不碰底圖。
    let (frame, ok) = game.compose_native_preparation_on_parts(&[9u8; 10], true, true);
    assert!(!ok && frame.is_empty() && Arc::ptr_eq(&shared, &game.prep_prompt_source));
}
