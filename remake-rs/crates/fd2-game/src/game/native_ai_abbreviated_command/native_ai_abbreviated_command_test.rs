//! 敵方指令 0..8 在戰鬥演出關閉時的簡略演出測試。規格見 56「2026-12-07 敵方指令的簡略演出」。Rust 新增，Go 沒有對應。

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;
use crate::game::native_ai_item_presentation::native_ai_item_presentation_test::{item_fixture, run_item_presentation};

/// 第一章 map0 道具夾具：敵方施放者在 (0,0)、我方目標在 (1,0)，戰鬥演出設定關閉，指令表與抗性表接上戰場。
fn command_fixture() -> Option<Game> {
    let mut g = item_fixture(battle::ENEMY)?;
    g.native_system_options =
        Some(fdother::NativeSystemOptions { raw_53af9: 1, ..fdother::default_native_system_options() });
    let (book, resistances) = (g.native_command_book.clone(), g.native_command_resistances.clone());
    let st = g.st.as_mut().unwrap();
    (st.native_command_book, st.native_command_resistances) = (book, resistances);
    (st.units[0].mp, st.units[0].max_mp) = (150, 150);
    // 指令 8 對 80 HP 的目標會擊殺，死亡演出另有 owner；這裡只驗不死的流程。
    (st.units[1].hp, st.units[1].max_hp) = (TARGET_HP, TARGET_HP);
    g.native_rng_state = 7;
    let bank = (0..16).map(|sample| (sample, vec![sample as u8 + 1; 4])).collect();
    g.separated_command_sfx.insert(80, bank);
    Some(g)
}

const TARGET_HP: i64 = 900;

fn command_plan(id: i64) -> battle::AIPlan {
    battle::AIPlan {
        u: Some(0),
        target: Some(1),
        native_action_kind: battle::NATIVE_AI_ACTION_COMMAND,
        native_command_id: id,
        native_action_destination: battle::Cell { x: 1, y: 0 },
        ..Default::default()
    }
}

/// ID 0..3、8 走 0x1CD17（效果張數＋10 張混色＋22 張數字），ID 4..7 走 0x1CAC7（10 張效果＋8 張切換＋22 張數字）。
/// HP、MP 與亂數都在最後一張混色／切換畫出後才一起寫回，數值與 `plan_native_ai_command_damage` 相同；
/// 收尾照完整演出的回呼設 acted 並交給 AI 後續。
#[test]
fn abbreviated_commands_use_original_indexed_tails_and_publish_mp_with_hp() {
    for (id, presentation, want_frames, want_publish, sounds) in [
        (0, 0x1cd17, 40, 18, vec![(0, 6)]),
        (3, 0x1cd17, 40, 18, vec![(0, 6)]),
        (8, 0x1cd17, 43, 21, vec![(0, 10), (3, 10), (6, 10)]),
        (4, 0x1cac7, 40, 18, vec![(0, 9)]),
        (7, 0x1cac7, 40, 18, vec![(0, 9)]),
    ] {
        let Some(mut g) = command_fixture() else { return };
        let plan = command_plan(id);
        let expected = {
            let st = g.st.as_ref().unwrap();
            st.plan_native_ai_command_damage(
                Some(0),
                plan.native_action_destination,
                id,
                &st.native_command_resistances,
                7,
            )
            .unwrap()
        };
        assert!(expected.results.iter().any(|result| result.target == Some(1)), "command {id} plan={expected:?}");
        let continued = Arc::new(AtomicUsize::new(0));
        let counter = continued.clone();
        g.native_ai_action_after = Some(Box::new(move |_: &mut Game| {
            counter.fetch_add(1, Ordering::SeqCst);
        }));
        g.execute_native_ai_action(&plan).unwrap();
        {
            let job = g.native_ai_item_presentation.as_ref().expect("簡略演出要建立");
            let tx = job.transaction.as_ref().unwrap();
            let route = tx.damage_route.unwrap();
            let st = g.st.as_ref().unwrap();
            assert!(
                tx.abbreviated_command
                    && route.presentation == presentation
                    && route.command_id == id
                    && job.frames.len() == want_frames
                    && job.publish_at == want_publish
                    && st.units[1].hp == TARGET_HP
                    && st.units[0].mp == 150
                    && g.native_rng_state == 7,
                "command {id}: frames={} publish={} route={route:?} hp={} mp={} rng={:#x}",
                job.frames.len(),
                job.publish_at,
                st.units[1].hp,
                st.units[0].mp,
                g.native_rng_state
            );
            let bank = &g.separated_command_sfx[&80];
            for (index, frame) in job.frames.iter().enumerate() {
                let want = sounds.iter().find(|&&(at, _)| at == index).map(|&(_, sample)| bank[&sample].clone());
                assert_eq!(frame.sound, want.unwrap_or_default(), "command {id} frame {index} sound");
            }
        }
        run_item_presentation(&mut g, |g, steps| {
            let st = g.st.as_ref().unwrap();
            assert!(
                steps >= want_publish - 1
                    || (st.units[1].hp == TARGET_HP && st.units[0].mp == 150 && g.native_rng_state == 7),
                "command {id} published early at step {steps}: hp={} mp={} rng={:#x}",
                st.units[1].hp,
                st.units[0].mp,
                g.native_rng_state
            );
        });
        let st = g.st.as_ref().unwrap();
        let (actor, target) = (&st.units[0], &st.units[1]);
        let want_hp = expected.results.iter().find(|result| result.target == Some(1)).unwrap().hp_after;
        assert!(
            g.native_ai_item_presentation.is_none()
                && target.hp == want_hp
                && actor.mp == expected.mp_after
                && g.native_rng_state == expected.rng_after
                && actor.acted
                && continued.load(Ordering::SeqCst) == 1,
            "command {id} incomplete: hp={}/{want_hp} mp={}/{} rng={:#x}/{:#x} acted={} continued={}",
            target.hp,
            actor.mp,
            expected.mp_after,
            g.native_rng_state,
            expected.rng_after,
            actor.acted,
            continued.load(Ordering::SeqCst)
        );
    }
}

/// 設定關閉時 ID 9 仍在任何狀態改變之前拒收；計畫不成立時也不留下半套演出或狀態。
#[test]
fn abbreviated_command_failures_leave_state_untouched() {
    let Some(mut g) = command_fixture() else { return };
    let records = native_item_runtime_records(&g.st.as_ref().unwrap().units).unwrap();
    let err = g.execute_native_ai_action(&command_plan(9)).unwrap_err();
    assert!(err.message().contains("funcs_1541F"), "command 9: {}", err.message());
    g.st.as_mut().unwrap().units[0].mp = 0;
    assert!(g.execute_native_ai_action(&command_plan(0)).is_err(), "MP 不足仍建立演出");
    g.st.as_mut().unwrap().units[0].mp = 150;
    assert!(
        g.native_ai_item_presentation.is_none()
            && g.native_rng_state == 7
            && native_item_runtime_records(&g.st.as_ref().unwrap().units).unwrap() == records,
        "failed dispatch changed state"
    );
}
