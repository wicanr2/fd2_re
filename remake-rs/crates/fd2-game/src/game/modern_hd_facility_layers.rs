//! Rust 新增（沒有對應的 Go 檔）：設施場景圖層的 CPU 預先合成。
//!
//! 外殼（`fd2-app/src/shell.rs` 的 `place_window_layers`）只做「取圖內矩形、線性濾鏡貼到 640×400 邏輯矩形、
//! 乘亮度」。Go `drawModernFacilityLayers`（`modern_hd_facility_scene.go:171`）另外用了兩樣外殼沒有的東西：
//!
//! - `ColorM.Translate(d, d, d, 0)`：成功演出的加白（`whiteDelta`，`:185..:188`，補丁在
//!   `modern_hd_facility_success.go:322..:325`）與離城轉場的變暗（`modernTownDepartureTransform.darken`，
//!   `modern_hd_town_transition.go:27`）。
//! - 離城轉場的縮放（`drawModernFacilityScene`，`:149..:168`）：先在 1920×1200 的離屏面上以
//!   `zoom.Scale(3, 3)` 的幾何畫三個圖層，再以 `Scale(1/3)` 縮回。
//!
//! 這裡把每一次 Go `DrawImage` 記成一個 [`FacilityDraw`]，沒有色彩位移時直接交給外殼；有色彩位移時以 CPU 合成
//! 新的 [`Picture`]，離城轉場則以 CPU 畫成 1920×1200 的離屏面。合成結果依來源影像與參數快取，來源與參數沒變就不
//! 重算。
//!
//! 精度：色彩位移在預乘空間之外做（先還原直通色、加位移、夾到 0..255、再預乘），離屏面的縮放是雙線性取樣。
//! 這是對 Ebiten GPU 濾鏡的 CPU 重現，不保證與 GPU 逐位元組相同；外殼最後的 1920→邏輯座標縮放仍走 GPU 線性濾鏡，
//! 與 Go 相同。

use std::sync::Mutex;

use super::*;

/// 一次 Go `DrawImage`：取 `image` 的 `region`，`Scale(1/3)` 後 `Translate(origin)`，加上色彩位移 `add`。
#[derive(Debug, Clone)]
pub(crate) struct FacilityDraw {
    pub(crate) image: Arc<Picture>,
    /// 取圖內的像素範圍（Go `SubImage`）。
    pub(crate) region: Rectangle,
    /// 640×400 邏輯座標的左上角（Go `GeoM.Translate`；游標的 `visible.Min/3` 可能不是整數）。
    pub(crate) origin: (f64, f64),
    /// `ColorM.Translate` 加到 R、G、B 的量，單位是 0..255 的色階（Go 的 `d` 乘 255；負值是變暗）。
    pub(crate) add: f32,
}

#[derive(Clone, PartialEq, Eq)]
struct CacheKey {
    /// 來源影像的位址。條目同時持有來源的 `Arc`，位址不會被別的影像重用。
    sources: Vec<usize>,
    params: Vec<i64>,
}

#[derive(Default)]
struct CacheEntry {
    key: Option<CacheKey>,
    _keep: Vec<Arc<Picture>>,
    result: Arc<Picture>,
}

/// 合成結果的快取。`window_layers` 只有 `&Game`，所以用 `Mutex`。
///
/// 兩份清單：大張的合成面（離城離屏面、加白的場景）放 `surfaces`，數量少；整備名冊每位成員一張的小圖（變暗的 HD
/// 人物）放 `small`，容量要容納一整份名冊（30 位），不能和大張的互相擠掉。
#[derive(Default)]
pub(crate) struct FacilityLayerCache {
    surfaces: Mutex<Vec<CacheEntry>>,
    small: Mutex<Vec<CacheEntry>>,
}

impl std::fmt::Debug for FacilityLayerCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("FacilityLayerCache")
    }
}

const CACHE_ENTRIES: usize = 6;
/// 整備名冊最多 30 位，每位至多一張變暗的人物圖。
const SMALL_CACHE_ENTRIES: usize = 64;

impl FacilityLayerCache {
    fn get_or_make(&self, sources: &[&Arc<Picture>], params: Vec<i64>, make: impl FnOnce() -> Picture) -> Arc<Picture> {
        self.get_or_make_in(&self.surfaces, CACHE_ENTRIES, sources, params, make)
    }

    fn get_or_make_in(
        &self,
        list: &Mutex<Vec<CacheEntry>>,
        capacity: usize,
        sources: &[&Arc<Picture>],
        params: Vec<i64>,
        make: impl FnOnce() -> Picture,
    ) -> Arc<Picture> {
        let key = CacheKey { sources: sources.iter().map(|image| Arc::as_ptr(image) as usize).collect(), params };
        let mut entries = list.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(entry) = entries.iter().find(|entry| entry.key.as_ref() == Some(&key)) {
            return entry.result.clone();
        }
        let result = Arc::new(make());
        if entries.len() >= capacity {
            entries.remove(0);
        }
        entries.push(CacheEntry {
            key: Some(key),
            _keep: sources.iter().map(|image| (*image).clone()).collect(),
            result: result.clone(),
        });
        result
    }

    /// `region` 取出後逐像素加色彩位移 `add`。
    pub(crate) fn shifted(&self, image: &Arc<Picture>, region: Rectangle, add: f32) -> Arc<Picture> {
        let params = vec![region.min.x, region.min.y, region.max.x, region.max.y, i64::from(add.to_bits())];
        self.get_or_make(&[image], params, || {
            let (w, h) = (region.max.x - region.min.x, region.max.y - region.min.y);
            let mut out = crop_picture(image, region.min.x, region.min.y, w, h);
            for px in out.pix.as_chunks_mut::<4>().0 {
                *px = shift_pixel(*px, add);
            }
            out
        })
    }

