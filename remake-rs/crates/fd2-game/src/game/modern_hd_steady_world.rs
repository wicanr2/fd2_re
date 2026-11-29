//! Rust 新增（沒有 Go 對應檔）：#331 第一片的 HD 凍結世界。
//!
//! Go 的到期框、獎勵訊息與完整獎勵在建立時以 `freezeNativeCommand9MapInput` 凍結當下穩定畫格的輸入
//! （`g.nativeMapFrameSource`，借用素材與戰場狀態），包成 `modernHDCompoundMapScene`，再由
//! `prepareModernHDCommandSteadyStage` 重新準備一張 HD 世界；整個流程在 `PORTING.md`「D 組：HD 預凍結延後」記為
//! `todo!`，屬 #334（複合指令與指令 9，已在 #334 移植）。Rust 的 `NativeFrameInput` 借用素材，不能存進 `Game`，所以這裡改成：
//!
//! - 每次穩定合成（不走行、沒有回合橫幅）且 HD 地圖美術開著，[`Game::compose_native_map_frame_buffers`] 把當時準備好的
//!   HD 世界連同它的原生 VGA 畫格記進 [`NativeMapHDSteady`]（準備失敗時記下錯誤，凍結時才回報，同 Go 的 `scene.err`）。
//! - 凍結時（[`Game::freeze_modern_hd_steady_world`]）核對記下的 VGA 與呼叫端的來源相同（Go 的
//!   `bytes.Equal(vga, g.nativeMapVGA)`），再照 `prepareModernHDCommandSteadyStage` 補原生邊框與「覆蓋層在介面之上」。
//!
//! 偏離 Go 的地方：世界在合成當下用合成當下的色盤準備（Go 在凍結時以當時的色盤重新準備；兩者之間色盤不變時相同，
//! 邊框的原生色仍用凍結時的色盤）；來源完整性的雜湊核對（`validate` 的重組比對）不做，因為世界直接來自那次合成。
//! R6 開關前：演出建立時留住這份來源快照（[`NativeMapHDSteady`]），換主題或換介面時用 [`Game::steady_world_from`] 重新準備世界。
//! 主題序號（[`Game::modern_theme_token`]）不符、又沒有重新準備的世界不用，該演出剩下的畫格畫原版（失敗即關閉，不畫近似畫面）。

use super::*;

/// 最近一次穩定合成的世界與它的來源（Go `nativeMapFrameSource` 加合成當時的 `nativeMapWork`、`nativeMapVGA`、DAC）。
///
/// R6 開關前：來源（`input`、`work`、`vga`、`dac`、`stage`）在每次穩定合成都無條件記下，不論當時有沒有 HD 美術，所以演出建立
/// 之後才開 F2 或換主題時，可以用同一份來源重新準備世界（[`Game::steady_world_from`]）。`frame` 只在合成當下 HD 地圖美術開著時
/// 備好（`theme` 是那時的主題序號，0 是沒有）。
#[derive(Debug, Clone)]
pub(crate) struct NativeMapHDSteady {
    /// 準備好的世界；失敗或合成當下沒有 HD 美術時是錯誤（`theme` 為 0）。
    pub(crate) frame: Result<Arc<ModernHDMapFrame>>,
    /// 準備 `frame` 時的主題序號（[`Game::modern_theme_token`]），0 是沒有。
    pub(crate) theme: u64,
    /// 準備 `frame` 時 HD 介面是否開著（世界帶 HUD 面板與否取決於它）：換介面後 `frame` 不能沿用。
    pub(crate) hd_interface: bool,
    /// 該次合成的原生 VGA 畫格。
    pub(crate) vga: Vec<u8>,
    /// 該次合成的暫存緩衝（Go 的 `scene.work`）。
    pub(crate) work: Vec<u8>,
    /// 該次合成的 DAC（Go 的 `scene.palette` 由它取得）。
    pub(crate) dac: Vec<u8>,
    /// 該次合成的第 23 章暫存底層（沒有是 `None`）。
    pub(crate) stage: Option<NativeCh23AdapterState>,
    /// #334 A 片：該次合成的凍結輸入（Go `nativeMapFrameSource` 經 `freezeCompoundMapInput` 的結果）。複合地圖場景
    /// （指令 32 到 35、修飾、道具）取它在不同調色盤與狀態下重新準備世界；失敗時是凍結的錯誤。
    pub(crate) input: Result<Arc<FrozenCompoundMapInput>>,
}

impl Game {
    /// Go `hdPresentationEnabled()`（`player_interface.go:32`）：介面 HD 或美術 HD。
    pub(crate) fn hd_presentation_enabled(&self) -> bool {
        self.modern_hd_interface_enabled() || self.modern_story_portraits.as_ref().is_some_and(|set| set.has_hd)
    }

    /// 主題的身分：Go 的 `g.modernStoryPortraits` 指標。沒有主題是 0，有主題是發布序號（每次發布加一，不為 0）。
    pub(crate) fn modern_theme_token(&self) -> u64 {
        if self.modern_story_portraits.is_some() { self.modern_theme_epoch } else { 0 }
    }

