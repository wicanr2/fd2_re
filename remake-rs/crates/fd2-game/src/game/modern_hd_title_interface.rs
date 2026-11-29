//! Go 來源：`remake/cmd/fd2/modern_hd_title_interface.go`（281 行）。
//!
//! 骨架：Go 檔的 11 個函式中產生 4 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! 忠實模式下載入標題與讀檔槽素材時也會凍結 HD 資料（Go 在載入時就核對原版素材雜湊，失敗即整批
//! 拒絕），所以這裡的核對要照 Go 完整移植。`seal` 只和自己比對（Go `valid()` 重算後比較），
//! Rust 以自己的位元組序列計算 SHA-256，不重現 Go `json.Marshal` 的位元組
//! （KNOWN_DIFFERENCES `hd-title-seal-bytes`）。

use super::*;
use sha2::{Digest, Sha256};

/// Go：`modern_hd_title_interface.go:18`
pub(crate) static MODERN_HD_TITLE_ITEM_HASHES: LazyLock<[String; 6]> = LazyLock::new(|| {
    [
        String::from("384f6a9d22e430c71aff99587aa22dccc55ee24d474fa2ec563d73fde0da9014"),
        String::from("6b82c6b8693ec55b5cfcb9f1e74e1bc9e67f232483a36363f2c4f7c786da314a"),
        String::from("cf10d302eec5615156f8d6061bec36780662a2c62ba226a983da3387bcdd1a96"),
        String::from("f237dfcd75c398f841c9a7c12ecbd846d8a35bb67ec85180e7b31baef55cf3c8"),
        String::from("8ff71b5cc1af08bdeec80b23248d101049f8e8adb2d35336f41ab8dc75f542cb"),
        String::from("842648c39e8cf0a6d897ab1d7ae166d07194b256e34481910cd3303137fc77b8"),
    ]
});

/// Go：`modern_hd_title_interface.go:26`
pub(crate) static MODERN_HD_TITLE_MASK_HASHES: LazyLock<[String; 3]> = LazyLock::new(|| {
    [
        String::from("97762f67cb746e5c82034901351a88ea591ac674323a745bfce7772d84ea0af1"),
        String::from("6c1d60b8f28ad79070aa42defb4681bc7ffe060277f44fae6f3b1f73dea31b04"),
        String::from("1dd7b5aec086135580c588a9e91cb20983cfdb38ce06d49567355c7944980ffc"),
    ]
});

/// Go：`modern_hd_title_interface.go:32`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDTitleMenuItem {
    pub(crate) item: i64,
    pub(crate) state: i64,
    pub(crate) source: fdother::Frame,
    pub(crate) blank: Vec<u8>,
    pub(crate) palette: ColorPalette,
    pub(crate) original: Option<Arc<Picture>>,
    pub(crate) picture: Option<Arc<Picture>>,
    pub(crate) picture_identity: Option<Arc<Picture>>,
    pub(crate) foreground: ColorRgba,
    pub(crate) shadow: ColorRgba,
    pub(crate) seal: [u8; 32],
}

/// Go `fmt.Sprintf("%x", sha256.Sum256(b))`。
pub(crate) fn sha256_hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

fn hash_i64(h: &mut Sha256, v: i64) {
    h.update(v.to_le_bytes());
}

fn hash_bytes(h: &mut Sha256, b: &[u8]) {
    hash_i64(h, b.len() as i64);
    h.update(b);
}

fn hash_colors(h: &mut Sha256, colors: &[ColorRgba]) {
    hash_i64(h, colors.len() as i64);
    for c in colors {
        h.update([c.r, c.g, c.b, c.a]);
    }
}

/// Go：`modern_hd_title_interface.go:42`，`func titleMenuHDSeal(h *modernHDTitleMenuItem) [32]byte`
/// Go 參數是 `*modernHDTitleMenuItem`，Rust 收唯讀借用（簽名變更見 `PORTING.md`）。
pub(crate) fn title_menu_hd_seal(h: Option<&ModernHDTitleMenuItem>) -> [u8; 32] {
    let Some(h) = h else {
        return [0; 32];
    };
    let mut d = Sha256::new();
    for v in [h.item, h.state, h.source.width, h.source.height] {
        hash_i64(&mut d, v);
    }
    hash_bytes(&mut d, &h.source.indexed);
    hash_bytes(&mut d, &h.source.mask);
    hash_bytes(&mut d, &h.blank);
    hash_colors(&mut d, &h.palette);
    hash_colors(&mut d, &[h.foreground, h.shadow]);
    d.finalize().into()
}

/// Go `color.Color.RGBA()` 的 16 位元預乘值（`ColorRgba` 已預乘，乘 0x101）。
fn rgba16(c: ColorRgba) -> (u32, u32, u32, u32) {
    (c.r as u32 * 0x101, c.g as u32 * 0x101, c.b as u32 * 0x101, c.a as u32 * 0x101)
}

