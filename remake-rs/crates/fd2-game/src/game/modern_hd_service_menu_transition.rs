//! Go 來源：`remake/cmd/fd2/modern_hd_service_menu_transition.go`（252 行）。
//!
//! #330 第五片：商店與教會服務選單的開收轉場綁定（`bindModernFacilityServiceMenu`）與 HD 繪製
//! （`drawModernHDFacilityServiceMenu`）。綁定在原生工作公開之前執行，只讀字型與狀態，忠實模式也照 Go 執行
//! （拿掉過去的 `facility-hd-precompute-faithful-skip` 提前返回）；描述不改原生畫格、時序與延續。
//! 繪製只在 HD 美術（F2）或 HD 文字層開著時有作用。
//!
//! Go 的描述記 `shopJob`／`churchJob` 指標，繪製時比對 `job != d.shopJob || job.serviceMenu != d`。Rust 的描述由工作持有
//! （`NativeClassUIJob::service_menu`、`NativeChurchUIJob::service_menu`），身分隱含在持有關係，不另存工作指標。

use super::*;

/// Go：`modern_hd_service_menu_transition.go:14`
///
/// 簽名改寫：`font` 是 [`FacilityFontId`]；`palette` 是 256 色的 `Vec`；`shopJob`、`churchJob` 不保存（見檔頭）；
/// `icon_sources`、`icons` 是 Go 的 `iconSources`、`icons`（以 `Arc` 共用）。
///
/// 不 derive `Debug`／`Clone`：欄位含整份畫格與凍結來源，只由工作持有一份。
#[derive(Default)]
pub(crate) struct NativeServiceMenuPresentation {
    pub(crate) owner: String,
    pub(crate) locale: String,
    pub(crate) variant: i64,
    pub(crate) resource: i64,
    pub(crate) closing: bool,
    pub(crate) font: FacilityFontId,
    pub(crate) palette: Vec<ColorRgba>,
    pub(crate) source: ModernChurchConfirmationSource,
    pub(crate) cells: [fdother::RawCell; 4],
    pub(crate) raw_frames: Vec<Vec<u8>>,
    pub(crate) chrome: Option<ModernHDDialogueChrome>,
    pub(crate) icon_sources: [Option<Arc<ModernHDServiceIcon>>; 4],
    pub(crate) icons: [Option<Arc<ModernHDServiceIcon>>; 4],
    pub(crate) last_draw: Option<ModernChurchConfirmationDraw>,
}

