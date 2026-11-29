//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_cursor.go`（156 行）。
//!
//! #330 第六片：整備名冊在 HD 介面（`interfaceMode == HD`）下的金框游標（原生配色的細斜角，四個角保留原版的角落範圍）與
//! 沒有主題人物時保留的原生選取格（在新游標之下還原「游標在人物之前」的遮蔽）。兩者都是 144×144 的程式材質，不依角色美術。
//! 名冊計畫（`modern_hd_preparation_roster.rs`）呼叫它們；圖層在 `append_preparation_roster_layers`。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_preparation_cursor.go:14`
///
/// `gpu`（Ebiten 貼圖）由外殼上傳，Rust 不保留；`picture` 以 `Arc` 共用。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernPreparationCursor {
    pub(crate) key: [u8; 32],
    pub(crate) picture: Arc<Picture>,
}

/// Go：`modern_hd_preparation_cursor.go:20`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernPreparationNativeCursorUnit {
    pub(crate) key: [u8; 32],
    pub(crate) picture: Arc<Picture>,
}

/// Go：`modern_hd_preparation_cursor.go:26`，`func preparationCursorSourceMatches(sprite fdicon.Sprite) bool`
pub(crate) fn preparation_cursor_source_matches(sprite: &fdicon::Sprite) -> bool {
    let matches = |raw: &[u8], want: &str| raw.len() == 24 * 24 && sha256_hex(raw) == want;
    matches(&sprite.pixels, "81b0eb08a1950bf99690c0366df3b9a90d194bd84a2498f0a6ca7d9b88aedf2e")
        && matches(&sprite.mask, "329fd24c50c8cf6420bcfbff2fddaf24ae6f86a935175804c1737e9c11a164e7")
        && matches(&sprite.remap_mask, "2bedf3eb1b34094c6b569bed31705229e709264a78ef7e935c5f026a4692b149")
}

/// Go：`modern_hd_preparation_cursor.go:36`，`func preparationCursorPalette(palette color.Palette) ([]color.RGBA, bool)`
pub(crate) fn preparation_cursor_palette(palette: &ColorPalette) -> (Vec<ColorRgba>, bool) {
    // Go 的 `color.Palette` 元素是介面值（nil 拒收），再經 `color.RGBAModel` 轉成預乘 RGBA；Rust 的
    // `ColorPalette` 元素本來就是 `ColorRgba`，所以只剩長度與不透明檢查。
    if palette.len() != 256 {
        return (Vec::new(), false);
    }
    if palette.iter().any(|c| c.a != 255) {
        return (Vec::new(), false);
    }
    (palette.clone(), true)
}

/// The approved native-color thin bevel keeps the original four corner extents.
/// It is a code-native UI material, independent of character artwork.
///
/// Go：`modern_hd_preparation_cursor.go:55`，`func preparationCursorPatch(sprite fdicon.Sprite, palette []color.RGBA) *image.RGBA`
pub(crate) fn preparation_cursor_patch(sprite: &fdicon::Sprite, palette: &[ColorRgba]) -> Picture {
    let mut picture = Picture::new_image(144, 144);
    let at = |x: i64, y: i64| palette[usize::from(sprite.pixels[(y * 24 + x) as usize])];
    for band in 0..3i64 {
        for x in 0..144i64 {
            if (60..84).contains(&x) {
                continue;
            }
            picture.set(x, band, at(4, band));
            picture.set(x, 143 - band, at(4, 23 - band));
        }
        for y in 0..144i64 {
            if (54..78).contains(&y) {
                continue;
            }
            picture.set(band, y, at(band, 4));
            picture.set(143 - band, y, at(23 - band, 4));
        }
    }
    for c in [[0, 0, 0, 0], [141, 0, 21, 0], [0, 141, 0, 21], [141, 141, 21, 21]] {
        for y in 0..3 {
            for x in 0..3 {
                picture.set(c[0] + x, c[1] + y, at(c[2] + x, c[3] + y));
            }
        }
    }
    picture
}

impl Game {
    /// Go：`modern_hd_preparation_cursor.go:84`，`func (g *Game) prepareModernHDPreparationCursor() *modernPreparationCursor`
    ///
    /// 只在 HD 介面（`interfaceMode == HD`）有值；快取鍵是游標精靈、遮罩與調色盤，沒變就回同一份（同一個 `Arc`，外殼不重傳貼圖）。
    pub(crate) fn prepare_modern_hd_preparation_cursor(&mut self) -> Option<Arc<ModernPreparationCursor>> {
        if self.interface_mode != PLAYER_INTERFACE_HD {
            return None;
        }
        let sprite = self.native_preparation_ui.as_ref()?.roster.as_ref()?.cursor.sprites.first()?.clone();
        if !preparation_cursor_source_matches(&sprite) {
            return None;
        }
        let (palette, ok) = preparation_cursor_palette(&self.native_class_ui.as_ref()?.palette);
        if !ok {
            return None;
        }
        let mut h = Sha256::new();
        for part in [&sprite.pixels, &sprite.mask, &sprite.remap_mask] {
            h.update(part);
        }
        for c in &palette {
            h.update([c.r, c.g, c.b, c.a]);
        }
        let key: [u8; 32] = h.finalize().into();
        if let Some(old) = self.prep_cursor_hd.as_ref()
            && old.key == key
        {
            return Some(old.clone());
        }
        let cursor =
            Arc::new(ModernPreparationCursor { key, picture: Arc::new(preparation_cursor_patch(&sprite, &palette)) });
        self.prep_cursor_hd = Some(cursor.clone());
        Some(cursor)
    }

    /// Native art is already in the indexed underlay. Replaying just this slot above
    /// the new cursor restores exactly the original cursor-before-unit occlusion.
    ///
    /// Go：`modern_hd_preparation_cursor.go:112`，`func (g *Game) prepareModernHDPreparationNativeCursorUnit(sprite fdicon.Sprite, selected bool) *modernPreparationNativeCursorUnit`
    pub(crate) fn prepare_modern_hd_preparation_native_cursor_unit(
        &mut self,
        sprite: &fdicon::Sprite,
        selected: bool,
    ) -> Option<Arc<ModernPreparationNativeCursorUnit>> {
        let (palette, ok) = preparation_cursor_palette(&self.native_class_ui.as_ref()?.palette);
        if !ok || sprite.pixels.len() != 24 * 24 || sprite.mask.len() != 24 * 24 {
            return None;
        }
        let mut picture = Picture::new_image(144, 144);
        for y in 0..24i64 {
            for x in 0..24i64 {
                let i = (y * 24 + x) as usize;
                if sprite.mask[i] == 0 {
                    continue;
                }
                let mut index = sprite.pixels[i];
                if !selected {
                    index = (index & 7) + 0x18;
                }
                picture.sub_image_mut(rect(x * 6, y * 6, (x + 1) * 6, (y + 1) * 6)).fill(palette[usize::from(index)]);
            }
        }
        let key = sha256_bytes(picture.read_pixels());
        if let Some(old) = self.prep_native_cursor_unit_hd.as_ref()
            && old.key == key
        {
            return Some(old.clone());
        }
        let unit = Arc::new(ModernPreparationNativeCursorUnit { key, picture: Arc::new(picture) });
        self.prep_native_cursor_unit_hd = Some(unit.clone());
        Some(unit)
    }
}
