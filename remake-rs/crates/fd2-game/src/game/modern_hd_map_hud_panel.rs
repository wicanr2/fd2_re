//! Go 來源：`remake/cmd/fd2/modern_hd_map_hud_panel.go`（277 行）。
//!
//! #332 第一片：HD 介面的左下 HUD 面板。面板外框、「A」「D」標籤、地形的攻防數值與單位血量用 TTF 在 6 倍的圖上重畫
//! （顏色取自原版面板與數字字模的墨色），地形圖與單位圖是原生 24×24 放大 6 倍，或有 HD 美術時取 HD 地形。
//! 五個函式全部移植：`modern_hud_glyph_ink`、`prepare_modern_hud_art`、`modern_hud_native_slot`、
//! `Game::prepare_modern_hd_map_hud_panel`、`clear_modern_hd_hud_panel_pixels`。
//!
//! 偏離 Go 的地方：
//! - Go 的 `modernHDMapHUDArt` 存在 `Game.modernHDMapHUDArt`，`prepareModernHDMapHUDPanel` 直接寫它；Rust 的準備函式是
//!   `&self`，快取改放 [`ModernHDMapHUDArtCache`]（`Mutex`，只是快取，失敗的交易不需要還原）。
//! - 快取鍵是 Rust 自己的 SHA-256 位元組序列（欄位順序固定），不是 Go 的 `json.Marshal`。字型身分（Go 的 `*Font`
//!   指標）改成「同一份 TTF 的 `Arc`、基準尺寸與字級倍率相同」。
//! - 單位圖欄位（`ModernHDMapHUDPanel` 的 `Terrain`、`NativeUnit`）與底圖都是 `Arc<Picture>`，跨幀沿用同一份。

use std::sync::Mutex;

use sha2::{Digest, Sha256};

use super::modern_hd_battle_panel::paint_modern_battle_panel_ink;
use super::modern_hd_terrain::TerrainColourContext;
use super::*;

/// Go：`modern_hd_map_hud_panel.go:17`，`modernHDMapHUDPanel`（`Rect` 是 1920×1200 的位置）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDMapHUDPanel {
    pub(crate) rect: Rectangle,
    pub(crate) base: Option<Arc<Picture>>,
    pub(crate) above: Option<Arc<Picture>>,
    pub(crate) terrain: Option<Arc<Picture>>,
    pub(crate) native_unit: Option<Arc<Picture>>,
    pub(crate) terrain_hd: bool,
}

/// Go：`modern_hd_map_hud_panel.go:24`，`modernHDMapHUDArt`。`font` 是字型身分（見模組說明）。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDMapHUDArt {
    pub(crate) key: [u8; 32],
    pub(crate) font: (usize, u64, u64),
    pub(crate) base: Option<Arc<Picture>>,
    pub(crate) above: Option<Arc<Picture>>,
}

/// `Game.modern_hd_map_hud_art` 的型別：上一份面板底圖，以及上一幀的地形格與單位格圖（內容相同就沿用同一個 `Arc`，
/// 外殼與圖層快取以位址辨認，面板沒變時不重傳貼圖）。
#[derive(Debug, Default)]
pub(crate) struct ModernHDMapHUDArtCache(pub(crate) Mutex<HudArtState>);

#[derive(Debug, Default)]
pub(crate) struct HudArtState {
    art: Option<Arc<ModernHDMapHUDArt>>,
    terrain: Option<Arc<Picture>>,
    native_unit: Option<Arc<Picture>>,
}

/// 內容與 `previous` 相同就回 `previous` 的 `Arc`。
fn reuse_picture(previous: &Option<Arc<Picture>>, fresh: Picture) -> Arc<Picture> {
    match previous {
        Some(old) if **old == fresh => old.clone(),
        _ => Arc::new(fresh),
    }
}

fn font_identity(f: &Font) -> (usize, u64, u64) {
    (f.sf.as_ref().map_or(0, |sf| Arc::as_ptr(sf) as *const u8 as usize), f.base.to_bits(), f.user_scale.to_bits())
}