/// Go：`modern_hd_title_interface.go:50`，`func freezeModernHDTitleMenuItem(source fdother.Frame, dac []byte, palette color.Palette, item, state int, original *ebiten.Image) (*modernHDTitleMenuItem, error)`
/// `original` 收 `&Arc<Picture>`（Go 以指標身分比對，Rust 存同一個 `Arc`；簽名變更見 `PORTING.md`）。
pub(crate) fn freeze_modern_hd_title_menu_item(
    source: &fdother::Frame,
    dac: &[u8],
    palette: &ColorPalette,
    item: i64,
    state: i64,
    original: Option<&Arc<Picture>>,
) -> Result<Option<ModernHDTitleMenuItem>> {
    let source_ok = (0..3).contains(&item)
        && (0..2).contains(&state)
        && original.is_some()
        && !(item == 0 && source.width != 61)
        && !(item != 0 && source.width != 62)
        && !(item < 2 && source.height != 7)
        && !(item == 2 && source.height != 8)
        && source.indexed.len() as i64 == source.width * source.height
        && source.mask.len() == source.indexed.len()
        && palette.len() == 256;
    if !source_ok
        || sha256_hex(dac) != "435ff992367240d0f195f62983288741548fa9c9a6d0293ebd8735b69ad40b51"
        || sha256_hex(&source.indexed) != MODERN_HD_TITLE_ITEM_HASHES[(item * 2 + state) as usize]
        || sha256_hex(&source.mask) != MODERN_HD_TITLE_MASK_HASHES[item as usize]
    {
        return Err(GameError::new("modern HD title: original item source differs"));
    }
    let expected = color_palette_from_nrgba(&fdother::vga_palette_from_dac(dac)?);
    if &expected != palette {
        return Err(GameError::new("modern HD title: palette differs"));
    }
    let mut h = ModernHDTitleMenuItem {
        item,
        state,
        source: source.clone(),
        palette: palette.clone(),
        original: original.cloned(),
        blank: source.indexed.clone(),
        ..Default::default()
    };
    // x0..6 and the last seven columns contain the selected jewels and shadows.
    // The verified x7 background is uniform across the remaining non-letter area.
    let mut brightest: i64 = -1;
    let w = source.width;
    for y in 0..source.height {
        let bg = source.indexed[(y * w + 7) as usize];
        let (r, _, b, _) = rgba16(palette[bg as usize]);
        if b > r {
            return Err(GameError::new("modern HD title: background sample differs"));
        }
        for x in 7..w - 7 {
            let at = (y * w + x) as usize;
            let index = source.indexed[at];
            if index == bg {
                continue;
            }
            let (r, g, b, _) = rgba16(palette[index as usize]);
            if b <= r {
                return Err(GameError::new("modern HD title: non-letter source in text region"));
            }
            let value = (r + g + b) as i64;
            if value > brightest {
                brightest = value;
                h.foreground = modern_hd_native_text_color(palette, index);
            }
            h.blank[at] = bg;
        }
    }
    if brightest < 0 {
        return Err(GameError::new("modern HD title: text source missing"));
    }
    h.shadow = modern_hd_native_text_color(palette, 253);
    let mut blank = h.source.clone();
    blank.indexed = h.blank.clone();
    h.picture = masked_rgba(&blank, palette);
    h.picture_identity = h.picture.clone();
    h.seal = title_menu_hd_seal(Some(&h));
    Ok(Some(h))
}

/// 與原生選單的中心位置及最後一列下緣相同，座標以 640×400 為基準。
pub(crate) fn title_interface_rect() -> Rectangle {
    rect(258, 328, 382, 380)
}

impl ModernHDTitleMenuItem {
    /// Go：`modern_hd_title_interface.go:108`，`func (h *modernHDTitleMenuItem) valid(item, state int, original *ebiten.Image) bool`
    ///
    /// `h` 是 nil 的情形由呼叫端的 `Option` 表示；貼圖指標相等以 `Arc::ptr_eq` 比對。
    pub(crate) fn valid(&self, item: i64, state: i64, original: &Arc<Picture>) -> bool {
        self.item == item
            && self.state == state
            && self.original.as_ref().is_some_and(|o| Arc::ptr_eq(o, original))
            && self
                .picture
                .as_ref()
                .zip(self.picture_identity.as_ref())
                .is_some_and(|(p, identity)| Arc::ptr_eq(p, identity))
            && self.seal == title_menu_hd_seal(Some(self))
    }

    fn render(
        &self,
        font: &mut Font,
        scale: f64,
        item: usize,
        state: usize,
        original: &Arc<Picture>,
    ) -> Result<Picture> {
        if !self.valid(item as i64, state as i64, original) {
            return Err(game_err!("modern HD title: source unavailable or changed"));
        }
        let picture = self.picture.as_ref().unwrap();
        let measure = font.measure.0.clone().ok_or_else(|| game_err!("modern HD title: font unavailable"))?;
        let label = ["START", "LOAD", "CONTINUE"][item];
        let (width, height) = ((picture.width - 14) * 6, picture.height * 6);
        let mut ink = Picture::new_image(width, height);
        let size = (54.0 * normalize_font_scale(scale)).round() as i64;
        let (face, bounds) = (6..=size)
            .rev()
            .find_map(|size| {
                let (face, _) = font.face_for(size);
                let face = face?;
                let bounds = measure.bound_string(&face, label);
                (rect_dx(&bounds) <= width && rect_dy(&bounds) <= height).then_some((face, bounds))
            })
            .ok_or_else(|| game_err!("modern HD title: text does not fit"))?;
        let x = (width - rect_dx(&bounds)) / 2 - bounds.min.x;
        let y = (height - rect_dy(&bounds)) / 2 - bounds.min.y;
        for (offset, color) in [(1, self.shadow), (0, self.foreground)] {
            let mut op = DrawImageOptions::default();
            op.geo_m.translate((x + offset) as f64, (y + offset) as f64);
            op.color_scale.scale_with_color(color);
            measure.draw_text(&face, &mut ink, label, &op);
        }
        let mut row = Picture::new_image(picture.width * 6, height);
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(6.0, 6.0);
        row.draw_image(picture, &op);
        let mut op = DrawImageOptions::default();
        op.geo_m.translate(42.0, 0.0);
        row.draw_image(&ink, &op);
        Ok(row)
    }
}

