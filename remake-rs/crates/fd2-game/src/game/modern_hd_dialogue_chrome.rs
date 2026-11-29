//! Go 來源：`remake/cmd/fd2/modern_hd_dialogue_chrome.go`（247 行）。
//!
//! 骨架：Go 檔的 7 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #330 第六片：`patchFor`、`goldPatchFor` 與 `drawModernHDDialogueChrome` 的圖層版（`window_layers` 的對話外框）。

use std::sync::Mutex;

use super::*;

/// This freezes FDOTHER#5's source validation and native panel colors.
/// Status/item panels keep the thin native bevel; dialogue owners explicitly
/// select the approved gold material in the same 18px border band.
///
/// Go：`modern_hd_dialogue_chrome.go:21`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDDialogueChrome {
    pub(crate) background: ColorRgba,
    /// top, right, bottom, left
    pub(crate) edges: [[ColorRgba; 3]; 4],
    /// top-left, top-right, bottom-left, bottom-right
    pub(crate) corners: [[ColorRgba; 9]; 4],
    pub(crate) gpu: Option<Arc<Picture>>,
    pub(crate) gold: Option<Arc<Picture>>,
    pub(crate) gold_gpu: BTreeMap<Point, Option<Arc<Picture>>>,
}

impl ModernHDDialogueChrome {
    pub(crate) fn thin_border(&mut self, area: Rectangle) -> Arc<Picture> {
        if let Some(border) = &self.gpu {
            return border.clone();
        }
        let border = Arc::new(self.patch_for(rect_dx(&area) * 3, rect_dy(&area) * 3));
        self.gpu = Some(border.clone());
        border
    }

    pub(crate) fn gold_border(&mut self, area: Rectangle) -> Option<Arc<Picture>> {
        self.gold_border_for_size(Point { x: 6 * rect_dx(&area), y: 6 * rect_dy(&area) })
    }

    pub(crate) fn gold_border_for_size(&mut self, size: Point) -> Option<Arc<Picture>> {
        if size.x < 36 || size.y < 36 {
            return None;
        }
        let tile = self.gold.clone()?;
        self.gold_gpu.entry(size).or_insert_with(|| Some(Arc::new(gold_border_picture(&tile, size)))).clone()
    }

    /// Go：`modern_hd_dialogue_chrome.go:140`，`func (c *modernHDDialogueChrome) patch() *image.RGBA`：310×86 面板的貼片。
    pub(crate) fn patch(&self) -> Picture {
        self.patch_for(310 * 6, 86 * 6)
    }

    /// Go：`modern_hd_dialogue_chrome.go:147`，`func (c *modernHDDialogueChrome) patchFor(width, height int) *image.RGBA`
    ///
    /// 原生細斜角外框：四條 18 像素的底色帶、三層邊線與四個 3×3 角落，內部透明（#330 第六片，`drawModernHDDialogueChrome`
    /// 的非金色分支）。
    pub(crate) fn patch_for(&self, width: i64, height: i64) -> Picture {
        let mut canvas = Picture::new_image(width, height);
        for band in [
            rect(0, 0, width, 18),
            rect(0, height - 18, width, height),
            rect(0, 18, 18, height - 18),
            rect(width - 18, 18, width, height - 18),
        ] {
            canvas.sub_image_mut(band).fill(self.background);
        }
        for band in 0..3i64 {
            let b = band as usize;
            canvas.sub_image_mut(rect(3, band, width - 3, band + 1)).fill(self.edges[0][b]);
            canvas.sub_image_mut(rect(width - 3 + band, 3, width - 2 + band, height - 3)).fill(self.edges[1][b]);
            canvas.sub_image_mut(rect(3, height - 3 + band, width - 3, height - 2 + band)).fill(self.edges[2][b]);
            canvas.sub_image_mut(rect(band, 3, band + 1, height - 3)).fill(self.edges[3][b]);
        }
        for (corner, (x, y)) in
            [(0, 0), (width - 3, 0), (0, height - 3), (width - 3, height - 3)].into_iter().enumerate()
        {
            for (i, &color) in self.corners[corner].iter().enumerate() {
                canvas.set(x + (i % 3) as i64, y + (i / 3) as i64, color);
            }
        }
        canvas
    }
}

