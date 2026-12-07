//! 重製端新增，Go 沒有對應：「敵方施法／道具得經驗」設定（#315）的遊戲層接線。

use super::*;

fn enemy_caster() -> battle::Unit {
    // `battle::Unit` 有 crate 私有欄位，跨 crate 不能用結構更新語法。
    let mut unit = battle::Unit::default();
    unit.camp = battle::ENEMY;
    unit.lv = 6;
    (unit.hp, unit.max_hp) = (50, 50);
    (unit.battle_fig, unit.has_battle_fig) = (4, true);
    (unit.native_record_byte5, unit.has_native_record_byte5) = (0, true);
    (unit.native_record_byte6, unit.has_native_record_byte6) = (0, true);
    (unit.native_record_class, unit.has_native_record_class) = (10, true);
    unit
}

fn game_with(units: Vec<battle::Unit>, enemy_exp: bool) -> Game {
    let mut st = battle::State::default();
    st.balance =
        enemy_exp.then(|| battle::BalanceOptions { enemy_action_experience: true, ..battle::new_balance_options() });
    st.units = units;
    Game { st: Some(st), ..Default::default() }
}

#[test]
fn enemy_action_experience_off_matches_original() {
    let mut g = game_with(vec![enemy_caster()], false);
    g.award_native_action_experience(ActionExperienceSource::Ai, 0, Ok(400), &[]);
    // 關的時候連累加量的錯誤都不看：原版本來就丟棄。
    g.award_native_action_experience(ActionExperienceSource::Ai, 0, Err(battle::BattleError::new("unused")), &[]);
    let st = g.st.as_ref().unwrap();
    assert_eq!((st.units[0].exp, g.pending_native_level_ups.len(), g.load_err.as_str()), (0.0, 0, ""));
}

#[test]
fn enemy_action_experience_on_awards_caster_and_queues_dialogue() {
    let mut g = game_with(vec![enemy_caster()], true);
    // 玩家控制器不發給敵方。
    g.award_native_action_experience(ActionExperienceSource::Player, 0, Ok(400), &[]);
    assert_eq!(g.st.as_ref().unwrap().units[0].exp, 0.0);
    g.award_native_action_experience(ActionExperienceSource::Ai, 0, Ok(400), &[]);
    // 有效等級 6 + 30 = 36；400 / 36 = 11。
    assert_eq!(g.st.as_ref().unwrap().units[0].exp, 11.0);
    assert_eq!(g.pending_native_level_ups.iter().map(|p| (p.unit, p.exp)).collect::<Vec<_>>(), [(Some(0), 11)]);
}

#[test]
fn ai_controller_never_awards_player_controlled_units() {
    // AI 回合替 +6 == 2 的單位行動時，原版 0x1546A 一樣丟棄；設定只開放敵方。
    let mut unit = enemy_caster();
    unit.camp = battle::OWN;
    unit.native_record_byte6 = 2;
    let mut g = game_with(vec![unit], true);
    g.award_native_action_experience(ActionExperienceSource::Ai, 0, Ok(400), &[]);
    assert_eq!(g.st.as_ref().unwrap().units[0].exp, 0.0);
    g.award_native_action_experience(ActionExperienceSource::Player, 0, Ok(400), &[]);
    assert_eq!(g.st.as_ref().unwrap().units[0].exp, 11.0, "玩家控制器照原版發");
}

#[test]
fn enemy_item_experience_uses_restore_score_or_damage_writer() {
    let restore = NativeEnemyItemExperience { targets: vec![0], restore_score: Some(400), damage: Vec::new() };
    let mut g = game_with(vec![enemy_caster()], false);
    g.award_native_enemy_item_experience(0, &restore);
    assert_eq!(g.st.as_ref().unwrap().units[0].exp, 0.0, "預設關：原版 0x21046 丟棄");
    let mut g = game_with(vec![enemy_caster()], true);
    g.award_native_enemy_item_experience(0, &restore);
    assert_eq!(g.st.as_ref().unwrap().units[0].exp, 11.0);
    // 傷害型：守方 +7 < 0x44 時 0x1C81F 不累加（敵人打我方的一般情形），不發經驗也不報錯。
    let mut target = enemy_caster();
    target.camp = battle::OWN;
    let damage = NativeEnemyItemExperience {
        targets: vec![1],
        restore_score: None,
        damage: vec![battle::NativeCommandDamage { hit: true, damage: 20 }],
    };
    let mut g = game_with(vec![enemy_caster(), target], true);
    g.award_native_enemy_item_experience(0, &damage);
    assert_eq!((g.st.as_ref().unwrap().units[0].exp, g.load_err.as_str()), (0.0, ""));
    // 傷害結果與目標數不符：失敗即關閉。
    let broken = NativeEnemyItemExperience { damage: Vec::new(), ..damage };
    g.award_native_enemy_item_experience(0, &broken);
    assert!(!g.load_err.is_empty());
}
