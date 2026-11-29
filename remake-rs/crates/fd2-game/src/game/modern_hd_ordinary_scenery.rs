//! Go 來源：`remake/cmd/fd2/modern_hd_ordinary_scenery.go`（160 行）。
//!
//! 一般指令演出的背景與台座：原版把 BG 與 TAI 經 LUT 換色（索引重映射）畫進 base。這裡逐格比對 base 與六種原生 LUT 變體，
//! 只接受完全吻合的變體，把背景與台座綁成 HD 場景來源，並用原生畫格重建 base 核對。不用階段名稱或近似顏色推斷當時有哪張背景。

use std::collections::BTreeMap;

use super::*;

/// Go：`modern_hd_ordinary_scenery.go:13`，`type modernOrdinarySceneryMatcher`
struct ModernOrdinarySceneryMatcher {
    source: ModernHDBattleSource,
    basis: Arc<ModernBattleSurfaceLUTBasis>,
    luts: BTreeMap<i64, Vec<u8>>,
}

impl ModernOrdinarySceneryMatcher {
    /// Go：`modern_hd_ordinary_scenery.go:19`，`func (m *modernOrdinarySceneryMatcher) match(base []byte) (modernHDBattleSource, error)`
    fn matching(&self, base: &[u8]) -> Result<ModernHDBattleSource> {
        if base.len() != 64000 {
            return Err(game_err!("modern HD ordinary scenery: incomplete base"));
        }
        let f = &self.source.frame;
        for index in 10..=15i64 {
            let lookup = self.luts.get(&index);
            if index != 10 && lookup.is_none_or(|lookup| lookup.len() != 256) {
                continue;
            }
            let matches = f.mask.iter().enumerate().all(|(i, &mask)| {
                if mask == 0 {
                    return true;
                }
                let value = f.pixels[i];
                let value = lookup.map_or(value, |lookup| lookup[value as usize]);
                base[((f.y + i as i64 / f.width) * 320 + f.x + i as i64 % f.width) as usize] == value
            });
            if matches {
                let mut source = self.source.clone();
                if let Some(lookup) = lookup {
                    source.surface_lut = Some(self.basis.profile(index, lookup)?);
                }
                return Ok(source);
            }
        }
        Err(game_err!(
            "modern HD ordinary scenery: {}:{} does not match a native LUT variant",
            self.source.archive,
            self.source.resource
        ))
    }
}

/// Match only exact, proven native variants. No phase names or approximate
/// colours are used to infer which background was present in a frame.
///
/// Go：`modern_hd_ordinary_scenery.go:59`，`func bindModernHDOrdinaryScenery(bank modernHDCommandBankSource, background fdother.Frame, bgIndex int, platform fdother.Frame, taiIndex int, palette color.Palette, luts [][]byte) error`
pub(crate) fn bind_modern_hd_ordinary_scenery(
    bank: &mut dyn ModernHDCommandBank,
    background: &fdother::Frame,
    bg_index: i64,
    platform: &fdother::Frame,
    tai_index: i64,
    palette: &ColorPalette,
    luts: &[Vec<u8>],
) -> Result<()> {
    if !modern_battle_backdrop_geometry(background) {
        return Ok(());
    }
    let mut bg = modern_hd_battle_surface_frame(background)?;
    (bg.x, bg.y) = (0, 50);
    let tai = modern_battle_platform_source(platform, tai_index)?;
    let originals = [
        ModernHDBattleSource {
            archive: "BG.DAT".to_string(),
            resource: bg_index,
            frame: bg,
            fill: -1,
            ..Default::default()
        },
        tai.clone(),
    ];
    let mut matchers = Vec::with_capacity(2);
    for source in originals {
        let basis = new_modern_battle_surface_lut_basis(&source.frame, palette)?;
        let mut table = BTreeMap::new();
        for index in 11..=15usize {
            if let Some(lut) = luts.get(index).filter(|lut| lut.len() == 256) {
                table.insert(index as i64, lut.clone());
            }
        }
        matchers.push(ModernOrdinarySceneryMatcher { source, basis, luts: table });
    }
    let frames = bank.source_frames();
    let mut staged: Vec<Option<ModernHDBattleSources>> = vec![None; frames.len()];
    for (index, frame) in frames.iter().enumerate() {
        let Some(original) = &frame.hd_sources else {
            continue;
        };
        let mut sources = original.clone();
        let mut moving = false;
        for layer in sources.layers.iter_mut() {
            if layer.resource >= 0 || layer.panel_text.is_some() {
                continue;
            }
            let differs = frame.hd_phase != "prelude"
                || moving
                || !layer.archive.is_empty()
                || layer.fill != -1
                || !same_surface_frame(&layer.frame, &tai.frame);
            if differs {
                return Err(game_err!("modern HD ordinary scenery: moving platform differs"));
            }
            (layer.archive, layer.resource) = ("TAI.DAT".to_string(), tai_index);
            moving = true;
        }
        let wrap = |err: GameError| err.wrap(format!("{}: ", frame.hd_phase));
        let selected = matchers[0].matching(&sources.base).map_err(wrap)?;
        let mut scenery = vec![selected];
        if !moving {
            scenery.push(matchers[1].matching(&sources.base).map_err(wrap)?);
        }
        bind_modern_physical_base_scenery(Some(&mut sources), &mut scenery)?;
        let mut rebuilt = sources.base.clone();
        for source in &sources.base_scenery {
            if source.panel_text.is_some() {
                continue;
            }
            modern_battle_surface_native_frame(source)?.blit_at(&mut rebuilt, 320)?;
        }
        if rebuilt != original.base {
            return Err(game_err!("modern HD ordinary scenery: complete native reconstruction differs"));
        }
        staged[index] = Some(sources);
    }
    // Publish only after every candidate was validated.
    for (frame, sources) in bank.source_frames_mut().into_iter().zip(staged) {
        if sources.is_some() {
            frame.hd_sources = sources;
        }
    }
    Ok(())
}
