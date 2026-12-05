//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_roster.go`（157 行）。
//!
//! #330 第三片：整備名冊的 HD 地圖人物（F2）。名冊計畫依美術層（`modernStoryPortraits`）或 HD 介面
//! （`interfaceMode == HD`）。
//!
//! #330 第六片：HD 介面的兩個欄位 `cursor`（HD 金框游標，`modern_hd_preparation_cursor.rs`）與 `native`（沒有主題時保留的
//! 原生選取格）。只開 HD 介面、沒有主題人物時，名冊的人物仍是原生圖，只有選取的那一格以原生配色重畫在新游標之下。

use super::*;

/// Go：`modern_hd_preparation_roster.go:11`
///
/// 簽名改寫：Go 的 `theme *modernStoryPortraitSet` 是指標，用來在顯示時確認主題沒被換掉（`plan.theme !=
/// g.modernStoryPortraits`）；Rust 以 `has_theme`（計畫是否依主題）加逐張記下計畫取用的 HD 人物圖（`Arc`）取代，顯示時
/// 比有無主題與位址（同 [`ModernFacilityRoster`]）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernPreparationRoster {
    pub(crate) has_theme: bool,
    pub(crate) units: Vec<ModernHDMapUnitDraw>,
    /// 與 `units` 逐筆成對的 HD 人物圖（有主題時）；沒有主題時 `units[0]` 是原生選取格，圖在 `native`。
    pub(crate) pictures: Vec<Arc<Picture>>,
    pub(crate) cursor: Option<Arc<ModernPreparationCursor>>,
    /// HD 像素（乘 6 的名冊座標）。
    pub(crate) cursor_rect: Rectangle,
    pub(crate) native: Option<Arc<ModernPreparationNativeCursorUnit>>,
}

impl Game {
    /// This plan consumes exactly the native raw selector keys, positions and cycle.
    /// A blank original group stays blank; an incomplete HD group retains native art.
    ///
    /// Go：`modern_hd_preparation_roster.go:20`，`func (g *Game) prepareModernHDPreparationRoster() *modernPreparationRoster`
    ///
    /// 簽名改寫：游標與原生選取格的快取在 `Game`，所以收 `&mut self`。有主題（F2）時每位成員一張 HD 人物；HD 介面沒有主題時
    /// 只有選取的那位以原生配色重畫（`native`），其餘成員不在計畫內（維持原生像素）。
    pub(crate) fn prepare_modern_hd_preparation_roster(&mut self) -> Option<ModernPreparationRoster> {
        if self.modern_story_portraits.is_none() && self.interface_mode != PLAYER_INTERFACE_HD {
            return None;
        }
        let ui = self.native_preparation_ui.as_ref()?;
        if ui.roster.is_none()
            || !self.prep_selecting
            || self.prep_confirm
            || self.prep_record_slots
            || self.native_class_ui_job.is_some()
            || self.camp.as_ref()?.node()?.r#type != "preparation"
            || self.prep_ids.is_empty()
            || self.prep_ids.len() as i64 > fdother::NATIVE_PREPARATION_ROSTER_MAXIMUM
            || self.prep_sel < 0
            || self.prep_sel >= self.prep_ids.len() as i64
        {
            return None;
        }
        let cycle = fdicon::native_frame_index(0, false, self.prep_idle_cycle, 0).ok()?;
        let mut plan = ModernPreparationRoster {
            has_theme: self.modern_story_portraits.is_some(),
            cursor: self.prepare_modern_hd_preparation_cursor(),
            ..Default::default()
        };
        if !plan.has_theme && plan.cursor.is_none() {
            return None;
        }
        if plan.cursor.is_some() {
            let (x, y) = fdother::native_preparation_roster_position(self.prep_sel, false, true).ok()?;
            plan.cursor_rect = rect(x * 6, y * 6, (x + 24) * 6, (y + 24) * 6);
        }
        for (i, id) in self.prep_ids.clone().iter().enumerate() {
            let unit = self.party_roster.get(id)?;
            if !unit.has_map_selector_key {
                return None;
            }
            let group = unit.map_selector_key;
            let bank = &self.native_preparation_ui.as_ref()?.roster.as_ref()?.units;
            let sprite = bank.sprite_for(group, 0, cycle).ok()?;
            if sprite.pixels.len() != 24 * 24 || sprite.mask.len() != sprite.pixels.len() {
                return None;
            }
            let selected = self.party_deploy.get(id).copied().unwrap_or(false);
            if !plan.has_theme {
                if i as i64 != self.prep_sel {
                    continue;
                }
                let sprite = sprite.clone();
                plan.native = Some(self.prepare_modern_hd_preparation_native_cursor_unit(&sprite, selected)?);
                let (x, y) = fdother::native_preparation_roster_position(i as i64, selected, false).ok()?;
                plan.units.push(ModernHDMapUnitDraw {
                    group,
                    frame: cycle,
                    rect: rect(x * 6, y * 6, (x + 24) * 6, (y + 24) * 6),
                    ..Default::default()
                });
                continue;
            }
            if !fdicon::native_source_group_has_pixels(group) {
                continue;
            }
            let theme = self.modern_story_portraits.as_ref()?;
            let picture = theme.map_sprites_hd.get(&group).and_then(|frames| frames.get(usize::try_from(cycle).ok()?));
            let picture = picture?.as_ref()?;
            if (picture.width, picture.height) != (144, 144) {
                return None;
            }
            let (x, y) = fdother::native_preparation_roster_position(i as i64, selected, false).ok()?;
            plan.pictures.push(picture.clone());
            plan.units.push(ModernHDMapUnitDraw {
                group,
                frame: cycle,
                rect: rect(x * 6, y * 6, (x + 24) * 6, (y + 24) * 6),
                palette_band: !selected,
                ..Default::default()
            });
        }
        Some(plan)
    }

