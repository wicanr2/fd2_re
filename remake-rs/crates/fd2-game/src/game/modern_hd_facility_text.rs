//! Go 來源：`remake/cmd/fd2/modern_hd_facility_text.go`（147 行）。
//!
//! #330 第四片：設施（酒店、教會、商店、整備、城鎮）的 HD 文字擷取。原生合成器逐字模寫入畫格時，呈現器
//! （`fdtxt::Font::with_native_presenter`）把可以用 TTF 重畫的字模改記成 HD 文字列（`capture.runs`），不寫原生像素
//! （回傳 true 的字模由 HD 文字層畫）；找不到字形或對應不唯一的字模回傳 false，仍畫原生墨色。

use std::collections::{BTreeSet, HashMap};

use super::*;

impl Game {
    /// A caller uses this only around a fresh composition, then publishes the
    /// returned runs alongside that exact frame. Cached animation frames need their
    /// own explicit descriptors and must not use this adapter.
    ///
    /// Go：`modern_hd_facility_text.go:17`，`func (g *Game) modernHDFacilityFont(source *fdtxt.Font, capture *modernHDIndexedText) *fdtxt.Font`
    ///
    /// 簽名改寫：Go 第 1 個回傳值是指向參數 `source` 的指標；Rust 回傳複本（`fdtxt::Font` 的位元組以 `Arc` 共用，
    /// 複製很便宜）。`capture` 是共用把手（呈現器的回呼與呼叫端寫同一份）。Go 的 `g.font.sf.GlyphIndex` 在字型沒有
    /// `sf` 時會 panic；Rust 當作字形不存在（回傳 false，畫原生墨色）。
    pub(crate) fn modern_hd_facility_font(
        &self,
        source: Option<&fdtxt::Font>,
        capture: Option<&ModernHDIndexedText>,
    ) -> Option<fdtxt::Font> {
        let (Some(source), Some(capture)) = (source, capture) else {
            return source.cloned();
        };
        let (Some(font), true) = (self.font.as_ref(), self.modern_hd_text.is_some()) else {
            return Some(source.clone());
        };
        let mut keys: HashMap<i64, String> = HashMap::new();
        let mut ambiguous: BTreeSet<i64> = BTreeSet::new();
        for (key, &id) in &self.native_battle_glyphs {
            if key.chars().count() != 1 {
                continue;
            }
            if let Some(prior) = keys.get(&id)
                && prior != key
            {
                ambiguous.insert(id);
            }
            keys.insert(id, key.clone());
        }
        let (sf, measure) = (font.sf.clone(), font.measure.0.clone());
        let run_font = self.modern_hd_run_font();
        let capture = capture.clone();
        let present: fdtxt::NativePresenter =
            Arc::new(move |stride: i64, base: i64, index: i64, style: fdtxt::NativeGlyphStyle| {
                let mut cap = capture.lock();
                let start = cap.runs.len() as i64;
                if let Some(writes) = cap.writes.as_mut() {
                    writes.push(ModernHDGlyphWrite {
                        start,
                        clear: rect(
                            base % stride * 2,
                            base / stride * 2,
                            (base % stride + 16) * 2,
                            (base / stride + 16) * 2,
                        ),
                        background: style.background != 0,
                    });
                }
                let Some(key) = keys.get(&index) else {
                    return false;
                };
                let (x, y) = (base % stride, base / stride);
                if ambiguous.contains(&index) || stride != 320 || x < 1 || x + 16 > 320 || y + 17 > 200 {
                    return false;
                }
                let (Some(sf), Some(measure)) = (sf.as_ref(), measure.as_ref()) else {
                    return false;
                };
                if !key.chars().all(|r| measure.has_glyph(sf, r)) {
                    return false;
                }
                let clip = rect((x - 1) * 2, y * 2, (x + 16) * 2, (y + 17) * 2);
                for (offset, ink) in [(1i64, style.shadow), (0, style.foreground)] {
                    let color = modern_hd_native_text_color(&cap.palette, ink);
                    cap.runs.push(ModernHDTextRun {
                        font: run_font.clone(),
                        text: key.clone(),
                        x: (x * 2) as f64 + offset as f64 / 3.0,
                        y: (y * 2) as f64 + offset as f64 / 3.0,
                        pixels: 28.0,
                        color,
                        clip,
                        ..Default::default()
                    });
                }
                true
            });
        Some(source.with_native_presenter(Some(present)))
    }

