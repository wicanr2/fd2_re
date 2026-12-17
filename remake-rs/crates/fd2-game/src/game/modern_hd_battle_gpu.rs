//! Go 來源：`remake/cmd/fd2/modern_hd_battle_gpu.go`（385 行）。
//!
//! HD 戰鬥世界的合成。Go 在 GPU 上用 Kage 著色器合成：320×200 底圖依畫質放大 6、4、3 倍，各層依計畫的目的矩形、
//! 裁切與鏡頭幾何畫上去，著色器對每個取樣點做填色（`FillColor`）、減色（`Subtract`）與朝目標色混合（`Mix`）。
//! Rust 與其他 HD 世界一樣在 CPU 以 [`Picture`] 合成：著色器只依取樣到的像素與 uniform，與位置無關，所以先對貼圖逐像素
//! 套用同一組運算（`f32`，用 `u2f`／`f2u` 模擬 llvmpipe 的 8 位元取樣與寫回），再用 Ebiten 繪製模擬（最近鄰、頂點對齊）
//! 畫到世界圖上（KNOWN_DIFFERENCES `battle-shader-cpu`）。

use std::collections::VecDeque;

use sha2::{Digest, Sha256};

use super::*;

/// 目的矩形由已驗證的呈現計畫提供；GPU 不替美術決定占寬或重新取錨點。
///
/// Go：`modern_hd_battle_gpu.go:16`，`type modernHDBattleLayer`
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDBattleLayer {
    pub(crate) screen_fixed: bool,
    pub(crate) preserve_palette: bool,
    pub(crate) native: figani::Frame,
    pub(crate) hd: Option<Arc<Picture>>,
    pub(crate) hd_key: String,
    pub(crate) rect: Rectangle,
    pub(crate) fill: i64,
    pub(crate) clip: Option<Rectangle>,
    pub(crate) packed_shader: i64,
    pub(crate) packed_colours: Vec<u8>,
    pub(crate) opacity: Option<f32>,
}

impl ModernHDBattleLayer {
    /// Go：`modern_hd_battle_gpu.go:103`，`func (layer modernHDBattleLayer) opacity() float32`
    pub(crate) fn opacity(&self) -> f32 {
        self.opacity.unwrap_or(1.0)
    }
}

/// Go：`modern_hd_battle_gpu.go:30`，`type modernHDBattlePlan`
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDBattlePlan {
    pub(crate) camera_ready: bool,
    pub(crate) camera_zoom: f64,
    pub(crate) base: Vec<u8>,
    pub(crate) palette: ColorPalette,
    pub(crate) layers: Vec<ModernHDBattleLayer>,
    pub(crate) particles: Vec<ModernHDBattleLayer>,
    pub(crate) hd_subtract: f32,
    pub(crate) hd_mix: f32,
    pub(crate) hd_target: [f32; 3],
}

impl ModernHDBattlePlan {
    /// 動態世界效果不能蓋住固定 HUD；沒有粒子的舊計畫維持原層序。
    ///
    /// Go：`modern_hd_battle_gpu.go:83`，`func (p modernHDBattlePlan) allLayers() []modernHDBattleLayer`
    pub(crate) fn all_layers(&self) -> Vec<&ModernHDBattleLayer> {
        if self.particles.is_empty() {
            return self.layers.iter().collect();
        }
        let mut layers: Vec<&ModernHDBattleLayer> = self.layers.iter().filter(|layer| !layer.screen_fixed).collect();
        layers.extend(&self.particles);
        layers.extend(self.layers.iter().filter(|layer| layer.screen_fixed));
        layers
    }
}

/// 打包的著色貼圖最多留這麼多張（Go 的 GPU 貼圖表沒有上限，Rust 的上限只用來限制 CPU 記憶體）。
const PACKED_TEXTURES_KEPT: usize = 24;

