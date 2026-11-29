//! Go 來源：`remake/cmd/fd2/modern_hd_shop_comparison.go`（145 行）。
//!
//! #330 第六片：商店「裝備收件人」名冊的能力比較標籤（`AP`、`DP`、`HIT`、`EV` 與箭頭）。圖示不是主題圖：以 TTF 在原生圖格的
//! 底色上重畫，墨色取原生圖格裡最亮的非底色，所以只依 HD 文字層（`modernHDText`）、不依美術層。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_shop_comparison.go:15`，`var shopComparisonLabels`：（文字、寬、高、像素雜湊）。
const SHOP_COMPARISON_LABELS: [(&str, i64, i64, &str); 5] = [
    ("AP", 13, 8, "28d736020fda195eb673add76fa5ae9b06168abea68eef57b7b1026197eb8487"),
    ("DP", 13, 8, "90e27bd889c745c5700bd59bd3d02ef319b00630890f7b2062e3dd51817e34e3"),
    ("HIT", 16, 8, "d3358ec250e6275b29cc60b56cc779a4801ff4a66ac27cca4af7956773887c5b"),
    ("EV", 13, 8, "1aa48ba38281a24199d2ba0d3d6dd930fe2377459180d0e2dc954947d3bcb3d9"),
    ("→", 7, 6, "23932878b128c12253a300e887bbebc6b47d27d907092361a22f92fcc061d392"),
];

/// Go：`modern_hd_shop_comparison.go:28`
///
/// `key` 是 Go 的 `json.Marshal` 後的 SHA-256；Rust 是自己的位元組序列（只與自己比對）。`font` 是 Go 的 `*Font` 指標，
/// 以 [`FacilityFontId`] 取代。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDShopComparison {
    pub(crate) key: [u8; 32],
    pub(crate) font: FacilityFontId,
    pub(crate) icons: [Arc<ModernHDServiceIcon>; 5],
}

/// Go：`modern_hd_shop_comparison.go:34`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ShopComparisonPlacement {
    pub(crate) cell: usize,
    pub(crate) origin: Point,
}

/// Go：`modern_hd_shop_comparison.go:39`，`func shopComparisonPlacements(rows int) []shopComparisonPlacement`
pub(crate) fn shop_comparison_placements(rows: usize) -> Vec<ShopComparisonPlacement> {
    let mut result = Vec::with_capacity(rows * 8);
    for row in 0..rows as i64 {
        let y = 117 + 26 * row;
        for (cell, x, dy) in
            [(0, 122, 3), (1, 122, 12), (2, 196, 3), (3, 196, 12), (4, 157, 4), (4, 157, 13), (4, 234, 4), (4, 234, 13)]
        {
            result.push(ShopComparisonPlacement { cell, origin: Point { x, y: y + dy } });
        }
    }
    result
}

