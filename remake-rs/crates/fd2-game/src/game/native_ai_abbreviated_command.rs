//! 敵方指令 ID 0..8 在戰鬥演出關閉（`0x53AF9` 非零）時的簡略演出。Rust 新增，Go 版凍結沒有這條路線。
//!
//! 原版 `0x15311` 在 `0x153DE..0x15408` 對 ID<10 且設定非零時，改呼叫 `0x1D4CB`、`funcs_1541F[ID]`、
//! `0x1D4F6`。ID 0..3、8 是 `0x21227`：`0x1C4CC → 0x1CD17 → 0x1CA89`（扣 MP）`→ 逐目標 0x1C75E →
//! 0x1E0DB／0x1E1DC → 0x21190`（`0x11CAC(0)` 與 `0x1DF58`）；ID 4..7 是 `0x213B7`，只把 `0x1CD17`
//! 換成 `0x1CAC7`。演出段不改狀態也不用亂數，數值與完整演出共用 `0x1C75E`，所以交易沿用
//! `plan_native_ai_command_damage` 的目標名單與結果；畫面借用敵方道具已接的 `0x1CD17`／`0x1CAC7` 演出，
//! 交易另含 MP。前後段（聚焦施放者與目標、收尾）與完整演出相同。
//! 證據：docs/data/ida/fd2_ai_abbreviated_command_20261207.json。

use super::*;

impl Game {
    pub(crate) fn execute_native_ai_abbreviated_command(&mut self, plan: &battle::AIPlan) -> Result<()> {
        let id = plan.native_command_id;
        let presentation = match id {
            0..=3 | 8 => 0x1cd17,
            4..=7 => 0x1cac7,
            _ => return Err(game_err!("指令 {id}：戰鬥演出關閉時走 funcs_1541F 簡略入口，尚未閉合")),
        };
        let actor = plan.u.ok_or_else(|| game_err!("簡略演出：指令 {id} 缺少施放者"))?;
        let target = plan.target.ok_or_else(|| game_err!("簡略演出：指令 {id} 缺少目標"))?;
        let origin = plan.native_action_destination;
        let state = self.st.as_ref().ok_or_else(|| game_err!("簡略演出：指令 {id} 缺少戰場"))?;
        let damage_plan = state.plan_native_ai_command_damage(
            Some(actor),
            origin,
            id,
            &state.native_command_resistances,
            self.native_rng_state,
        )?;
        let before = native_item_runtime_records(&state.units)?;
        let mut post = state.units.clone();
        post[actor].mp = damage_plan.mp_after;
        let mut targets = Vec::with_capacity(damage_plan.results.len());
        for result in &damage_plan.results {
            let index = result.target.ok_or_else(|| game_err!("簡略演出：指令 {id} 的目標名單無效"))?;
            // 0x1C75E 只寫 HP；死亡的 +5 由收尾的 0x1DB65 寫，與完整演出相同。
            post[index].hp = result.hp_after;
            targets.push(index);
        }
        let transaction = NativeAIItemTransaction {
            before,
            after: native_item_runtime_records(&post)?,
            targets,
            damage: damage_plan.results.iter().map(|result| result.native_command_damage).collect(),
            damage_route: Some(battle::NativeItemCommandDamageRoute {
                item_type: 0,
                command_id: id,
                presentation,
                consumes_source: false,
            }),
            rng_before: damage_plan.rng_before,
            rng_after: damage_plan.rng_after,
            abbreviated_command: true,
            ..Default::default()
        };
        let results = damage_plan.results.clone();
        let finish = native_ai_damage_command_then(id, actor, target);
        // 0x15311 先聚焦施放者與目標格，再進演出；畫格要從聚焦後的視圖合成。
        self.begin_native_ai_command_job(actor, origin);
        // 0x1C4CC 開頭的 0x11CAC(0) 從目前戰場完整重畫；前一段演出留在 VGA 的畫面（例如 #335 收尾的血條）
        // 不會帶進效果張。敵方道具 owner 同理（execute_native_ai_item_restore）。
        self.compose_native_map_frame()?;
        let job = self.build_native_target_item_presentation(transaction, Box::new(move |g| finish(g, results)))?;
        self.native_ai_item_presentation = Some(job);
        Ok(())
    }
}

#[cfg(test)]
#[path = "native_ai_abbreviated_command/native_ai_abbreviated_command_test.rs"]
mod native_ai_abbreviated_command_test;
