//! Go 來源：`remake/cmd/fd2/native_chapter_slot_restore_test.go` 的三個晚期整備截圖測試
//! （`:271` `TestReviewedLatePreparationShotUsesProductionLoadOwner`、`:292`
//! `TestReviewedLatePreparationShotRejectsNonScreenshotUse`、`:299`
//! `TestReviewedLatePreparationShotRejectsInvalidSpritePhase`）。期望值不改。
//!
//! 需要外部存檔的兩個（`FD2_LATE_CHAPTER_SLOT_SAVE`，固定雜湊的原版第 30 章整備槽）在沒有提供時略過，與 Go 的
//! `t.Skip` 相同；這個存檔不是 `FD2_REQUIRE_ORIGINAL` 要求的素材，所以不隨該旗標失敗。環境變數由子行程帶入。

use super::*;

fn late_slot_env(dir: &std::path::Path, save: &str, phase: Option<&str>) -> Vec<(&'static str, std::ffi::OsString)> {
    let mut envs: Vec<(&'static str, std::ffi::OsString)> = vec![
        ("XDG_DATA_HOME", dir.into()),
        ("FD2_NATIVE_SAVE", save.into()),
        ("FD2_SHOT_LATE_PREPARATION", "1".into()),
        ("FD2_MUTE", "1".into()),
    ];
    if let Some(phase) = phase {
        envs.push(("FD2_SHOT_LATE_PREPARATION_PHASE", phase.into()));
    }
    envs
}

fn late_slot_game() -> Game {
    let graph = campaign::load(&asset_path("assets/scenarios/campaign_full.json")).expect("campaign.Load");
    Game { camp: Some(campaign::new_runner(&graph)), shot_path: "late-preparation.png".into(), ..Default::default() }
}

/// Go：`native_chapter_slot_restore_test.go:271` `TestReviewedLatePreparationShotUsesProductionLoadOwner`
#[test]
fn test_reviewed_late_preparation_shot_uses_production_load_owner() {
    let Ok(save) = std::env::var("FD2_LATE_CHAPTER_SLOT_SAVE") else {
        eprintln!("略過：未提供固定雜湊的外部晚期章節槽存檔");
        return;
    };
    let name = "test_reviewed_late_preparation_shot_uses_production_load_owner";
    if f_child_env(module_path!(), name, |dir| late_slot_env(dir, &save, None)).is_none() {
        return;
    }
    let mut g = late_slot_game();
    g.prepare_reviewed_late_preparation_shot().expect("prepareReviewedLatePreparationShot");
    assert!(
        g.title_phase.is_empty()
            && g.camp.as_ref().unwrap().node_id() == "preparation_ch30"
            && g.prep_selecting
            && g.prep_sel == 0
            && g.prep_limit == 19
            && g.preparation_selected() == 0
            && g.party_roster.len() == 29
            && g.gold == 60,
        "晚期整備截圖未停在正式初始選人邊界：phase={:?} node={:?} selecting={} cursor={} limit={} selected={} roster={} gold={}",
        g.title_phase,
        g.camp.as_ref().unwrap().node_id(),
        g.prep_selecting,
        g.prep_sel,
        g.prep_limit,
        g.preparation_selected(),
        g.party_roster.len(),
        g.gold
    );
}

/// Go：`native_chapter_slot_restore_test.go:292` `TestReviewedLatePreparationShotRejectsNonScreenshotUse`
#[test]
fn test_reviewed_late_preparation_shot_rejects_non_screenshot_use() {
    let name = "test_reviewed_late_preparation_shot_rejects_non_screenshot_use";
    if f_child_env(module_path!(), name, |_| vec![("FD2_SHOT_LATE_PREPARATION", "1".into())]).is_none() {
        return;
    }
    assert!(Game::default().prepare_reviewed_late_preparation_shot().is_err(), "晚期整備截圖入口接受非截圖模式");
}

/// Rust 新增：沒有 `FD2_SHOT_LATE_PREPARATION=1` 時同樣拒絕（Go 同一個條件的另一半）。
#[test]
fn reviewed_late_preparation_shot_requires_explicit_flag() {
    let name = "reviewed_late_preparation_shot_requires_explicit_flag";
    if f_child_env(module_path!(), name, |_| vec![("FD2_SHOT_LATE_PREPARATION", "".into())]).is_none() {
        return;
    }
    let mut g = Game { shot_path: "late-preparation.png".into(), ..Default::default() };
    assert!(g.prepare_reviewed_late_preparation_shot().is_err(), "未設旗標也接受");
}

/// Rust 新增：存檔雜湊不是已審查來源時拒絕（Go `prepareReviewedLatePreparationShot` 的雜湊檢查）。
#[test]
fn reviewed_late_preparation_shot_rejects_unreviewed_save_hash() {
    let name = "reviewed_late_preparation_shot_rejects_unreviewed_save_hash";
    if f_child_env(module_path!(), name, |dir| {
        let save = dir.join("FD2.SAV");
        std::fs::write(&save, b"not the reviewed slot").expect("寫入假存檔");
        late_slot_env(dir, &save.to_string_lossy(), None)
    })
    .is_none()
    {
        return;
    }
    let mut g = Game { shot_path: "late-preparation.png".into(), ..Default::default() };
    let err = g.prepare_reviewed_late_preparation_shot().unwrap_err();
    assert!(err.message().contains("不是已審查來源"), "{}", err.message());
}

/// Go：`native_chapter_slot_restore_test.go:299` `TestReviewedLatePreparationShotRejectsInvalidSpritePhase`
#[test]
fn test_reviewed_late_preparation_shot_rejects_invalid_sprite_phase() {
    let Ok(save) = std::env::var("FD2_LATE_CHAPTER_SLOT_SAVE") else {
        eprintln!("略過：未提供固定雜湊的外部晚期章節槽存檔");
        return;
    };
    let name = "test_reviewed_late_preparation_shot_rejects_invalid_sprite_phase";
    if f_child_env(module_path!(), name, |dir| late_slot_env(dir, &save, Some("3"))).is_none() {
        return;
    }
    let mut g = late_slot_game();
    assert!(g.prepare_reviewed_late_preparation_shot().is_err(), "晚期整備截圖入口接受越界的角色圖像相位");
}
