//! Go 來源：`remake/cmd/fd2/modern_hd_text.go`（180 行）。
//!
//! #330 第四片：HD 文字層核心。
//!
//! # 所有權（與 Go 的對應）
//!
//! Go 的 `modernHDTextFrame` 是指標：`beginModernHDText` 把同一個框指派給 `g.modernHDText`、`g.font.hd`、
//! `g.fontNm.hd`，`Font.Draw` 與各個 `appendModernHDFacility*` 都往同一個 `runs` 追加，文字列的先後就是疊放
//! 順序。Rust 不共用可變參考，改成：
//!
//! - `Game.modern_hd_text` 擁有整個 [`ModernHDTextFrame`]（金幣面板、圖示、對話面板……）。
//! - `runs` 是 [`ModernHDRunSink`]（`Arc<Mutex<Vec>>` 的包裝）。框與每個字型的記錄器 [`ModernHDTextRecorder`] 持有
//!   同一個清單的把手，所以 `Font::draw` 與直接 `push` 的順序與 Go 完全相同；除了 `runs` 以外的欄位只有 Game 寫。
//! - 文字列的 `font` 是 [`Arc<Font>`]：開幀時為 `g.font`、`g.font_nm` 各拍一份快照（不含 `hd`、`indexed_hd`，
//!   所以沒有環），記錄與擷取的文字列共用同一份，不必每個字複製整個字型。
//! - 框的 `scene`（Go 的 `*ebiten.Image`）是畫面 [`Picture`] 的位址；`Font::draw` 比對 `dst` 的位址，同 Go 的指標相等。
//!
//! `modernHDIndexedText`（索引色畫面的文字擷取）同樣以把手共用：呈現器的回呼、`g.font.indexedHD` 與呼叫端的區域變數
//! 在 Go 是同一個指標。
//!
//! # 繪製
//!
//! Go `drawModernHDText` 在 1920×1200 的文字面上以 `modernHDTextFace` 選字級、畫每個文字列，再以線性濾鏡縮 1/3
//! 貼上。Rust 的 [`render_modern_hd_text`] 畫出同一張 1920×1200 的 [`Picture`]，外殼以 [`WindowLayer`] 縮放貼上；
//! 以文字列內容做快取鍵，沒變就回同一個 `Arc`（外殼依 `Arc::ptr_eq` 決定要不要重傳貼圖）。

use std::collections::HashMap;
use std::sync::Mutex;

use super::*;

/// Text uses the same logical coordinates as the game, with a separate raster
/// surface at the selected HD resolution. Game state and line wrapping stay
/// independent of display resolution.
///
/// Go：`modern_hd_text.go:16`
///
/// 簽名改寫：`font` 是 `Arc<Font>` 快照（見模組文件）；`layoutSize`、`layoutOffset` 是 `image.Point`。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDTextRun {
    pub(crate) font: Option<Arc<Font>>,
    pub(crate) text: String,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) pixels: f64,
    pub(crate) color: ColorRgba,
    pub(crate) clip: Rectangle,
    pub(crate) ink_top: bool,
    pub(crate) user_scaled: bool,
    pub(crate) layout_size: Point,
    pub(crate) layout_offset: Point,
}

impl ModernHDTextRun {
    /// Go：`modern_hd_text.go:27`，`func (run modernHDTextRun) freezeLayout() modernHDTextRun`
    ///
    /// Go 以值接收者回傳修改後的複本；Rust 取走自己再回傳。
    pub(crate) fn freeze_layout(mut self) -> ModernHDTextRun {
        if self.layout_size == Point::default() && !rect_empty(&self.clip) {
            self.layout_size = Point { x: rect_dx(&self.clip), y: rect_dy(&self.clip) };
            self.layout_offset =
                Point { x: self.clip.min.x - self.x.round() as i64, y: self.clip.min.y - self.y.round() as i64 };
        }
        self
    }
}

/// 一份可在多個擁有者之間共用的文字列清單（Go 的 `modernHDTextFrame.runs` 因框是指標而共用）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDRunSink(Arc<Mutex<Vec<ModernHDTextRun>>>);

impl ModernHDRunSink {
    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<ModernHDTextRun>> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(crate) fn push(&self, run: ModernHDTextRun) {
        self.lock().push(run);
    }

    pub(crate) fn extend(&self, runs: impl IntoIterator<Item = ModernHDTextRun>) {
        self.lock().extend(runs);
    }

    /// Go `frame.runs = nil`。
    pub(crate) fn clear(&self) {
        self.lock().clear();
    }

