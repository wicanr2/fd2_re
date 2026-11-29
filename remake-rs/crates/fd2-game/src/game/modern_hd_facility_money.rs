//! Go 來源：`remake/cmd/fd2/modern_hd_facility_money.go`（178 行）。
//!
//! #330 第四片：商店與教會左下角的金幣面板。原生畫格照常畫好後，`appendModernHDFacilityMoney` 驗證面板位置的
//! 原生像素與固定的來源格完全相同，才記下面板（金幣數字窗口留空，數字仍是原生字模或 HD 數字）；
//! `DrawFinalScreen` 以 `Scale(1/3)`、`Translate(10, 190)` 畫 378×90 的斜面底圖並把 `$` 併入文字列。
//! Rust 的底圖由 `ModernHDTextCache::money` 產生，外殼以 `WindowLayer` 貼上（見 `append_modern_hd_money_layers`）。

use super::*;

/// Go：`modern_hd_facility_money.go:15`，`var facilityMoneyRect = image.Rect(5, 95, 68, 110)`
pub(crate) const FACILITY_MONEY_RECT: Rectangle =
    Rectangle { min: Point { x: 5, y: 95 }, max: Point { x: 68, y: 110 } };
/// Go：`modern_hd_facility_money.go:16`，`var facilityMoneyDigits = image.Rect(16, 98, 64, 107)`
pub(crate) const FACILITY_MONEY_DIGITS: Rectangle =
    Rectangle { min: Point { x: 16, y: 98 }, max: Point { x: 64, y: 107 } };

/// 金幣面板原生來源格（63×15）的像素 SHA-256。
const FACILITY_MONEY_CELL_SHA256: &str = "3ae75118a0206611cf5e3b8bc90821fffad3ace38c99407e33cef7c238816837";

/// Go：`modern_hd_facility_money.go:18`
///
/// 簽名改寫：`palette` 是長度 256 的 `Vec`（Go 的 `[256]color.RGBA`；Rust 的陣列沒有大於 32 的 `Default`）；
/// `font` 是 `g.font` 的快照（`ModernHDTextFrame::font`）。`presented` 在 Go 由 `drawModernHDFacilityMoney` 設定；
/// Rust 的圖層建構（`window_layers`）只有 `&self`，不回寫，所以恆為 `false`（Go 只有稽核紀錄讀它，Rust 的稽核沒有這項）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDFacilityMoneyPanel {
    pub(crate) owner: String,
    pub(crate) variant: i64,
    pub(crate) resource: i64,
    pub(crate) cell: fdother::RawCell,
    pub(crate) palette: Vec<ColorRgba>,
    pub(crate) font: Option<Arc<Font>>,
    pub(crate) presented: bool,
    pub(crate) foreground: u8,
    pub(crate) rolling: bool,
    pub(crate) art_hd: bool,
}

/// Go：`modern_hd_facility_money.go:28`，`func facilityMoneySourceMatches(frame []byte, c fdother.RawCell) bool`
pub(crate) fn facility_money_source_matches(frame: &[u8], c: &fdother::RawCell) -> bool {
    if frame.len() != 64000 || c.width != 63 || c.height != 15 || c.pixels.len() != 945 {
        return false;
    }
    if sha256_hex(&c.pixels) != FACILITY_MONEY_CELL_SHA256 {
        return false;
    }
    for y in 0..15i64 {
        for x in 0..63i64 {
            let at = Point { x: 5 + x, y: 95 + y };
            let in_digits = at.x >= FACILITY_MONEY_DIGITS.min.x
                && at.x < FACILITY_MONEY_DIGITS.max.x
                && at.y >= FACILITY_MONEY_DIGITS.min.y
                && at.y < FACILITY_MONEY_DIGITS.max.y;
            if !in_digits && frame[(at.y * 320 + at.x) as usize] != c.pixels[(y * 63 + x) as usize] {
                return false;
            }
        }
    }
    true
}