/// 舊式與原生故事對白共用的外框準備：沒有原生介面素材就載入，再凍結外框。取欄位而不是整個 `Game`，讓繪製中仍借著
/// 對白資料的呼叫端可以使用。
///
/// Go：`modern_hd_dialogue_chrome.go:210`，`func (g *Game) prepareModernHDStoryDialogueChrome() error` 的本體
pub(crate) fn prepare_story_dialogue_chrome(
    class_ui: &mut Option<NativeClassUIAssets>,
    chrome: &mut Option<ModernHDDialogueChrome>,
) -> Result<()> {
    if class_ui.is_none() {
        *class_ui = load_native_class_ui_assets()?;
    }
    // Go 在素材為 nil 時解參考 panic；Rust 失敗即關閉。
    let assets = class_ui.as_ref().ok_or_else(|| game_err!("modern HD dialogue: source unavailable"))?;
    *chrome = freeze_modern_hd_dialogue_chrome(&assets.dialogue, &assets.palette)?;
    Ok(())
}

/// Go `goldPatchFor`（`modern_hd_dialogue_chrome.go:229`）：只有四邊 18 像素的外框帶取自 48×48 的金色素材，內部透明。
pub(crate) fn gold_border_picture(tile: &Picture, size: Point) -> Picture {
    let axis = |at: i64, size: i64| {
        if at < 18 {
            at
        } else if at >= size - 18 {
            48 - size + at
        } else {
            24
        }
    };
    let source = tile.read_pixels().as_chunks::<4>().0;
    let mut pixels = vec![[0; 4]; (size.x * size.y) as usize];
    for y in 0..size.y {
        for x in 0..size.x {
            if x < 18 || x >= size.x - 18 || y < 18 || y >= size.y - 18 {
                let from = axis(y, size.y) * 48 + axis(x, size.x);
                pixels[(y * size.x + x) as usize] = source[from as usize];
            }
        }
    }
    let mut border = Picture::new_image(size.x, size.y);
    border.write_pixels(pixels.as_flattened());
    border
}

/// 外框貼圖的快取鍵（Rust 新增）：外框的原生顏色、材質與尺寸。
#[derive(Clone, PartialEq, Eq)]
struct PanelPatchKey {
    colors: Vec<ColorRgba>,
    gold: bool,
    size: Point,
}

/// 對話外框與確認按鈕貼圖的快取（Rust 新增）。Go 的 `drawModernHDDialogueChrome`、`buttonImage` 把貼圖存在外框、按鈕的擁有者
/// 上（`gpu`、`goldGPU`、`images`）；Rust 的圖層建構是 `&self`，所以快取放在 `Game`，依內容為鍵：外框顏色與尺寸沒變就
/// 回同一個 `Arc`（外殼依位址決定要不要重傳貼圖）。
#[derive(Default)]
pub(crate) struct ModernHDPanelCache {
    patches: Mutex<Vec<(PanelPatchKey, Arc<Picture>)>>,
    buttons: Mutex<Vec<(ModernHDConfirmationImageKey, Arc<Picture>)>>,
}

impl std::fmt::Debug for ModernHDPanelCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ModernHDPanelCache")
    }
}

/// 外框、按鈕各留幾張（整備與設施同時出現的外框不到十種）。
const PANEL_CACHE_ENTRIES: usize = 24;