    pub(crate) fn len(&self) -> usize {
        self.lock().len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }

    /// 目前清單的複本（Go 讀 `frame.runs` 後 `append` 到新切片）。
    pub(crate) fn to_vec(&self) -> Vec<ModernHDTextRun> {
        self.lock().clone()
    }

    /// Go `frame.runs = runs`。
    pub(crate) fn replace(&self, runs: Vec<ModernHDTextRun>) {
        *self.lock() = runs;
    }

    pub(crate) fn retain(&self, keep: impl FnMut(&ModernHDTextRun) -> bool) {
        self.lock().retain(keep);
    }

    /// 兩個把手是不是同一份清單（Go 比框指標）。
    pub(crate) fn same(&self, other: &ModernHDRunSink) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// `Font.hd`：Go `f.hd *modernHDTextFrame` 在 `Font.Draw` 用到的部分。`Font::draw` 只讀 `scene`、只寫 `runs`，
/// 所以記錄器只帶這兩樣加上文字列要記的字型快照。
///
/// Go：`font.go:37`（`hd *modernHDTextFrame`）
#[derive(Debug, Clone)]
pub(crate) struct ModernHDTextRecorder {
    /// 畫面 [`Picture`] 的位址（Go `frame.scene`）。
    pub(crate) scene: usize,
    pub(crate) runs: ModernHDRunSink,
    /// 這個字型在開幀時的快照（Go 的 `font: f` 指標）。
    pub(crate) font: Arc<Font>,
}

/// Go：`modern_hd_text.go:66`
///
/// 簽名改寫：`scene` 是畫面 `Picture` 的位址（0 表示沒有畫面，不會與任何 `dst` 相等）；`runs` 是共用把手；
/// `font` 是 Rust 新增的 `g.font` 快照，給 `appendModernHDFacilityMoney` 的 `font: g.font` 與其他自己建立文字列的
/// 呼叫端用，不必每次複製整個字型。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDTextFrame {
    pub(crate) money: Option<ModernHDFacilityMoneyPanel>,
    pub(crate) service_icons: Vec<ModernHDServiceIconPlacement>,
    pub(crate) scene: usize,
    pub(crate) runs: ModernHDRunSink,
    pub(crate) panels: Vec<ModernHDDialoguePanel>,
    pub(crate) choices: Vec<ModernHDConfirmationPlacement>,
    pub(crate) font: Option<Arc<Font>>,
}

/// `modernHDIndexedText` 的內容。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDIndexedInner {
    pub(crate) runs: Vec<ModernHDTextRun>,
    pub(crate) palette: ColorPalette,
    /// Go `writes *[]modernHDGlyphWrite`：非 `None` 時，每次原生字模寫入都記一筆（`modernHDFacilityFont`）。
    pub(crate) writes: Option<Vec<ModernHDGlyphWrite>>,
}

/// Go：`modern_hd_text.go:75`
///
/// 簽名改寫：把手（`Arc<Mutex<..>>`）；複製把手等於複製 Go 的指標。`.lock()` 取內容。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDIndexedText(Arc<Mutex<ModernHDIndexedInner>>);

impl ModernHDIndexedText {
    /// Go `&modernHDIndexedText{palette: palette}`。
    pub(crate) fn new(palette: ColorPalette) -> ModernHDIndexedText {
        ModernHDIndexedText(Arc::new(Mutex::new(ModernHDIndexedInner { palette, ..Default::default() })))
    }

