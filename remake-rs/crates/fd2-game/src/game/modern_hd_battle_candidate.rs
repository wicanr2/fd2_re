//! Go 來源：`remake/cmd/fd2/modern_hd_battle_candidate.go`（98 行）。
//!
//! 離線候選，不由 `Game::draw` 呼叫。READY-CANDIDATE 契約見規格 61。HD 圖像的邊界與原生 descriptor 綁定；不依墨跡
//! 裁切或重算人物位置。
//!
//! Go 的 HD 圖參數是 `image.Image`；Rust 收預乘 RGBA 的 [`Picture`]（主題集合保存的形式），輸出也是 [`Picture`]
//! （Go 是不透明底圖上的 `*image.RGBA`）。部分透明像素的 `draw.Over` 以預乘 8 位元來源計算
//! （KNOWN_DIFFERENCES `candidate-premultiplied-over`）；不透明與全透明像素逐位元相同。

use super::*;

/// Go：`modern_hd_battle_candidate.go:15`，`func composeModernHDBattleBodyCandidate(base []byte, attack, idle figani.Frame, rawSide byte, present battlepresent.NativePhysicalBodyPresent, palette color.Palette, attackHD, idleHD image.Image) (*image.RGBA, error)`
///
/// Go 的 `value == nil`（調色盤項目為空）在 Rust 不會出現。
#[allow(clippy::too_many_arguments)]
pub(crate) fn compose_modern_hd_battle_body_candidate(
    base: &[u8],
    attack: &figani::Frame,
    idle: &figani::Frame,
    raw_side: u8,
    present: &battlepresent::NativePhysicalBodyPresent,
    palette: &ColorPalette,
    attack_hd: Option<&Picture>,
    idle_hd: Option<&Picture>,
) -> Result<Picture> {
    if base.len() != 320 * 200 || palette.len() != 256 || (present.opaque_fill != -1 && present.opaque_fill != 33) {
        return Err(game_err!("modern HD battle candidate: invalid base, palette or fill"));
    }
    for frame in [attack, idle] {
        if frame.width <= 0
            || frame.height <= 0
            || frame.width > 1024
            || frame.height > 1024
            || frame.pixels.len() as i64 != frame.width * frame.height
            || frame.mask.len() != frame.pixels.len()
            || !(-32768..=32767).contains(&frame.x)
            || !(-32768..=32767).contains(&frame.y)
        {
            return Err(game_err!("modern HD battle candidate: invalid native frame"));
        }
    }
    // 原始物理演出只使用有界的 staging 位移；拒絕會溢位的候選輸入。
    if !(-32768..=32767).contains(&present.dx) || !(-32768..=32767).contains(&present.dy) {
        return Err(game_err!("modern HD battle candidate: invalid displacement"));
    }
    let attack_picture = modern_hd_battle_candidate_picture(attack, palette, attack_hd)?;
    let mut idle_picture = modern_hd_battle_candidate_picture(idle, palette, idle_hd)?;
    if present.opaque_fill == 33 {
        idle_picture = fill_with_colour(&idle_picture, palette[33]);
    }
    let mut out = modern_hd_battle_candidate_indexed(320, 200, base, None, palette);
    let mut blit = |picture: &Picture, x: i64, y: i64| draw_over(&mut out, picture, x * 6, y * 6);
    let attack_first = (raw_side == 0 && attack.raw_byte7 & 1 == 0) || (raw_side != 0 && attack.raw_byte7 & 1 != 0);
    if attack_first {
        blit(&attack_picture, attack.x, attack.y);
    }
    blit(&idle_picture, idle.x + present.dx, idle.y + present.dy);
    if !attack_first {
        blit(&attack_picture, attack.x, attack.y);
    }
    Ok(out)
}