impl ModernHDPanelCache {
    /// `drawModernHDDialogueChrome` 的貼圖：金色材質取 `goldPatchFor`（只有外框帶），否則取原生細斜角 `patchFor`。
    pub(crate) fn patch(&self, chrome: &ModernHDDialogueChrome, gold: bool, size: Point) -> Option<Arc<Picture>> {
        if size.x < 36 || size.y < 36 {
            return None;
        }
        let mut colors = vec![chrome.background];
        colors.extend(chrome.edges.iter().flatten());
        colors.extend(chrome.corners.iter().flatten());
        let key = PanelPatchKey { colors, gold, size };
        let mut entries = self.patches.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((_, picture)) = entries.iter().find(|(k, _)| *k == key) {
            return Some(picture.clone());
        }
        let picture =
            if gold { gold_border_picture(chrome.gold.as_ref()?, size) } else { chrome.patch_for(size.x, size.y) };
        let picture = Arc::new(picture);
        if entries.len() >= PANEL_CACHE_ENTRIES {
            entries.remove(0);
        }
        entries.push((key, picture.clone()));
        Some(picture)
    }

    /// 確認按鈕貼圖：沒有就以 `make` 畫出（Go `buttonImage` 的 `c.images[key]`）。
    pub(crate) fn button(
        &self,
        key: &ModernHDConfirmationImageKey,
        make: impl FnOnce() -> Option<Picture>,
    ) -> Option<Arc<Picture>> {
        let mut entries = self.buttons.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((_, picture)) = entries.iter().find(|(k, _)| k == key) {
            return Some(picture.clone());
        }
        let picture = Arc::new(make()?);
        if entries.len() >= PANEL_CACHE_ENTRIES {
            entries.remove(0);
        }
        entries.push((key.clone(), picture.clone()));
        Some(picture)
    }
}

impl Game {
    /// Go：`modern_hd_dialogue_chrome.go:210`，`func (g *Game) prepareModernHDStoryDialogueChrome() error`
    ///
    /// 故事對白的金色外框：原生介面素材沒載入就載入，凍結後存在 `nativeDialogueChrome`（HD 介面開著的每一句對白、
    /// 舊式對白在第一次畫外框時呼叫）。
    pub(crate) fn prepare_modern_hd_story_dialogue_chrome(&mut self) -> Result<()> {
        prepare_story_dialogue_chrome(&mut self.native_class_ui, &mut self.native_dialogue_chrome)
    }

    /// Go：`modern_hd_dialogue_chrome.go:140`，`func (g *Game) appendModernHDDialogueChrome(chrome *modernHDDialogueChrome, shift int)`
    ///
    /// 金色外框的對話框面板，位置隨對話框的位移（`shift`）移動；沒有 HD 文字層什麼都不做。
    pub(crate) fn append_modern_hd_dialogue_chrome(&mut self, chrome: Option<&ModernHDDialogueChrome>, shift: i64) {
        if let (Some(chrome), Some(text)) = (chrome, self.modern_hd_text.as_mut()) {
            text.panels.push(ModernHDDialoguePanel {
                chrome: Some(chrome.clone()),
                rect: rect(5, 112 + shift, 315, 198 + shift),
                gold: true,
                ..Default::default()
            });
        }
    }