impl Game {
    /// Go：`modern_hd_shop_comparison.go:55`，`func (g *Game) prepareModernHDShopComparison(cells [5]fdother.LMI1Entry) *modernHDShopComparison`
    ///
    /// 簽名改寫：快取在 `shop_comparison_hd`（鍵與字型身分都沒變就回同一份）；失敗回 `None`。
    pub(crate) fn prepare_modern_hd_shop_comparison(
        &mut self,
        cells: &[fdother::LMI1Entry; 5],
    ) -> Option<Arc<ModernHDShopComparison>> {
        self.font.as_ref()?.sf.as_ref()?;
        let (palette, ok) = preparation_cursor_palette(&self.native_class_ui.as_ref()?.palette);
        if !ok {
            return None;
        }
        for (cell, (_, width, height, sha)) in cells.iter().zip(SHOP_COMPARISON_LABELS) {
            if cell.width != width
                || cell.height != height
                || cell.pixels.len() as i64 != width * height
                || sha256_hex(&cell.pixels) != sha
            {
                return None;
            }
        }
        let font = self.font.as_ref()?;
        let key: [u8; 32] = {
            let mut h = Sha256::new();
            for cell in cells {
                h.update(cell.width.to_le_bytes());
                h.update(cell.height.to_le_bytes());
                h.update(&cell.pixels);
            }
            for c in &palette {
                h.update([c.r, c.g, c.b, c.a]);
            }
            h.update(font.effective_scale(48.0).to_bits().to_le_bytes());
            h.finalize().into()
        };
        if let Some(h) = self.shop_comparison_hd.as_ref()
            && h.key == key
            && h.font.is(Some(font))
        {
            return Some(h.clone());
        }
        let font_id = FacilityFontId::of(Some(font));
        let font = self.font.as_mut()?;
        let mut icons: [Arc<ModernHDServiceIcon>; 5] = Default::default();
        for (i, (text, width, height, _)) in SHOP_COMPARISON_LABELS.into_iter().enumerate() {
            let glyphs_ok = font
                .sf
                .as_ref()
                .zip(font.measure.0.as_ref())
                .is_some_and(|(sf, measure)| text.chars().all(|ch| measure.has_glyph(sf, ch)));
            if !glyphs_ok {
                return None;
            }
            let background = cells[i].pixels[0];
            let (mut ink, mut best) = (palette[usize::from(background)], -1i64);
            for &index in &cells[i].pixels {
                if index == background {
                    continue;
                }
                let c = palette[usize::from(index)];
                let light = i64::from(c.r) + i64::from(c.g) + i64::from(c.b);
                if light > best {
                    (ink, best) = (c, light);
                }
            }
            if best < 0 {
                return None;
            }
            let mut picture = Picture::new_image(width * 6, height * 6);
            picture.fill(palette[usize::from(background)]);
            let bounds = picture.bounds();
            paint_modern_battle_panel_ink(&mut picture, font, text, bounds, height * 6, ink).ok()?;
            let digest = sha256_bytes(picture.read_pixels());
            icons[i] = Arc::new(ModernHDServiceIcon { picture: Arc::new(picture), digest, ..Default::default() });
        }
        let h = Arc::new(ModernHDShopComparison { key, font: font_id, icons });
        self.shop_comparison_hd = Some(h.clone());
        Some(h)
    }

    /// Compare all complete opaque source rectangles before publishing any labels.
    /// The existing small-image painter keeps these vector glyphs independent of F2.
    ///
    /// Go：`modern_hd_shop_comparison.go:115`，`func (g *Game) appendModernHDShopComparison(frame []byte)`
    pub(crate) fn append_modern_hd_shop_comparison(&mut self, frame: &[u8]) {
        if self.modern_hd_text.is_none() || frame.len() != 64000 {
            return;
        }
        let Some(source) = self.modern_facility_roster_source() else {
            return;
        };
        if source.owner != "shop" || source.mode != "recipient_equipment" {
            return;
        }
        let cells = {
            let (assets, _, _, ok) = self.native_shop_state();
            match assets.filter(|_| ok) {
                Some(assets) => assets.compare_cells.clone(),
                None => return,
            }
        };
        let Some(h) = self.prepare_modern_hd_shop_comparison(&cells) else {
            return;
        };
        let positions = shop_comparison_placements(source.ids.len());
        for p in &positions {
            let cell = &cells[p.cell];
            for y in 0..cell.height {
                let at = ((p.origin.y + y) * 320 + p.origin.x) as usize;
                let want = &cell.pixels[(y * cell.width) as usize..((y + 1) * cell.width) as usize];
                if frame.get(at..at + cell.width as usize) != Some(want) {
                    return;
                }
            }
        }
        if let Some(text) = self.modern_hd_text.as_mut() {
            for p in positions {
                text.service_icons.push(ModernHDServiceIconPlacement {
                    icon: h.icons[p.cell].clone(),
                    origin: p.origin,
                    clip: Rectangle::default(),
                });
            }
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_shop_comparison_test.rs"]
mod tests;