    /// 整備名冊沒出戰成員的變暗：Go `ColorScale.Scale(r, g, b, 1)` 把（預乘的）RGB 各乘一個係數，alpha 不動。
    pub(crate) fn tinted(&self, image: &Arc<Picture>, scale: [f32; 3]) -> Arc<Picture> {
        let params = scale.iter().map(|v| i64::from(v.to_bits())).collect();
        self.get_or_make_in(&self.small, SMALL_CACHE_ENTRIES, &[image], params, || {
            let mut out = (**image).clone();
            for px in out.pix.as_chunks_mut::<4>().0 {
                for (channel, factor) in px.iter_mut().zip(scale) {
                    *channel = (f32::from(*channel) * factor).round().clamp(0.0, 255.0) as u8;
                }
            }
            out
        })
    }

    /// 離城轉場的 1920×1200 離屏面。`draws` 與 `params` 決定快取鍵；沒命中時以 `render` 畫出新的離屏面。
    pub(crate) fn surface(
        &self,
        draws: &[FacilityDraw],
        params: Vec<i64>,
        render: impl FnOnce(&mut Picture),
    ) -> Arc<Picture> {
        let sources: Vec<&Arc<Picture>> = draws.iter().map(|draw| &draw.image).collect();
        let mut key = params;
        for draw in draws {
            key.extend([
                draw.region.min.x,
                draw.region.min.y,
                draw.region.max.x,
                draw.region.max.y,
                draw.origin.0.to_bits() as i64,
                draw.origin.1.to_bits() as i64,
                i64::from(draw.add.to_bits()),
            ]);
        }
        self.get_or_make(&sources, key, || {
            let mut surface = Picture::new_image(MODERN_HD_WIDTH, MODERN_HD_HEIGHT);
            render(&mut surface);
            surface
        })
    }
}

/// `ColorM.Translate(d, d, d, 0)`：Ebiten 的 `ColorM` 作用在直通色上，結果夾在 0..1 後再預乘。
pub(crate) fn shift_pixel(p: [u8; 4], add: f32) -> [u8; 4] {
    let a = p[3];
    if a == 0 || add == 0.0 {
        return p;
    }
    let shift = |c: u8| -> u8 {
        let straight = if a == 255 { f32::from(c) } else { f32::from(c) * 255.0 / f32::from(a) };
        let moved = (straight + add).clamp(0.0, 255.0);
        if a == 255 { moved.round() as u8 } else { (moved * f32::from(a) / 255.0).round() as u8 }
    };
    [shift(p[0]), shift(p[1]), shift(p[2]), a]
}

/// 雙線性取樣 `src` 的 `region`（超出範圍夾到邊緣），畫到 `surface`：`region` 內的像素 `p` 落在
/// `scale * p + (tx, ty)`，目的像素中心在這個矩形內才覆蓋，source-over 混合。對應 Go 對離屏面的
/// `DrawImage(..., FilterLinear)`。
pub(crate) fn draw_linear_scaled(
    surface: &mut Picture,
    src: &Picture,
    region: Rectangle,
    scale: f64,
    tx: f64,
    ty: f64,
    add: f32,
) {
    let (w, h) = (region.max.x - region.min.x, region.max.y - region.min.y);
    if w <= 0 || h <= 0 || scale <= 0.0 {
        return;
    }
    let x0 = (tx.floor() as i64).max(0);
    let y0 = (ty.floor() as i64).max(0);
    let x1 = ((tx + w as f64 * scale).ceil() as i64).min(surface.width);
    let y1 = ((ty + h as f64 * scale).ceil() as i64).min(surface.height);
    let at = |x: i64, y: i64| -> [f32; 4] {
        let i = (((region.min.y + y) * src.width + region.min.x + x) * 4) as usize;
        [f32::from(src.pix[i]), f32::from(src.pix[i + 1]), f32::from(src.pix[i + 2]), f32::from(src.pix[i + 3])]
    };
    for y in y0..y1 {
        let v = (y as f64 + 0.5 - ty) / scale;
        if !(0.0..h as f64).contains(&v) {
            continue;
        }
        let fy = v - 0.5;
        let (ya, wy) = (fy.floor(), (fy - fy.floor()) as f32);
        let (ya, yb) = ((ya as i64).clamp(0, h - 1), (ya as i64 + 1).clamp(0, h - 1));
        for x in x0..x1 {
            let u = (x as f64 + 0.5 - tx) / scale;
            if !(0.0..w as f64).contains(&u) {
                continue;
            }
            let fx = u - 0.5;
            let (xa, wx) = (fx.floor(), (fx - fx.floor()) as f32);
            let (xa, xb) = ((xa as i64).clamp(0, w - 1), (xa as i64 + 1).clamp(0, w - 1));
            let (p00, p10, p01, p11) = (at(xa, ya), at(xb, ya), at(xa, yb), at(xb, yb));
            let mut px = [0u8; 4];
            for c in 0..4 {
                let top = p00[c] + (p10[c] - p00[c]) * wx;
                let bottom = p01[c] + (p11[c] - p01[c]) * wx;
                px[c] = (top + (bottom - top) * wy).round().clamp(0.0, 255.0) as u8;
            }
            let src_px = shift_pixel(px, add);
            let i = ((y * surface.width + x) * 4) as usize;
            let dst = &mut surface.pix[i..i + 4];
            let keep = 255 - u32::from(src_px[3]);
            for c in 0..4 {
                dst[c] = (u32::from(src_px[c]) + mul255(u32::from(dst[c]) * keep)).min(255) as u8;
            }
        }
    }
}
