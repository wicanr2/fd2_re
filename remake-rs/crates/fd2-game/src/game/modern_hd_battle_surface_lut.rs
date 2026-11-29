//! Go 來源：`remake/cmd/fd2/modern_hd_battle_surface_lut.go`（213 行）。
//!
//! 一般指令演出在原版把戰鬥背景與台座經 LUT 換色（索引重映射）。HD 場景圖用同一份 LUT 的色差，以地形的四近鄰 RGB
//! 插值重新著色；原生來源像素不變，確切的 LUT 只用在原生退路。
//!
//! 每個基底與它至多五個色彩變體屬於同一個指令擁有者。Go 的 profile 是指標、快取在其中改寫；Rust 的基底與 profile 是
//! `Arc` 加內部鎖，來源複製後仍共用同一份快取。

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

use sha2::{Digest, Sha256};

use super::modern_hd_terrain::{ColourWeights, TerrainColourContext};
use super::*;

fn sha(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[derive(Debug, Default)]
struct BasisState {
    weights: HashMap<u32, ColourWeights>,
    profiles: BTreeMap<i64, Arc<ModernBattleSurfaceLUT>>,
}

/// Go：`modern_hd_battle_surface_lut.go:18`，`type modernBattleSurfaceLUTBasis`
#[derive(Debug)]
pub(crate) struct ModernBattleSurfaceLUTBasis {
    native: figani::Frame,
    palette: ColorPalette,
    palette_sha: [u8; 32],
    colours: Vec<u8>,
    state: Mutex<BasisState>,
}

#[derive(Debug, Default)]
struct LutCache {
    map: HashMap<String, (Arc<Picture>, String)>,
    active_key: String,
}

/// Go：`modern_hd_battle_surface_lut.go:26`，`type modernBattleSurfaceLUT`
#[derive(Debug)]
pub(crate) struct ModernBattleSurfaceLUT {
    pub(crate) index: i64,
    pub(crate) lookup: Vec<u8>,
    lookup_sha: [u8; 32],
    basis: Arc<ModernBattleSurfaceLUTBasis>,
    cache: Mutex<LutCache>,
}

impl PartialEq for ModernBattleSurfaceLUT {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

/// Go：`modern_hd_battle_surface_lut.go:40`，`func newModernBattleSurfaceLUTBasis(native figani.Frame, palette color.Palette) (*modernBattleSurfaceLUTBasis, error)`
pub(crate) fn new_modern_battle_surface_lut_basis(
    native: &figani::Frame,
    palette: &ColorPalette,
) -> Result<Arc<ModernBattleSurfaceLUTBasis>> {
    let raw = modern_hd_battle_palette(palette);
    let incomplete = || game_err!("modern HD surface LUT: incomplete basis");
    let raw = raw.map_err(|_| incomplete())?;
    if native.width <= 0
        || native.height <= 0
        || native.pixels.len() as i64 != native.width * native.height
        || native.mask.len() != native.pixels.len()
    {
        return Err(incomplete());
    }
    let mut seen = [false; 256];
    for (i, &mask) in native.mask.iter().enumerate() {
        if mask != 0 && mask != 255 {
            return Err(game_err!("modern HD surface LUT: invalid source mask"));
        }
        if mask != 0 {
            seen[native.pixels[i] as usize] = true;
        }
    }
    let palette: ColorPalette =
        (0..256).map(|i| ColorRgba { r: raw[4 * i], g: raw[4 * i + 1], b: raw[4 * i + 2], a: 255 }).collect();
    let colours = (0..=255u8).filter(|&i| seen[i as usize]).collect();
    Ok(Arc::new(ModernBattleSurfaceLUTBasis {
        native: native.clone(),
        palette,
        palette_sha: sha(&raw),
        colours,
        state: Mutex::default(),
    }))
}

impl ModernBattleSurfaceLUTBasis {
    /// Go：`modern_hd_battle_surface_lut.go:67`，`func (b *modernBattleSurfaceLUTBasis) profile(index int, lookup []byte) (*modernBattleSurfaceLUT, error)`
    pub(crate) fn profile(self: &Arc<Self>, index: i64, lookup: &[u8]) -> Result<Arc<ModernBattleSurfaceLUT>> {
        if !(11..=15).contains(&index) || lookup.len() != 256 {
            return Err(game_err!("modern HD surface LUT: unsupported lookup"));
        }
        let mut state = self.state.lock().map_err(|_| game_err!("modern HD surface LUT: basis poisoned"))?;
        if let Some(old) = state.profiles.get(&index) {
            if old.lookup != lookup {
                return Err(game_err!("modern HD surface LUT: lookup changed during preparation"));
            }
            return Ok(old.clone());
        }
        let profile = Arc::new(ModernBattleSurfaceLUT {
            index,
            lookup: lookup.to_vec(),
            lookup_sha: sha(lookup),
            basis: self.clone(),
            cache: Mutex::default(),
        });
        state.profiles.insert(index, profile.clone());
        Ok(profile)
    }
}

impl ModernBattleSurfaceLUT {
    /// Go：`modern_hd_battle_surface_lut.go:82`，`func (p *modernBattleSurfaceLUT) validate(frame figani.Frame) error`
    pub(crate) fn validate(&self, frame: &figani::Frame) -> Result<()> {
        let differs = || game_err!("modern HD surface LUT: frozen lookup differs");
        if !(11..=15).contains(&self.index) || self.lookup.len() != 256 || sha(&self.lookup) != self.lookup_sha {
            return Err(differs());
        }
        let b = &self.basis;
        let raw = modern_hd_battle_palette(&b.palette);
        if raw.map(|raw| sha(&raw) != b.palette_sha).unwrap_or(true)
            || frame.width != b.native.width
            || frame.height != b.native.height
            || frame.pixels != b.native.pixels
            || frame.mask != b.native.mask
        {
            return Err(game_err!("modern HD surface LUT: frozen palette or raw source differs"));
        }
        Ok(())
    }

    /// Go：`modern_hd_battle_surface_lut.go:95`，`func (p *modernBattleSurfaceLUT) nativeFrame(frame figani.Frame) (figani.Frame, error)`
    pub(crate) fn native_frame(&self, frame: &figani::Frame) -> Result<figani::Frame> {
        self.validate(frame)?;
        let mut out = frame.clone();
        for (i, &mask) in frame.mask.iter().enumerate() {
            if mask != 0 {
                out.pixels[i] = self.lookup[frame.pixels[i] as usize];
            }
        }
        Ok(out)
    }

    /// Go：`modern_hd_battle_surface_lut.go:108`，`func (p *modernBattleSurfaceLUT) prepare(set *modernStoryPortraitSet, raw image.Image, rawKey string, frame figani.Frame) error`
    pub(crate) fn prepare(&self, raw: Option<&Arc<Picture>>, raw_key: &str, frame: &figani::Frame) -> Result<()> {
        self.validate(frame)?;
        let Some(raw) = raw else {
            return Ok(()); // An entirely unregistered surface keeps exact native fallback.
        };
        let mut cache = self.cache.lock().map_err(|_| game_err!("modern HD surface LUT: cache poisoned"))?;
        if cache.map.contains_key(raw_key) {
            return Ok(());
        }
        let b = &self.basis;
        let unavailable = || game_err!("modern HD surface LUT: colour inputs unavailable");
        let ctx = TerrainColourContext::new(0, &b.palette, &b.palette, &self.lookup).map_err(|_| unavailable())?;
        if b.colours.is_empty() || raw.width != frame.width * 6 || raw.height != frame.height * 6 || raw_key.is_empty()
        {
            return Err(unavailable());
        }
        let (mut identity, mut black, mut white) = (true, true, true);
        for &index in &b.colours {
            let (mapped, base) = (ctx.mapped()[index as usize], ctx.base()[index as usize]);
            identity &= mapped == base;
            black &= mapped == [0, 0, 0];
            white &= mapped == [255, 255, 255];
        }
        let (mut picture, mut key) = (raw.clone(), raw_key.to_string());
        if !identity {
            let mut out = vec![0u8; raw.pix.len()];
            let mut mapped_cache = HashMap::<u32, [u8; 3]>::new();
            let mut state = self.basis.state.lock().map_err(|_| game_err!("modern HD surface LUT: basis poisoned"))?;
            for (dst, src) in out.as_chunks_mut::<4>().0.iter_mut().zip(raw.read_pixels().as_chunks::<4>().0) {
                let a = src[3];
                if a == 0 {
                    continue;
                }
                let straight = |v: u8| -> u8 {
                    if a == 255 {
                        return v;
                    }
                    ((u32::from(v) * 0x101 * 0xffff / (u32::from(a) * 0x101)) >> 8) as u8
                };
                let v = [straight(src[0]), straight(src[1]), straight(src[2])];
                let rgb = u32::from(v[0]) << 16 | u32::from(v[1]) << 8 | u32::from(v[2]);
                let value = *mapped_cache.entry(rgb).or_insert_with(|| {
                    if black {
                        [0; 3]
                    } else if white {
                        [255; 3]
                    } else {
                        let weights = state
                            .weights
                            .entry(rgb)
                            .or_insert_with(|| ColourWeights::new(v, &b.colours, ctx.base()))
                            .clone();
                        weights.apply(v, ctx.base(), ctx.mapped())
                    }
                });
                *dst = [
                    premultiply_channel(value[0], a),
                    premultiply_channel(value[1], a),
                    premultiply_channel(value[2], a),
                    a,
                ];
            }
            picture = Arc::new(Picture { width: raw.width, height: raw.height, pix: out });
            key = format!("surface-lut/{raw_key}/{}/{}", hex(&self.lookup_sha), hex(&b.palette_sha));
        }
        // Keep the last drawn content while a different F2 candidate is checked.
        // Equal source hashes can share content after the normal raw-source guard.
        if cache.map.len() == 2
            && let Some(old) = cache.map.keys().find(|old| **old != cache.active_key).cloned()
        {
            cache.map.remove(&old);
        }
        cache.map.insert(raw_key.to_string(), (picture, key));
        if cache.active_key.is_empty() {
            cache.active_key = raw_key.to_string();
        }
        Ok(())
    }

    /// Go：`modern_hd_battle_surface_lut.go:192`，`func (p *modernBattleSurfaceLUT) prepared(set *modernStoryPortraitSet, raw image.Image, rawKey string, frame figani.Frame) (image.Image, string, error)`
    pub(crate) fn prepared(
        &self,
        raw: Option<&Arc<Picture>>,
        raw_key: &str,
        frame: &figani::Frame,
    ) -> Result<Option<(Arc<Picture>, String)>> {
        self.validate(frame)?;
        if raw.is_none() {
            return Ok(None);
        }
        let mut cache = self.cache.lock().map_err(|_| game_err!("modern HD surface LUT: cache poisoned"))?;
        let Some((picture, key)) = cache.map.get(raw_key).cloned().filter(|(_, key)| !key.is_empty()) else {
            return Err(game_err!("modern HD surface LUT: colour image was not prepared"));
        };
        cache.active_key = raw_key.to_string();
        Ok(Some((picture, key)))
    }
}

/// Go：`modern_hd_battle_surface_lut.go:207`，`func prepareModernBattleSurfaceSource(set *modernStoryPortraitSet, source modernHDBattleSource) error`
pub(crate) fn prepare_modern_battle_surface_source(
    set: &ModernStoryPortraitSet,
    source: &ModernHDBattleSource,
) -> Result<()> {
    let picture = set.battle_surface_hd(source)?;
    let Some(lut) = source.surface_lut.as_ref() else {
        return Ok(());
    };
    match picture {
        Some((picture, key)) => lut.prepare(Some(&picture), &key, &source.frame),
        None => lut.prepare(None, "", &source.frame),
    }
}

/// Go：`modern_hd_ordinary_scenery.go:155`，`func modernBattleSurfaceNativeFrame(source modernHDBattleSource) (figani.Frame, error)`
pub(crate) fn modern_battle_surface_native_frame(source: &ModernHDBattleSource) -> Result<figani::Frame> {
    match source.surface_lut.as_ref() {
        None => Ok(source.frame.clone()),
        Some(lut) => lut.native_frame(&source.frame),
    }
}