impl Game {
    /// Go：`modern_hd_facility_money.go:52`，`func (g *Game) appendModernHDFacilityMoney(frame []byte, palette color.Palette)`
    ///
    /// 只在 `modernHDText` 非 nil 時做事（先把 `money` 清成 nil）；來源（節點類型、模式、商店變體、來源格雜湊、畫格
    /// 原生像素）任何一項不符就維持 nil。`$` 的顏色取來源格 `(4..10, 4..12)` 內最亮的非 73 號墨色。
    pub(crate) fn append_modern_hd_facility_money(&mut self, frame: &[u8], palette: &ColorPalette) {
        if self.modern_hd_text.is_none() {
            return;
        }
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.money = None;
        }
        let Some(node) = self.camp.as_ref().and_then(|camp| camp.node()) else {
            return;
        };
        let Some(class_ui) = self.native_class_ui.as_ref() else {
            return;
        };
        if self.font.as_ref().is_none_or(|font| font.sf.is_none())
            || self.help_visible
            || self.transient_ui
            || self.native_full_dac_black
            || self.native_full_dac_white
        {
            return;
        }
        let mut d = ModernHDFacilityMoneyPanel {
            owner: node.r#type.clone(),
            font: self.modern_hd_run_font(),
            ..Default::default()
        };
        match d.owner.as_str() {
            "shop" => {
                if !matches!(
                    self.native_shop_mode.as_str(),
                    "menu"
                        | "purchase"
                        | "confirm"
                        | "insufficient"
                        | "recipient_consumable"
                        | "recipient_equipment"
                        | "recipient_full"
                        | "no_recipient"
                        | "equip_confirm"
                        | "equip_roster"
                        | "equip_panel"
                        | "sell_roster"
                        | "sell_items"
                        | "sell_empty"
                        | "sell_confirm"
                        | "success"
                        | "sell_success"
                        | "transfer_intro"
                        | "transfer_empty"
                        | "transfer_dest_prompt"
                        | "transfer_full"
                        | "transfer_source"
                        | "transfer_dest"
                        | "transfer_items"
                ) {
                    return;
                }
                let (assets, _, _, ok) = self.native_shop_state();
                let Some(a) = assets.filter(|_| ok) else {
                    return;
                };
                let resource = match self.native_shop_variant {
                    1 => 12,
                    3 => 29,
                    5 => 63,
                    _ => 0,
                };
                if node.native_hub_variant != self.native_shop_variant || a.resource_id != resource {
                    return;
                }
                (d.variant, d.resource) = (self.native_shop_variant, a.resource_id);
                d.cell = fdother::RawCell {
                    width: a.decoration.width,
                    height: a.decoration.height,
                    pixels: a.decoration.pixels.clone(),
                };
            }
            "church" => {
                if !matches!(
                    self.church_mode.as_str(),
                    "menu"
                        | "class"
                        | "class_confirm"
                        | "revive"
                        | "revive_confirm"
                        | "revive_empty"
                        | "revive_insufficient"
                        | "status_roster"
                        | "status_commands"
                        | "status_view"
                        | "transfer_source"
                        | "transfer_dest"
                        | "transfer_item"
                        | "transfer_full"
                ) {
                    return;
                }
                if class_ui.entries.len() <= 1 {
                    return;
                }
                let c = &class_ui.entries[1];
                d.resource = 14;
                d.cell = fdother::RawCell { width: c.width, height: c.height, pixels: c.pixels.clone() };
            }
            _ => return,
        }
        if !facility_money_source_matches(frame, &d.cell) {
            return;
        }
        let (colors, ok) = preparation_cursor_palette(palette);
        if !ok {
            return;
        }
        d.palette = colors;
        let mut best: i64 = -1;
        for y in 4..12usize {
            for x in 4..10usize {
                let index = d.cell.pixels[y * 63 + x];
                if index == 73 {
                    continue;
                }
                let ink = d.palette[usize::from(index)];
                let brightness = i64::from(ink.r) + i64::from(ink.g) + i64::from(ink.b);
                if brightness > best {
                    (d.foreground, best) = (index, brightness);
                }
            }
        }
        if best < 0 {
            return;
        }
        d.rolling = d.owner == "shop"
            && self.native_shop_ui_job.as_ref().is_some_and(|job| job.gold_text.is_some() && !job.timeline.is_empty());
        d.art_hd = self.modern_story_portraits.is_some();
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.money = Some(d);
        }
    }

    /// Go `drawModernHDFacilityMoney`（`modern_hd_facility_money.go:157`）的圖層版：378×90 的斜面底圖縮 1/3 放在
    /// `(10, 190)`，即邏輯矩形 `(10, 190)`–`(136, 220)`。Go 用最近鄰濾鏡；外殼的圖層一律線性濾鏡，視窗縮放剛好是
    /// 3 倍時兩者逐像素相同，其他縮放比會比 Go 柔和。
    pub(crate) fn append_modern_hd_money_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let Some(d) = self.modern_hd_text.as_ref().and_then(|frame| frame.money.as_ref()) else {
            return;
        };
        layers.push(WindowLayer {
            image: self.modern_hd_text_cache.money(d),
            source: None,
            rect: rect(10, 190, 10 + 378 / 3, 190 + 90 / 3),
            band: WindowLayerBand::AboveGame,
            brightness,
        });
    }
}