    /// Go：`modern_hd_facility_text.go:62`，`func (g *Game) beginModernHDFacilityText() (*modernHDIndexedText, func())`
    ///
    /// Go 複製 `nativeClassUI` 結構、只換複本的 `font`，收尾把指標換回。Rust 的 `native_class_ui` 以值存放（很大），
    /// 所以就地換掉 `font`，收尾換回原字型；其他欄位（Go 複本與原本共用的切片）沒有改動，唯一會動的是
    /// `draw_modern_hd_facility_frame` 的 `digits`，它自己還原。
    pub(crate) fn begin_modern_hd_facility_text(
        &mut self,
    ) -> (Option<ModernHDIndexedText>, Option<Box<dyn FnMut(&mut Game) + Send>>) {
        if self.modern_hd_text.is_none() || self.font.is_none() || self.native_class_ui.is_none() {
            return (None, Some(Box::new(|_: &mut Game| {})));
        }
        let ui = self.native_class_ui.as_ref().unwrap();
        let capture = ModernHDIndexedText::new(ui.palette.clone());
        let original = ui.font.clone();
        let adapted = self.modern_hd_facility_font(original.as_ref(), Some(&capture));
        self.native_class_ui.as_mut().unwrap().font = adapted;
        let restore = Box::new(move |g: &mut Game| {
            if let Some(ui) = g.native_class_ui.as_mut() {
                ui.font = original.clone();
            }
        });
        (Some(capture), Some(restore))
    }
}

impl Game {
    /// Go：`modern_hd_facility_text.go:74`，`func (g *Game) drawModernHDFacilityFrame(screen *ebiten.Image, compose func() ([]byte, bool), digits bool) bool`
    ///
    /// 酒店、教會的呈現出口。有 HD 文字層時（`beginModernHDFacilityText` 回非 nil 擷取）：字型的 `indexedHD` 指到擷取、
    /// `digits` 為真時把共用十進位字模換成 HD 佔位字模（`modernHDDecimalSprite`），畫完把擷取的文字列併進
    /// `modernHDText.runs`。HD 美術（F2）分支：`drawModernHDStableFacilityScene` 在主題帶配對場景時以 HD 場景呈現並
    /// 回傳畫格，之後 `appendModernHDFacilityPortrait` 補靜態 HD 頭像；否則 `compose` 後 `presentNativeClassFrame`。
    /// 最後依序 `drawModernHDFacilityRosterUnderlay`、`appendModernHDFacilityDialogue`、`ServiceIcons`、`ItemRows`、
    /// `ChurchFeeCurrency`。
    ///
    /// 簽名改寫：`compose` 會被呼叫三次（兩次標記通道、一次實畫），收 `FnMut`。Go 的 `defer` 在每條 return 路徑最後
    /// 執行（後註冊的先跑：先還原 `indexedHD`，再 `restore`），這裡本體放進 `draw_modern_hd_facility_frame_body`，
    /// 收尾在外面一處。`digits` 在 Go 改的是 `nativeClassUI` 的複本，Rust 就地改、收尾換回原本的十進位字模。
    pub(crate) fn draw_modern_hd_facility_frame(
        &mut self,
        screen: &mut Picture,
        mut compose: impl FnMut(&mut Game) -> (Vec<u8>, bool),
        digits: bool,
    ) -> bool {
        let (capture, restore) = self.begin_modern_hd_facility_text();
        let previous = self.font.as_ref().and_then(|f| f.indexed_hd.clone());
        let mut original_digits = None;
        if let Some(capture) = &capture {
            self.font.as_mut().expect("beginModernHDFacilityText 保證 g.font 非 nil").indexed_hd =
                Some(capture.clone());
            if digits {
                let ui = self.native_class_ui.as_ref().expect("beginModernHDFacilityText 保證 nativeClassUI 非 nil");
                let source = ui.digits.clone();
                for (digit, frame) in source.iter().enumerate() {
                    let sprite = self.modern_hd_decimal_sprite(frame, digit as i64);
                    self.native_class_ui.as_mut().unwrap().digits[digit] = sprite;
                }
                original_digits = Some(source);
            }
        }
        let ok = self.draw_modern_hd_facility_frame_body(screen, &mut compose, capture.as_ref());
        if capture.is_some() {
            if let Some(font) = self.font.as_mut() {
                font.indexed_hd = previous;
            }
            if let (Some(source), Some(ui)) = (original_digits, self.native_class_ui.as_mut()) {
                ui.digits = source;
            }
        }
        if let Some(mut restore) = restore {
            restore(self);
        }
        ok
    }