    pub(crate) fn lock(&self) -> std::sync::MutexGuard<'_, ModernHDIndexedInner> {
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// 兩個把手是不是同一個擷取（Go 比指標）。
    pub(crate) fn same(&self, other: &ModernHDIndexedText) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

/// Go：`modern_hd_text.go:81`，`func modernHDNativeTextColor(palette color.Palette, index byte) color.RGBA`
pub(crate) fn modern_hd_native_text_color(palette: &ColorPalette, index: u8) -> ColorRgba {
    match index {
        0xcd => ColorRgba { r: 240, g: 244, b: 255, a: 255 },
        0x4c => ColorRgba { r: 20, g: 30, b: 60, a: 255 },
        _ => native_palette_color(palette, index, ColorRgba { r: 240, g: 244, b: 255, a: 255 }),
    }
}

/// Go `*ebiten.Image` 的指標相等在 Rust 的對應：畫面 `Picture` 的位址。
pub(crate) fn picture_scene_id(screen: &Picture) -> usize {
    screen as *const Picture as usize
}

/// Go `image.Rectangle.In`：`r` 的每個點都在 `s` 內；空的 `r` 恆為真。
pub(crate) fn rect_in(r: Rectangle, s: Rectangle) -> bool {
    if rect_empty(&r) {
        return true;
    }
    s.min.x <= r.min.x && r.max.x <= s.max.x && s.min.y <= r.min.y && r.max.y <= s.max.y
}

pub(crate) fn rect_add(r: Rectangle, p: Point) -> Rectangle {
    Rectangle { min: Point { x: r.min.x + p.x, y: r.min.y + p.y }, max: Point { x: r.max.x + p.x, y: r.max.y + p.y } }
}

/// Go：`modern_hd_text.go:33`，`func modernHDTextFace(f *Font, run modernHDTextRun, scale float64) (font.Face, float64)`
///
/// 回傳 `(face, baseline)`；Go 的 `nil, 0` 對應 `None`。`scale` 是 `g.fontScale`。
pub(crate) fn modern_hd_text_face(f: &mut Font, run: &ModernHDTextRun, scale: f64) -> Option<(Arc<FontFace>, f64)> {
    const FACTOR: f64 = (MODERN_HD_WIDTH / LOGICAL_W) as f64;
    let base = (run.pixels * FACTOR).round() as i64;
    let mut size = base;
    if !run.user_scaled {
        size = (base as f64 * normalize_font_scale(scale)).round() as i64;
    }
    let run = run.clone().freeze_layout();
    let mut layout = Rectangle::default();
    if run.layout_size != Point::default() {
        let at = Point { x: run.x.round() as i64 + run.layout_offset.x, y: run.y.round() as i64 + run.layout_offset.y };
        layout = rect(at.x * 3, at.y * 3, (at.x + run.layout_size.x) * 3, (at.y + run.layout_size.y) * 3);
    }
    loop {
        let (face, asc) = f.face_for(size);
        let face = face?;
        let measure = f.measure.0.clone().expect("modernHDTextFace：face_for 成功時已注入 TextMeasure");
        let bounds = measure.bound_string(&face, &run.text);
        let mut baseline = (run.y * FACTOR).round() + asc;
        if run.ink_top {
            baseline = (run.y * FACTOR).round() - bounds.min.y as f64;
        }
        let at = Point { x: (run.x * FACTOR).round() as i64, y: baseline as i64 };
        if run.user_scaled || size <= base || rect_empty(&layout) || rect_in(rect_add(bounds, at), layout) {
            return Some((face, baseline));
        }
        size -= 1;
    }
}

/// 文字面的快取鍵：每個文字列的內容（不含字型快照的位址，每幀都重拍）。
#[derive(Clone, PartialEq)]
struct RunKey {
    font: FontKey,
    text: String,
    bits: [u64; 3],
    color: ColorRgba,
    clip: Rectangle,
    flags: [bool; 2],
    layout: [Point; 2],
}

/// 字型的身分：同一份字型資料、同一個基準尺寸與字級倍率（快照每幀重拍，位址不能當鍵）。
#[derive(Clone, PartialEq, Eq)]
struct FontKey {
    sf: usize,
    index: u32,
    base: u64,
    user_scale: u64,
    /// 有沒有該語系的區域字型（它的字型資料位址）。
    regional: usize,
}

fn font_key(font: &Font, locale: &str) -> FontKey {
    let sf_of = |f: &Font| f.sf.as_ref().map_or(0, |sf| Arc::as_ptr(sf) as usize);
    FontKey {
        sf: sf_of(font),
        index: font.sf.as_ref().map_or(0, |sf| sf.index),
        base: font.base.to_bits(),
        user_scale: font.user_scale.to_bits(),
        regional: font.hd_fonts.get(locale).map_or(0, sf_of),
    }
}

fn run_key(run: &ModernHDTextRun, locale: &str) -> RunKey {
    RunKey {
        font: run.font.as_deref().map(|f| font_key(f, locale)).unwrap_or(FontKey {
            sf: 0,
            index: 0,
            base: 0,
            user_scale: 0,
            regional: 0,
        }),
        text: run.text.clone(),
        bits: [run.x.to_bits(), run.y.to_bits(), run.pixels.to_bits()],
        color: run.color,
        clip: run.clip,
        flags: [run.ink_top, run.user_scaled],
        layout: [run.layout_size, run.layout_offset],
    }
}

/// 文字面與金幣面板的快取（`window_layers` 只有 `&Game`，所以用 `Mutex`）。
#[derive(Default)]
pub(crate) struct ModernHDTextCache {
    surface: Mutex<Option<(Vec<RunKey>, String, u64, Arc<Picture>)>>,
    money: Mutex<Option<(Vec<ColorRgba>, Vec<u8>, Arc<Picture>)>>,
}

impl std::fmt::Debug for ModernHDTextCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ModernHDTextCache")
    }
}