    /// Go：`modern_hd_preparation_roster.go:93`，`func (g *Game) drawModernHDPreparationRoster(screen *ebiten.Image, capture *modernHDIndexedText) bool`
    ///
    /// 簽名改寫：`capture` 是共用把手（`beginModernHDPreparationText` 的擷取，沒有 HD 文字層時是 `None`）。
    /// 有主題時原生畫格不畫名冊人物，HD 人物由 `append_preparation_roster_layers` 疊在畫格上；沒有主題而有 HD 游標時，
    /// 原生畫格只畫被選取的那一格（`drawUnits = plan.native != nil`），讓它蓋在新游標之下（還原原版「游標在人物之前」的遮蔽）。
    /// 游標照原生畫，除非有 HD 游標（`drawCursor = plan.cursor == nil`）。背景沒有畫成城鎮場景時，擷取先清空，畫完原生
    /// 畫格後把擷取的文字列併進 `modernHDText.runs`。
    pub(crate) fn draw_modern_hd_preparation_roster(
        &mut self,
        screen: &mut Picture,
        capture: Option<&ModernHDIndexedText>,
    ) -> bool {
        let Some(plan) = self.prepare_modern_hd_preparation_roster() else {
            return false;
        };
        let (draw_units, draw_cursor) = (plan.native.is_some(), plan.cursor.is_none());
        let town = self.prep_town_source.clone();
        let source = self.prep_prompt_source.clone();
        let mut compose =
            |g: &mut Game, source: &[u8]| g.compose_native_preparation_on_parts(source, draw_units, draw_cursor);
        if !self.draw_modern_hd_preparation_background(screen, town.as_deref(), &source, &mut compose, capture) {
            if let Some(capture) = capture {
                capture.lock().runs.clear();
            }
            let (frame, ok) = self.compose_native_preparation_stable_frame_parts(draw_units, draw_cursor);
            if !ok {
                return false;
            }
            self.present_native_class_frame(screen, &frame);
            if let (Some(capture), Some(text)) = (capture, self.modern_hd_text.as_ref()) {
                text.runs.extend(capture.lock().runs.clone());
            }
        }
        self.preparation_roster_hd = Some(plan);
        true
    }

    /// Go：`modern_hd_preparation_roster.go:121`，`func (p *modernHDPresentation) drawModernHDPreparationRoster(screen ebiten.FinalScreen, geometry ebiten.GeoM, brightness float64)`
    ///
    /// 簽名改寫：產生 `AboveGame` 圖層（取代直接畫到最終畫面）。HD 游標（144×144 程式材質，最近鄰）貼到 48×48 的邏輯矩形；
    /// 有原生選取格時再貼它並結束（`units` 只有那一格）；否則每位成員一張 144×144 的 HD 圖貼到 48×48 的邏輯矩形
    /// （Go `Scale(1/3)`＋`Translate(rect.Min/3)`，線性濾鏡）；沒出戰的成員乘 `ColorScale(0.55, 0.55, 0.6, 1)`，外殼只有
    /// 一致亮度，所以先在 CPU 乘好（`FacilityLayerCache::tinted`）。隱藏條件照 Go：整備選人階段以外、確認、記錄槽、
    /// 有轉場工作、暫時介面或玩家狀態窗開著都不畫。`plan.theme != g.modernStoryPortraits` 改成比有無主題與逐張人物圖的 `Arc` 位址。
    pub(crate) fn append_preparation_roster_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let Some(plan) = self.preparation_roster_hd.as_ref() else {
            return;
        };
        if plan.has_theme != self.modern_story_portraits.is_some()
            || !self.prep_selecting
            || self.prep_confirm
            || self.prep_record_slots
            || self.native_class_ui_job.is_some()
            || self.transient_ui
            || self.native_player_status.is_some()
        {
            return;
        }
        let brightness = brightness.clamp(0.0, 1.0);
        let place = |picture: &Arc<Picture>, area: Rectangle| WindowLayer {
            image: picture.clone(),
            source: None,
            // 邏輯座標是 HD 座標的三分之一；名冊格都落在整數邏輯像素（`x * 6 / 3`）。
            rect: rect(area.min.x / 3, area.min.y / 3, area.max.x / 3, area.max.y / 3),
            band: WindowLayerBand::BelowPortrait,
            brightness,
        };
        if let Some(cursor) = &plan.cursor {
            layers.push(place(&cursor.picture, plan.cursor_rect));
        }
        if let Some(native) = &plan.native {
            if let Some(unit) = plan.units.first() {
                layers.push(place(&native.picture, unit.rect));
            }
            return;
        }
        let Some(set) = self.modern_story_portraits.as_ref() else {
            return;
        };
        let current = plan.units.len() == plan.pictures.len()
            && plan.units.iter().zip(&plan.pictures).all(|(unit, picture)| {
                set.map_sprites_hd
                    .get(&unit.group)
                    .and_then(|frames| frames.get(usize::try_from(unit.frame).ok()?))
                    .and_then(|frame| frame.as_ref())
                    .is_some_and(|now| Arc::ptr_eq(now, picture))
            });
        if !current {
            return;
        }
        for (unit, picture) in plan.units.iter().zip(&plan.pictures) {
            let image = if unit.palette_band {
                self.modern_hd_layer_cache.tinted(picture, [0.55, 0.55, 0.6])
            } else {
                picture.clone()
            };
            layers.push(place(&image, unit.rect));
        }
    }
}