fn opaque(c: [u8; 4]) -> ColorRgba {
    ColorRgba { r: c[0], g: c[1], b: c[2], a: 255 }
}

/// Go：`modern_hd_map_hud_panel.go:30`，`func modernHUDGlyphInk(frame fdother.Frame, palette color.Palette) (color.RGBA, error)`
pub(crate) fn modern_hud_glyph_ink(frame: &fdother::Frame, palette: &[ColorRgba]) -> Result<ColorRgba> {
    if frame.width <= 0 || frame.height <= 0 || frame.width > 18 || frame.height > 8 {
        return Err(game_err!("modern HD map HUD: invalid glyph geometry"));
    }
    let pixels = overwrite_layer((frame.width * frame.height) as usize, palette, |dst| {
        frame.blit_at(dst, frame.width, 0, -1)?;
        Ok(())
    })?;
    let mut ink = None;
    let mut best = -1i64;
    for c in pixels {
        let sum = i64::from(c[0]) + i64::from(c[1]) + i64::from(c[2]);
        if c[3] == 255 && sum > best {
            ink = Some(opaque(c));
            best = sum;
        }
    }
    ink.ok_or_else(|| game_err!("modern HD map HUD: glyph has no source ink"))
}

/// 快取鍵：原版 HUD 畫格（面板、符號、兩組數字與溢位）、調色盤、地形控制位元組與單位血量。
fn hud_art_key(input: &indexedmap::NativeFrameInput<'_>, palette: &[ColorRgba]) -> [u8; 32] {
    let mut h = Sha256::new();
    let f = &input.frames;
    let frames = [&f.panel, &f.positive_sign, &f.negative_sign, &f.hp_equal_overflow, &f.hp_mismatch_overflow]
        .into_iter()
        .chain(&f.digits)
        .chain(&f.hp_mismatch_digits);
    for frame in frames {
        for v in [frame.x, frame.y, frame.width, frame.height] {
            h.update(v.to_le_bytes());
        }
        for part in [&frame.pixels, &frame.indexed, &frame.mask] {
            h.update((part.len() as u64).to_le_bytes());
            h.update(part);
        }
    }
    for c in palette {
        h.update([c.r, c.g, c.b]);
    }
    h.update([input.hud.terrain_control]);
    match input.hud.optional_unit {
        Some(u) => {
            h.update([1]);
            h.update(u.current.to_le_bytes());
            h.update(u.maximum.to_le_bytes());
        }
        None => h.update([0]),
    }
    h.finalize().into()
}

fn fill_picture(picture: &mut Picture, r: Rectangle, ink: ColorRgba) {
    let r = rect_intersect(r, picture.bounds());
    let width = picture.width;
    let data = picture.pixels_mut();
    for y in r.min.y..r.max.y {
        for x in r.min.x..r.max.x {
            let at = ((y * width + x) * 4) as usize;
            data[at..at + 4].copy_from_slice(&[ink.r, ink.g, ink.b, ink.a]);
        }
    }
}

fn stroke_picture(picture: &mut Picture, r: Rectangle, ink: ColorRgba) {
    fill_picture(picture, rect(r.min.x, r.min.y, r.max.x, r.min.y + 3), ink);
    fill_picture(picture, rect(r.min.x, r.max.y - 3, r.max.x, r.max.y), ink);
    fill_picture(picture, rect(r.min.x, r.min.y, r.min.x + 3, r.max.y), ink);
    fill_picture(picture, rect(r.max.x - 3, r.min.y, r.max.x, r.max.y), ink);
}