impl Game {
    /// Go：`modern_hd_service_menu_transition.go:31`，`func (g *Game) bindModernFacilityServiceMenu(shopJob *nativeClassUIJob, churchJob *nativeChurchUIJob, closing bool) *nativeServiceMenuPresentation`
    ///
    /// 簽名改寫：兩個工作收共享借用（Go 只讀 `frames`／`restore`，另存指標供 HD 繪製比對身分；Rust 的描述由工作持有，
    /// 不另存）。
    ///
    /// 忠實模式也照 Go 執行（只看字型與狀態，不看 HD 開關）；任何一項核對不符回 `None`，工作維持原樣。
    pub(crate) fn bind_modern_facility_service_menu(
        &mut self,
        shop_job: Option<&NativeClassUIJob>,
        church_job: Option<&NativeChurchUIJob>,
        closing: bool,
    ) -> Option<NativeServiceMenuPresentation> {
        let class_ui = self.native_class_ui.as_ref()?;
        let font = self.font.as_ref()?;
        if font.sf.is_none() || font.indexed_hd.is_some() {
            return None;
        }
        let node = self.camp.as_ref()?.node()?;
        if self.native_shop_ui_job.is_some()
            || self.native_class_ui_job.is_some()
            || self.native_church_ui_job.is_some()
        {
            return None;
        }
        let mut d = NativeServiceMenuPresentation {
            owner: node.r#type.clone(),
            locale: self.locale_id.clone(),
            font: FacilityFontId::of(Some(font)),
            closing,
            ..Default::default()
        };
        let compose;
        let (frames, restore): (&[Vec<u8>], &[u8]);
        match d.owner.as_str() {
            "shop" => {
                let (a, _, _, ok) = self.native_shop_state();
                let expected = [(1, 12), (3, 29), (5, 63)]
                    .iter()
                    .find(|(v, _)| *v == self.native_shop_variant)
                    .map_or(0, |(_, r)| *r);
                let a = a.filter(|_| ok)?;
                let shop_job = shop_job?;
                if church_job.is_some()
                    || self.native_shop_mode != "menu"
                    || node.native_hub_variant != self.native_shop_variant
                    || a.resource_id != expected
                {
                    return None;
                }
                (d.variant, d.resource) = (self.native_shop_variant, a.resource_id);
                compose = FacilityProducer::ShopStable;
                for i in 0..d.cells.len() {
                    d.cells[i] = a.service_cells[i][0].clone();
                }
                (frames, restore) = (&shop_job.frames, &shop_job.restore);
            }
            "church" => {
                let church_job = church_job?;
                if shop_job.is_some() || self.church_mode != "menu" || class_ui.entries.len() <= 10 {
                    return None;
                }
                d.resource = 14;
                compose = FacilityProducer::ChurchSource;
                for i in 0..d.cells.len() {
                    let c = &class_ui.entries[3 + 2 * i];
                    d.cells[i] = fdother::RawCell { width: c.width, height: c.height, pixels: c.pixels.clone() };
                }
                (frames, restore) = (&church_job.frames, &church_job.restore);
            }
            _ => return None,
        }
        if d.cells.iter().any(|c| c.width != 24 || c.height != 20 || c.pixels.len() != 480) {
            return None;
        }
        let (frames, restore) = (frames.to_vec(), restore.to_vec());
        let (palette, ok) = preparation_cursor_palette(&class_ui.palette);
        if !ok {
            return None;
        }
        d.palette = palette;
        let owner = d.owner.clone();
        let (source, ok) =
            self.capture_modern_facility_confirmation_source(&owner, &mut |g| g.compose_facility_producer(compose));
        if !ok {
            return None;
        }
        d.source = source;
        let chrome = match self.prepare_modern_hd_facility_dialogue() {
            Ok(Some(h)) if facility_dialogue_border_visible(&d.source.raw, &h.borders[1]) => h.chrome.clone(),
            _ => return None,
        };
        d.chrome = chrome;
        if frames.len() != 4 || closing && restore != d.source.raw || !closing && !restore.is_empty() {
            return None;
        }
        for (i, frame) in frames.iter().enumerate() {
            let (raw, _) = d.compose(i as i64, false);
            if raw.pixels != *frame {
                return None;
            }
            d.raw_frames.push(frame.clone());
        }
        Some(d)
    }
}

impl NativeServiceMenuPresentation {
    /// All four entries are normal cells. Preserve native signed division and order.
    ///
    /// Go：`modern_hd_service_menu_transition.go:101`，`func (d *nativeServiceMenuPresentation) compose(index int, hd bool) (p modernChurchConfirmationFrame, ok bool)`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    ///
    /// 簽名改寫：`&self`（Go 只讀接收者）。
    pub(crate) fn compose(&self, index: i64, hd: bool) -> (ModernChurchConfirmationFrame, bool) {
        let mut p = ModernChurchConfirmationFrame::default();
        if !(0..=4).contains(&index) || index == 4 && !self.closing {
            return (p, false);
        }
        (p.pixels, p.mask) = (self.source.raw.clone(), self.source.mask.clone());
        if hd {
            p.pixels = self.source.hd.clone();
            p.runs = self.source.runs.clone();
            p.panels = vec![ModernHDDialoguePanel {
                chrome: self.chrome.clone(),
                rect: Rectangle { min: Point { x: 5, y: 112 }, max: Point { x: 315, y: 198 } },
                gold: true,
                ..Default::default()
            }];
        }
        p.name = String::from("restore");
        if index == 4 {
            return (p, true);
        }
        p.name = String::from("menu");
        let divisor = if self.closing { index + 1 } else { 4 - index };
        for (option, offset) in [-39i64, -13, 13, 39].into_iter().enumerate() {
            let cell = &self.cells[option];
            let x0 = 240 + offset / divisor;
            if cell.blit_at(&mut p.pixels, 320, x0, 169).is_err() {
                return (p, false);
            }
            for y in 0..20i64 {
                for x in 0..24i64 {
                    if cell.pixels[(y * 24 + x) as usize] != 0 {
                        p.mask[((169 + y) * 320 + x0 + x) as usize] = 255;
                    }
                }
            }
        }
        (p, true)
    }
}

