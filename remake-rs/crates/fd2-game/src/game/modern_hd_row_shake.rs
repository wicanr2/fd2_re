//! Go 來源：`remake/cmd/fd2/modern_hd_row_shake.go`（122 行）。
//!
//! #332 第一片：0x24B4D 兩列交替震動的 HD 幀。HD 美術（F2）開著時，兩個來源列各準備一張 HD 世界（地形多畫一列、
//! 視窗取位移列，HUD 單位補丁與面板上移一個原生像素），四周的原生邊框取該列的 VGA。
//!
//! 移植的 Go：`prepareModernHDRowShake`、`validateModernHDRowShake` 的製作端檢查（調色盤長度），其餘見下。
//!
//! 偏離 Go 的地方（Rust 的 `NativeFrameInput` 借用素材，不能存進工作，見 `modern_hd_steady_world.rs`）：
//! - Go 的凍結來源（`modernHDRowShakeSource`）持有 `indexedmap.NativeFrameInput`；Rust 持有擁有的凍結輸入
//!   （[`FrozenCompoundMapInput`]）加播種緩衝與啟動前的 VGA，素材庫的 bank 在使用當下借出。來源與 Go 一樣在建立時無條件凍結，
//!   換主題或換介面時用它重新準備（[`Game::stage_modern_hd_row_shake`]，Go `stageModernHDRowShake`）。
//! - Go 的簽章（`modernHDRowShakeSignature`）是 JSON 摘要；Rust 的來源就是建立當下的值，簽章改比對輸入身分的 SHA-256
//!   （[`FrozenCompoundMapInput::digest`]），其餘三項重新推導比對（原生暫存緩衝、原生視窗）照 Go 在重新準備前執行。
//! - 原版模式（沒有主題）的凍結失敗是潛伏的，換主題時才回報。

use super::*;

/// Go：`modern_hd_row_shake.go:14`，`type modernHDRowShakeSource struct`
///
/// 欄位改寫：`Input` 是擁有的凍結輸入；`MapIndex` 在輸入裡；簽章是輸入身分的摘要。
#[derive(Debug, Clone)]
pub(crate) struct ModernHDRowShakeSource {
    pub(crate) input: FrozenCompoundMapInput,
    pub(crate) seed: Vec<u8>,
    pub(crate) initial_vga: Vec<u8>,
    pub(crate) signature: [u8; 32],
}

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

impl ModernHDRowShakeSource {
    /// 凍結列震動的來源：`input` 是合成前的輸入（Go `freezeModernHDCommandGeometry(in)` 的結果），`seed` 是啟動前的
    /// 暫存緩衝，`initial_vga` 是啟動前的 VGA。
    pub(crate) fn freeze(
        assets: &NativeMapAssets,
        input: &indexedmap::NativeFrameInput<'_>,
        seed: &[u8],
        initial_vga: &[u8],
    ) -> Result<Self> {
        let input = freeze_compound_map_input(assets.map_index, input)?;
        let signature = input.digest(assets)?;
        Ok(Self { input, seed: seed.to_vec(), initial_vga: initial_vga.to_vec(), signature })
    }
}

impl Game {
    /// 以凍結來源重新合成原生暫存緩衝與兩列視窗，必須與工作保存的逐位元組相同；簽章與調色盤長度也要相符。
    ///
    /// Go：`modern_hd_row_shake.go:41`，`func (g *Game) validateModernHDRowShake(j *transitionRevealJob) error`
    pub(crate) fn validate_modern_hd_row_shake(&self, j: &TransitionRevealJob) -> Result<()> {
        let incomplete = || game_err!("modern HD row shake: incomplete producer");
        let (Some(assets), Some(s)) = (self.native_map_assets.as_ref(), j.hd_source.as_ref()) else {
            return Err(incomplete());
        };
        if s.input.map_index != assets.map_index || j.palette.len() != 256 {
            return Err(incomplete());
        }
        if s.input.digest(assets)? != s.signature {
            return Err(game_err!("modern HD row shake: frozen source changed"));
        }
        s.input.with_input(assets, |input| {
            let mut work = s.seed.clone();
            let mut vga = s.initial_vga.clone();
            indexedmap::compose_native24_b4_d_staging(&mut work, &native_transition_input(input))?;
            indexedmap::compose_native_frame(&mut work, &mut vga, input)?;
            if work != j.work {
                return Err(game_err!("modern HD row shake: native work changed"));
            }
            for row in 0..2usize {
                let mut pixels = vga.clone();
                fdother::copy_native_transition_viewport(
                    &mut pixels[0x504..],
                    320,
                    &work,
                    fdother::NATIVE_TRANSITION_STAGE_OFFSET + row as i64 * fdother::NATIVE_TRANSITION_STAGE_STRIDE,
                    fdother::NATIVE_TRANSITION_STAGE_STRIDE,
                    fdother::NATIVE_TRANSITION_STAGE_WIDTH,
                    fdother::NATIVE_TRANSITION_STAGE_HEIGHT,
                )?;
                if pixels != j.frames[row] {
                    return Err(game_err!("modern HD row shake: native viewport changed"));
                }
            }
            Ok(())
        })
    }

    /// 換主題或換介面時替進行中的列震動重新準備兩列 HD 幀（沒有主題或主題沒有 HD 地圖人物時清空）。
    ///
    /// Go：`modern_hd_row_shake.go:108`，`func (g *Game) stageModernHDRowShake(set *modernStoryPortraitSet) (func(), error)`
    pub(crate) fn stage_modern_hd_row_shake(&self) -> Result<StagedAction> {
        let Some(job) = self.transition_reveal.as_ref() else { return Ok(Box::new(|_| {})) };
        let set = self.modern_story_portraits.as_ref().filter(|set| !set.map_sprites_hd.is_empty());
        let frames = match set {
            None => None,
            Some(set) => {
                if set.map_sprites_hd.len() != 125 {
                    return Err(game_err!("modern HD row shake: partial HD world"));
                }
                let Some(source) = job.hd_source.as_ref() else {
                    return Err(match job.hd_source_err.as_deref() {
                        Some(err) => game_err!("modern HD row shake: frozen source unavailable: {err}"),
                        None => incomplete_row_shake(),
                    });
                };
                self.validate_modern_hd_row_shake(job)?;
                let assets = self.native_map_assets.as_ref().ok_or_else(incomplete_row_shake)?;
                source.input.with_input(assets, |input| {
                    self.prepare_modern_hd_row_shake(input, &source.seed, &job.palette, &job.frames, Some(set))
                })?
            }
        };
        let token = if frames.is_some() { self.modern_theme_token() } else { 0 };
        Ok(Box::new(move |g: &mut Game| {
            if let Some(job) = g.transition_reveal.as_mut() {
                job.hd_frames = frames.unwrap_or_default();
                job.hd_theme = token;
            }
        }))
    }
}

fn incomplete_row_shake() -> GameError {
    game_err!("modern HD row shake: incomplete producer")
}

#[cfg(test)]
#[path = "modern_hd_row_shake_test.rs"]
mod tests;