/// Go：`modern_hd_map_hud_panel.go:53`，`func prepareModernHUDArt(in indexedmap.NativeFrameInput, palette color.Palette, f *Font, previous *modernHDMapHUDArt) (*modernHDMapHUDArt, error)`
///
/// 簽名改寫：`f` 取唯讀字型再複製一份用來畫字（`paint_modern_battle_panel_ink` 需要 `&mut Font`；只在快取未命中時複製）；
/// 回傳 `Arc`，快取命中時是 `previous` 本身。
pub(crate) fn prepare_modern_hud_art(
    input: &indexedmap::NativeFrameInput<'_>,
    palette: &[ColorRgba],
    f: &Font,
    previous: Option<&Arc<ModernHDMapHUDArt>>,
) -> Result<Arc<ModernHDMapHUDArt>> {
    if f.sf.is_none() || palette.len() != 256 || input.frames.panel.width != 69 || input.frames.panel.height != 34 {
        return Err(game_err!("modern HD map HUD: incomplete panel or font"));
    }
    let panel = overwrite_layer(69 * 34, palette, |dst| {
        input.frames.panel.blit_at(dst, 69, 0, -1)?;
        Ok(())
    })?;
    if panel.iter().any(|c| c[3] != 255) {
        return Err(game_err!("modern HD map HUD: panel is not opaque"));
    }
    if palette.iter().any(|c| c.a != 255) {
        return Err(game_err!("modern HD map HUD: nonopaque palette"));
    }
    let key = hud_art_key(input, palette);
    let identity = font_identity(f);
    if let Some(previous) = previous
        && previous.key == key
        && previous.font == identity
    {
        return Ok(previous.clone());
    }
    let mut font = f.clone();
    let mut base = Picture::new_image(414, 204);
    let mut above = Picture::new_image(414, 204);
    let at = |x: i64, y: i64| opaque(panel[(y * 69 + x) as usize]);
    fill_picture(&mut base, rect(0, 0, 414, 204), at(0, 1));
    fill_picture(&mut base, rect(6, 6, 408, 198), at(1, 1));
    fill_picture(&mut base, rect(12, 12, 402, 192), at(40, 3));
    stroke_picture(&mut base, rect(12, 12, 402, 192), at(2, 2));
    fill_picture(&mut base, rect(30, 24, 186, 180), at(6, 4));
    fill_picture(&mut base, rect(36, 30, 180, 174), at(6, 5));
    fill_picture(&mut base, rect(30, 30, 33, 180), at(5, 5));
    fill_picture(&mut base, rect(30, 177, 180, 180), at(5, 29));
    let paint = |dst: &mut Picture, font: &mut Font, text: &str, r: Rectangle, ink: ColorRgba| {
        paint_modern_battle_panel_ink(
            dst,
            font,
            text,
            rect(r.min.x * 6, r.min.y * 6, r.max.x * 6, r.max.y * 6),
            48,
            ink,
        )
    };
    for (i, label) in ["A", "D"].into_iter().enumerate() {
        let y = 8 + 11 * i as i64;
        let (mut ink, mut best) = (ColorRgba::default(), -1i64);
        let (background, shadow) = (at(40, 3), at(6, 4));
        for row in y..y + 8 {
            for x in 35..41 {
                let c = at(x, row);
                let sum = i64::from(c.r) + i64::from(c.g) + i64::from(c.b);
                if c != background && c != shadow && sum > best {
                    (ink, best) = (c, sum);
                }
            }
        }
        // A palette flash may make ink and background identical.
        if best < 0 {
            ink = at(38, y);
        }
        paint(&mut base, &mut font, label, rect(35, y, 41, y + 8), ink)?;
    }
    let (ap, dp) = indexedmap::native_map_hud_terrain_apdp(input.hud.terrain_control)?;
    for (i, value) in [ap, dp].into_iter().enumerate() {
        let y = 8 + 11 * i as i64;
        let (mut value, mut sign, mut glyph) = (value, "+", &input.frames.positive_sign);
        if value < 0 {
            (value, sign, glyph) = (-value, "-", &input.frames.negative_sign);
        }
        let ink = modern_hud_glyph_ink(glyph, palette)?;
        paint(&mut base, &mut font, sign, rect(43, y, 49, y + glyph.height), ink)?;
        for (place, digit) in [value / 10, value % 10].into_iter().enumerate() {
            let frame = input
                .frames
                .digits
                .get(digit as usize)
                .ok_or_else(|| game_err!("modern HD map HUD: terrain value outside two digits"))?;
            let ink = modern_hud_glyph_ink(frame, palette)?;
            let x = 51 + place as i64 * 6;
            paint(&mut base, &mut font, &digit.to_string(), rect(x, y, x + 6, y + 8), ink)?;
        }
    }
    if let Some(u) = input.hud.optional_unit {
        let (digits, overflow) = if u.current != u.maximum {
            (&input.frames.hp_mismatch_digits, &input.frames.hp_mismatch_overflow)
        } else {
            (&input.frames.digits, &input.frames.hp_equal_overflow)
        };
        let value = if u.current > 999 { "???".to_owned() } else { format!("{:03}", u.current) };
        for (i, ch) in value.chars().enumerate() {
            let glyph = if ch == '?' { overflow } else { &digits[(ch as u8 - b'0') as usize] };
            let ink = modern_hud_glyph_ink(glyph, palette)?;
            let x = 9 + i as i64 * 6;
            paint(&mut above, &mut font, &ch.to_string(), rect(x, 21, x + 6, 29), ink)?;
        }
    }
    Ok(Arc::new(ModernHDMapHUDArt { key, font: identity, base: Some(Arc::new(base)), above: Some(Arc::new(above)) }))
}

