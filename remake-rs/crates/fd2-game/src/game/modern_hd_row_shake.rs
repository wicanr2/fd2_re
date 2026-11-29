//! Go 來源：`remake/cmd/fd2/modern_hd_row_shake.go`（122 行）。
//!
//! #332 第一片：0x24B4D 兩列交替震動的 HD 幀。HD 美術（F2）開著時，兩個來源列各準備一張 HD 世界（地形多畫一列、
//! 視窗取位移列，HUD 單位補丁與面板上移一個原生像素），四周的原生邊框取該列的 VGA。
//!
//! 移植的 Go：`prepareModernHDRowShake`、`validateModernHDRowShake` 的製作端檢查（調色盤長度），其餘見下。
//!
//! 偏離 Go 的地方（Rust 的 `NativeFrameInput` 借用素材，不能存進工作，見 `modern_hd_steady_world.rs`）：
//! - 不保存凍結來源（`modernHDRowShakeSource`）與簽章（`modernHDRowShakeSignature`）：HD 幀在 `start_native_24b4d` 內
//!   以同一份借用輸入直接準備，來源不可能在準備與使用之間被改寫，所以 `validateModernHDRowShake` 的「凍結來源改變」「原生
//!   暫存緩衝改變」「原生視窗改變」三項重新推導比對不做（它們比對的就是啟動時剛算出來的值）。
//! - `stageModernHDRowShake`（換主題時替進行中的工作重做 HD 幀）不移植，維持 `r8`：工作持有建立時的主題序號
//!   （[`Game::modern_theme_token`]），序號不符時 `draw_native_24b4d` 退回原生索引畫格（同 Go `job.hdTheme == g.modernStoryPortraits`
//!   不成立的分支），工作之後不再有 HD 幀；下一個列震動用新主題。

use super::*;

/// Go：`modern_hd_row_shake.go:14`
///
/// Rust 不保存凍結來源（見模組說明），這個型別只是骨架保留的空結構，`TransitionRevealJob.hd_source` 恆為 `None`。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ModernHDRowShakeSource {}

impl Game {
    /// Go：`modern_hd_row_shake.go:81`，`func (g *Game) prepareModernHDRowShake(j *transitionRevealJob, set *modernStoryPortraitSet) ([]*modernHDMapFrame, error)`
    ///
    /// 簽名改寫：Go 從工作的凍結來源取輸入；Rust 直接收借用的輸入、播種緩衝（`seed`，啟動前的 `nativeMapWork`）、調色盤與
    /// 兩列的 VGA 畫格。沒有主題或主題沒有 HD 地圖人物回 `None`（Go 的 `nil, nil`）；只有部分人物是錯誤。
    pub(crate) fn prepare_modern_hd_row_shake(
        &self,
        input: &indexedmap::NativeFrameInput<'_>,
        seed: &[u8],
        palette: &[ColorRgba],
        frames: &[Vec<u8>; 2],
        set: Option<&ModernStoryPortraitSet>,
    ) -> Result<Option<Vec<ModernHDMapFrame>>> {
        let Some(set) = set.filter(|set| !set.map_sprites_hd.is_empty()) else {
            return Ok(None);
        };
        if set.map_sprites_hd.len() != 125 {
            return Err(game_err!("modern HD row shake: partial HD world"));
        }
        if palette.len() != 256 || self.native_map_assets.is_none() {
            return Err(game_err!("modern HD row shake: incomplete producer"));
        }
        let terrain = self.hd_terrain_source(input, palette, set)?;
        let terrain = terrain.as_ref().map(|(map, colours)| (&**map, colours));
        let mut result = Vec::with_capacity(2);
        for (row, native) in frames.iter().enumerate() {
            let mut frame = prepare_modern_hd_map_frame(
                input,
                seed,
                palette,
                &set.map_sprites_hd,
                terrain,
                ModernHDMapMotion::Row(row as i64),
                None,
                None,
            )?;
            self.apply_modern_hd_map_hud(&mut frame, input, palette, set, Some(row as i64))?;
            let background =
                frame.background.as_ref().ok_or_else(|| game_err!("modern HD world: incomplete published sources"))?;
            let mut border = (**background).clone();
            let width = border.width as usize;
            let data = border.pixels_mut();
            for y in 0..200usize {
                for x in 0..320usize {
                    if !(4..316).contains(&x) || !(4..196).contains(&y) {
                        let c = palette[usize::from(native[y * 320 + x])];
                        data[(y * width + x) * 4..(y * width + x) * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, 255]);
                    }
                }
            }
            frame.background = Some(Arc::new(border));
            frame.overlays_above_ui = true;
            result.push(frame);
        }
        Ok(Some(result))
    }
}

#[cfg(test)]
#[path = "modern_hd_row_shake_test.rs"]
mod tests;
