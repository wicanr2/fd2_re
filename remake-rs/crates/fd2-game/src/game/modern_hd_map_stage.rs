//! Go 來源：`remake/cmd/fd2/modern_hd_map_stage.go`（281 行）。
//!
//! #334 A 片：HD 圖依調色盤重新著色（`shadeModernHDImage`、`shadeModernHDMapFigure`），複合地圖的效果層與道具傷害混色用。
//! 第 23 章整張舞台（`loadModernMapStageHD`、`prepareModernHDMapStage`）在本檔後半。

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use super::modern_hd_terrain::{ColourWeights, TerrainColourContext, TerrainPalette, TerrainRgb};
use super::*;

/// 原生色引擎的恆等 LUT（Go `modernHDIdentityLUT`）。
pub(crate) fn modern_hd_identity_lut() -> Vec<u8> {
    (0..=255).collect()
}

/// The native palette drives colour only. Authored HD coverage remains intact.
///
/// Go：`modern_hd_map_stage.go:210`，`func shadeModernHDImage(raw image.Image, colours []byte, ctx modernTerrainColourContext) (*image.RGBA, error)`
///
/// 像素在非預乘空間改色（Go 先把來源轉成 NRGBA，改完再轉回 RGBA）；恆等映射仍照 Go 做一次轉換往返，所以半透明像素的捨入
/// 與 Go 相同。
pub(crate) fn shade_modern_hd_image(raw: &Picture, colours: &[u8], ctx: &TerrainColourContext) -> Result<Picture> {
    shade_modern_hd_image_to(raw, colours, &ctx.base, &ctx.raw)
}

/// [`shade_modern_hd_image`]，目標調色盤明確給（`ctx.raw` 或經 LUT 重映射後的 `ctx.mapped()`）。
pub(crate) fn shade_modern_hd_image_to(
    raw: &Picture,
    colours: &[u8],
    base: &TerrainPalette,
    target: &TerrainPalette,
) -> Result<Picture> {
    if raw.width > 1920 || raw.height > 1200 || colours.is_empty() {
        return Err(game_err!("modern HD palette: source absent or outside bounds"));
    }
    let (mut identity, mut black, mut white) = (true, true, true);
    for &i in colours {
        let i = usize::from(i);
        identity &= target[i] == base[i];
        black &= target[i] == [0; 3];
        white &= target[i] == [255; 3];
    }
    let mut out = Picture::new_image(raw.width, raw.height);
    let source = raw.read_pixels();
    let data = out.pixels_mut();
    let mut values: HashMap<u32, TerrainRgb> = HashMap::new();
    for (to, from) in data.as_chunks_mut::<4>().0.iter_mut().zip(source.as_chunks::<4>().0) {
        let n = go_nrgba_from_rgba(ColorRgba { r: from[0], g: from[1], b: from[2], a: from[3] });
        let mut rgb = [n.r, n.g, n.b];
        if !identity && n.a != 0 {
            let key = u32::from(n.r) << 16 | u32::from(n.g) << 8 | u32::from(n.b);
            rgb = *values.entry(key).or_insert_with(|| {
                if white {
                    [255; 3]
                } else if black {
                    [0; 3]
                } else {
                    ColourWeights::new(rgb, colours, base).apply(rgb, base, target)
                }
            });
        }
        let c = ColorNrgba { r: rgb[0], g: rgb[1], b: rgb[2], a: n.a }.premultiplied();
        *to = [c.r, c.g, c.b, c.a];
    }
    Ok(out)
}

/// 單位的原生畫格用到哪些色盤索引（遮罩非零的像素），遞增。
fn native_sprite_colours(sprite: &fdicon::Sprite) -> Vec<u8> {
    let mut seen = [false; 256];
    for (index, &mask) in sprite.mask.iter().enumerate() {
        if mask != 0 {
            seen[usize::from(sprite.pixels[index])] = true;
        }
    }
    (0..=255u8).filter(|&i| seen[usize::from(i)]).collect()
}