    fn draw_modern_hd_facility_frame_body(
        &mut self,
        screen: &mut Picture,
        compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool),
        capture: Option<&ModernHDIndexedText>,
    ) -> bool {
        let (mut frame, hd_scene) = self.draw_modern_hd_stable_facility_scene(screen, compose, capture);
        if !hd_scene {
            let (composed, ok) = compose(self);
            if !ok {
                return false;
            }
            frame = composed;
            self.present_native_class_frame(screen, &frame);
        } else {
            self.append_modern_hd_facility_portrait(&frame);
        }
        if let (Some(capture), Some(text)) = (capture, self.modern_hd_text.as_ref()) {
            text.runs.extend(capture.lock().runs.clone());
        }
        // 酒店沒有名冊（`modernFacilityRosterSource` 的擁有者只認 shop、church），計畫為 nil，只清 `facilityRosterHD`；
        // 商店與教會的名冊底圖由各自的繪圖函式呼叫（`draw_native_shop_service`、`draw_native_church_service`）。
        self.draw_modern_hd_facility_roster_underlay(screen, &frame);
        self.append_modern_hd_facility_dialogue(&frame);
        self.append_modern_hd_service_icons(&frame);
        self.append_modern_hd_facility_item_rows(&frame);
        self.append_modern_hd_church_fee_currency(&frame);
        true
    }

    /// Go：`modern_hd_facility_text.go:109`，`func (g *Game) modernHDChurchItemAssets(assets battle.NativeItemPanelDataAssets) battle.NativeItemPanelDataAssets`
    ///
    /// 擷取已綁在字型（`modernHDShopText`）時，把物品面板資產的字型換成寫入擷取的呈現器、十進位圖格換成 HD 佔位。
    pub(crate) fn modern_hd_church_item_assets(
        &mut self,
        mut assets: battle::NativeItemPanelDataAssets,
    ) -> battle::NativeItemPanelDataAssets {
        if self.modern_hd_text.is_some() && self.modern_hd_shop_text() {
            let capture = self.font.as_ref().and_then(|f| f.indexed_hd.clone());
            assets.font = self.modern_hd_facility_font(assets.font.as_ref(), capture.as_ref());
            assets.frames = assets.frames.map(|frames| self.modern_hd_decimal_frames(&frames));
        }
        assets
    }

    /// Preparation owns a separate status font and decimal bank. Adapt value copies
    /// only during a stable Draw; its prebuilt transition frames keep native ink.
    ///
    /// Go：`modern_hd_facility_text.go:120`，`func (g *Game) beginModernHDPreparationText() (*modernHDIndexedText, func())`
    ///
    /// Go 複製 `nativePreparationUI`，只換複本的狀態資產（字型與十進位）與名冊的數字；Rust 就地換、收尾換回原本。
    pub(crate) fn begin_modern_hd_preparation_text(
        &mut self,
    ) -> (Option<ModernHDIndexedText>, Option<Box<dyn FnOnce(&mut Game) + Send>>) {
        if self.native_preparation_ui.is_none() {
            return (None, Some(Box::new(|_: &mut Game| {})));
        }
        let (capture, mut restore_class) = self.begin_modern_hd_facility_text();
        let Some(capture) = capture else {
            return (None, restore_class.map(|restore| restore as Box<dyn FnOnce(&mut Game) + Send>));
        };
        let previous = self.font.as_ref().and_then(|f| f.indexed_hd.clone());
        self.font.as_mut().expect("beginModernHDFacilityText 保證 g.font 非 nil").indexed_hd = Some(capture.clone());
        // 只移出有 HD 替代物的欄位。名冊的 units、cursor 都是含多組像素的圖庫。
        let ui = self.native_preparation_ui.as_mut().unwrap();
        let font = ui.status.font.take();
        let frames = ui.status.frames.take();
        let digits = ui
            .roster
            .as_mut()
            .map(|roster| (std::mem::take(&mut roster.quota_digits), std::mem::take(&mut roster.remaining_digits)));
        let adapted_font = self.modern_hd_facility_font(font.as_ref(), Some(&capture));
        let adapted_frames = frames.as_ref().map(|frames| self.modern_hd_decimal_frames(frames));
        let adapted_digits = digits.as_ref().map(|(quota, remaining)| {
            (
                std::array::from_fn(|i| self.modern_hd_decimal_sprite(&quota[i], i as i64)),
                std::array::from_fn(|i| self.modern_hd_decimal_sprite(&remaining[i], i as i64)),
            )
        });
        let ui = self.native_preparation_ui.as_mut().unwrap();
        (ui.status.font, ui.status.frames) = (adapted_font, adapted_frames);
        if let (Some(roster), Some(adapted)) = (ui.roster.as_mut(), adapted_digits) {
            (roster.quota_digits, roster.remaining_digits) = adapted;
        }
        let restore = Box::new(move |g: &mut Game| {
            if let Some(ui) = g.native_preparation_ui.as_mut() {
                (ui.status.font, ui.status.frames) = (font, frames);
                if let (Some(roster), Some(original)) = (ui.roster.as_mut(), digits) {
                    (roster.quota_digits, roster.remaining_digits) = original;
                }
            }
            if let Some(font) = g.font.as_mut() {
                font.indexed_hd = previous;
            }
            if let Some(mut restore_class) = restore_class.take() {
                restore_class(g);
            }
        });
        (Some(capture), Some(restore))
    }
}

#[cfg(test)]
#[path = "modern_hd_facility_text_test.rs"]
mod tests;
