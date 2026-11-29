//! Go 來源：`remake/cmd/fd2/modern_hd_field_event61.go`（130 行）。
//!
//! #332 第二片：事件 61（第 26 章，FDOTHER #45 共 59 幀）的 HD 呈現。HD 美術開著時，每一幀是凍結的穩定 HD 世界，加上
//! 一塊 48×12 的覆蓋層（原生 FDOTHER #45 只寫 8×2 個目的位元組，放大 6 倍）；原版美術加 HD 介面時，只在事件開始時留住
//! 該幀的 HUD 面板，原生幀照原樣畫。
//!
//! 偏離 Go 的地方（Rust 的 `NativeFrameInput` 借用素材，不能存進工作，見 `modern_hd_steady_world.rs`）：
//! - Go 的 `freezeModernHDFieldEvent61` 以 `freezeNativeCommand9MapInput` 凍結穩定畫格的輸入，再由
//!   `prepareModernHDCommandSteadyStage` 重新準備世界。Rust 改取 `compose_native_map_frame` 剛記下的穩定世界
//!   （[`Game::freeze_modern_hd_steady_world`]，核對它的原生 VGA 就是 `native_map_vga`），並照 Go 的 `validate` 檢查
//!   時程常數與每一幀在 8×2 矩形外沒有任何寫入；來源簽章（`hashes`）不保存，因為幀就是剛才算出來的。
//! - `prepareModernHDFieldEvent61NativeHUD`：原版美術加 HD 介面時，HUD 面板就是 `compose_native_map_frame` 剛存進
//!   `native_interface_hud` 的那一個（Go 以凍結輸入重新準備同一個面板）。
//! - `stageModernHDFieldEvent61`（換主題時替進行中的事件重做 HD 幀）：工作持有事件建立時的穩定來源快照
//!   （[`NativeMapHDSteady`]，Go 的 `h.scene`），換主題或換介面時由 [`Game::stage_modern_hd_field_event61`] 用它重新準備
//!   （R6 開關前，解除 `event61-no-restage`）。事件建立時沒有主題也照 Go 留住來源快照。

use super::*;

/// Only the existing sixteen destination bytes cover the frozen HD world.
/// The native owner keeps every full frame, clock and completion transaction.
///
/// Go：`modern_hd_field_event61.go:14`
///
/// 欄位改寫：Go 另存 `scene`、`presentation`、`hashes`（只用來在準備時重新驗證），Rust 在建立時驗證一次，不保存。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDFieldEvent61 {
    /// HD 世界加覆蓋層的 59 張幀（沒有 HD 地圖人物時空）。
    pub(crate) frames: Vec<Arc<ModernHDMapFrame>>,
    /// 準備幀時的主題序號（Go `theme` 指標；0 是沒有主題）。
    pub(crate) theme: u64,
    /// 原版美術加 HD 介面時留住的 HUD 面板（Go `nativeHUD`）。
    pub(crate) native_hud: Option<ModernHDMapHUDPanel>,
    /// 建立事件時的 DAC 調色盤（Go `scene.palette`）：HUD 圖層補畫 8×2 色塊用。
    pub(crate) palette: ColorPalette,
}

/// 事件 61 的時程常數，與每一幀只在 `x∈[36,44)`、`y∈[151,153)` 這 16 個位元組與穩定畫格不同。
///
/// Go：`modern_hd_field_event61.go:77`，`func (g *Game) validateModernHDFieldEvent61(job *nativeFieldEvent61Job) error`
///
/// 簽名改寫：Go 從工作與凍結來源取值，Rust 收事件計畫、各幀與凍結時的原生 VGA；Go 對 `scene.validate(g)` 與每幀 SHA-256
/// 的重新比對不做（見模組說明）。
pub(crate) fn validate_modern_hd_field_event61(
    plan: &battle::NativeFieldEvent61Plan,
    frames: &[Vec<u8>],
    vga: &[u8],
) -> Result<()> {
    let p = &plan.presentation;
    if p.resource != 45
        || p.frames != 59
        || p.stride != 320
        || p.destination_offset != 48356
        || p.transparent != -1
        || p.delay_ticks != 2
        || frames.len() as i64 != p.frames
    {
        return Err(game_err!("modern HD event61: native schedule changed"));
    }
    for frame in frames {
        if frame.len() != 64000 || vga.len() != 64000 {
            return Err(game_err!("modern HD event61: native frame changed"));
        }
        for (at, &value) in frame.iter().enumerate() {
            let (x, y) = (at % 320, at / 320);
            if (!(36..44).contains(&x) || !(151..153).contains(&y)) && value != vga[at] {
                return Err(game_err!("modern HD event61: write outside source rectangle"));
            }
        }
    }
    Ok(())
}

