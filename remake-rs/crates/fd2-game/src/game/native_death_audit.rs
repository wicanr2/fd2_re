//! Go 來源：`remake/cmd/fd2/native_death_audit.go`（46 行）。
//!
//! 輸入稽核（`input_audit_trace.rs`）裡死亡演出的欄位。只觀測表演 job 的中繼資料；owner 的 `frame`
//! 可能已經跟在最後一次 Draw 之後，所以畫面見證用 `presented_frame`，不是下一個 owner 幀。

use super::*;

impl Game {
    /// Go：`native_death_audit.go:7`，`func (g *Game) recordNativeDeathAuditState(result map[string]any)`
    ///
    /// 不寫的 HD 欄位（Rust 的 HD 狀態屬 R6）：`unit_death_presented_hd`、`unit_death_targets`、
    /// `unit_death_viewport`、`unit_death_layers`。Go 在 `presentedHD` 為假或尚未呈現時本來就不寫
    /// 後兩項，所以忠實模式的輸出與 Go 相同。
    pub(crate) fn record_native_death_audit_state(&self, result: &mut AuditRow) {
        result.insert("unit_death_scene", self.native_ch28_post_present.is_some().into());
        let Some(job) = &self.native_ch28_post_present else {
            return;
        };
        result.insert("unit_death_owner", format!("{job:p}").into());
        result.insert("unit_death_kind", job.kind.as_str().into());
        result.insert("unit_death_frame", job.frame.into());
        result.insert("unit_death_drawn", job.drawn.into());
        result.insert("unit_death_presented_frame", job.presented_frame.into());
        let phase = match job.presented_frame {
            0..13 => "pose",
            13..19 => "overlay_a",
            19..25 => "overlay_b",
            25 => "steady",
            _ => "pending",
        };
        result.insert("unit_death_phase", phase.into());
    }
}

#[cfg(test)]
#[path = "native_death_audit/native_death_audit_test.rs"]
mod native_death_audit_test;