    /// Go `drawModernHDDialogueChrome`（`modern_hd_dialogue_chrome.go:155`）的圖層版：每個面板貼它與 `clip`、畫面範圍相交
    /// 的外框（金色材質只有四邊的外框帶，內部透明），有 `values` 時另貼同一子範圍的數值層。Go 以最近鄰濾鏡縮 1/3；
    /// 外殼的圖層一律線性濾鏡，面板座標是 6 的倍數時兩者相同。成功演出的 `whiteDelta` 以 CPU 位移（`ColorM.Translate`）。
    pub(crate) fn append_modern_hd_dialogue_chrome_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let Some(frame) = self.modern_hd_text.as_ref() else {
            return;
        };
        let screen = rect(0, 0, MODERN_HD_WIDTH, MODERN_HD_HEIGHT);
        for panel in &frame.panels {
            if !panel.status && self.native_player_status.is_some() {
                continue;
            }
            let mut area = rect_mul(panel.rect, 6);
            if !rect_empty(&panel.physical_rect) {
                area = panel.physical_rect;
            }
            let mut visible = rect_intersect(area, screen);
            if !rect_empty(&panel.clip) {
                visible = rect_intersect(visible, rect_mul(panel.clip, 6));
            }
            let Some(chrome) = panel.chrome.as_ref().filter(|_| !rect_empty(&visible)) else {
                continue;
            };
            let size = if panel.gold {
                Point { x: rect_dx(&area), y: rect_dy(&area) }
            } else {
                Point { x: rect_dx(&panel.rect) * 6, y: rect_dy(&panel.rect) * 6 }
            };
            let Some(texture) = self.modern_hd_panel_cache.patch(chrome, panel.gold, size) else {
                continue;
            };
            let local = rect(
                visible.min.x - area.min.x,
                visible.min.y - area.min.y,
                visible.max.x - area.min.x,
                visible.max.y - area.min.y,
            );
            let add = if panel.white_delta > 0 { panel.white_delta as f32 / 63.0 * 255.0 } else { 0.0 };
            // 範圍的四邊都是 3 的倍數時，邏輯畫格上的貼放範圍剛好等於實體範圍除以 3，圖層直接取子範圍。
            // 不是 3 的倍數時（舊式故事對白框的開收動畫，`physical_rect` 是 `round(y*3)`），取整後的貼放範圍會把
            // 圖拉伸最多一個邏輯像素；改在 1920×1200 的離屏面上以整數像素位置畫，整張離屏面當圖層，與 Go 在實體像素
            // 上貼 `visible.Min/3` 的位置一致。
            let aligned = [visible.min.x, visible.min.y, visible.max.x, visible.max.y].iter().all(|v| v % 3 == 0);
            let target = rect(visible.min.x / 3, visible.min.y / 3, visible.max.x / 3, visible.max.y / 3);
            let mut place = |image: &Arc<Picture>| {
                let part = rect_intersect(local, image.bounds());
                if part != local {
                    return;
                }
                if !aligned {
                    let draw = FacilityDraw {
                        image: image.clone(),
                        region: local,
                        origin: (visible.min.x as f64 / 3.0, visible.min.y as f64 / 3.0),
                        add,
                    };
                    let surface = self.modern_hd_layer_cache.surface(&[draw], vec![0x5ca1e], |surface| {
                        draw_linear_scaled(surface, image, local, 1.0, visible.min.x as f64, visible.min.y as f64, add)
                    });
                    layers.push(WindowLayer {
                        image: surface,
                        source: None,
                        rect: rect(0, 0, LOGICAL_W, LOGICAL_H),
                        band: WindowLayerBand::AboveGame,
                        brightness,
                    });
                    return;
                }
                let (image, source) = if add != 0.0 {
                    (self.modern_hd_layer_cache.shifted(image, local, add), None)
                } else {
                    (image.clone(), (local != image.bounds()).then_some(local))
                };
                layers.push(WindowLayer { image, source, rect: target, band: WindowLayerBand::AboveGame, brightness });
            };
            place(&texture);
            if let Some(values) = &panel.values {
                place(&values.picture);
            }
        }
    }
}

/// Go：`modern_hd_dialogue_chrome.go:30`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDDialoguePanel {
    /// 成功演出的加白量（Go `whiteDelta`；#330 第五片）。
    pub(crate) white_delta: i64,
    pub(crate) chrome: Option<ModernHDDialogueChrome>,
    /// Frozen native 320x200 coordinates, before clipping.
    pub(crate) rect: Rectangle,
    /// 移動中的原生面板只畫這個範圍（Go `clip`；#330 第五片）。
    pub(crate) clip: Rectangle,
    /// Only dialogue owners use the approved antique-gold material.
    pub(crate) gold: bool,
    /// Legacy story box geometry, snapped to HD pixels.
    pub(crate) physical_rect: Rectangle,
    /// Status/item panels remain visible while the status owner is active.
    pub(crate) status: bool,
    /// 外框內的數值層（Go `values`；整備的人數標籤與狀態面板、單位狀態面板用）。
    pub(crate) values: Option<Arc<ModernHDItemPanelValues>>,
}