impl ModernHDTextCache {
    /// 文字面：文字列、語系與字級倍率都沒變就回同一個 `Arc`。
    pub(crate) fn surface(&self, runs: &[ModernHDTextRun], locale: &str, font_scale: f64) -> Arc<Picture> {
        let keys: Vec<RunKey> = runs.iter().map(|run| run_key(run, locale)).collect();
        let scale = font_scale.to_bits();
        let mut slot = self.surface.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((k, l, s, image)) = slot.as_ref()
            && *k == keys
            && l == locale
            && *s == scale
        {
            return image.clone();
        }
        let image = Arc::new(render_modern_hd_text(runs, locale, font_scale));
        *slot = Some((keys, locale.to_string(), scale, image.clone()));
        image
    }

    /// 金幣面板底圖：調色盤與來源格都沒變就回同一個 `Arc`。Go 的 `moneyChrome` 只比調色盤；Rust 的鍵多比來源格像素
    /// （商店與教會的格可以不同，只比調色盤會留下前一個擁有者的圖）。
    pub(crate) fn money(&self, panel: &ModernHDFacilityMoneyPanel) -> Arc<Picture> {
        let mut slot = self.money.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some((palette, pixels, image)) = slot.as_ref()
            && *palette == panel.palette
            && *pixels == panel.cell.pixels
        {
            return image.clone();
        }
        let image = Arc::new(panel.picture());
        *slot = Some((panel.palette.clone(), panel.cell.pixels.clone(), image.clone()));
        image
    }
}

/// Go `drawModernHDText` 的繪製部分（`modern_hd_text.go:112`..`:151`）：把文字列畫進 1920×1200 的文字面。
///
/// 每個文字列：先取該語系的區域字型（`run.font.hdFonts[localeID]`，沒有就用原字型）、以 [`modern_hd_text_face`] 選字級
/// 與基線、依 `clip`（乘 3 後與文字面相交）裁切、在 `round(x*3)` 處以文字列顏色畫字。
pub(crate) fn render_modern_hd_text(runs: &[ModernHDTextRun], locale: &str, font_scale: f64) -> Picture {
    const FACTOR: f64 = (MODERN_HD_WIDTH / LOGICAL_W) as f64;
    let mut surface = Picture::new_image(MODERN_HD_WIDTH, MODERN_HD_HEIGHT);
    // 同一份字型快照的文字列共用一份可寫的字型（面快取在 `Font`）；以快照位址分組，只在這次繪製內有效。
    let mut fonts: HashMap<usize, Font> = HashMap::new();
    for run in runs {
        let source = run.font.as_ref().expect("drawModernHDText：文字列沒有字型");
        let render_font =
            fonts.entry(Arc::as_ptr(source) as usize).or_insert_with(|| match source.hd_fonts.get(locale) {
                Some(regional) => regional.clone(),
                None => (**source).clone(),
            });
        let Some((face, baseline)) = modern_hd_text_face(render_font, run, font_scale) else {
            continue;
        };
        let measure = render_font.measure.0.clone().expect("drawModernHDText：face_for 成功時已注入 TextMeasure");
        let mut clip = surface.bounds();
        if !rect_empty(&run.clip) {
            let r = rect_intersect(
                rect(
                    (run.clip.min.x as f64 * FACTOR) as i64,
                    (run.clip.min.y as f64 * FACTOR) as i64,
                    (run.clip.max.x as f64 * FACTOR) as i64,
                    (run.clip.max.y as f64 * FACTOR) as i64,
                ),
                surface.bounds(),
            );
            if rect_empty(&r) {
                continue;
            }
            clip = r;
        }
        let mut op = DrawImageOptions::default();
        op.geo_m.translate((run.x * FACTOR).round(), baseline);
        op.color_scale.scale_with_color(run.color);
        measure.draw_text_clipped(&face, &mut surface, clip, &run.text, &op);
    }
    surface
}