/// Go：`modern_hd_battle_candidate.go:70`，`func modernHDBattleCandidatePicture(frame figani.Frame, palette color.Palette, hd image.Image) (image.Image, error)`
pub(crate) fn modern_hd_battle_candidate_picture(
    frame: &figani::Frame,
    palette: &ColorPalette,
    hd: Option<&Picture>,
) -> Result<Picture> {
    if let Some(hd) = hd {
        if (hd.width, hd.height) != (frame.width * 6, frame.height * 6) {
            return Err(game_err!("modern HD battle candidate: HD source disagrees with native geometry"));
        }
        return Ok(hd.clone());
    }
    Ok(modern_hd_battle_candidate_indexed(frame.width, frame.height, &frame.pixels, Some(&frame.mask), palette))
}

/// Go：`modern_hd_battle_candidate.go:80`，`func modernHDBattleCandidateIndexed(width, height int, pixels, mask []byte, palette color.Palette) *image.NRGBA`
///
/// 每個原生像素展開成 6×6；遮罩為 0 的像素留下全透明。調色盤顏色逐位元組複製（原版調色盤不透明，預乘與否相同）。
pub(crate) fn modern_hd_battle_candidate_indexed(
    width: i64,
    height: i64,
    pixels: &[u8],
    mask: Option<&[u8]>,
    palette: &ColorPalette,
) -> Picture {
    let mut out = Picture::new_image(width * 6, height * 6);
    let stride = (width * 6 * 4) as usize;
    let pix = out.pixels_mut();
    for y in 0..height as usize {
        for x in 0..width as usize {
            let i = y * width as usize + x;
            if mask.is_some_and(|mask| mask[i] == 0) {
                continue;
            }
            let c = palette[pixels[i] as usize];
            for py in 0..6 {
                let row = (y * 6 + py) * stride + x * 24;
                for px in 0..6 {
                    pix[row + px * 4..row + px * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
    }
    out
}

/// Go `draw.DrawMask(filled, bounds, &image.Uniform{C: colour}, image.Point{}, picture, image.Point{}, draw.Src)`：
/// 以 `picture` 的 alpha 當遮罩，把整張圖填成同一個顏色。遮罩全滿時是顏色本身，全透明時是全透明，其餘是
/// `顏色 × 遮罩 / 0xffff`（16 位元，再取高位元組）。
fn fill_with_colour(picture: &Picture, colour: ColorRgba) -> Picture {
    let mut out = Picture::new_image(picture.width, picture.height);
    let c16 = |v: u8| u32::from(v) * 0x101;
    for (dst, src) in out.pixels_mut().as_chunks_mut::<4>().0.iter_mut().zip(picture.read_pixels().as_chunks::<4>().0) {
        let ma = c16(src[3]);
        if ma == 0 {
            continue;
        }
        if ma == 0xffff {
            *dst = [colour.r, colour.g, colour.b, colour.a];
            continue;
        }
        let scaled = |v: u8| ((c16(v) * ma / 0xffff) >> 8) as u8;
        *dst = [scaled(colour.r), scaled(colour.g), scaled(colour.b), scaled(colour.a)];
    }
    out
}

/// Go `draw.Draw(out, picture.Bounds().Add(Pt(x, y)), picture, image.Point{}, draw.Over)`：只寫入 `out` 範圍內的部分。
fn draw_over(out: &mut Picture, picture: &Picture, x: i64, y: i64) {
    let (ow, oh) = (out.width, out.height);
    let (x0, y0) = (x.max(0), y.max(0));
    let (x1, y1) = ((x + picture.width).min(ow), (y + picture.height).min(oh));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let src = picture.read_pixels();
    let dst = out.pixels_mut();
    for dy in y0..y1 {
        for dx in x0..x1 {
            let s = (((dy - y) * picture.width + (dx - x)) * 4) as usize;
            let d = ((dy * ow + dx) * 4) as usize;
            let sa = u32::from(src[s + 3]) * 0x101;
            // `a = (m - sa) * 0x101`；來源已預乘，`dst = (dst * a / m + src) >> 8`（16 位元）。
            let a = (0xffff - sa) * 0x101;
            for k in 0..4 {
                let sv = u32::from(src[s + k]) * 0x101;
                dst[d + k] = ((u32::from(dst[d + k]) * a / 0xffff + sv) >> 8) as u8;
            }
        }
    }
}

#[cfg(test)]
#[path = "modern_hd_battle_candidate_test.rs"]
mod tests;