    /// 演出持有的世界是否屬於目前的主題（Go `p.world != nil && p.theme == g.modernStoryPortraits`）。
    pub(crate) fn modern_hd_world_current(&self, world: Option<&Arc<ModernHDMapFrame>>, theme: u64) -> bool {
        world.is_some() && theme != 0 && theme == self.modern_theme_token()
    }

    /// 最近一次穩定合成的凍結輸入（Go `freezeNativeCommand9MapInput` 的結果）。穩定世界缺少、或它的原生畫格與目前的
    /// `native_map_vga` 不同（例如合成之後又換了畫面）失敗，同 Go 的 `typed input differs from frozen VGA snapshot`。
    ///
    /// Go：`modern_hd_player9_map.go:22`，`func (g *Game) freezeNativeCommand9MapInput() (indexedmap.NativeFrameInput, error)`
    pub(crate) fn steady_compound_input(&self) -> Result<Arc<FrozenCompoundMapInput>> {
        let Some(steady) = self.native_map_hd_steady.as_ref() else {
            return Err(game_err!("modern HD compound map: frozen source absent"));
        };
        if steady.vga != self.native_map_vga {
            return Err(game_err!("modern HD player9: typed input differs from frozen VGA snapshot"));
        }
        steady.input.clone()
    }

    /// 最近一次穩定合成的凍結輸入，不核對原生畫格（Go `*g.nativeMapFrameSource`，天空之鑰的 `freezeModernSkyKeyWorld` 直接取它）。
    /// 沒有穩定世界回 `None`；凍結當時失敗時是那個錯誤。
    pub(crate) fn steady_input(&self) -> Option<Result<Arc<FrozenCompoundMapInput>>> {
        self.native_map_hd_steady.as_ref().map(|steady| steady.input.clone())
    }

    /// 凍結一張 HD 世界給進行中的演出：取最近一次穩定合成的世界，核對它的原生畫格就是 `source`，補原生邊框並讓覆蓋層畫在
    /// 介面之上（Go `prepareModernHDCommandSteadyStage` 的結尾）。
    ///
    /// Go：`modern_hd_commands10_12_map.go:43`，`func (g *Game) prepareModernHDCommandSteadyStage(in indexedmap.NativeFrameInput, work, vga []byte, palette color.Palette, set *modernStoryPortraitSet, stage *nativeCh23AdapterState) (*modernHDMapFrame, error)`
    pub(crate) fn freeze_modern_hd_steady_world(&self, source: &[u8]) -> Result<Arc<ModernHDMapFrame>> {
        let Some(steady) = self.native_map_hd_steady.as_ref() else {
            return Err(game_err!("modern HD compound map: frozen source absent"));
        };
        self.steady_world_from(steady, source)
    }

    /// [`Game::freeze_modern_hd_steady_world`] 對一份演出持有的穩定來源快照（Go 的 `scene`）：快照的世界屬於目前主題就直接用，
    /// 否則（建立之後才開 F2 或換了主題）以快照的輸入、暫存緩衝、VGA 與 DAC 重新準備，同 Go `stageModernHD*` 的重新準備。
    pub(crate) fn steady_world_from(&self, steady: &NativeMapHDSteady, source: &[u8]) -> Result<Arc<ModernHDMapFrame>> {
        if steady.vga.len() != 64000 || source.len() != 64000 || steady.vga != source {
            return Err(game_err!("modern HD player9: typed input differs from frozen VGA snapshot"));
        }
        let token = self.modern_theme_token();
        let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&steady.dac)?);
        let frame = if token != 0 && steady.theme == token && steady.hd_interface == self.modern_hd_interface_enabled()
        {
            match &steady.frame {
                Ok(frame) => frame.clone(),
                Err(err) => {
                    return Err(game_err!("modern HD compound map: frozen source unavailable: {}", err.message()));
                }
            }
        } else {
            let (Some(set), Some(assets)) = (
                self.modern_story_portraits.as_ref().filter(|set| set.map_sprites_hd.len() == 125),
                self.native_map_assets.as_ref(),
            ) else {
                return Err(game_err!("modern HD compound map: frozen source unavailable: no HD world for this theme"));
            };
            let input = match &steady.input {
                Ok(input) => input.clone(),
                Err(err) => {
                    return Err(game_err!("modern HD compound map: frozen source unavailable: {}", err.message()));
                }
            };
            let frame = input.with_input(assets, |input| {
                self.prepare_modern_hd_command_steady_stage(
                    input,
                    &steady.work,
                    &steady.vga,
                    &palette,
                    set,
                    steady.stage.as_ref(),
                )
            })?;
            return Ok(Arc::new(frame));
        };
        let Some(background) = frame.background.as_ref() else {
            return Err(game_err!("modern HD world: incomplete published sources"));
        };
        let mut pixels = background.read_pixels().to_vec();
        for y in 0..200usize {
            for x in 0..320usize {
                if !(4..316).contains(&x) || !(4..196).contains(&y) {
                    let c = palette[usize::from(source[y * 320 + x])];
                    pixels[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, 255]);
                }
            }
        }
        let mut picture = Picture::new_image(320, 200);
        picture.write_pixels(&pixels);
        let mut frozen = (*frame).clone();
        frozen.background = Some(Arc::new(picture));
        frozen.overlays_above_ui = true;
        Ok(Arc::new(frozen))
    }
}
