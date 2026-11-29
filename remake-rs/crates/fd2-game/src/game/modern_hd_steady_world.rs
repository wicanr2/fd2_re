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
//! 凍結來源不保存，所以換主題時不能替進行中的演出重做世界：主題序號（[`Game::modern_theme_token`]）不符的世界不用，
//! 該演出剩下的畫格畫原版（失敗即關閉，不畫近似畫面）。

use super::*;

/// 最近一次穩定合成的 HD 世界（Go `nativeMapFrameSource` 的 HD 對應）。
#[derive(Clone)]
pub(crate) struct NativeMapHDSteady {
    /// 準備好的世界；失敗時是當時的錯誤。
    pub(crate) frame: Result<Arc<ModernHDMapFrame>>,
    /// 該次合成的原生 VGA 畫格。
    pub(crate) vga: Vec<u8>,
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

    /// 凍結一張 HD 世界給進行中的演出：取最近一次穩定合成的世界，核對它的原生畫格就是 `source`，補原生邊框並讓覆蓋層
    /// 畫在介面之上（Go `prepareModernHDCommandSteadyStage` 的結尾）。
    ///
    /// Go：`modern_hd_commands10_12_map.go:43`，`func (g *Game) prepareModernHDCommandSteadyStage(in indexedmap.NativeFrameInput, work, vga []byte, palette color.Palette, set *modernStoryPortraitSet, stage *nativeCh23AdapterState) (*modernHDMapFrame, error)`
    pub(crate) fn freeze_modern_hd_steady_world(&self, source: &[u8]) -> Result<Arc<ModernHDMapFrame>> {
        let Some(steady) = self.native_map_hd_steady.as_ref() else {
            return Err(game_err!("modern HD compound map: frozen source absent"));
        };
        let frame = match &steady.frame {
            Ok(frame) => frame,
            Err(err) => {
                return Err(game_err!("modern HD compound map: frozen source unavailable: {}", err.message()));
            }
        };
        if steady.vga.len() != 64000 || source.len() != 64000 || steady.vga != source {
            return Err(game_err!("modern HD player9: typed input differs from frozen VGA snapshot"));
        }
        let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&self.native_map_dac)?);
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
        let mut frozen = (**frame).clone();
        frozen.background = Some(Arc::new(picture));
        frozen.overlays_above_ui = true;
        Ok(Arc::new(frozen))
    }
}