impl ModernHDFacilityMoneyPanel {
    /// Match the existing HD panel contract: three one-HD-pixel bevel bands and
    /// three-by-three corners, retaining native colors and the original full bounds.
    ///
    /// Go：`modern_hd_facility_money.go:94`，`func (d *modernHDFacilityMoneyPanel) picture() *image.RGBA`
    ///
    /// 回傳 [`Picture`]（預乘 RGBA；除了數字窗口全部不透明，透明窗口的像素是 0，預乘與否相同）。
    pub(crate) fn picture(&self) -> Picture {
        const W: i64 = 378;
        const H: i64 = 90;
        let mut canvas = Picture::new_image(W, H);
        let ink = |index: usize| -> ColorRgba { self.palette[usize::from(self.cell.pixels[index])] };
        // `draw.Draw(canvas, r, image.NewUniform(c), image.Point{}, draw.Src)`：覆蓋，裁在畫布內。
        let mut fill = |r: Rectangle, c: ColorRgba| canvas.sub_image_mut(r).fill(c);
        fill(rect(0, 0, W, H), self.palette[73]);
        for band in 0..3i64 {
            let b = band as usize;
            fill(rect(3, band, 375, band + 1), ink(b * 63 + 20));
            fill(rect(375 + band, 3, 376 + band, 87), ink(4 * 63 + 60 + b));
            fill(rect(3, 87 + band, 375, 88 + band), ink((12 + b) * 63 + 20));
            fill(rect(band, 3, band + 1, 87), ink(4 * 63 + b));
        }
        let corners = [
            (Point { x: 0, y: 0 }, Point { x: 0, y: 0 }),
            (Point { x: 375, y: 0 }, Point { x: 60, y: 0 }),
            (Point { x: 0, y: 87 }, Point { x: 0, y: 12 }),
            (Point { x: 375, y: 87 }, Point { x: 60, y: 12 }),
        ];
        for (to, from) in corners {
            for y in 0..3i64 {
                for x in 0..3i64 {
                    let c = ink(((from.y + y) * 63 + from.x + x) as usize);
                    fill(rect(to.x + x, to.y + y, to.x + x + 1, to.y + y + 1), c);
                }
            }
        }
        // hole := facilityMoneyDigits.Sub(facilityMoneyRect.Min)，座標與大小各乘 6。
        let hole = rect(
            (FACILITY_MONEY_DIGITS.min.x - FACILITY_MONEY_RECT.min.x) * 6,
            (FACILITY_MONEY_DIGITS.min.y - FACILITY_MONEY_RECT.min.y) * 6,
            (FACILITY_MONEY_DIGITS.max.x - FACILITY_MONEY_RECT.min.x) * 6,
            (FACILITY_MONEY_DIGITS.max.y - FACILITY_MONEY_RECT.min.y) * 6,
        );
        fill(hole, ColorRgba::default());
        canvas
    }

    /// Go：`modern_hd_facility_money.go:151`，`func (d *modernHDFacilityMoneyPanel) currencyRun() modernHDTextRun`
    pub(crate) fn currency_run(&self) -> ModernHDTextRun {
        ModernHDTextRun {
            font: self.font.clone(),
            text: "$".into(),
            x: 18.0,
            y: 198.0,
            pixels: 20.0,
            color: self.palette[usize::from(self.foreground)],
            clip: rect(18, 198, 30, 214),
            ink_top: true,
            ..Default::default()
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_facility_money_test.rs"]
mod tests;