/// Go：`modern_hd_battle_gpu.go:43`，`type modernHDBattleGPU`
///
/// Go 的 `World`、`base`、`shader`、`sources`（GPU 貼圖表）在 Rust 是世界圖 `world` 與打包著色貼圖的快取。擁有者與主題是
/// 辨識用的標記（Go 比 `any` 與指標）：主題用 `modern_theme_token()` 的序號。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDBattleGPU {
    quality: HdTextureQuality,
    textures: HdTextureCache,
    pub(crate) world: Option<Arc<Picture>>,
    pub(crate) owner: Option<OwnerToken>,
    pub(crate) theme: u64,
    pub(crate) camera_owner: Option<OwnerToken>,
    pub(crate) camera_theme: u64,
    pub(crate) camera_start_frame: i64,
    pub(crate) camera_active: bool,
    frame_key: [u8; 32],
    frame_valid: bool,
    pub(crate) rendered: u64,
    pub(crate) reused: u64,
    packed: VecDeque<(String, Arc<Picture>)>,
}

/// Go：`modern_hd_battle_gpu.go:202`，`func modernHDBattlePalette(palette color.Palette) ([]byte, error)`
///
/// Go 的元素是 `color.Color` 介面，`value == nil` 的分支在 Rust 不會出現（元素是 [`ColorRgba`]）。
/// `color.RGBA.RGBA()` 回傳 16 位元的預乘值（`v * 0x101`），`>> 8` 即原位元組；`a != 0xffff` 即 `a != 255`。
pub(crate) fn modern_hd_battle_palette(palette: &ColorPalette) -> Result<Vec<u8>> {
    if palette.len() != 256 {
        return Err(game_err!("modern HD battle: palette unavailable"));
    }
    let mut raw = vec![0u8; 1024];
    for (i, value) in palette.iter().enumerate() {
        if value.a != 255 {
            return Err(game_err!("modern HD battle: native palette must be opaque"));
        }
        raw[i * 4..i * 4 + 4].copy_from_slice(&[value.r, value.g, value.b, 255]);
    }
    Ok(raw)
}

/// Go：`modern_hd_battle_gpu.go:220`，`func modernHDBattleNativeImage(frame figani.Frame, palette []byte) *image.NRGBA`
pub(crate) fn modern_hd_battle_native_image(frame: &figani::Frame, palette: &[u8]) -> Picture {
    let mut out = Picture::new_image(frame.width, frame.height);
    let pix = out.pixels_mut();
    for (i, &pixel) in frame.pixels.iter().enumerate() {
        if frame.mask[i] != 0 {
            // 調色盤不透明，直通與預乘相同。
            pix[i * 4..i * 4 + 4].copy_from_slice(&palette[pixel as usize * 4..pixel as usize * 4 + 4]);
        }
    }
    out
}

fn is_valid_unit(value: f32) -> bool {
    (0.0..=1.0).contains(&value)
}

/// 著色器對一個取樣點的運算（`modernHDBattleShader` 的 `Fragment`，`color` 是 1）。`src` 是預乘 RGBA 的 8 位元。
pub(crate) fn shade_pixel(src: [u8; 4], fill: Option<[f32; 3]>, subtract: f32, tint: [f32; 3], mix: f32) -> [u8; 4] {
    if src[3] == 0 {
        return [0; 4];
    }
    let a = u2f(src[3]);
    let mut rgb = [u2f(src[0]) / a, u2f(src[1]) / a, u2f(src[2]) / a];
    if let Some(fill) = fill {
        rgb = fill;
    }
    for (i, value) in rgb.iter_mut().enumerate() {
        *value = (*value - subtract).max(0.0);
        *value = *value * (1.0 - mix) + tint[i] * mix;
    }
    [f2u(rgb[0] * a), f2u(rgb[1] * a), f2u(rgb[2] * a), src[3]]
}