/// Go：`modern_hd_title_interface.go:112`，`func (g *Game) titleMenuHDRuns(h *modernHDTitleMenuItem) ([]modernHDTextRun, bool)`
///
/// 簽名改寫：取欄位而不是整個 `Game`，標題繪製中仍借著素材的呼叫端可以使用。`font` 是 `g.font`，`run_font` 是文字列
/// 記的字型快照（Go 的 `font: g.font`）。字級從 `round(54 × 字級倍率)` 往下找第一個放得進選單項寬高三倍的。
pub(crate) fn title_menu_hd_runs(
    font: Option<&mut Font>,
    run_font: Option<Arc<Font>>,
    locale: &str,
    font_scale: f64,
    h: &ModernHDTitleMenuItem,
) -> Option<Vec<ModernHDTextRun>> {
    let font = font.filter(|f| f.sf.is_some())?;
    let f = if font.hd_fonts.contains_key(locale) { font.hd_fonts.get_mut(locale).unwrap() } else { font };
    let label = ["START", "LOAD", "CONTINUE"].get(usize::try_from(h.item).ok()?)?;
    let left = (320 - h.source.width) / 2;
    let y = title_menu_y(h.item);
    let area = rect((left + 7) * 2, y * 2, (left + h.source.width - 7) * 2, (y + h.source.height) * 2);
    let mut size = (54.0 * normalize_font_scale(font_scale)).round() as i64;
    while size >= 6 {
        let (face, asc) = f.face_for(size);
        let face = face?;
        let measure = f.measure.0.clone().expect("titleMenuHDRuns：face_for 成功時已注入 TextMeasure");
        let bounds = measure.bound_string(&face, label);
        if rect_dx(&bounds) > rect_dx(&area) * 3 || rect_dy(&bounds) > rect_dy(&area) * 3 {
            size -= 1;
            continue;
        }
        let run = ModernHDTextRun {
            font: run_font,
            text: label.to_string(),
            pixels: size as f64 / 3.0,
            user_scaled: true,
            clip: area,
            color: h.foreground,
            x: (area.min.x * 3 + (rect_dx(&area) * 3 - rect_dx(&bounds)) / 2 - bounds.min.x) as f64 / 3.0,
            y: ((area.min.y * 3 + (rect_dy(&area) * 3 - rect_dy(&bounds)) / 2 - bounds.min.y) as f64 - asc) / 3.0,
            ..Default::default()
        };
        let mut shadow = run.clone();
        shadow.x += 1.0 / 3.0;
        shadow.y += 1.0 / 3.0;
        shadow.color = h.shadow;
        return Some(vec![shadow, run]);
    }
    None
}

/// Go：`modern_hd_title_interface.go:147`，`func (g *Game) drawModernHDTitleMenuItem(screen *ebiten.Image, assets *titleAssets, item, state int, original *ebiten.Image) bool`
///
/// HD 介面（`modernHDText` 存在）時畫標題選單項：去掉文字的原版圖以 2 倍貼到原位，文字列追加進 HD 文字層；來源無效、
/// 字型放不下時回 false，呼叫端畫原版圖。簽名改寫：取欄位（`text` 是 `g.modernHDText`、`font` 是 `g.font`），理由同
/// [`title_menu_hd_runs`]。
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_modern_hd_title_menu_item(
    text: Option<&ModernHDTextFrame>,
    font: Option<&mut Font>,
    run_font: Option<Arc<Font>>,
    locale: &str,
    font_scale: f64,
    screen: &mut Picture,
    assets: Option<&TitleAssets>,
    item: i64,
    state: i64,
    original: &Arc<Picture>,
) -> bool {
    let (Some(text), Some(assets)) = (text, assets) else {
        return false;
    };
    if !(0..3).contains(&item) || !(0..2).contains(&state) {
        return false;
    }
    let h = &assets.hd_items[item as usize][state as usize];
    if !h.valid(item, state, original) {
        return false;
    }
    let Some(runs) = title_menu_hd_runs(font, run_font, locale, font_scale, h) else {
        return false;
    };
    let Some(picture) = h.picture.as_ref() else {
        return false;
    };
    let mut op = DrawImageOptions::default();
    op.geo_m.scale(2.0, 2.0);
    op.geo_m.translate(((320 - h.source.width) / 2 * 2) as f64, (title_menu_y(item) * 2) as f64);
    screen.draw_image(picture, &op);
    text.runs.extend(runs);
    true
}