impl Game {
    /// Go：`modern_hd_service_menu_transition.go:131`，`func (g *Game) modernServiceMenuIcons(d *nativeServiceMenuPresentation, index int) ([]modernHDServiceIconPlacement, bool)`
    ///
    /// 簽名改寫：失敗回 `None`。四個選項的 HD 圖示取自主題的 `uiServiceIcons`（40 張），來源圖的透明度改由原生
    /// 索引 0 的寫入決定，不看圖色；重建的圖示快取在描述裡（`icons`、`icon_sources`）。Rust 的主題載入器未移植圖示
    /// （見 `modern_hd_service_icons.rs`），沒有 40 張時等同 Go 載入沒有圖示的主題，回 `None`。
    pub(crate) fn modern_service_menu_icons(
        &self,
        d: &mut NativeServiceMenuPresentation,
        index: i64,
    ) -> Option<Vec<ModernHDServiceIconPlacement>> {
        if index == 4 {
            return Some(Vec::new());
        }
        let set = self.interface_asset_theme()?;
        if set.ui_service_icons.len() != 40 || d.palette.get(74) != Some(&ColorRgba { r: 40, g: 69, b: 138, a: 255 }) {
            return None;
        }
        let divisor = if d.closing { index + 1 } else { 4 - index };
        let mut placements = Vec::new();
        for (option, offset) in [-39i64, -13, 13, 39].into_iter().enumerate() {
            let c = &d.cells[option];
            let source = set.ui_service_icons.get(&[d.resource, 3 + 2 * option as i64])?.clone();
            if source.native != modern_ui_raw_description(3 + 2 * option as i64, c)
                || source.picture.bounds() != rect(0, 0, 144, 120)
                || sha256_bytes(source.picture.read_pixels()) != source.digest
            {
                return None;
            }
            let rebuilt = !d.icon_sources[option].as_ref().is_some_and(|known| Arc::ptr_eq(known, &source))
                || d.icons[option].is_none();
            if rebuilt {
                // Derive coverage from literal index-zero writes, never from image colors.
                let mut picture = (*source.picture).clone();
                for y in 0..120usize {
                    for x in 0..144usize {
                        if c.pixels[(y / 6) * 24 + x / 6] == 0 {
                            let at = (y * 144 + x) * 4;
                            picture.pix[at..at + 4].fill(0);
                        }
                    }
                }
                let digest = sha256_bytes(&picture.pix);
                d.icon_sources[option] = Some(source.clone());
                d.icons[option] = Some(Arc::new(ModernHDServiceIcon {
                    native: source.native.clone(),
                    picture: Arc::new(picture),
                    digest,
                }));
            }
            let icon = d.icons[option].as_ref().expect("上面已建立").clone();
            if sha256_bytes(icon.picture.read_pixels()) != icon.digest {
                return None;
            }
            placements.push(ModernHDServiceIconPlacement {
                icon,
                origin: Point { x: 240 + offset / divisor, y: 169 },
                clip: Rectangle::default(),
            });
        }
        Some(placements)
    }

    /// Go：`modern_hd_service_menu_transition.go:182`，`func (g *Game) drawModernHDFacilityServiceMenu(screen *ebiten.Image, d *nativeServiceMenuPresentation) bool`
    ///
    /// 簽名改寫：商店的描述在 `native_shop_ui_job`，教會主選單的描述在 `native_church_ui_job`（另一個工作型別，由
    /// [`Game::draw_modern_hd_church_service_menu`] 處理）。描述從工作取出、畫完放回。
    pub(crate) fn draw_modern_hd_shop_service_menu(&mut self, screen: &mut Picture) -> bool {
        let Some(job) = self.native_shop_ui_job.as_mut() else {
            return false;
        };
        let Some(mut d) = job.service_menu.take() else {
            return false;
        };
        let ok = self.draw_modern_hd_facility_service_menu(screen, &mut d, true);
        if let Some(job) = self.native_shop_ui_job.as_mut() {
            job.service_menu = Some(d);
        }
        ok
    }

