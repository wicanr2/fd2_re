//! Go 來源：`remake/cmd/fd2/modern_hd_packed_colour.go`（145 行）。
//!
//! 指令 6 的受擊色循環（packed shader）：原生 indexed 畫格把像素改成 0xb0 起的 8 個索引，HD 圖另保留未變色的可見索引
//! 作色差基底，用既有地形的四近鄰 RGB 色差插值重新著色。這是現代美術的近似，沒有恢復原版索引。

use std::collections::HashMap;

use sha2::{Digest, Sha256};

use super::modern_hd_terrain::{ColourWeights, TerrainPalette};
use super::*;

/// Go：`modern_hd_packed_colour.go:13`，`func validModernHDPackedShader(shader int) bool`
pub(crate) fn valid_modern_hd_packed_shader(shader: i64) -> bool {
    shader == 0 || (shader > 0 && shader & 0xff == 0xb0 && (2..=8).contains(&(shader >> 8)))
}

/// Go：`modern_hd_packed_colour.go:17`，`func validateModernHDPackedGuide(frame figani.Frame, shader int, colours []byte) error`
pub(crate) fn validate_modern_hd_packed_guide(frame: &figani::Frame, shader: i64, colours: &[u8]) -> Result<()> {
    if !valid_modern_hd_packed_shader(shader) || (shader == 0 && !colours.is_empty()) {
        return Err(game_err!("modern HD packed: invalid shader"));
    }
    if shader == 0 {
        return Ok(());
    }
    if frame.width <= 0
        || frame.height <= 0
        || frame.width > 1024
        || frame.height > 1024
        || frame.pixels.len() as i64 != frame.width * frame.height
        || frame.mask.len() != frame.pixels.len()
        || colours.len() > 256
    {
        return Err(game_err!("modern HD packed: invalid native guide"));
    }
    if colours.windows(2).any(|pair| pair[1] <= pair[0]) {
        return Err(game_err!("modern HD packed: unordered native colours"));
    }
    let mut mapped = [false; 256];
    for &index in colours {
        mapped[(((i64::from(index) + (shader >> 8)) & 7) + 0xb0) as usize] = true;
    }
    for (index, &mask) in frame.mask.iter().enumerate() {
        if mask != 0 && !mapped[frame.pixels[index] as usize] {
            return Err(game_err!("modern HD packed: native guide is not shaded or complete"));
        }
    }
    if colours.is_empty() && frame.mask.iter().any(|&mask| mask != 0) {
        return Err(game_err!("modern HD packed: visible source has no colours"));
    }
    Ok(())
}

/// 原 indexed 拷貝保持現行 command6 公式；HD 另保留未變色的可見索引作色差基底。
///
/// Go：`modern_hd_packed_colour.go:53`，`func modernHDPackedTargetSource(source modernHDBattleSource, shader int) (modernHDBattleSource, error)`
pub(crate) fn modern_hd_packed_target_source(
    mut source: ModernHDBattleSource,
    shader: i64,
) -> Result<ModernHDBattleSource> {
    if shader == 0 {
        return Ok(source);
    }
    let frame = &source.frame;
    if !valid_modern_hd_packed_shader(shader)
        || frame.width <= 0
        || frame.height <= 0
        || frame.width > 1024
        || frame.height > 1024
        || frame.pixels.len() as i64 != frame.width * frame.height
        || frame.mask.len() != frame.pixels.len()
    {
        return Err(game_err!("modern HD packed: target source unavailable"));
    }
    let mut visible = [false; 256];
    let mut pixels = frame.pixels.clone();
    for (index, &value) in frame.pixels.iter().enumerate() {
        if frame.mask[index] != 0 {
            visible[value as usize] = true;
        }
        pixels[index] = (((i64::from(value) + (shader >> 8)) & 7) as u8) + 0xb0;
    }
    source.frame.pixels = pixels;
    source.packed_shader = shader;
    source.packed_colours = (0..=255u8).filter(|&index| visible[index as usize]).collect();
    Ok(source)
}

/// Go：`modern_hd_packed_colour.go:79`，`func modernHDPackedTextureKey(key string, palette, colours []byte, shader int) string`
pub(crate) fn modern_hd_packed_texture_key(key: &str, palette: &[u8], colours: &[u8], shader: i64) -> String {
    let mut h = Sha256::new();
    h.update([shader as u8, (shader >> 8) as u8]);
    h.update(palette);
    h.update(colours);
    format!("{key}/packed/{}", h.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>())
}

/// 沿既有地形的四近鄰 RGB 色差插值；這是現代美術近似，沒有恢復原版索引。使用直通 RGB 計算，保留來源 alpha；只在新增
/// 貼圖時呼叫。
///
/// Go：`modern_hd_packed_colour.go:89`，`func modernHDPackedPicture(picture image.Image, palette, colours []byte, shader int) (image.Image, error)`
pub(crate) fn modern_hd_packed_picture(
    picture: &Arc<Picture>,
    palette: &[u8],
    colours: &[u8],
    shader: i64,
) -> Result<Arc<Picture>> {
    if shader == 0 {
        return Ok(picture.clone());
    }
    if picture.width <= 0
        || picture.height <= 0
        || picture.width > 6144
        || picture.height > 6144
        || palette.len() != 1024
        || !valid_modern_hd_packed_shader(shader)
        || colours.len() > 256
    {
        return Err(game_err!("modern HD packed: colour inputs unavailable"));
    }
    if colours.windows(2).any(|pair| pair[1] <= pair[0]) {
        return Err(game_err!("modern HD packed: unordered colour inputs"));
    }
    if colours.is_empty() {
        return Ok(picture.clone());
    }
    let (mut base, mut mapped): (TerrainPalette, TerrainPalette) = ([[0; 3]; 256], [[0; 3]; 256]);
    for index in 0..256usize {
        if palette[index * 4 + 3] != 255 {
            return Err(game_err!("modern HD packed: palette must be opaque"));
        }
        let to = (((index as i64 + (shader >> 8)) & 7) + 0xb0) as usize;
        for channel in 0..3 {
            base[index][channel] = palette[index * 4 + channel];
            mapped[index][channel] = palette[to * 4 + channel];
        }
    }
    let mut out = vec![0u8; picture.pix.len()];
    let mut cache = HashMap::<u32, [u8; 3]>::new();
    for (dst, src) in out.as_chunks_mut::<4>().0.iter_mut().zip(picture.read_pixels().as_chunks::<4>().0) {
        let a = src[3];
        if a == 0 {
            continue;
        }
        // Go `color.NRGBAModel.Convert`：預乘轉直通，`v * 0xffff / a`（16 位元）再取高位元組。
        let straight = |v: u8| -> u8 {
            if a == 255 {
                return v;
            }
            let (v16, a16) = (u32::from(v) * 0x101, u32::from(a) * 0x101);
            ((v16 * 0xffff / a16) >> 8) as u8
        };
        let value = [straight(src[0]), straight(src[1]), straight(src[2])];
        let key = u32::from(value[0]) << 16 | u32::from(value[1]) << 8 | u32::from(value[2]);
        let rgb =
            *cache.entry(key).or_insert_with(|| ColourWeights::new(value, colours, &base).apply(value, &base, &mapped));
        let premult = |v: u8| premultiply_channel(v, a);
        *dst = [premult(rgb[0]), premult(rgb[1]), premult(rgb[2]), a];
    }
    Ok(Arc::new(Picture { width: picture.width, height: picture.height, pix: out }))
}