/// Go：`modern_hd_dialogue_chrome.go:41`，`func freezeModernHDDialogueChrome(cells []fdother.RawCell, palette color.Palette) (*modernHDDialogueChrome, error)`
pub(crate) fn freeze_modern_hd_dialogue_chrome(
    cells: &[fdother::RawCell],
    palette: &ColorPalette,
) -> Result<Option<ModernHDDialogueChrome>> {
    if cells.len() <= 13 || palette.len() != 256 {
        return Err(game_err!("modern HD dialogue: source unavailable"));
    }
    // Go 以 map 字面值逐格檢查（順序隨機）；Rust 依格號升冪（只影響多格同時不符時回報哪一格）。
    for (i, (w, h)) in [
        (1, (3, 3)),
        (2, (3, 3)),
        (3, (3, 3)),
        (4, (3, 3)),
        (9, (16, 3)),
        (10, (3, 16)),
        (11, (3, 16)),
        (12, (16, 3)),
        (13, (16, 16)),
    ] {
        let cell = &cells[i];
        if cell.width != w || cell.height != h || cell.pixels.len() as i64 != w * h {
            return Err(game_err!("modern HD dialogue: raw cell{} shape differs", i));
        }
    }
    let bg = cells[13].pixels[0];
    if cells[13].pixels.iter().any(|&pixel| pixel != bg) {
        return Err(game_err!("modern HD dialogue: background is not uniform"));
    }
    // Go `palette[index].RGBA()`：`color.Palette` 的元素在 Rust 是 `ColorRgba`，不會是 nil；alpha 不是 255 就不是不透明。
    let rgba = |index: u8| -> Result<ColorRgba> {
        let c = palette[index as usize];
        if c.a != 255 {
            return Err(game_err!("modern HD dialogue: source color is not opaque"));
        }
        Ok(ColorRgba { r: c.r, g: c.g, b: c.b, a: 255 })
    };
    let tile = match decode_png_picture(&MODERN_HD_GOLD_DIALOGUE_TILE) {
        Some(tile) if tile.width == 48 && tile.height == 48 => tile,
        _ => return Err(game_err!("modern HD dialogue: embedded gold material invalid")),
    };
    let mut result = ModernHDDialogueChrome { gold: Some(Arc::new(tile)), ..Default::default() };
    result.background = rgba(bg)?;
    for (side, source) in [9usize, 11, 12, 10].into_iter().enumerate() {
        let cell = &cells[source];
        for band in 0..3usize {
            let index = if cell.width == 16 { cell.pixels[band * 16 + 8] } else { cell.pixels[8 * 3 + band] };
            for along in 0..16usize {
                let at = if cell.width == 3 { along * 3 + band } else { band * 16 + along };
                if cell.pixels[at] != index {
                    return Err(game_err!("modern HD dialogue: raw cell{} bevel is not uniform", source));
                }
            }
            result.edges[side][band] = rgba(index)?;
        }
    }
    for corner in 0..result.corners.len() {
        for (i, &index) in cells[corner + 1].pixels.iter().enumerate() {
            result.corners[corner][i] = rgba(index)?;
        }
    }
    Ok(Some(result))
}

/// Code-generated from the approved SVG, not original game artwork. The 18px
/// corners stay fixed; the flat center strips repeat without scaling the bevel.
///
/// Go：`modern_hd_dialogue_chrome.go:208`
///
/// Go 以 `//go:embed modern_hd_gold_dialogue.png` 嵌入 `remake/cmd/fd2/modern_hd_gold_dialogue.png`；素材放哪裡由擁有本檔的組決定（`include_bytes!` 或執行期讀檔）。
///
/// R4 D 組：Rust 容器只掛 `remake-rs`，`include_bytes!` 讀不到 `remake/cmd/fd2`，所以把這張 310 位元組、由 SVG 產生的
/// 程式素材（不是原版美術）照原樣寫成位元組常數。來源 `remake/cmd/fd2/modern_hd_gold_dialogue.png`，
/// SHA-256 `e03b4aa090221e8145d36e1541c42490546cc37197279327af81df3d0d09afb8`（單元測試核對）。
pub(crate) static MODERN_HD_GOLD_DIALOGUE_TILE: LazyLock<Vec<u8>> =
    LazyLock::new(|| MODERN_HD_GOLD_DIALOGUE_TILE_BYTES.to_vec());