    /// 教會主選單的 `drawModernHDFacilityServiceMenu`（描述在 `native_church_ui_job`）。
    pub(crate) fn draw_modern_hd_church_service_menu(&mut self, screen: &mut Picture) -> bool {
        let Some(job) = self.native_church_ui_job.as_mut() else {
            return false;
        };
        let Some(mut d) = job.service_menu.take() else {
            return false;
        };
        let ok = self.draw_modern_hd_facility_service_menu(screen, &mut d, false);
        if let Some(job) = self.native_church_ui_job.as_mut() {
            job.service_menu = Some(d);
        }
        ok
    }

    fn draw_modern_hd_facility_service_menu(
        &mut self,
        screen: &mut Picture,
        d: &mut NativeServiceMenuPresentation,
        shop_slot: bool,
    ) -> bool {
        d.last_draw = None;
        // 忠實模式（沒有 HD 美術也沒有 HD 文字）每幀都在這裡結束；其餘檢查都只回 false，提前結束不改結果。
        if self.modern_story_portraits.is_none() && self.modern_hd_text.is_none() {
            return false;
        }
        let Some(node) = self.camp.as_ref().and_then(|camp| camp.node()) else {
            return false;
        };
        if self.native_class_ui.is_none()
            || node.r#type != d.owner
            || self.locale_id != d.locale
            || !d.font.is(self.font.as_ref())
            || self.native_class_ui_job.is_some()
            || self.facility_view_blocked()
            || d.chrome.is_none()
        {
            return false;
        }
        let hub_variant = node.native_hub_variant;
        let (frames, restore, index): (&[Vec<u8>], &[u8], i64);
        if d.owner == "shop" {
            let Some(job) = self.native_shop_ui_job.as_ref().filter(|_| shop_slot) else {
                // 描述取出時工作欄位仍在；沒有工作代表呼叫端錯誤。
                return false;
            };
            if self.native_church_ui_job.is_some()
                || self.native_shop_mode != "menu"
                || self.native_shop_variant != d.variant
                || hub_variant != d.variant
            {
                return false;
            }
            (frames, restore, index) = (&job.frames, &job.restore, job.frame);
        } else if d.owner == "church" {
            let Some(job) = self.native_church_ui_job.as_ref().filter(|_| !shop_slot) else {
                return false;
            };
            if self.native_shop_ui_job.is_some() || self.church_mode != "menu" {
                return false;
            }
            (frames, restore, index) = (&job.frames, &job.restore, job.frame);
        } else {
            return false;
        }
        let (palette, ok) = preparation_cursor_palette(&self.native_class_ui.as_ref().unwrap().palette);
        if !ok || palette != d.palette || frames.len() != 4 || !(0..=4).contains(&index) {
            return false;
        }
        if index < 4 {
            if d.raw_frames.get(index as usize) != Some(&frames[index as usize]) {
                return false;
            }
        } else if !d.closing || restore != d.source.raw {
            return false;
        }
        let (ui, art) = (self.modern_hd_text.is_some(), self.modern_story_portraits.is_some());
        let (p, ok) = d.compose(index, ui);
        if !ok {
            return false;
        }
        let mut icons = Vec::new();
        if ui {
            match self.modern_service_menu_icons(d, index) {
                Some(placements) => icons = placements,
                None => {
                    // 清冊宣告了 HD 圖示而 Rust 沒載入時失敗即關閉；沒有宣告時等同 Go 載入沒有圖示的主題。
                    if let Some(set) = self.interface_asset_theme() {
                        self.guard_unloaded_ui_icons(set);
                    }
                    return false;
                }
            }
        }
        if art {
            if !self.present_modern_facility_scene_frame(screen, d.resource, &p.pixels, &p.mask) {
                return false;
            }
        } else {
            self.present_native_class_frame(screen, &p.pixels);
        }
        if ui {
            let text = self.modern_hd_text.as_mut().expect("ui 為真時文字框存在");
            text.runs.extend(p.runs);
            text.panels.extend(p.panels);
            text.service_icons = icons;
        }
        d.last_draw = Some(ModernChurchConfirmationDraw {
            frame: index,
            phase: p.name,
            interface_hd: ui,
            art_hd: art,
            ..Default::default()
        });
        true
    }
}

#[cfg(test)]
#[path = "modern_hd_service_menu_transition_test.rs"]
mod tests;