impl Game {
    /// Go：`modern_hd_title_interface.go:255`，`func (g *Game) preflightModernHDTitleInterface() error`
    ///
    /// `setInterfaceMode` 切到 HD 介面前的預檢；Rust 的介面切換由 #331、#332 完成後接線（`interface_mode` 目前固定原版，
    /// 工具列「介面」鈕走 `enable_hd_title_interface`）。
    pub(crate) fn preflight_modern_hd_title_interface(&mut self) -> Result<()> {
        match self.title_phase.as_str() {
            "menu" => {
                let Some(assets) = self.title_assets.as_ref() else {
                    return Ok(());
                };
                let (locale, scale) = (self.locale_id.clone(), self.font_scale);
                for item in 0..3usize {
                    for state in 0..2usize {
                        let h = &assets.hd_items[item][state];
                        let valid = assets.items[item][state]
                            .as_ref()
                            .is_some_and(|original| h.valid(item as i64, state as i64, original));
                        if !valid {
                            return Err(game_err!("modern HD title: source unavailable or changed"));
                        }
                        if title_menu_hd_runs(self.font.as_mut(), None, &locale, scale, h).is_none() {
                            return Err(game_err!("modern HD title: font unavailable"));
                        }
                    }
                }
            }
            "loadslots" => {
                if let Some(ui) = self.native_load_slots_ui.as_ref() {
                    if !ui.title_slot_chrome_valid(false) {
                        return Err(game_err!("modern HD title slots: source unavailable or changed"));
                    }
                    if !native_load_slot_metadata().1 && !ui.title_slot_chrome_valid(true) {
                        return Err(game_err!("modern HD JSON title slots: source unavailable or changed"));
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Go：`modern_hd_title_interface.go:248`，`func (g *Game) appendModernHDJSONLoadFrame()`
    ///
    /// HD 文字層開著、JSON 讀檔槽（沒有原版存檔槽）的外框有效時，在 `(70,35)–(250,160)` 追加金色外框以外的薄外框面板。
    pub(crate) fn append_modern_hd_json_load_frame(&mut self) {
        let Some(chrome) = self
            .native_load_slots_ui
            .as_ref()
            .filter(|ui| ui.title_slot_chrome_valid(true))
            .and_then(|ui| ui.hd.as_ref())
            .and_then(|hd| hd.json_chrome.clone())
        else {
            return;
        };
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.panels.push(ModernHDDialoguePanel {
                chrome: Some(chrome),
                rect: rect(70, 35, 250, 160),
                ..Default::default()
            });
        }
    }

    pub(crate) fn prepare_hd_title_interface(&self) -> Result<[Arc<Picture>; 4]> {
        let assets = self.title_assets.as_ref().ok_or_else(|| game_err!("modern HD title: missing menu"))?;
        let font = self.font.as_ref().ok_or_else(|| game_err!("modern HD title: font unavailable"))?;
        let mut font = font.hd_fonts.get(&self.locale_id).unwrap_or(font).clone();
        let mut rows = Vec::with_capacity(3);
        for (item, entries) in assets.hd_items.iter().enumerate() {
            let mut render = |state: usize| {
                let original = assets.items[item][state]
                    .as_ref()
                    .ok_or_else(|| game_err!("modern HD title: missing original item"))?;
                entries[state].render(&mut font, self.font_scale, item, state, original)
            };
            rows.push([render(0)?, render(1)?]);
        }
        let rect = title_interface_rect();
        Ok(std::array::from_fn(|selection| {
            let mut menu = Picture::new_image(rect_dx(&rect) * 3, rect_dy(&rect) * 3);
            for (item, states) in rows.iter().enumerate() {
                let row = &states[usize::from(item == selection)];
                let mut op = DrawImageOptions::default();
                op.geo_m.translate(
                    ((320 - row.width / 6) / 2 * 6 - rect.min.x * 3) as f64,
                    ((title_menu_y(item as i64) * 2 - rect.min.y) * 3) as f64,
                );
                menu.draw_image(row, &op);
            }
            Arc::new(menu)
        }))
    }

    pub(crate) fn hd_title_interface_picture(&self) -> Option<&Arc<Picture>> {
        if self.help_visible || self.native_full_dac_black || self.native_full_dac_white || self.title_phase != "menu" {
            return None;
        }
        let selected = (0..3).contains(&self.title_sel) && (self.title_flash == 0 || self.title_flash / 3 % 2 == 0);
        let index = if selected { self.title_sel as usize } else { 3 };
        self.hd_title_menu.as_ref().map(|pictures| &pictures[index])
    }
}

/// Go：`modern_hd_title_interface.go:167`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDTitleLoadSlots {
    pub(crate) chrome: Option<ModernHDDialogueChrome>,
    pub(crate) chrome_identity: Option<ModernHDDialogueChrome>,
    pub(crate) json_chrome: Option<ModernHDDialogueChrome>,
    pub(crate) json_identity: Option<ModernHDDialogueChrome>,
    pub(crate) cells: Vec<fdother::RawCell>,
    pub(crate) seal: [u8; 32],
}

impl NativeLoadSlotsUIAssets {
    pub(crate) fn title_slot_chrome_valid(&self, json: bool) -> bool {
        let Some(hd) = &self.hd else { return false };
        let same_source = |chrome: &ModernHDDialogueChrome, identity: &ModernHDDialogueChrome| {
            chrome.background == identity.background
                && chrome.edges == identity.edges
                && chrome.corners == identity.corners
        };
        let Some((native, identity)) = hd.chrome.as_ref().zip(hd.chrome_identity.as_ref()) else { return false };
        if !same_source(native, identity) || hd.seal != title_load_slots_hd_seal(Some(self), Some(hd)) {
            return false;
        }
        !json
            || hd.json_chrome.as_ref().zip(hd.json_identity.as_ref()).is_some_and(|(chrome, identity)| {
                same_source(chrome, identity)
                    && chrome.background == ColorRgba::default()
                    && chrome.edges == native.edges
                    && chrome.corners == native.corners
            })
    }
}

/// Go：`modern_hd_title_interface.go:176`，`func titleLoadSlotsHDSeal(a *nativeLoadSlotsUIAssets, h *modernHDTitleLoadSlots) [32]byte`
/// Rust 收唯讀借用（簽名變更見 `PORTING.md`）。
pub(crate) fn title_load_slots_hd_seal(
    a: Option<&NativeLoadSlotsUIAssets>,
    h: Option<&ModernHDTitleLoadSlots>,
) -> [u8; 32] {
    let (Some(a), Some(h)) = (a, h) else {
        return [0; 32];
    };
    let Some(chrome) = h.chrome.as_ref() else {
        return [0; 32];
    };
    let mut d = Sha256::new();
    hash_i64(&mut d, a.dialogue_box.width);
    hash_i64(&mut d, a.dialogue_box.height);
    hash_bytes(&mut d, &a.dialogue_box.pixels);
    hash_colors(&mut d, &a.palette);
    hash_i64(&mut d, h.cells.len() as i64);
    for cell in &h.cells {
        hash_i64(&mut d, cell.width);
        hash_i64(&mut d, cell.height);
        hash_bytes(&mut d, &cell.pixels);
    }
    hash_colors(&mut d, &[chrome.background]);
    for edge in &chrome.edges {
        hash_colors(&mut d, edge);
    }
    for corner in &chrome.corners {
        hash_colors(&mut d, corner);
    }
    d.finalize().into()
}

/// Go：`modern_hd_title_interface.go:184`，`func freezeModernHDTitleLoadSlots(a *nativeLoadSlotsUIAssets, dac []byte) (*modernHDTitleLoadSlots, error)`
/// Rust 收唯讀借用（簽名變更見 `PORTING.md`）。
pub(crate) fn freeze_modern_hd_title_load_slots(
    a: Option<&NativeLoadSlotsUIAssets>,
    dac: &[u8],
) -> Result<Option<ModernHDTitleLoadSlots>> {
    let a = match a {
        Some(a)
            if a.dialogue_box.width == 310
                && a.dialogue_box.height == 86
                && sha256_hex(&a.dialogue_box.pixels)
                    == "c009ad5ed72466295e3c60d4cb5117c3331444bcbe23d5d1befd2f413b15ac00"
                && sha256_hex(dac) == "b89f66fd8cec0b38e9e8697cc72ee63095f0a61b14edcee10d6ea908fff429ae" =>
        {
            a
        }
        _ => return Err(GameError::new("modern HD title slots: original panel or palette differs")),
    };
    let mut expected = color_palette_from_nrgba(&fdother::vga_palette_from_dac(dac)?);
    expected[0] = ColorRgba { a: 255, ..Default::default() };
    if expected != a.palette {
        return Err(GameError::new("modern HD title slots: palette differs"));
    }
    let shared = fdother::load_separated_item_panel_entries(separated_asset_path("ui"))?;
    let mut h = ModernHDTitleLoadSlots { cells: Vec::with_capacity(20), ..Default::default() };
    for i in 0..20 {
        let Some(cell) = shared.raw.get(&i) else {
            return Err(GameError::new("modern HD title slots: dialogue cells missing"));
        };
        h.cells.push(cell.clone());
    }
    let mut hash = Sha256::new();
    for i in [1usize, 2, 3, 4, 9, 10, 11, 12, 13] {
        let cell = &h.cells[i];
        hash.update([i as u8, cell.width as u8, cell.height as u8]);
        hash.update(&cell.pixels);
    }
    let digest: String = hash.finalize().iter().map(|x| format!("{x:02x}")).collect();
    if digest != "3171adb1c2c47ddb7a8e3057460efdefdf42fc6176f12083687272f55700e22f" {
        return Err(GameError::new("modern HD title slots: original dialogue cells differ"));
    }
    h.chrome = freeze_modern_hd_dialogue_chrome(&h.cells, &a.palette)?;
    h.chrome_identity = h.chrome.clone();
    let mut json_chrome = h.chrome.clone().unwrap_or_default();
    json_chrome.background = ColorRgba::default();
    json_chrome.gpu = None;
    json_chrome.gold_gpu = BTreeMap::new();
    h.json_chrome = Some(json_chrome.clone());
    h.json_identity = Some(json_chrome);
    h.seal = title_load_slots_hd_seal(Some(a), Some(&h));
    Ok(Some(h))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support;

    /// Go：`modern_hd_title_interface_test.go:98` `TestModernHDTitleInterfaceRejectsSource` 的工廠部分
    /// （五種來源錯誤在算顏色之前就拒收）。前半段經 `setInterfaceMode`／`drawModernHDTitleMenuItem`（R6）。
    #[test]
    fn freeze_modern_hd_title_menu_item_rejects_factory_faults() {
        if test_support::input("FD2_ASSET_PACK", "surfaces").is_none() {
            return;
        }
        let pack = std::env::var("FD2_ASSET_PACK").unwrap();
        let source = fdother::load_separated_nested_single_frame(join_path(&[&pack, "surfaces"]), 7, 1).unwrap();
        let (dac, palette) = fdother::load_separated_fdother_palette(join_path(&[&pack, "palette"]), 8).unwrap();
        let palette = color_palette_from_nrgba(&palette);
        let original = masked_rgba(&source, &palette).unwrap();
        let mut bad_shape = source.clone();
        (bad_shape.width, bad_shape.height) = (7, 61);
        assert!(
            freeze_modern_hd_title_menu_item(&bad_shape, &dac, &palette, 0, 0, Some(&original)).is_err(),
            "same count wrong geometry admitted"
        );
        for field in ["pixels", "mask", "dac", "palette", "original"] {
            let (mut s, mut d, mut p) = (source.clone(), dac.clone(), palette.clone());
            let mut o = Some(&original);
            match field {
                "pixels" => s.indexed[0] ^= 1,
                "mask" => s.mask[0] ^= 255,
                "dac" => d[0] ^= 1,
                "palette" => p[0] = ColorRgba { r: 1, a: 255, ..Default::default() },
                _ => o = None,
            }
            let err = freeze_modern_hd_title_menu_item(&s, &d, &p, 0, 0, o).unwrap_err();
            let want = if field == "palette" {
                "modern HD title: palette differs"
            } else {
                "modern HD title: original item source differs"
            };
            assert_eq!(err.message(), want, "factory admitted {field}");
        }
    }

    /// 標題素材（Go `titleInterfaceTestAssets`）。
    fn title_assets() -> Option<TitleAssets> {
        test_support::input("FD2_ASSET_PACK", "surfaces")?;
        let mut a = TitleAssets::default();
        load_separated_title_fdother(&separated_asset_path(""), Some(&mut a)).expect("標題素材");
        Some(a)
    }

    /// Go `TestModernHDTitleInterfaceSources`：六個來源都綁定原版圖、珠寶與選單外的像素不動，
    /// 四個語系、三種字級的文字都放得進原版範圍（乘三後的外框）。
    #[test]
    fn title_sources_are_bound_and_runs_stay_inside_the_original_clip() {
        let Some(a) = title_assets() else { return };
        if !crate::test_support::cjk_font_available() {
            return;
        }
        let font = load_font().expect("font unavailable");
        let (mut layouts, mut replaced) = (0, 0);
        for item in 0..3usize {
            for state in 0..2usize {
                let h = &a.hd_items[item][state];
                assert!(h.valid(item as i64, state as i64, a.items[item][state].as_ref().unwrap()), "source not bound");
                let before = title_menu_hd_seal(Some(h));
                for at in 0..h.source.indexed.len() {
                    let x = at as i64 % h.source.width;
                    if x < 7 || x >= h.source.width - 7 {
                        assert_eq!(h.blank[at], h.source.indexed[at], "jewel or outside text changed");
                    }
                    replaced += usize::from(h.source.indexed[at] != h.blank[at]);
                }
                let label = ["START", "LOAD", "CONTINUE"][item];
                for locale in ["zh-Hant", "zh-Hans", "en", "ja"] {
                    for scale in [0.6, 1.0, 1.6] {
                        let mut f = font.clone();
                        let runs = title_menu_hd_runs(Some(&mut f), None, locale, scale, h)
                            .unwrap_or_else(|| panic!("text admission {locale} {scale}"));
                        assert!(runs.len() == 2 && runs[1].text == label);
                        let run = &runs[1];
                        let regional = f.hd_fonts.get_mut(locale);
                        let render_font = match regional {
                            Some(regional) => regional,
                            None => &mut f,
                        };
                        let (face, baseline) = modern_hd_text_face(render_font, run, scale).expect("face");
                        let bounds = render_font.measure.0.clone().unwrap().bound_string(&face, &run.text);
                        let moved =
                            rect_add(bounds, Point { x: (run.x * 3.0 + 0.5) as i64, y: (baseline + 0.5) as i64 });
                        assert!(
                            rect_in(moved, rect_mul(run.clip, 3)),
                            "text escaped original clip {locale} {scale} {moved:?}"
                        );
                        layouts += 1;
                    }
                }
                assert_eq!(before, title_menu_hd_seal(Some(h)), "layout mutated frozen source");
            }
        }
        assert!(layouts == 72 && replaced > 0);
    }

    /// Go `TestModernHDTitleInterfaceRejectsSource`：十種活的來源錯誤，`valid`、預檢與 HD 繪製都拒收。
    #[test]
    fn title_rejects_every_live_source_fault() {
        let Some(base) = title_assets() else { return };
        if !crate::test_support::cjk_font_available() {
            return;
        }
        let font = load_font().expect("font");
        for fault in [
            "missing",
            "owner",
            "selected",
            "source_pixels",
            "source_mask",
            "blank",
            "palette",
            "foreground",
            "picture",
            "original",
        ] {
            let mut a = base.clone();
            let h = &mut a.hd_items[0][0];
            match fault {
                "missing" => *h = ModernHDTitleMenuItem::default(),
                "owner" => h.item = 1,
                "selected" => h.state = 1,
                "source_pixels" => h.source.indexed[0] ^= 1,
                "source_mask" => h.source.mask[0] ^= 255,
                "blank" => h.blank[0] ^= 1,
                "palette" => h.palette[0] = ColorRgba { r: 1, a: 255, ..Default::default() },
                "foreground" => h.foreground.r ^= 1,
                "picture" => h.picture = Some(Arc::new(Picture::new_image(61, 7))),
                "original" => a.items[0][0] = Some(Arc::new(Picture::new_image(61, 7))),
                _ => unreachable!(),
            }
            let original = a.items[0][0].clone().unwrap();
            assert!(!a.hd_items[0][0].valid(0, 0, &original), "{fault}：改過的來源被接受");
            let mut g = Game {
                title_phase: String::from("menu"),
                title_assets: Some(a),
                font: Some(font.clone()),
                font_scale: 1.0,
                title_sel: 2,
                title_flash: 3,
                ..Default::default()
            };
            assert!(g.preflight_modern_hd_title_interface().is_err(), "{fault}：預檢沒有拒收");
            assert!(g.title_sel == 2 && g.title_flash == 3, "{fault}：失敗改了控制狀態");
            g.modern_hd_text = Some(ModernHDTextFrame::default());
            let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
            let drawn = draw_modern_hd_title_menu_item(
                g.modern_hd_text.as_ref(),
                g.font.as_mut(),
                None,
                "",
                1.0,
                &mut screen,
                g.title_assets.as_ref(),
                0,
                0,
                &original,
            );
            assert!(!drawn && g.modern_hd_text.as_ref().unwrap().runs.is_empty(), "{fault}：壞來源仍畫 HD");
        }
    }

    /// 標題選單項的 HD 繪製：去掉文字的原版圖以 2 倍貼到原位，兩個文字列（陰影、本色）進文字層；沒有 HD 文字層時不畫；
    /// 整個選單畫面（`draw_title`）在 HD 介面下沒有中止，未選與選取兩種狀態都換成 HD 文字。
    #[test]
    fn title_menu_item_draws_blank_art_and_hd_text() {
        let Some(a) = title_assets() else { return };
        if !crate::test_support::cjk_font_available() {
            return;
        }
        let mut font = load_font().expect("font");
        let text = ModernHDTextFrame::default();
        for item in 0..3usize {
            for state in 0..2usize {
                let original = a.items[item][state].clone().unwrap();
                let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
                assert!(!draw_modern_hd_title_menu_item(
                    None,
                    Some(&mut font),
                    None,
                    "",
                    1.0,
                    &mut screen,
                    Some(&a),
                    item as i64,
                    state as i64,
                    &original
                ));
                assert!(screen.read_pixels().iter().all(|&b| b == 0), "沒有 HD 文字層仍畫了");
                assert!(draw_modern_hd_title_menu_item(
                    Some(&text),
                    Some(&mut font),
                    None,
                    "zh-Hant",
                    1.0,
                    &mut screen,
                    Some(&a),
                    item as i64,
                    state as i64,
                    &original
                ));
                let h = &a.hd_items[item][state];
                let left = (320 - h.source.width) / 2 * 2;
                let top = title_menu_y(item as i64) * 2;
                // 圖貼在原位（2 倍），文字區沒有原生字（以 blank 取代）。
                assert!(
                    screen_px_alpha(&screen, left + 2, top + 2) != 0
                        || (0..h.source.width * 2).any(|x| screen_px_alpha(&screen, left + x, top + 4) != 0)
                );
            }
        }
        assert_eq!(text.runs.len(), 12, "六個選單項各兩個文字列");
        // 範圍之外、不認識的選項：不畫。
        let original = a.items[0][0].clone().unwrap();
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        assert!(!draw_modern_hd_title_menu_item(
            Some(&text),
            Some(&mut font),
            None,
            "",
            1.0,
            &mut screen,
            Some(&a),
            3,
            0,
            &original
        ));
        assert!(!draw_modern_hd_title_menu_item(
            Some(&text),
            Some(&mut font),
            None,
            "",
            1.0,
            &mut screen,
            Some(&a),
            0,
            2,
            &original
        ));
        assert!(!draw_modern_hd_title_menu_item(
            Some(&text),
            Some(&mut font),
            None,
            "",
            1.0,
            &mut screen,
            None,
            0,
            0,
            &original
        ));
    }

    fn screen_px_alpha(screen: &Picture, x: i64, y: i64) -> u8 {
        screen.read_pixels()[((y * screen.width + x) * 4 + 3) as usize]
    }

    /// `draw_title` 的選單畫面在 HD 介面（文字層開著）時，三個選單項走 HD 分支，沒有任何 `todo!`；原版介面維持原圖。
    #[test]
    fn title_menu_screen_uses_the_hd_branch_only_with_the_text_layer() {
        let Some(a) = title_assets() else { return };
        if !crate::test_support::cjk_font_available() {
            return;
        }
        let mut g = Game {
            title_phase: String::from("menu"),
            title_assets: Some(a),
            font: Some(load_font().expect("font")),
            font_scale: 1.0,
            locale_id: String::from("zh-Hant"),
            title_sel: 1,
            ..Default::default()
        };
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        g.draw_title(&mut screen);
        assert!(g.modern_hd_text.is_none());
        let original = screen.read_pixels().to_vec();
        g.interface_mode = PLAYER_INTERFACE_HD.into();
        g.modern_hd_text = Some(ModernHDTextFrame { font: g.modern_hd_run_font(), ..Default::default() });
        let mut hd = Picture::new_image(LOGICAL_W, LOGICAL_H);
        g.draw_title(&mut hd);
        assert_eq!(g.modern_hd_text.as_ref().unwrap().runs.len(), 6, "三個選單項各兩個文字列");
        assert!(hd.read_pixels() != original.as_slice(), "HD 介面的選單畫面與原版相同");
    }

    /// `appendModernHDJSONLoadFrame` 與 `preflightModernHDTitleInterface` 的讀檔槽部分。
    #[test]
    fn json_load_frame_and_slot_preflight_follow_the_frozen_chrome() {
        if test_support::input("FD2_ASSET_PACK", "ui").is_none() {
            return;
        }
        let Some(assets) = load_native_load_slots_ui_assets().expect("load slots") else { return };
        if assets.hd.is_none() {
            return;
        }
        let mut g =
            Game { title_phase: String::from("loadslots"), native_load_slots_ui: Some(assets), ..Default::default() };
        assert!(g.preflight_modern_hd_title_interface().is_ok());
        // 沒有 HD 文字層：不加面板。
        g.append_modern_hd_json_load_frame();
        assert!(g.modern_hd_text.is_none());
        g.modern_hd_text = Some(ModernHDTextFrame::default());
        g.append_modern_hd_json_load_frame();
        let panels = &g.modern_hd_text.as_ref().unwrap().panels;
        assert_eq!(panels.len(), 1);
        assert!(panels[0].rect == rect(70, 35, 250, 160) && !panels[0].gold && panels[0].chrome.is_some());
        assert_eq!(panels[0].chrome.as_ref().unwrap().background, ColorRgba::default(), "JSON 外框的底色不是透明");
        // 外框改動：預檢與面板都拒收。
        g.modern_hd_text = Some(ModernHDTextFrame::default());
        g.native_load_slots_ui.as_mut().unwrap().hd.as_mut().unwrap().seal[0] ^= 1;
        assert!(g.preflight_modern_hd_title_interface().is_err());
        g.append_modern_hd_json_load_frame();
        assert!(g.modern_hd_text.as_ref().unwrap().panels.is_empty());
    }

    /// 原生四槽畫面在 HD 介面下的文字擷取：文字列進文字層、外框面板在 (5,112)–(315,198)；原版介面不加。
    #[test]
    fn native_load_slots_screen_captures_hd_text() {
        if test_support::input("FD2_ASSET_PACK", "ui").is_none() || !crate::test_support::cjk_font_available() {
            return;
        }
        let Some(assets) = load_native_load_slots_ui_assets().expect("load slots") else { return };
        if assets.hd.is_none() {
            return;
        }
        let mut g = Game {
            title_phase: String::from("loadslots"),
            native_load_slots_ui: Some(assets),
            font: Some(load_font().expect("font")),
            native_battle_glyphs: load_native_battle_name_assets().expect("glyphs").1,
            locale_id: String::from("zh-Hant"),
            ..Default::default()
        };
        let mut screen = Picture::new_image(LOGICAL_W, LOGICAL_H);
        // 原版介面：只有原生畫格，沒有文字層。
        assert!(g.draw_native_load_slots(&mut screen), "原生四槽畫面不可用");
        assert!(g.modern_hd_text.is_none());
        let native = screen.read_pixels().to_vec();
        crate::game::modern_hd_facility_test_support::enable_hd_text(&mut g);
        let mut hd = Picture::new_image(LOGICAL_W, LOGICAL_H);
        assert!(g.draw_native_load_slots(&mut hd));
        let text = g.modern_hd_text.as_ref().unwrap();
        assert!(!text.runs.is_empty(), "沒有擷取到 HD 文字列");
        assert_eq!(text.panels.len(), 1);
        assert!(text.panels[0].rect == rect(5, 112, 315, 198) && text.choices.is_empty());
        // 擷取到的字模不再畫原生像素（文字改由 HD 文字層畫），其餘的原生畫格不變。
        assert!(hd.read_pixels().iter().zip(&native).filter(|(a, b)| a != b).count() > 0, "HD 擷取沒有取代原生字模");
        assert!(hd.read_pixels().iter().any(|&b| b != 0), "原生畫格沒有畫");
    }
}