/// 色盤也影響 HD 單位圖：保留涵蓋與既有的非行動單位色帶，四色的 RGB 對映是美術延伸（Go 註解）。
///
/// Go：`modern_hd_map_stage.go:190`，`func shadeModernHDMapFigure(raw image.Image, native fdicon.Sprite, ctx modernTerrainColourContext) (*image.RGBA, error)`
pub(crate) fn shade_modern_hd_map_figure(
    raw: Option<&Picture>,
    native: &fdicon::Sprite,
    ctx: &TerrainColourContext,
) -> Result<Picture> {
    let Some(raw) = raw.filter(|raw| (raw.width, raw.height) == (144, 144)) else {
        return Err(game_err!("modern HD map stage: figure source absent"));
    };
    if native.pixels.len() != 576 || native.mask.len() != 576 {
        return Err(game_err!("modern HD map stage: figure source absent"));
    }
    shade_modern_hd_image(raw, &native_sprite_colours(native), ctx)
}

// ---- 第 23 章整張舞台（`loadModernMapStageHD`、`validate`、`prepareModernHDMapStage`）----

/// 舞台底圖的來源（FDOTHER #42 的 312×192）與 HD 重繪（1872×1152，完全不透明）。
///
/// Go：`modern_hd_map_stage.go:19`，`type modernMapStageHD struct`
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ModernMapStageHD {
    pub(crate) native: figani::Frame,
    /// HD 重繪（Go `art.Image`）。
    pub(crate) image: Arc<Picture>,
    /// 原生索引面用到的顏色（Go `art.Colours`）。
    pub(crate) colours: Vec<u8>,
    pub(crate) hash: String,
}

#[derive(serde::Deserialize)]
#[serde(tag = "role")]
enum StageCatalogEntry {
    #[serde(rename = "map_stage_hd")]
    Stage(Box<StageAsset>),
    #[serde(other)]
    Other,
}

