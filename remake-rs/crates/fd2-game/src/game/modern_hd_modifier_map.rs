//! Go 來源：`remake/cmd/fd2/modern_hd_modifier_map.go`（88 行）。
//!
//! #334 A 片：修飾（指令 17 到 23、25 到 27 的玩家調色盤閃爍，以及敵方指令修飾）的地圖演出。調色盤閃爍的八個相位只改 DAC 第 0
//! 色，每個不同的第 0 色各準備一張穩定世界（場景複本帶各自的調色盤）；效果、遮罩與數字格綁到交易前後的場景。

use super::*;

/// Go：`modern_hd_modifier_map.go:56`，`type modernHDModifierSources struct`
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDModifierSources {
    pub(crate) initial: Option<Arc<ModernHDCompoundMapScene>>,
    pub(crate) post: Option<Arc<ModernHDCompoundMapScene>>,
    pub(crate) palettes: Vec<ColorPalette>,
    pub(crate) effects: Vec<Vec<u8>>,
    pub(crate) digits: Vec<Vec<u8>>,
    pub(crate) effect_sources: Vec<Vec<indexedmap::NativeCommandTailLayer>>,
    pub(crate) digit_sources: Vec<Vec<indexedmap::NativeCommandTailLayer>>,
    pub(crate) targets: Vec<indexedmap::NativeCommandHealTailTarget>,
    pub(crate) mask: Vec<u8>,
    pub(crate) mask_index: u8,
}

impl Game {
    /// Selection closures are frozen by the same checked writer used by player9.
    /// A failed capture remains attached to the candidate until HD admission.
    ///
    /// Go：`modern_hd_modifier_map.go:12`，`func (g *Game) freezeModernHDModifierScene(palette color.Palette) *modernHDCompoundMapScene`
    ///
    /// 凍結輸入取穩定畫格記下的輸入（[`Game::steady_compound_input`]，Go `freezeNativeCommand9MapInput`）。
    pub(crate) fn freeze_modern_hd_modifier_scene(&self, palette: &[ColorRgba]) -> Arc<ModernHDCompoundMapScene> {
        let input = self.steady_compound_input();
        self.new_modern_hd_compound_map_scene(input, &self.native_map_work, &self.native_map_vga, palette)
    }

    /// Go：`modern_hd_modifier_map.go:17`，`func bindModernHDModifierPalette(frames []nativeCompoundPresentedFrame, scene *modernHDCompoundMapScene, palettes []color.Palette) error`
    ///
    /// 簽名改寫：場景複本要封印，所以是 `Game` 的方法（取素材庫）。`scene` 為 `None` 時只檢查調色盤彼此一致（Go 還比對場景的
    /// 調色盤；兩者都由同一個 DAC 只改第 0 色組成）。
    pub(crate) fn bind_modern_hd_modifier_palette(
        &self,
        frames: &mut [NativeCompoundPresentedFrame],
        scene: Option<&Arc<ModernHDCompoundMapScene>>,
        palettes: &[ColorPalette],
    ) -> Result<()> {
        let reference = scene.map(|scene| scene.palette.as_slice()).or_else(|| palettes.first().map(Vec::as_slice));
        if reference.is_none_or(|palette| palette.len() != 256) || frames.len() != 8 || palettes.len() != 8 {
            return Err(game_err!("modern HD modifier: palette source count differs"));
        }
        let reference = reference.expect("上面檢查過");
        let mut scenes: Vec<([u8; 4], Arc<ModernHDCompoundMapScene>)> = Vec::new();
        for (i, palette) in palettes.iter().enumerate() {
            if palette.len() != 256 {
                return Err(game_err!("modern HD modifier: palette source absent"));
            }
            if palette[1..] != reference[1..] {
                return Err(game_err!("modern HD modifier: palette changed outside entry zero"));
            }
            let zero = palette[0];
            let Some(scene) = scene else { continue };
            let key = [zero.r, zero.g, zero.b, zero.a];
            let coloured = match scenes.iter().find(|(cached, _)| *cached == key) {
                Some((_, coloured)) => coloured.clone(),
                None => {
                    let mut copy = (**scene).clone();
                    copy.palette = palette.clone();
                    if let Some(assets) = self.native_map_assets.as_ref() {
                        copy.seal(assets);
                    }
                    let coloured = Arc::new(copy);
                    scenes.push((key, coloured.clone()));
                    coloured
                }
            };
            bind_modern_hd_compound_map(
                &mut frames[i..i + 1],
                Some(&coloured),
                std::slice::from_ref(&scene.vga),
                None,
                &[],
                0,
                false,
                "map-palette",
            )?;
        }
        if scene.is_none() {
            // 沒有場景（忠實模式）：長度與重複綁定的檢查照 Go 做。
            for frame in frames.iter() {
                if frame.hd_sources.is_some() || frame.hd_map.is_some() {
                    return Err(game_err!("modern HD compound map: native frame unavailable or already bound"));
                }
            }
        }
        Ok(())
    }
}

/// Only provenance is attached here. The native producer owns all image bytes,
/// stage counts, samples and the separate transaction publication boundary.
///
/// Go：`modern_hd_modifier_map.go:65`，`func bindModernHDModifierFrames(frames []nativeCompoundPresentedFrame, source modernHDModifierSources) error`
impl Game {
    pub(crate) fn bind_modern_hd_modifier_frames(
        &self,
        frames: &mut [NativeCompoundPresentedFrame],
        source: &ModernHDModifierSources,
    ) -> Result<()> {
        let (prefix, effects, digits) = (source.palettes.len(), source.effects.len(), source.digits.len());
        if (source.initial.is_some() != source.post.is_some())
            || (prefix != 0 && prefix != 8)
            || effects == 0
            || source.effect_sources.len() != effects
            || source.digit_sources.len() != digits
            || frames.len() != prefix + effects + 11 + digits
        {
            return Err(game_err!("modern HD modifier: source schedule differs"));
        }
        let (initial, post) = (source.initial.as_ref(), source.post.as_ref());
        if prefix != 0 {
            self.bind_modern_hd_modifier_palette(&mut frames[..prefix], initial, &source.palettes)?;
        }
        bind_modern_hd_compound_map(
            &mut frames[prefix..prefix + effects],
            initial,
            &source.effects,
            Some(&source.effect_sources),
            &[],
            0,
            true,
            "map-effect",
        )?;
        // Go 取 `source.initial.vga`，也就是演出開始時的原生 VGA 畫格。
        bind_modern_hd_compound_map_mask(
            &mut frames[prefix + effects..prefix + effects + 11],
            initial,
            &self.native_map_vga,
            &source.mask,
            &source.targets,
            source.mask_index,
            "map-mask",
        )?;
        if digits != 0 {
            return bind_modern_hd_compound_map(
                &mut frames[prefix + effects + 11..],
                post,
                &source.digits,
                Some(&source.digit_sources),
                &[],
                0,
                true,
                "map-digits",
            );
        }
        Ok(())
    }
}