/// 沒有鏡頭縮放時，底圖是 320x200 調色盤圖的整數倍最近鄰放大。不透明來源以 `draw_image` 繪製，結果就是逐像素複製
/// （測試 `base_fast_path_equals_the_generic_draw`），所以直接填列，省下逐像素的取樣與混色。
fn fill_scaled_base(world: &mut Picture, base: &[u8], palette: &[u8]) {
    let scale = world.width as usize / 320;
    let row_bytes = 320 * scale * 4;
    let pix = world.pixels_mut();
    for y in 0..200 {
        let first = y * scale * row_bytes;
        for x in 0..320 {
            let at = base[y * 320 + x] as usize * 4;
            for k in 0..scale {
                pix[first + (x * scale + k) * 4..first + (x * scale + k) * 4 + 4].copy_from_slice(&palette[at..at + 4]);
            }
        }
        for k in 1..scale {
            pix.copy_within(first..first + row_bytes, first + k * row_bytes);
        }
    }
}

impl ModernHDBattleGPU {
    pub(crate) fn set_quality(&mut self, quality: HdTextureQuality) {
        if self.quality != quality {
            self.quality = quality;
            self.world = None;
            self.reset_sources();
        }
    }

    /// Go：`modern_hd_battle_gpu.go:110`，`func (r *modernHDBattleGPU) resetSources()`
    pub(crate) fn reset_sources(&mut self) {
        self.textures = HdTextureCache::default();
        self.frame_valid = false;
        self.packed.clear();
    }

    /// Go：`modern_hd_battle_gpu.go:184`，`func (r *modernHDBattleGPU) close()`
    pub(crate) fn close(&mut self) {
        self.reset_sources();
        self.world = None;
        (self.owner, self.theme) = (None, 0);
        (self.camera_owner, self.camera_theme, self.camera_active, self.camera_start_frame) = (None, 0, false, 0);
    }

    /// Go：`modern_hd_battle_camera.go:80`，`func (r *modernHDBattleGPU) presentationZoom(frame int, maximum float64) float64`
    pub(crate) fn presentation_zoom(&mut self, frame: i64, maximum: f64) -> f64 {
        if !self.camera_active || self.camera_owner != self.owner || self.camera_theme != self.theme {
            (self.camera_start_frame, self.camera_owner, self.camera_theme) = (frame, self.owner, self.theme);
            self.camera_active = true;
        }
        let t = ((frame - self.camera_start_frame) as f64 / 54.0).clamp(0.0, 1.0);
        1.0 + (maximum - 1.0) * t * t * (3.0 - 2.0 * t)
    }

    /// Go：`modern_hd_battle_gpu.go:120`，`func modernHDBattleFrameKey(plan modernHDBattlePlan, palette []byte) [32]byte`
    ///
    /// 貼圖快取把 `HDKey` 當已驗證的影像身分；所有會被消費的可變值都進摘要，不保留呼叫端的切片。
    fn frame_key_of(plan: &ModernHDBattlePlan, palette: &[u8]) -> [u8; 32] {
        let mut h = Sha256::new();
        h.update(plan.camera_zoom.to_bits().to_le_bytes());
        let integer = |h: &mut Sha256, value: i64| h.update(value.to_le_bytes());
        let data = |h: &mut Sha256, value: &[u8]| {
            h.update((value.len() as i64).to_le_bytes());
            h.update(value);
        };
        data(&mut h, palette);
        data(&mut h, &plan.base);
        for value in [plan.hd_subtract, plan.hd_mix, plan.hd_target[0], plan.hd_target[1], plan.hd_target[2]] {
            integer(&mut h, i64::from(value.to_bits()));
        }
        let layers = plan.all_layers();
        integer(&mut h, layers.len() as i64);
        for layer in layers {
            integer(&mut h, i64::from(layer.opacity().to_bits()));
            h.update([u8::from(layer.screen_fixed)]);
            let f = &layer.native;
            integer(&mut h, f.width);
            integer(&mut h, f.height);
            data(&mut h, &f.pixels);
            data(&mut h, &f.mask);
            match &layer.hd {
                None => integer(&mut h, 0),
                Some(hd) => {
                    integer(&mut h, 1);
                    integer(&mut h, hd.width);
                    integer(&mut h, hd.height);
                }
            }
            data(&mut h, layer.hd_key.as_bytes());
            for value in [
                layer.rect.min.x,
                layer.rect.min.y,
                layer.rect.max.x,
                layer.rect.max.y,
                layer.fill,
                layer.packed_shader,
            ] {
                integer(&mut h, value);
            }
            data(&mut h, &layer.packed_colours);
            integer(&mut h, i64::from(layer.preserve_palette));
            match layer.clip {
                None => integer(&mut h, 0),
                Some(c) => {
                    integer(&mut h, 1);
                    for value in [c.min.x, c.min.y, c.max.x, c.max.y] {
                        integer(&mut h, value);
                    }
                }
            }
        }
        h.finalize().into()
    }