#[derive(serde::Deserialize)]
struct StageAsset {
    source_archive: String,
    source_resource: i64,
    status: String,
    consumer_contract: String,
    layout_policy: String,
    alpha_contract: String,
    width: i64,
    height: i64,
    native_frames: Vec<StageNativeFrame>,
    file: String,
    sha256: String,
    source_metadata_sha256: String,
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct StageNativeFrame {
    x: i64,
    y: i64,
    width: i64,
    height: i64,
    delay_native: i64,
    raw_byte_4: i64,
    raw_byte_5: i64,
    raw_byte_7: i64,
}

/// 原生舞台索引面的 SHA-256（Go 常數）。
const STAGE_NATIVE_SHA256: &str = "1c95b24d091e860b4a91c75ad300e89ebf039b6e9dfc9b1dd7223bb0680a3158";

impl ModernStoryPortraitSet {
    /// 載入並核對舞台底圖（Go `loadModernMapStageHD`）：清冊契約、原生來源的中繼資料與索引面雜湊、PNG 雜湊與幾何、完全不透明。
    /// 清冊沒有這個角色時什麼都不做（舊主題照原版索引色呈現）。
    pub(crate) fn load_map_stage(&mut self, catalog: &Path, root: &Path) -> Result<()> {
        for entry in read_theme_catalog::<StageCatalogEntry>(catalog)? {
            let StageCatalogEntry::Stage(asset) = entry else { continue };
            let invalid = || game_err!("modern HD map stage: invalid or duplicate source");
            let native_ok = asset.native_frames.len() == 1
                && asset.native_frames[0].width == 312
                && asset.native_frames[0].height == 192
                && [
                    asset.native_frames[0].x,
                    asset.native_frames[0].y,
                    asset.native_frames[0].delay_native,
                    asset.native_frames[0].raw_byte_4,
                    asset.native_frames[0].raw_byte_5,
                    asset.native_frames[0].raw_byte_7,
                ]
                .iter()
                .all(|&v| v == 0);
            if asset.source_archive != "FDOTHER.DAT"
                || asset.source_resource != 42
                || !matches!(asset.status.as_str(), "runtime_candidate" | "runtime_ready")
                || asset.consumer_contract != "native_map_stage_rgba_hd6_v1"
                || asset.layout_policy != "native_map_stage_hd6"
                || asset.alpha_contract != "coverage"
                || (asset.width, asset.height) != (1872, 1152)
                || !native_ok
                || theme_file_extension(&asset.file) != Some("png")
                || self.map_stages.contains_key(&42)
            {
                return Err(invalid());
            }
            let metadata = read_theme_file(&PathBuf::from(separated_asset_path("surfaces/FDOTHER_042/resource.json")))?;
            if format!("{:x}", Sha256::digest(&metadata)) != asset.source_metadata_sha256 {
                return Err(game_err!("modern HD map stage: metadata changed"));
            }
            let source = fdother::load_separated_native_ch23_stage(separated_asset_path("surfaces"))?;
            let native = modern_hd_battle_surface_frame(&source)?;
            if format!("{:x}", Sha256::digest(&native.pixels)) != STAGE_NATIVE_SHA256 {
                return Err(game_err!("modern HD map stage: native indexed source changed"));
            }
            let mut seen = [false; 256];
            for (i, &m) in native.mask.iter().enumerate() {
                if m != 255 {
                    return Err(game_err!("modern HD map stage: native source is not opaque"));
                }
                seen[usize::from(native.pixels[i])] = true;
            }
            let colours: Vec<u8> = (0..=255u8).filter(|&i| seen[usize::from(i)]).collect();
            let raw = read_verified_theme_file(&root.join(&asset.file), &asset.sha256)?;
            let image = decode_opaque_png_with_size(&raw, 1872, 1152).ok_or_else(|| {
                game_err!("modern HD map stage: invalid image geometry or opaque source requires opaque art")
            })?;
            self.map_stages.insert(
                42,
                Arc::new(ModernMapStageHD { native, image: Arc::new(image), colours, hash: asset.sha256.clone() }),
            );
            self.has_hd = true;
        }
        Ok(())
    }
}

impl ModernMapStageHD {
    /// 舞台的列旋轉與原生暫存面一致（Go `validate`）。
    ///
    /// Go：`modern_hd_map_stage.go:93`，`func (s *modernMapStageHD) validate(state *nativeCh23AdapterState) error`
    pub(crate) fn validate(&self, state: Option<&NativeCh23AdapterState>) -> Result<()> {
        let Some(state) = state.filter(|state| {
            (0..192).contains(&state.row_shift)
                && state.staging.len() == 312 * 192
                && self.native.pixels.len() == 312 * 192
        }) else {
            return Err(game_err!("modern HD map stage: source provenance absent"));
        };
        if (self.image.width, self.image.height) != (1872, 1152) || self.hash.is_empty() || self.colours.is_empty() {
            return Err(game_err!("modern HD map stage: HD source absent or wrong size"));
        }
        for y in 0..192i64 {
            let src = ((y - state.row_shift + 192) % 192 * 312) as usize;
            let row = (y * 312) as usize;
            if state.staging[row..row + 312] != self.native.pixels[src..src + 312] {
                return Err(game_err!("modern HD map stage: indexed row rotation changed"));
            }
        }
        Ok(())
    }
}

impl Game {
    /// Native literal writes hide the HD underlay. Destination-remap spans select
    /// the same LUT colour profile, and transparent spans retain the current DAC.
    ///
    /// Go：`modern_hd_map_stage.go:117`，`func (g *Game) prepareModernHDMapStage(in indexedmap.FrameInput, palette color.Palette, viewportRow int, state *nativeCh23AdapterState) (*image.RGBA, error)`
    ///
    /// 簽名改寫：主題與狀態明確傳入（Go 讀 `g.modernStoryPortraits`）。沒有狀態、沒有主題、不是第 23 章或主題沒有舞台底圖時回
    /// `None`。
    pub(crate) fn prepare_modern_hd_map_stage(
        &self,
        input: &indexedmap::FrameInput<'_>,
        palette: &[ColorRgba],
        viewport_row: i64,
        state: Option<&NativeCh23AdapterState>,
        theme: &ModernStoryPortraitSet,
    ) -> Result<Option<Picture>> {
        let Some(assets) = self.native_map_assets.as_ref().filter(|a| a.map_index == 23 && state.is_some()) else {
            return Ok(None);
        };
        let Some(stage) = theme.map_stages.get(&42) else { return Ok(None) };
        stage.validate(state)?;
        let state = state.expect("上面檢查過");
        let viewport_row = viewport_row.max(0);
        let ctx = TerrainColourContext::new(23, &assets.palette, palette, input.lut)?;
        let raw = shade_modern_hd_stage(&stage.image, &stage.colours, &ctx, true)?;
        let mut mapped: Option<Picture> = None;
        let terrain = input.terrain_bank.ok_or_else(|| game_err!("modern HD map stage: terrain bank absent"))?;
        let mut out = Picture::new_image(1872, 1152);
        let stride = 1872 * 4usize;
        for row in 0..8i64 {
            for col in 0..13i64 {
                let at = (input.camera_y + row) * input.map_width + input.camera_x + col;
                let cell = usize::try_from(at)
                    .ok()
                    .and_then(|at| input.cells.get(at))
                    .ok_or_else(|| game_err!("modern HD map stage: terrain cell absent"))?;
                let tile = i64::from(cell.tile & 0x3ff);
                if tile * 4 >= input.controls.len() as i64 {
                    return Err(game_err!("modern HD map stage: terrain control absent"));
                }
                let frame = fdicon::native_terrain_frame_index(
                    tile,
                    input.controls[(tile * 4) as usize],
                    input.flip,
                    input.terrain_cycle,
                )
                .map_err(|err| game_err!("{err}"))?;
                let sprite =
                    terrain.sprite_for(frame / 12, (frame % 12) / 3, frame % 3).map_err(|err| game_err!("{err}"))?;
                if sprite.mask.len() != 576 || sprite.remap_mask.len() != 576 {
                    return Err(game_err!("modern HD map stage: terrain masks absent"));
                }
                for y in 0..24i64 {
                    for x in 0..24i64 {
                        let i = (y * 24 + x) as usize;
                        if sprite.mask[i] != 0 {
                            continue;
                        }
                        let picture = if cell.blit_mode != 0xff && sprite.remap_mask[i] != 0 {
                            if mapped.is_none() {
                                mapped = Some(shade_modern_hd_stage(&stage.image, &stage.colours, &ctx, false)?);
                            }
                            mapped.as_ref().expect("上面設定過")
                        } else {
                            &raw
                        };
                        let (dx, dy) = ((col * 24 + x) * 6, (row * 24 + y - viewport_row) * 6);
                        if dy < 0 || dy + 6 > 1152 {
                            continue;
                        }
                        let sy = (((row * 24 + y) * 6 - state.row_shift * 6 + 1152) % 1152) as usize;
                        let source = picture.read_pixels();
                        let data = out.pixels_mut();
                        for yy in 0..6usize {
                            let to = (dy as usize + yy) * stride + dx as usize * 4;
                            let from = (sy + yy) * stride + dx as usize * 4;
                            data[to..to + 24].copy_from_slice(&source[from..from + 24]);
                        }
                    }
                }
            }
        }
        Ok(Some(out))
    }
}

/// 舞台底圖依調色盤著色（Go `modernTerrainHDAsset.shade`）：`raw` 取目前調色盤，否則取經 LUT 重映射後的調色盤。
fn shade_modern_hd_stage(image: &Picture, colours: &[u8], ctx: &TerrainColourContext, raw: bool) -> Result<Picture> {
    let target = if raw { &ctx.raw } else { ctx.mapped() };
    shade_modern_hd_image_to(image, colours, &ctx.base, target)
}

impl Game {
    /// 依目前調色盤重新著色畫格內每個 HD 單位（含 HUD 單位）的圖，存進各單位的 `colour_image`。
    ///
    /// Go：`modern_hd_map_stage.go:257`，`func (g *Game) colourModernHDStageFigures(frame *modernHDMapFrame, in indexedmap.NativeFrameInput, palette color.Palette) error`
    ///
    /// 簽名改寫：主題與素材庫由參數傳入（Go 讀 `g.modernStoryPortraits`、`g.nativeMapAssets`）。
    pub(crate) fn colour_modern_hd_stage_figures(
        &self,
        frame: &mut ModernHDMapFrame,
        input: &indexedmap::NativeFrameInput<'_>,
        palette: &[ColorRgba],
        set: &ModernStoryPortraitSet,
    ) -> Result<()> {
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD map stage: native assets absent"))?;
        let ctx = TerrainColourContext::new(assets.map_index as u8, &assets.palette, palette, input.frame.lut)?;
        let bank = input.frame.unit_bank.ok_or_else(|| game_err!("modern HD map stage: unit bank absent"))?;
        let prepare = |unit: &mut ModernHDMapUnitDraw| -> Result<()> {
            let native = bank.sprite_for(unit.group, unit.frame / 3, unit.frame % 3)?;
            let raw = set
                .map_sprites_hd
                .get(&unit.group)
                .and_then(|frames| frames.get(usize::try_from(unit.frame).ok()?))
                .and_then(Option::as_deref);
            unit.colour_image = Some(Arc::new(shade_modern_hd_map_figure(raw, native, &ctx)?));
            Ok(())
        };
        for unit in &mut frame.units {
            prepare(unit)?;
        }
        if let Some(patch) = frame.hud_unit.as_mut() {
            prepare(&mut patch.unit)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "modern_hd_map_stage_test.rs"]
pub(crate) mod tests;