/// Go：`modern_hd_map_hud_panel.go:185`，`func modernHUDNativeSlot(palette color.Palette, render func([]byte) error) (*image.RGBA, error)`
pub(crate) fn modern_hud_native_slot(
    palette: &[ColorRgba],
    render: impl FnMut(&mut [u8]) -> Result<()>,
) -> Result<Picture> {
    let pixels = overwrite_layer(24 * 24, palette, render)?;
    let mut picture = Picture::new_image(144, 144);
    let data = picture.pixels_mut();
    for y in 0..144usize {
        for x in 0..144usize {
            let at = (y * 144 + x) * 4;
            data[at..at + 4].copy_from_slice(&pixels[(y / 6) * 24 + x / 6]);
        }
    }
    Ok(picture)
}

impl Game {
    /// Go：`modern_hd_map_hud_panel.go:199`，`func (g *Game) prepareModernHDMapHUDPanel(in indexedmap.NativeFrameInput, palette color.Palette) (*modernHDMapHUDPanel, error)`
    ///
    /// 簽名改寫：多一個 `theme`（Go 以 `g.modernStoryPortraits` 判斷有沒有 HD 美術，候選主題用 `view := *g` 換上；
    /// Rust 的準備函式是 `&self`，改成明確傳入。原版美術的 HD 介面傳 `None`）。
    ///
    /// 兩個顯示閘門沒開或沒有字型回 `None`（Go 的 `nil, nil`）。有 HD 美術時，面板的地形格換成該地形的 HD 圖
    /// （`terrainHDMap` 與 `validateTerrainHD` 由 `ModernTerrainArt::map` 完成），否則是原生地形放大 6 倍。
    pub(crate) fn prepare_modern_hd_map_hud_panel(
        &self,
        input: &indexedmap::NativeFrameInput<'_>,
        palette: &[ColorRgba],
        theme: Option<&ModernStoryPortraitSet>,
    ) -> Result<Option<ModernHDMapHUDPanel>> {
        let hud = &input.hud;
        let Some(font) = self.font.as_ref() else { return Ok(None) };
        if !hud.display_gate_a || !hud.display_gate_b {
            return Ok(None);
        }
        let layout = fdicon::native_map_hud_layout_for(hud.anchor_x, fdicon::NATIVE_MAP_STRIDE)?;
        let font = font.hd_fonts.get(&self.locale_id).unwrap_or(font);
        let mut art_cache =
            self.modern_hd_map_hud_art.0.lock().map_err(|_| game_err!("modern HD map HUD: art cache poisoned"))?;
        let art = prepare_modern_hud_art(input, palette, font, art_cache.art.as_ref())?;
        let tile = hud.terrain_descriptor;
        let sprites = input.hud_terrain.map(|bank| &bank.sprites);
        let Some(sprite) = sprites.filter(|_| (0..=1023).contains(&tile)).and_then(|s| s.get(tile as usize)) else {
            return Err(game_err!("modern HD map HUD: terrain source absent"));
        };
        let mut terrain = modern_hud_native_slot(palette, |dst| {
            sprite.blit_at(dst, 24, 0, 0)?;
            Ok(())
        })?;
        let mut terrain_hd = false;
        if let (Some(theme), Some(assets)) = (theme, self.native_map_assets.as_ref())
            && let (Some(pack), Some(bank), Ok(map_id)) =
                (theme.terrain_hd.as_ref(), assets.terrain.as_ref(), u8::try_from(assets.map_index))
            && let Some(map) = pack.map(map_id, bank)?
            && map.frames.contains_key(&(tile as u16))
        {
            let identity: Vec<u8> = (0..=255).collect();
            let ctx = TerrainColourContext::new(map_id, &assets.palette, palette, &identity)?;
            let shaded = map
                .shade(tile as u16, &ctx, true)?
                .ok_or_else(|| game_err!("modern HD map HUD: HD terrain frame absent"))?;
            if (shaded.width, shaded.height) != (144, 144) {
                return Err(game_err!("modern HD map HUD: HD terrain frame is not 144x144"));
            }
            terrain = (*shaded).clone();
            terrain_hd = true;
        }
        let mut native_unit = None;
        if let Some(u) = hud.optional_unit {
            fdicon::native_map_hud_unit_frame_index(u.selector_slot, u.raw_state)?;
            let (Some(units), Some(cache)) = (input.hud_units, input.hud_cache) else {
                return Err(game_err!("modern HD map HUD: optional unit source absent"));
            };
            let cycle = if u.raw_state == 3 { 1 } else { u.raw_state };
            let sprite = units.sprite_for_native_slot(cache, u.selector_slot, 0, cycle)?;
            let fresh = modern_hud_native_slot(palette, |dst| {
                sprite.blit_at(dst, 24, 0, 0)?;
                Ok(())
            })?;
            native_unit = Some(reuse_picture(&art_cache.native_unit, fresh));
        }
        let (x, y) = (layout.frame % 456 + 4, layout.frame / 456 + 4);
        let terrain = reuse_picture(&art_cache.terrain, terrain);
        art_cache.art = Some(art.clone());
        art_cache.terrain = Some(terrain.clone());
        art_cache.native_unit.clone_from(&native_unit);
        Ok(Some(ModernHDMapHUDPanel {
            rect: rect(x * 6, y * 6, (x + 69) * 6, (y + 34) * 6),
            base: art.base.clone(),
            above: art.above.clone(),
            terrain: Some(terrain),
            native_unit,
            terrain_hd,
        }))
    }
}

/// Go：`modern_hd_map_hud_panel.go:266`，`func clearModernHDHUDPanelPixels(ui *image.RGBA, panel *modernHDMapHUDPanel)`
///
/// 面板蓋住的介面像素（面板範圍除以 6）清成透明，面板由 HD 圖層畫。
pub(crate) fn clear_modern_hd_hud_panel_pixels(ui: &mut Picture, panel: Option<&ModernHDMapHUDPanel>) {
    let Some(panel) = panel else { return };
    let bounds = ui.bounds();
    let width = ui.width;
    let data = ui.pixels_mut();
    for y in panel.rect.min.y / 6..panel.rect.max.y / 6 {
        for x in panel.rect.min.x / 6..panel.rect.max.x / 6 {
            if (bounds.min.x..bounds.max.x).contains(&x) && (bounds.min.y..bounds.max.y).contains(&y) {
                let at = ((y * width + x) * 4) as usize;
                data[at..at + 4].copy_from_slice(&[0; 4]);
            }
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_map_hud_panel_test.rs"]
mod tests;
