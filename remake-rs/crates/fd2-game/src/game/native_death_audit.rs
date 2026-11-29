//! Go 來源：`remake/cmd/fd2/native_death_audit.go`（46 行）。
//!
//! 輸入稽核（`input_audit_trace.rs`）裡死亡演出的欄位。只觀測表演 job 的中繼資料；owner 的 `frame`
//! 可能已經跟在最後一次 Draw 之後，所以畫面見證用 `presented_frame`，不是下一個 owner 幀。

use super::*;

impl Game {
    /// Go：`native_death_audit.go:7`，`func (g *Game) recordNativeDeathAuditState(result map[string]any)`
    ///
    /// 沒有移植的欄位：`unit_death_presented_hd`、`unit_death_targets`（Go 在忠實模式也寫，Rust 沒有，輸出沿用
    /// 之前的列，KNOWN_DIFFERENCES `death-audit-no-targets`）。#334 B 片補上 HD 呈現時的 `unit_death_viewport`、
    /// `unit_death_layers`：Go 在 `presentedHD` 為假或尚未呈現時本來就不寫，所以忠實模式的輸出與 Go 相同。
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
        if !job.presented_hd || job.presented_frame < 0 {
            return;
        }
        let Some(frame) = self.modern_hd_map_presented.as_ref() else {
            return;
        };
        let clip = if rect_empty(&frame.viewport) { modern_hd_map_viewport() } else { frame.viewport };
        let corners =
            |r: Rectangle| AuditValue::Array(vec![r.min.x.into(), r.min.y.into(), r.max.x.into(), r.max.y.into()]);
        result.insert("unit_death_viewport", corners(clip));
        let layers = frame
            .overlays
            .iter()
            .map(|layer| AuditValue::Struct(vec![("entry", layer.entry.into()), ("rect", corners(layer.rect))]))
            .collect();
        result.insert("unit_death_layers", AuditValue::Array(layers));
    }
}

#[cfg(test)]
#[path = "native_death_audit/native_death_audit_test.rs"]
mod native_death_audit_test;