impl Game {
    /// Go：`modern_hd_text.go:92`，`func (g *Game) beginModernHDText(screen *ebiten.Image) func()`
    ///
    /// 忠實模式（HD 介面關閉）只清掉 `modernHDText` 並回傳空的收尾；HD 介面開著而且有字型時建立文字框，並把
    /// `g.font`、`g.font_nm` 的記錄器指向它，收尾解開兩個字型的記錄器。Go 的 `screen` 是 `*ebiten.Image`，這裡以
    /// `Picture` 的位址識別（見模組文件）。
    pub(crate) fn begin_modern_hd_text(&mut self, screen: &Picture) -> Option<Box<dyn FnMut(&mut Game) + Send>> {
        self.begin_modern_hd_text_scene(picture_scene_id(screen))
    }

    /// 沒有畫面的呈現回報（`acknowledge_present`）：框存在，但沒有任何 `dst` 與它相等，字型的 `draw` 不會記錄。
    pub(crate) fn begin_modern_hd_text_scene(&mut self, scene: usize) -> Option<Box<dyn FnMut(&mut Game) + Send>> {
        self.modern_hd_text = None;
        if !self.modern_hd_interface_enabled() || self.font.is_none() {
            return Some(Box::new(|_: &mut Game| {}));
        }
        let runs = ModernHDRunSink::default();
        // 每個字型各拍一份快照：框的 `font`（`g.font`）與字型記錄器共用同一份。
        let snapshots = [self.font.as_ref(), self.font_nm.as_ref()].map(|f| f.map(|f| Arc::new(f.snapshot())));
        self.modern_hd_text =
            Some(ModernHDTextFrame { scene, runs: runs.clone(), font: snapshots[0].clone(), ..Default::default() });
        for (f, snapshot) in [self.font.as_mut(), self.font_nm.as_mut()].into_iter().zip(snapshots) {
            if let (Some(f), Some(font)) = (f, snapshot) {
                f.hd = Some(ModernHDTextRecorder { scene, runs: runs.clone(), font });
            }
        }
        Some(Box::new(|g: &mut Game| g.unbind_modern_hd_text()))
    }

    /// `beginModernHDText` 回傳的收尾：兩個字型不再記錄。
    pub(crate) fn unbind_modern_hd_text(&mut self) {
        for f in [self.font.as_mut(), self.font_nm.as_mut()].into_iter().flatten() {
            f.hd = None;
        }
    }

    /// Go：`modern_hd_text.go:158`，`func (g *Game) clearModernHDText()`
    pub(crate) fn clear_modern_hd_text(&mut self) {
        if let Some(frame) = &self.modern_hd_text {
            frame.runs.clear();
        }
    }

    /// Rust 新增：框裡自己建立文字列的呼叫端用的 `g.font`（Go 的 `font: g.font`）。沒有框時現拍一份。
    pub(crate) fn modern_hd_run_font(&self) -> Option<Arc<Font>> {
        self.modern_hd_text
            .as_ref()
            .and_then(|frame| frame.font.clone())
            .or_else(|| self.font.as_ref().map(|f| Arc::new(f.snapshot())))
    }

    /// Go：`modern_hd_text.go:166`，`func (g *Game) modernHDShopText() bool`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn modern_hd_shop_text(&self) -> bool {
        self.font.as_ref().is_some_and(|f| f.indexed_hd.is_some())
    }

    /// Go：`modern_hd_text.go:170`，`func (g *Game) clearModernHDShopText()`
    pub(crate) fn clear_modern_hd_shop_text(&mut self) {
        if self.modern_hd_shop_text() {
            let capture = self.font.as_ref().unwrap().indexed_hd.as_ref().unwrap();
            capture.lock().runs.retain(|run| run.y < 220.0);
        }
    }

    /// Go `drawModernHDText`（`modern_hd_text.go:112`）的圖層版：金幣面板的 `$` 併進文字列（`:123`），畫成 1920×1200 的
    /// 文字面，整個 640×400 一張。沒有文字列時不出圖層。
    pub(crate) fn append_modern_hd_text_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let Some(frame) = self.modern_hd_text.as_ref() else {
            return;
        };
        let mut runs = frame.runs.to_vec();
        if let Some(money) = &frame.money {
            runs.push(money.currency_run());
        }
        if runs.is_empty() {
            return;
        }
        let image = self.modern_hd_text_cache.surface(&runs, &self.locale_id, self.font_scale);
        layers.push(WindowLayer {
            image,
            source: None,
            rect: rect(0, 0, LOGICAL_W, LOGICAL_H),
            band: WindowLayerBand::AboveGame,
            brightness,
        });
    }
}

#[cfg(test)]
#[path = "modern_hd_text_test.rs"]
mod tests;
