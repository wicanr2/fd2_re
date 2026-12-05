//! Go 來源：`remake/cmd/fd2/native_battle_name.go`（135 行）。
//!
//! 骨架：Go 檔的 5 個函式中產生 2 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。

use super::*;

/// nativeBattleNameAssets 是全螢幕戰鬥狀態欄的原版姓名字模來源。
/// 原版 0x18c6d→0x15f84 走 FDOTHER#4 的 16×16 1bpp glyph，不與對話／現代
/// UTF-8 字型共用；索引表仍是可編輯資產，未知字元一律拒絕 native 路徑。
///
/// Go：`native_battle_name.go:22`，`func loadNativeBattleNameAssets() (*fdtxt.Font, map[string]int, error)`
pub(crate) fn load_native_battle_name_assets() -> Result<(Option<fdtxt::Font>, BTreeMap<String, i64>)> {
    let font = fdtxt::load_separated_font(separated_asset_path("fonts"))?;
    let path = asset_path("assets/fonts/unicode_to_glyph.json");
    let index_raw = fd2_formats::vfs::read(&path).map_err(|e| game_err!("open {path}: {e}"))?;
    let encoded: BTreeMap<String, serde_json::Value> =
        serde_json::from_slice(&index_raw).map_err(|e| game_err!("{e}"))?;
    let mut index = BTreeMap::new();
    for (key, value) in encoded {
        if key == "_comment" {
            continue;
        }
        // Go `json.Unmarshal(value, &glyph)`（`int`）：只接受整數值。
        let glyph = value.as_i64().ok_or_else(|| {
            game_err!("native battle name glyph {}: {}", battle::go_quote(&key), "json: cannot unmarshal")
        })?;
        index.insert(key, glyph);
    }
    for (key, &glyph) in &index {
        if glyph < 0 || glyph >= font.glyph_count() as i64 {
            return Err(game_err!("native battle name glyph {}={glyph} is outside font", battle::go_quote(key)));
        }
    }
    Ok((Some(font), index))
}

/// Go：`native_battle_name.go:87`，`func nativePaletteColor(palette color.Palette, index byte, fallback color.RGBA) color.RGBA`
pub(crate) fn native_palette_color(palette: &ColorPalette, index: u8, fallback: ColorRgba) -> ColorRgba {
    if index as usize >= palette.len() {
        return fallback;
    }
    // Go `palette[index].RGBA()` 是 16 位元預乘值，`>> 8` 即 `color.RGBA` 的原位元組。
    palette[index as usize]
}

/// Go：`native_battle_name.go:15`
pub(crate) const NATIVE_BATTLE_NAME_ORIGIN_X: i64 = 5;
pub(crate) const NATIVE_BATTLE_NAME_ORIGIN_Y: i64 = 4;

/// 0x4EA2A 的名字字模：每個字 16 格寬，左邊留一格給 x−1 的陰影，下面多一列給陰影。
///
/// Go：`native_battle_name.go:57`，`func renderNativeBattleNameIndexed(font *fdtxt.Font, index map[string]int, name string, foreground, shadow byte) ([]byte, int, int, error)`
pub(crate) fn render_native_battle_name_indexed(
    font: Option<&fdtxt::Font>,
    index: &BTreeMap<String, i64>,
    name: &str,
    foreground: u8,
    shadow: u8,
) -> Result<(Vec<u8>, i64, i64)> {
    let Some(font) = font.filter(|_| !index.is_empty() && !name.is_empty()) else {
        return Err(game_err!("native battle name assets are unavailable"));
    };
    let mut glyphs = Vec::with_capacity(name.chars().count());
    for ch in name.chars() {
        let key = ch.to_string();
        let Some(&glyph) = index.get(&key) else {
            return Err(game_err!("native battle name glyph {} is unavailable", battle::go_quote(&key)));
        };
        if glyph < 0 || glyph >= font.glyph_count() as i64 {
            return Err(game_err!("native battle name glyph {}={glyph} is invalid", battle::go_quote(&key)));
        }
        glyphs.push(glyph);
    }
    let stride = (glyphs.len() * fdtxt::GLYPH_WIDTH + 2) as i64;
    let height = fdtxt::GLYPH_HEIGHT as i64 + 1; // native shadow may land on the following row
    let mut indexed = vec![0u8; (stride * height) as usize];
    for (i, &glyph) in glyphs.iter().enumerate() {
        let style = fdtxt::NativeGlyphStyle { foreground, shadow, ..Default::default() };
        font.blit_native_glyph(&mut indexed, stride, 1 + (i * fdtxt::GLYPH_WIDTH) as i64, glyph, style)?;
    }
    Ok((indexed, stride, height))
}

/// 把索引色字模換成 2× 畫布用的透明圖；0 保留透明，與 0x4EA2A 保留目的端的字模 blit 相同。
///
/// Go：`native_battle_name.go:99`，`func nativeBattleNameImage(font *fdtxt.Font, index map[string]int, palette color.Palette, name string) (*ebiten.Image, bool)`
pub(crate) fn native_battle_name_image(
    font: Option<&fdtxt::Font>,
    index: &BTreeMap<String, i64>,
    palette: &ColorPalette,
    name: &str,
) -> Option<Picture> {
    let (indexed, stride, height) = render_native_battle_name_indexed(font, index, name, 0xcd, 0x4c).ok()?;
    let foreground = native_palette_color(palette, 0xcd, ColorRgba { r: 0xe0, g: 0xee, b: 0xff, a: 0xff });
    let shadow = native_palette_color(palette, 0x4c, ColorRgba { r: 0x20, g: 0x30, b: 0x60, a: 0xff });
    let mut pix = vec![0u8; (stride * height * 4) as usize];
    for (i, &value) in indexed.iter().enumerate() {
        let c = match value {
            0xcd => foreground,
            0x4c => shadow,
            _ => continue,
        };
        // Go `color.NRGBA(foreground)` 直接轉型位元組，不做反預乘。
        pix[i * 4..i * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
    }
    Some(Picture::from_nrgba(stride, height, &pix))
}

impl Game {
    /// Go：`native_battle_name.go:120`，`func (g *Game) drawNativeBattleName(screen *ebiten.Image, x, y float64, name string) bool`
    pub(crate) fn draw_native_battle_name(&mut self, screen: &mut Picture, x: f64, y: f64, name: &str) -> bool {
        let Some(img) = native_battle_name_image(
            self.native_battle_font.as_ref(),
            &self.native_battle_glyphs,
            &self.native_ui_palette,
            name,
        ) else {
            return false;
        };
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(2.0, 2.0);
        // 索引輔助函式為 x−1 陰影保留一個原生像素。0x18C6D 傳給 0x15F84 的座標是 panel+(5,4)，因此暫存面從
        // 原生 x=4 開始，第一個前景像素仍在 x=5。
        op.geo_m.translate(
            x + ((NATIVE_BATTLE_NAME_ORIGIN_X - 1) * 2) as f64,
            y + (NATIVE_BATTLE_NAME_ORIGIN_Y * 2) as f64,
        );
        screen.draw_image(&img, &op);
        true
    }
}