impl Game {
    /// 事件 61 的 HD 呈現（事件建立時，原生每一幀都已合成）。沒有 HD 地圖人物也不是原版美術加 HD 介面時回 `None`。
    ///
    /// 合併 Go 的 `freezeModernHDFieldEvent61`、`prepareModernHDFieldEvent61`（`modern_hd_field_event61.go:40`）與
    /// `prepareModernHDFieldEvent61NativeHUD`（`:101`）。HD 地圖人物只有部分組數是錯誤；穩定世界缺少或與原生畫格不同
    /// 也是錯誤（失敗即關閉，事件不發布，呼叫端回報）。
    pub(crate) fn prepare_modern_hd_field_event61(
        &self,
        plan: &battle::NativeFieldEvent61Plan,
        frames: &[Vec<u8>],
    ) -> Result<Option<ModernHDFieldEvent61>> {
        self.prepare_modern_hd_field_event61_from(
            plan,
            frames,
            self.native_map_hd_steady.as_ref(),
            &self.native_map_vga,
            &self.native_map_dac,
            false,
        )
    }

    /// [`Game::prepare_modern_hd_field_event61`] 對一份凍結的來源（Go 的 `h.scene`：穩定來源快照、事件建立時的 VGA 與 DAC）。
    /// `recompute_hud` 為真時原版美術加 HD 介面的 HUD 面板由來源的輸入重新準備（換主題或換介面，Go
    /// `prepareModernHDFieldEvent61NativeHUD`）；否則取事件開始時 `compose_native_map_frame` 剛存進 `native_interface_hud` 的那一個。
    pub(crate) fn prepare_modern_hd_field_event61_from(
        &self,
        plan: &battle::NativeFieldEvent61Plan,
        frames: &[Vec<u8>],
        scene: Option<&NativeMapHDSteady>,
        vga: &[u8],
        dac: &[u8],
        recompute_hud: bool,
    ) -> Result<Option<ModernHDFieldEvent61>> {
        let hd_world = self.modern_story_portraits.as_ref().filter(|set| !set.map_sprites_hd.is_empty());
        let hud_only = self.modern_story_portraits.is_none() && self.modern_hd_interface_enabled();
        if hd_world.is_none() && !hud_only {
            return Ok(None);
        }
        let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(dac)?);
        let mut hd = ModernHDFieldEvent61 { palette: palette.clone(), ..Default::default() };
        if let Some(set) = hd_world {
            if set.map_sprites_hd.len() != 125 {
                return Err(game_err!("modern HD event61: incomplete world or frozen source"));
            }
            validate_modern_hd_field_event61(plan, frames, vga)?;
            let scene = scene.ok_or_else(|| game_err!("modern HD compound map: frozen source absent"))?;
            let base = self.steady_world_from(scene, vga)?;
            for (i, source) in frames.iter().enumerate() {
                let mut patch = Picture::new_image(48, 12);
                let data = patch.pixels_mut();
                for y in 0..12usize {
                    for x in 0..48usize {
                        let c = palette[usize::from(source[(151 + y / 6) * 320 + 36 + x / 6])];
                        data[(y * 48 + x) * 4..(y * 48 + x) * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                    }
                }
                let mut frame = (*base).clone();
                frame.overlays.push(ModernHDMapOverlayDraw {
                    entry: i as i64,
                    image: Some(Arc::new(patch)),
                    rect: rect(36 * 6, 151 * 6, 36 * 6 + 48, 151 * 6 + 12),
                    scale_to_rect: false,
                });
                frame.overlays_above_ui = true;
                hd.frames.push(Arc::new(frame));
            }
            hd.theme = self.modern_theme_token();
        } else {
            validate_modern_hd_field_event61(plan, frames, vga)?;
            hd.native_hud = if recompute_hud {
                let scene = scene.ok_or_else(|| game_err!("modern HD compound map: frozen source absent"))?;
                let input = scene.input.clone()?;
                let assets =
                    self.native_map_assets.as_ref().ok_or_else(|| game_err!("native map assets unavailable"))?;
                input.with_input(assets, |input| self.prepare_modern_hd_map_hud_panel(input, &palette, None))?
            } else {
                self.native_interface_hud.clone()
            };
        }
        Ok(Some(hd))
    }

    /// 換主題或換介面時替進行中的事件 61 重新準備 HD 幀與（原版美術加 HD 介面的）HUD 面板。
    ///
    /// Go：`modern_hd_field_event61.go:113`，`func (g *Game) stageModernHDFieldEvent61(set *modernStoryPortraitSet) (func(), error)`
    pub(crate) fn stage_modern_hd_field_event61(&self) -> Result<StagedAction> {
        let Some(job) = self.native_field_event61.as_ref() else { return Ok(Box::new(|_| {})) };
        let (vga, dac) = match job.scene.as_ref() {
            Some(scene) => (scene.vga.as_slice(), scene.dac.as_slice()),
            None => (&[][..], &[][..]),
        };
        let hd =
            self.prepare_modern_hd_field_event61_from(&job.plan, &job.frames, job.scene.as_ref(), vga, dac, true)?;
        Ok(Box::new(move |g: &mut Game| {
            if let Some(job) = g.native_field_event61.as_mut() {
                job.hd = hd;
            }
        }))
    }
}

#[cfg(test)]
#[path = "modern_hd_field_event61_test.rs"]
mod tests;