    /// Go：`modern_hd_battle_gpu.go:230`，`func (r *modernHDBattleGPU) draw(plan modernHDBattlePlan) error`
    pub(crate) fn draw(&mut self, plan: &ModernHDBattlePlan) -> Result<()> {
        let palette = modern_hd_battle_palette(&plan.palette)?;
        if plan.base.len() != 64000 || !is_valid_unit(plan.hd_subtract) || !is_valid_unit(plan.hd_mix) {
            return Err(game_err!("modern HD battle: invalid base or shade"));
        }
        if plan.camera_zoom.is_nan()
            || plan.camera_zoom.is_infinite()
            || plan.camera_zoom != 0.0 && !(1.0..=1.07).contains(&plan.camera_zoom)
        {
            return Err(game_err!("modern HD battle: invalid camera zoom"));
        }
        if plan.hd_target.iter().any(|&value| !is_valid_unit(value)) {
            return Err(game_err!("modern HD battle: invalid tint"));
        }
        // 先驗完整計畫；錯誤不清除上一張世界。
        let layers = plan.all_layers();
        for layer in &layers {
            if !is_valid_unit(layer.opacity()) {
                return Err(game_err!("modern HD battle: invalid layer opacity"));
            }
            let f = &layer.native;
            validate_modern_hd_packed_guide(f, layer.packed_shader, &layer.packed_colours)?;
            let r = layer.rect;
            if rect_empty(&r)
                || r.min.x < -(1 << 20)
                || r.min.y < -(1 << 20)
                || r.max.x > 1 << 20
                || r.max.y > 1 << 20
                || (layer.fill != -1 && layer.fill != 33)
            {
                return Err(game_err!("modern HD battle: invalid layer rectangle or fill"));
            }
            if let Some(c) = layer.clip
                && (c.min.x > c.max.x
                    || c.min.y > c.max.y
                    || c.min.x < -(1 << 20)
                    || c.min.y < -(1 << 20)
                    || c.max.x > 1 << 20
                    || c.max.y > 1 << 20)
            {
                return Err(game_err!("modern HD battle: invalid layer clip"));
            }
            match &layer.hd {
                None => {
                    if f.width <= 0
                        || f.height <= 0
                        || f.width > 1024
                        || f.height > 1024
                        || f.pixels.len() as i64 != f.width * f.height
                        || f.mask.len() != f.pixels.len()
                    {
                        return Err(game_err!("modern HD battle: native layer unavailable"));
                    }
                }
                Some(hd) => {
                    if layer.hd_key.is_empty() || hd.width <= 0 || hd.height <= 0 || hd.width > 6144 || hd.height > 6144
                    {
                        return Err(game_err!("modern HD battle: HD layer unavailable"));
                    }
                }
            }
        }
        let frame_key = Self::frame_key_of(plan, &palette);
        if self.frame_valid && self.world.is_some() && self.frame_key == frame_key {
            self.reused += 1;
            return Ok(());
        }
        // A later texture preparation failure cannot leave a partial frame cached.
        self.frame_valid = false;
        self.textures.trim();
        let mut world = self.quality.world();
        let bounds = world.bounds();
        if plan.camera_zoom <= 1.0 {
            fill_scaled_base(&mut world, &plan.base, &palette);
        } else {
            let mut base = Picture::new_image(320, 200);
            for (dst, &pixel) in base.pixels_mut().as_chunks_mut::<4>().0.iter_mut().zip(&plan.base) {
                dst.copy_from_slice(&palette[pixel as usize * 4..pixel as usize * 4 + 4]);
            }
            let mut op = DrawImageOptions::default();
            op.geo_m.scale(self.quality.scale() as f64, self.quality.scale() as f64);
            modern_battle_camera_geometry(&mut op.geo_m, plan.camera_zoom, bounds);
            world.draw_image(&base, &op);
        }
        for layer in layers {
            let mut region = bounds;
            if let Some(clip) = layer.clip {
                let clip = if layer.screen_fixed { clip } else { modern_battle_camera_clip(clip, plan.camera_zoom) };
                region = rect_intersect(bounds, self.quality.raster_rect(clip));
                if rect_empty(&region) {
                    continue;
                }
            }
            let texture: Arc<Picture> = match &layer.hd {
                Some(hd) => {
                    if layer.packed_shader != 0 {
                        let key = modern_hd_packed_texture_key(
                            &format!("hd/{}", layer.hd_key),
                            &palette,
                            &layer.packed_colours,
                            layer.packed_shader,
                        );
                        self.packed_texture(&key, hd, &palette, layer)?
                    } else {
                        hd.clone()
                    }
                }
                None => Arc::new(modern_hd_battle_native_image(&layer.native, &palette)),
            };
            let texture = if layer.hd.is_some() { self.textures.texture(self.quality, &texture) } else { texture };
            let fill = (layer.fill == 33).then(|| {
                [f32::from(palette[132]) / 255.0, f32::from(palette[133]) / 255.0, f32::from(palette[134]) / 255.0]
            });
            let (subtract, mix) = if layer.hd.is_some() && !layer.preserve_palette {
                (plan.hd_subtract, plan.hd_mix)
            } else {
                (0.0, 0.0)
            };
            let texture = if fill.is_some() || subtract != 0.0 || mix != 0.0 {
                let mut pix = vec![0u8; texture.pix.len()];
                for (dst, src) in pix.as_chunks_mut::<4>().0.iter_mut().zip(texture.read_pixels().as_chunks::<4>().0) {
                    *dst = shade_pixel(*src, fill, subtract, plan.hd_target, mix);
                }
                Arc::new(Picture { width: texture.width, height: texture.height, pix })
            } else {
                texture
            };
            let mut draw = DrawImageOptions::default();
            let opacity = layer.opacity();
            draw.color_scale.scale(opacity, opacity, opacity, opacity);
            draw.geo_m.scale(
                (layer.rect.max.x - layer.rect.min.x) as f64 / texture.width as f64,
                (layer.rect.max.y - layer.rect.min.y) as f64 / texture.height as f64,
            );
            draw.geo_m.translate(layer.rect.min.x as f64, layer.rect.min.y as f64);
            draw.geo_m.scale(self.quality.density(), self.quality.density());
            if !layer.screen_fixed {
                modern_battle_camera_geometry(&mut draw.geo_m, plan.camera_zoom, bounds);
            }
            world.sub_image_mut(region).draw_image(&texture, &draw);
        }
        self.world = Some(Arc::new(world));
        (self.frame_key, self.frame_valid) = (frame_key, true);
        self.rendered += 1;
        Ok(())
    }

    /// 打包著色（指令 6 的受擊色循環）的 HD 貼圖，依鍵快取。
    fn packed_texture(
        &mut self,
        key: &str,
        hd: &Arc<Picture>,
        palette: &[u8],
        layer: &ModernHDBattleLayer,
    ) -> Result<Arc<Picture>> {
        if let Some((_, texture)) = self.packed.iter().find(|(held, _)| held == key) {
            return Ok(texture.clone());
        }
        let texture = modern_hd_packed_picture(hd, palette, &layer.packed_colours, layer.packed_shader)?;
        if self.packed.len() == PACKED_TEXTURES_KEPT {
            self.packed.pop_front();
        }
        self.packed.push_back((key.to_string(), texture.clone()));
        Ok(texture)
    }
}

#[cfg(test)]
#[path = "modern_hd_battle_gpu_test.rs"]
mod tests;
