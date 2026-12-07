//! Go 來源：`remake/cmd/fd2/native_command_experience.go`（113 行）。玩家指令的經驗發放。
//!
//! 原版玩家控制器 0x117E7 在 0x18890（玩家行動）返回後才 0x11959 壓 99、0x1196D 呼叫 0x1E292 發經驗；物理攻擊由
//! battle 結算直接發放，這裡處理其餘指令家族。各家族的累加量與寫入端位址見 `fd2-rules` 的
//! `native_command_experience.rs`。時機和物理攻擊相同：在指令結果回呼裡、`finish_successful_unit_action` 之前
//! 發放並排入升級對話。

use super::*;

impl Game {
    /// 指令與道具行動的經驗發放入口，`source` 是行動走的控制器。玩家控制器（`0x117E7`）只發給原版 +6 == 2 的
    /// 單位，照 `0x18D8C`／`0x11959`／`0x1196D`。AI 控制器原版一律丟棄（指令 `0x1546A`、道具 `0x152FD`）；
    /// 只有能力設定打開「敵方施法／道具得經驗」時才發給施術的敵方單位（重製端擴充，#315）。不發的情形
    /// 不檢查累加量。要發時累加量或行動者等級除數算不出來就失敗即關閉，寫 `load_err` 且不發經驗。
    ///
    /// Go：`native_command_experience.go:17`，`func (g *Game) awardNativePlayerCommandExperience(actor *battle.Unit, delta int, err error, targets []*battle.Unit)`。
    /// Go（凍結）只有玩家控制器；`source` 與 AI 分支是 Rust 新增。
    pub(crate) fn award_native_action_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        delta: battle::Result<i64>,
        targets: &[UnitIdx],
    ) {
        let Some(st) = self.st.as_mut() else { return };
        let unit = &st.units[actor];
        let eligible = match source {
            ActionExperienceSource::Player => unit.has_native_record_byte6 && unit.native_record_byte6 == 2,
            ActionExperienceSource::Ai => unit.camp == battle::ENEMY && st.enemy_action_experience_enabled(),
        };
        if !eligible {
            return;
        }
        let delta = match delta {
            Ok(delta) => delta,
            Err(err) => {
                self.load_err = err.to_string();
                return;
            }
        };
        let award = match source {
            ActionExperienceSource::Player => {
                st.award_native_player_action_experience(Some(actor), delta, self.native_rng_state, targets)
            }
            ActionExperienceSource::Ai => {
                st.award_native_enemy_action_experience(Some(actor), delta, self.native_rng_state, targets)
            }
        };
        let (got, ups, next) = match award {
            Ok(award) => award,
            Err(err) => {
                self.load_err = err.to_string();
                return;
            }
        };
        self.native_rng_state = next;
        self.queue_native_level_up_dialogue(Some(actor), got, &ups);
    }

    /// 敵方道具（`0x20C6F`）在原版收尾清零前累加的經驗，只在「敵方施法／道具得經驗」打開時發給使用者。
    /// 回復型走 `0x211A4` → `0x1C916` 的 score；20／24 型與 21 型（經 `0x2111A`）逐目標走 `0x1C75E` →
    /// `0x1C81F`，打空不累加，守方 HP 取道具交易寫回後的值。
    pub(crate) fn award_native_enemy_item_experience(&mut self, actor: UnitIdx, item: &NativeEnemyItemExperience) {
        let Some(st) = self.st.as_ref() else { return };
        if !st.enemy_action_experience_enabled() {
            return;
        }
        let delta = match &item.restore_score {
            Some(score) => Ok(*score),
            None if item.damage.len() != item.targets.len() => {
                Err(battle::BattleError::new(String::from("native item EXP: damage results do not match targets")))
            }
            None => {
                let results: Vec<battle::NativeCommandDamageResult> = item
                    .targets
                    .iter()
                    .zip(&item.damage)
                    .map(|(&target, damage)| battle::NativeCommandDamageResult {
                        target: Some(target),
                        native_command_damage: *damage,
                        hp_after: st.units.get(target).map_or(0, |unit| unit.hp),
                        ..Default::default()
                    })
                    .collect();
                battle::native_command_damage_experience(&st.units, &results)
            }
        };
        self.award_native_action_experience(ActionExperienceSource::Ai, actor, delta, &item.targets);
    }

    /// 指令 0～12（0x2A6BD → 0x1C75E → 0x1C81F）。
    ///
    /// Go：`native_command_experience.go:31`，`func (g *Game) awardNativeCommandDamageExperience(actor *battle.Unit, results []battle.NativeCommandDamageResult)`
    pub(crate) fn award_native_command_damage_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        results: &[battle::NativeCommandDamageResult],
    ) {
        let targets: Vec<UnitIdx> = results.iter().filter_map(|result| result.target).collect();
        let exp = battle::native_command_damage_experience(&self.st.as_ref().unwrap().units, results);
        self.award_native_action_experience(source, actor, exp, &targets);
    }

    /// 指令 13～16（0x1C916）。
    ///
    /// Go：`native_command_experience.go:41`，`func (g *Game) awardNativeCommandHealExperience(actor *battle.Unit, results []battle.NativeCommandHealResult)`
    pub(crate) fn award_native_command_heal_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        results: &[battle::NativeCommandHealResult],
    ) {
        let targets: Vec<UnitIdx> = results.iter().filter_map(|result| result.target).collect();
        let exp = battle::native_command_heal_experience(&self.st.as_ref().unwrap().units, results);
        self.award_native_action_experience(source, actor, Ok(exp), &targets);
    }

    /// 指令 24、28～31（0x276EC → 0x1C81F）。
    ///
    /// Go：`native_command_experience.go:50`，`func (g *Game) awardNativeCommandDerivedStrikeExperience(actor *battle.Unit, results []battle.NativeCommand24Damage)`
    pub(crate) fn award_native_command_derived_strike_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        results: &[battle::NativeCommand24Damage],
    ) {
        let targets: Vec<UnitIdx> = results.iter().filter_map(|result| result.target).collect();
        let exp = battle::native_command_derived_strike_experience(&self.st.as_ref().unwrap().units, results);
        self.award_native_action_experience(source, actor, exp, &targets);
    }

    /// 指令 32（0x27FC9 → 0x1C75E）。
    ///
    /// Go：`native_command_experience.go:74`，`func (g *Game) awardNativeCompoundCommand32Experience(actor *battle.Unit, result battle.NativeCompoundCommand32Result)`
    pub(crate) fn award_native_compound_command32_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        result: &battle::NativeCompoundCommand32Result,
    ) {
        let targets: Vec<UnitIdx> = result.targets.iter().filter_map(|target| target.target).collect();
        let exp = battle::native_compound_command32_experience(&self.st.as_ref().unwrap().units, result);
        self.award_native_action_experience(source, actor, exp, &targets);
    }

    /// 指令 33（0x211A4 → 0x1C916）。
    ///
    /// Go：`native_command_experience.go:84`，`func (g *Game) awardNativeCompoundCommand33Experience(actor *battle.Unit, result battle.NativeCompoundCommand33Result)`
    pub(crate) fn award_native_compound_command33_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        result: &battle::NativeCompoundCommand33Result,
    ) {
        let targets: Vec<UnitIdx> = result.targets.iter().filter_map(|target| target.target).collect();
        let exp = battle::native_compound_command33_experience(result);
        self.award_native_action_experience(source, actor, Ok(exp), &targets);
    }

    /// 指令 34（0x27FC9 → 0x22721／0x22866／0x22997）。
    ///
    /// Go：`native_command_experience.go:93`，`func (g *Game) awardNativeCompoundCommand34Experience(actor *battle.Unit, result battle.NativeCompoundCommand34Result)`
    pub(crate) fn award_native_compound_command34_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        result: &battle::NativeCompoundCommand34Result,
    ) {
        let targets: Vec<UnitIdx> =
            result.stage_states.first().into_iter().flatten().filter_map(|state| state.target).collect();
        let exp = battle::native_compound_command34_experience(result);
        self.award_native_action_experience(source, actor, Ok(exp), &targets);
    }

    /// 指令 35（0x27FC9 → 三次 0x22D1B）。
    ///
    /// Go：`native_command_experience.go:104`，`func (g *Game) awardNativeCompoundCommand35Experience(actor *battle.Unit, result battle.NativeCompoundCommand35Result)`
    pub(crate) fn award_native_compound_command35_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        result: &battle::NativeCompoundCommand35Result,
    ) {
        let targets: Vec<UnitIdx> =
            result.stage_states.first().into_iter().flatten().filter_map(|state| state.target).collect();
        let exp = battle::native_compound_command35_experience(&self.st.as_ref().unwrap().units, result);
        self.award_native_action_experience(source, actor, exp, &targets);
    }

    /// 指令 17～19（0x22721／0x22866／0x22997）：累加量已在結果的 accumulator。
    ///
    /// Go：`native_command_experience.go:60`，`func (g *Game) awardNativeCommandModifierExperience(actor *battle.Unit, result battle.NativeCommandModifierResult, targets []*battle.Unit)`
    pub(crate) fn award_native_command_modifier_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        result: &battle::NativeCommandModifierResult,
        targets: &[UnitIdx],
    ) {
        self.award_native_action_experience(source, actor, Ok(result.accumulator), targets);
    }

    /// 指令 20～22、25～27（0x22AF6／0x22D1B／0x22C04）。
    ///
    /// Go：`native_command_experience.go:65`，`func (g *Game) awardNativeCommand2022Experience(actor *battle.Unit, plan *battle.NativeAICommand2022Plan)`
    pub(crate) fn award_native_command2022_experience(
        &mut self,
        source: ActionExperienceSource,
        actor: UnitIdx,
        plan: &battle::NativeAICommand2022Plan,
    ) {
        let exp = battle::native_command2022_experience(&self.st.as_ref().unwrap().units, plan);
        let targets = plan.targets.clone();
        self.award_native_action_experience(source, actor, exp, &targets);
    }
}

/// 行動走的控制器：玩家控制器 `0x117E7` 或 AI 控制器（敵方指令 `0x15311`、道具 `0x15055`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ActionExperienceSource {
    Player,
    Ai,
}

/// 敵方道具交易裡算經驗要用的部分（交易本身移進演出工作，先抄出來）。
#[derive(Debug, Clone, Default)]
pub(crate) struct NativeEnemyItemExperience {
    pub(crate) targets: Vec<UnitIdx>,
    pub(crate) restore_score: Option<i64>,
    pub(crate) damage: Vec<battle::NativeCommandDamage>,
}

#[cfg(test)]
mod native_command_experience_test;
