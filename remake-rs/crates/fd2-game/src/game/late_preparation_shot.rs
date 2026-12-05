//! Go 來源：`remake/cmd/fd2/late_preparation_shot.go`（57 行）。
//!
//! 已審查的第 30 章整備存檔槽截圖路線。測試在 `late_preparation_shot/late_preparation_shot_test.rs`
//! （Go `native_chapter_slot_restore_test.go` 的三個晚期整備截圖測試）。

use super::*;
use sha2::{Digest, Sha256};

/// Go：`late_preparation_shot.go:10`
pub(crate) const REVIEWED_LATE_CHAPTER_SLOT_SAVE_SHA256: &str =
    "f46d9c54d3037f84f05d72714569c282e63f39bf125251a9cf5cd9593ff3241f";

impl Game {
    /// prepareReviewedLatePreparationShot owns the bounded screenshot route from
    /// the reviewed native slot through the production title LOAD and preparation
    /// owners. It never runs without explicit screenshot mode and exact provenance.
    ///
    /// Go：`late_preparation_shot.go:16`，`func (g *Game) prepareReviewedLatePreparationShot() error`
    pub(crate) fn prepare_reviewed_late_preparation_shot(&mut self) -> Result<()> {
        if self.shot_path.is_empty() || shot_env("FD2_SHOT_LATE_PREPARATION") != "1" {
            return Err(game_err!("晚期整備截圖需要 FD2_SHOT 與 FD2_SHOT_LATE_PREPARATION=1"));
        }
        let path = shot_env("FD2_NATIVE_SAVE");
        let stored = fd2_formats::vfs::read(&path).map_err(|err| game_err!("晚期整備截圖讀取原版槽：{err}"))?;
        let got: String = Sha256::digest(&stored).iter().map(|b| format!("{b:02x}")).collect();
        if got != REVIEWED_LATE_CHAPTER_SLOT_SAVE_SHA256 {
            return Err(game_err!("晚期整備截圖存檔 SHA-256={got}，不是已審查來源"));
        }
        if self.camp.as_ref().is_none_or(|camp| camp.c.is_none()) {
            return Err(game_err!("晚期整備截圖的正式戰役圖尚未載入"));
        }

        (self.title_phase, self.title_slot_sel) = ("loadslots".to_string(), 0);
        if !self.confirm_title_load_slot(0) {
            return Err(game_err!("晚期整備截圖的正式 LOAD 被拒絕：{}", self.msg));
        }
        let node_id = self.camp.as_ref().map(|camp| camp.node_id()).unwrap_or_default();
        if node_id != "preparation_ch30"
            || self.gold != 60
            || self.party_roster.len() != 29
            || self.party_join_order.len() != 29
        {
            return Err(game_err!(
                "晚期整備截圖 LOAD 邊界不符：node={node_id:?} gold={} roster={} order={}",
                self.gold,
                self.party_roster.len(),
                self.party_join_order.len()
            ));
        }
        if self.accept_town_departure_prompt()
            || !self.prep_selecting
            || self.prep_sel != 0
            || self.prep_limit != 19
            || self.preparation_selected() != 0
        {
            return Err(game_err!(
                "晚期整備截圖選人邊界不符：selecting={} cursor={} limit={} selected={}",
                self.prep_selecting,
                self.prep_sel,
                self.prep_limit,
                self.preparation_selected()
            ));
        }
        let raw = shot_env("FD2_SHOT_LATE_PREPARATION_PHASE");
        if !raw.is_empty() {
            let phase = raw.parse::<i64>().ok().filter(|phase| (0..=2).contains(phase));
            let Some(phase) = phase else {
                return Err(game_err!("晚期整備截圖相位 {raw:?} 不在 0..2"));
            };
            self.prep_idle_cycle = phase;
        }
        // 這個入口用來比對一個指定的合法圖像相位。若仍讓正式 BIOS
        // 時鐘在擷取前推進，環境變數的值就不是實際被擷取的相位。
        // 只凍結固定雜湊截圖；正常遊戲仍使用 0→1→2→1 週期。
        self.prep_shot_cycle_frozen = true;
        Ok(())
    }
}

#[cfg(test)]
mod late_preparation_shot_test;
