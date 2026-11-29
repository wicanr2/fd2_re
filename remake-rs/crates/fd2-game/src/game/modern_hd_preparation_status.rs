//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_status.go`（81 行）。
//!
//! #330 第六片：整備名冊右上的選取成員狀態面板（223×86 的原生面板，六倍重繪）：標籤與血條取自
//! `prepareModernHDItemPanelValues`，上半部圖示取自主題的面板圖示（`uiPanelIcons`）。主題沒有那十張圖示時不畫 HD 面板
//! （Go：`modernHDItemPanelIconSources` 回錯誤，函式回 nil），保留原生面板。只依 HD 文字層。

use sha2::{Digest as _, Sha256};

use super::*;

/// Go：`modern_hd_preparation_status.go:13`
///
/// `key` 是 Go 的 `json.Marshal` 後的 SHA-256；Rust 是自己的位元組序列（只與自己比對）。`font` 是 Go 的 `*Font` 指標，
/// 以 [`FacilityFontId`] 取代；`theme` 指標由 `key` 內的圖示摘要取代。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDPreparationStatus {
    pub(crate) key: [u8; 32],
    pub(crate) font: FacilityFontId,
    pub(crate) chrome: Arc<ModernHDItemPanelChrome>,
    pub(crate) values: Arc<ModernHDItemPanelValues>,
}

impl Game {
    /// Use the same native record as RenderNativeItemPanelData, without manufacturing
    /// an item list or treating its base icon as a character portrait.
    ///
    /// Go：`modern_hd_preparation_status.go:21`，`func (g *Game) prepareModernHDPreparationStatus(ui *nativePreparationUIAssets) *modernHDPreparationStatus`
    ///
    /// 簽名改寫：`ui` 取 `native_preparation_ui`；快取鍵（原生畫格、能力值、圖示的封印）與字型身分都沒變就回同一份，每幀只
    /// 做雜湊、不重畫 223×86 的六倍面板。
    pub(crate) fn prepare_modern_hd_preparation_status(&mut self) -> Option<Arc<ModernHDPreparationStatus>> {
        let Self { native_preparation_ui, native_class_ui, font, camp, modern_hd_text, party_roster, .. } = self;
        let (ui, class_ui) = (native_preparation_ui.as_ref()?, native_class_ui.as_ref()?);
        let roster = ui.roster.as_ref()?;
        if modern_hd_text.is_none()
            || font.as_ref()?.sf.is_none()
            || !self.prep_selecting
            || self.prep_confirm
            || self.prep_record_slots
            || self.native_class_ui_job.is_some()
            || camp.as_ref()?.node()?.r#type != "preparation"
            || self.prep_sel < 0
            || self.prep_sel >= self.prep_ids.len() as i64
            || self.prep_prompt_source.len() != 64000
            || roster.upper_right.width != 223
            || roster.upper_right.height != 86
            || roster.upper_right.pixels != ui.status.item_panel_upper.pixels
        {
            return None;
        }
        let unit = party_roster.get(&self.prep_ids[self.prep_sel as usize])?;
        let record = battle::native_item_panel_record_for_unit(Some(unit)).ok()?;
        let d = ItemPanelSource {
            record: &record,
            base: &self.prep_prompt_source,
            item_rows: &[],
            assets: &ui.status,
            command_ids: &[],
            command_book: &[],
        };
        let set = interface_theme(
            &self.interface_mode,
            self.modern_story_portraits.as_ref(),
            self.modern_theme_cache.as_ref(),
            self.modern_story_portraits.as_ref(),
        );
        let sources = modern_hd_item_panel_icon_sources(Some(&d), set).ok()?;
        let palette = &class_ui.palette;
        let key: [u8; 32] = {
            let mut h = Sha256::new();
            h.update(modern_hd_item_panel_source_seal(&d, palette));
            h.update(modern_hd_item_panel_values_seal(&d, palette));
            for (native, digest) in &sources {
                h.update(native.index.to_le_bytes());
                h.update(native.pixels_sha256.as_bytes());
                h.update(digest);
            }
            h.finalize().into()
        };
        if let Some(h) = self.prep_status_hd.as_ref()
            && h.key == key
            && h.font.is(font.as_ref())
        {
            return Some(h.clone());
        }
        let chrome = prepare_modern_hd_item_panel_chrome(&d, palette, None).ok()?;
        let values = prepare_modern_hd_item_panel_values(&d, palette, font.as_mut(), None).ok()?;
        let mut picture = (*values.picture).clone();
        // 只需要面板圖示表來貼上半部的圖示；暫存集合只借用同一批 `Arc`（`set` 不能跨過可變借用 `font`）。
        let icons = ModernStoryPortraitSet { ui_panel_icons: set?.ui_panel_icons.clone(), ..Default::default() };
        paint_modern_hd_item_panel_upper_icons(&mut picture, &d, &icons).ok()?;
        let h = Arc::new(ModernHDPreparationStatus {
            key,
            font: FacilityFontId::of(font.as_ref()),
            chrome,
            values: Arc::new(ModernHDItemPanelValues { seal: key, picture: Arc::new(picture) }),
        });
        self.prep_status_hd = Some(h.clone());
        Some(h)
    }

    /// Go：`modern_hd_preparation_status.go:74`，`func (g *Game) appendModernHDPreparationStableLayers(ui *nativePreparationUIAssets)`
    ///
    /// 整備穩定畫面的 HD 層：對話框（確認與必要角色提示的外框、按鈕與 75 號頭像）、人數面板、狀態面板。
    pub(crate) fn append_modern_hd_preparation_stable_layers(&mut self) {
        self.append_modern_hd_preparation_dialogue();
        self.append_modern_hd_preparation_counts();
        let Some(h) = self.prepare_modern_hd_preparation_status() else {
            return;
        };
        if let Some(text) = self.modern_hd_text.as_mut() {
            text.panels.push(ModernHDDialoguePanel {
                chrome: Some(h.chrome.frames[1].clone()),
                values: Some(h.values.clone()),
                rect: h.chrome.art[1],
                status: true,
                ..Default::default()
            });
        }
    }
}