/// [`MODERN_HD_GOLD_DIALOGUE_TILE`] 的位元組。
const MODERN_HD_GOLD_DIALOGUE_TILE_BYTES: [u8; 310] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00,
    0x30, 0x00, 0x00, 0x00, 0x30, 0x08, 0x06, 0x00, 0x00, 0x00, 0x57, 0x02, 0xf9, 0x87, 0x00, 0x00, 0x00, 0x09, 0x70,
    0x48, 0x59, 0x73, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x84, 0x79, 0x17, 0x73, 0x00, 0x00, 0x00,
    0xe8, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0xed, 0xda, 0x31, 0x0a, 0xc2, 0x40, 0x10, 0x85, 0xe1, 0xbd, 0x85, 0x68,
    0x2b, 0x22, 0x69, 0x44, 0xb0, 0xb1, 0xb1, 0x11, 0x8b, 0x94, 0xa2, 0x8d, 0x58, 0xa5, 0xb3, 0x15, 0xc5, 0xd6, 0x1b,
    0x58, 0x59, 0x08, 0x56, 0xf6, 0x9e, 0xc0, 0x6b, 0x78, 0x08, 0xaf, 0xb1, 0xf2, 0x84, 0x34, 0xa2, 0xb0, 0x6b, 0x76,
    0x9d, 0x9d, 0xf0, 0x02, 0x3f, 0x84, 0x40, 0xc2, 0x7c, 0x90, 0x90, 0x90, 0xc4, 0xcc, 0x26, 0x99, 0xdd, 0x15, 0x43,
    0x95, 0x61, 0x76, 0x83, 0x95, 0xdb, 0x79, 0xa1, 0x32, 0xcc, 0x4e, 0x00, 0x01, 0x31, 0x00, 0xa7, 0x7d, 0x2e, 0x7e,
    0x81, 0xbe, 0x87, 0x99, 0x9c, 0x01, 0xd8, 0xf6, 0xb8, 0x5f, 0x92, 0xa9, 0xdf, 0x6d, 0xda, 0x6f, 0x73, 0x7e, 0x04,
    0x48, 0x0f, 0x5c, 0x76, 0x3d, 0xae, 0xec, 0x7a, 0xde, 0x7b, 0xb5, 0x59, 0x0e, 0xfc, 0x01, 0x90, 0x4b, 0x36, 0x1d,
    0xb5, 0x09, 0x20, 0x80, 0x80, 0x18, 0x80, 0x58, 0x37, 0x26, 0x02, 0x7c, 0x01, 0xa1, 0x4e, 0x15, 0x51, 0x40, 0xa3,
    0xd5, 0xa9, 0x14, 0x01, 0xa1, 0x00, 0xc6, 0x73, 0x21, 0x80, 0x00, 0x02, 0x08, 0x20, 0x80, 0x00, 0x02, 0x08, 0xa8,
    0x13, 0x40, 0xfd, 0xc3, 0x9c, 0x5a, 0x40, 0x88, 0xc4, 0x00, 0xa1, 0x23, 0xc0, 0x15, 0xf0, 0xaf, 0x08, 0x20, 0x40,
    0x12, 0x80, 0x77, 0xf3, 0x38, 0x80, 0x64, 0x45, 0x9e, 0xfd, 0x0e, 0x28, 0x77, 0x4c, 0x25, 0x2f, 0x00, 0xb6, 0x49,
    0x0f, 0x5c, 0x09, 0x80, 0x0f, 0x6a, 0xd8, 0x21, 0xa5, 0x0e, 0xdb, 0xb1, 0x3b, 0x40, 0x4b, 0x04, 0x48, 0x57, 0x0f,
    0x80, 0xf6, 0xdf, 0x6d, 0x9e, 0x87, 0x50, 0x18, 0xdd, 0xd4, 0x21, 0x1e, 0x5c, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

#[cfg(test)]
#[path = "modern_hd_dialogue_chrome/modern_hd_dialogue_chrome_test.rs"]
mod modern_hd_dialogue_chrome_test;
