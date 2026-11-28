//! Ebiten v2.6.6 `ebitenutil.DebugPrint`／`DebugPrintAt`（`ebitenutil/debugprint.go`）：以 Ebiten 內嵌的 6×16 除錯字圖
//! `text.png` 畫 U+0000..U+00FF 的字元。Go 版在畫不出原生演出、F3 除錯與 `FD2_UNIT_LABELS` 時呼叫它；字圖原樣收錄在
//! `crates/fd2-game/third_party/ebiten-v2.6.6-ebitenutil-text.png`（SHA-256
//! `b88c6afcc98cf3a58fbb7cc938f4d0d0ff353ef54b2d42980a71f41e5d60868a`），授權全文
//! `third_party/ebiten-v2.6.6-LICENSE`。性質同 `go_ebiten_keys.rs`：Ebiten 函式庫的資料，不是 Go 標準函式庫。
//!
//! Copyright 2014 Hajime Hoshi
//!
//! Licensed under the Apache License, Version 2.0 (the "License");
//! you may not use this file except in compliance with the License.
//! You may obtain a copy of the License at
//!
//!     http://www.apache.org/licenses/LICENSE-2.0
//!
//! Unless required by applicable law or agreed to in writing, software
//! distributed under the License is distributed on an "AS IS" BASIS,
//! WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//! See the License for the specific language governing permissions and
//! limitations under the License.

use super::*;

static DEBUG_PRINT_TEXT_IMAGE: std::sync::LazyLock<Picture> = std::sync::LazyLock::new(|| {
    decode_png_picture(include_bytes!("../../third_party/ebiten-v2.6.6-ebitenutil-text.png"))
        .expect("Ebiten 內嵌除錯字圖解不出來")
});

/// Go：`ebitenutil/debugprint.go:46`，`func DebugPrint(image *ebiten.Image, str string)`
pub(crate) fn debug_print(screen: &mut Picture, s: &str) {
    debug_print_at(screen, s, 0, 0);
}

/// Go：`ebitenutil/debugprint.go:53`，`func DebugPrintAt(image *ebiten.Image, str string, x, y int)`
pub(crate) fn debug_print_at(screen: &mut Picture, s: &str, ox: i64, oy: i64) {
    const CW: i64 = 6;
    const CH: i64 = 16;
    let text = &*DEBUG_PRINT_TEXT_IMAGE;
    let b = text.bounds();
    let n = (b.max.x - b.min.x) / CW;
    let (mut x, mut y) = (0, 0);
    for c in s.chars() {
        if c == '\n' {
            (x, y) = (0, y + CH);
            continue;
        }
        let code = c as i64;
        let (sx, sy) = ((code % n) * CW, (code / n) * CH);
        let mut op = DrawImageOptions::default();
        op.geo_m.translate(x as f64, y as f64);
        op.geo_m.translate((ox + 1) as f64, oy as f64);
        screen.draw_sub_image(text.sub_image(rect(sx, sy, sx + CW, sy + CH)), &op);
        x += CW;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 字圖照 Ebiten 的 32 欄 × 8 列排；'A'（0x41）的格子有白色前景與半透明黑陰影，0x100 以上沒有字。
    #[test]
    fn debug_print_draws_latin1_glyphs_from_the_embedded_sheet() {
        let b = DEBUG_PRINT_TEXT_IMAGE.bounds();
        assert_eq!((b.max.x - b.min.x, b.max.y - b.min.y), (192, 128));
        let mut screen = Picture::new_image(40, 20);
        debug_print_at(&mut screen, "A", 3, 2);
        let pix = screen.read_pixels();
        assert!(pix.chunks(4).any(|p| p == [0xff, 0xff, 0xff, 0xff]), "white foreground missing");
        assert!(pix.chunks(4).any(|p| p[3] != 0 && p[3] != 0xff), "translucent shadow missing");
        let mut blank = Picture::new_image(40, 20);
        debug_print_at(&mut blank, "\u{4e00}", 0, 0);
        assert!(blank.read_pixels().iter().all(|&v| v == 0), "rune outside the sheet must draw nothing");
    }
}
