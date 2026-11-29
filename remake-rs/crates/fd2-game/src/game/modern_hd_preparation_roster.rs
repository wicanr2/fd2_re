//! Go 來源：`remake/cmd/fd2/modern_hd_preparation_roster.go`（157 行）。
//!
//! #330 第三片：整備名冊的 HD 地圖人物（F2）。名冊計畫只依美術層（`modernStoryPortraits`）；Go 另有兩個只在 HD 介面
//! （`interfaceMode == HD`）才有的欄位，`cursor`（HD 金框游標）與 `native`（沒有主題時保留的原生選取格），
//! 屬 #330 下一片，Rust 的計畫不保存它們，遇到 HD 介面時 `todo!`。

use super::*;

/// Go：`modern_hd_preparation_roster.go:11`
///
/// 簽名改寫：Go 的 `theme *modernStoryPortraitSet` 是指標，用來在顯示時確認主題沒被換掉（`plan.theme !=
/// g.modernStoryPortraits`）；Rust 逐張記下計畫取用的 HD 人物圖（`Arc`），顯示時比位址（同 [`ModernFacilityRoster`]）。
/// `cursor`、`cursorRect`、`native` 只在 HD 介面有值（#330 下一片）。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernPreparationRoster {
    pub(crate) units: Vec<ModernHDMapUnitDraw>,
    /// 與 `units` 逐筆成對的 HD 人物圖。
    pub(crate) pictures: Vec<Arc<Picture>>,
}

impl Game {
    /// This plan consumes exactly the native raw selector keys, positions and cycle.
    /// A blank original group stays blank; an incomplete HD group retains native art.
    ///
    /// Go：`modern_hd_preparation_roster.go:20`，`func (g *Game) prepareModernHDPreparationRoster() *modernPreparationRoster`
    ///
    /// 只開 F2（有主題、介面固定原版）時 `plan.cursor` 與 `plan.native` 都是 nil，`plan.theme` 非 nil。HD 介面開著
    /// （`interfaceMode == HD`）才會有游標與原生選取格，那是 #330 下一片，`todo!`。
    pub(crate) fn prepare_modern_hd_preparation_roster(&self) -> Option<ModernPreparationRoster> {
        if self.modern_story_portraits.is_none() && self.interface_mode != PLAYER_INTERFACE_HD {
            return None;
        }
        let ui = self.native_preparation_ui.as_ref()?;
        let bank = &ui.roster.as_ref()?.units;
        if !self.prep_selecting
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
        if self.interface_mode == PLAYER_INTERFACE_HD {
            // `prepareModernHDPreparationCursor`（HD 金框游標）與沒有主題時的原生選取格。
            todo!("r6:modern_hd_preparation_roster.go:prepareModernHDPreparationRoster 的 HD 介面分支（#330 下一片）");
        }
        let theme = self.modern_story_portraits.as_ref()?;
        let mut plan = ModernPreparationRoster::default();
        for (i, id) in self.prep_ids.iter().enumerate() {
            let unit = self.party_roster.get(id)?;
            if !unit.has_map_selector_key {
                return None;
            }
            let group = unit.map_selector_key;
            let sprite = bank.sprite_for(group, 0, cycle).ok()?;
            if sprite.pixels.len() != 24 * 24 || sprite.mask.len() != sprite.pixels.len() {
                return None;
            }
            if !fdicon::native_source_group_has_pixels(group) {
                continue;
            }
            let picture = theme.map_sprites_hd.get(&group).and_then(|frames| frames.get(usize::try_from(cycle).ok()?));
            let picture = picture?.as_ref()?;
            if (picture.width, picture.height) != (144, 144) {
                return None;
            }
            let selected = self.party_deploy.get(id).copied().unwrap_or(false);
            let (x, y) = fdother::native_preparation_roster_position(i as i64, selected, false).ok()?;
            plan.units.push(ModernHDMapUnitDraw {
                group,
                frame: cycle,
                rect: rect(x * 6, y * 6, (x + 24) * 6, (y + 24) * 6),
                palette_band: !selected,
                ..Default::default()
            });
            plan.pictures.push(picture.clone());
        }
        Some(plan)
    }

    /// Go：`modern_hd_preparation_roster.go:93`，`func (g *Game) drawModernHDPreparationRoster(screen *ebiten.Image, capture *modernHDIndexedText) bool`
    ///
    /// 簽名改寫：`capture` 是共用把手（`beginModernHDPreparationText` 的擷取，F2 沒有 HD 文字層時是 `None`）。
    /// 原生畫格不畫名冊人物（`drawUnits = plan.native != nil` 為 false），HD 人物由 `append_preparation_roster_layers`
    /// 疊在畫格上；游標照原生畫（`drawCursor = plan.cursor == nil` 為 true）。背景沒有畫成城鎮場景時，擷取先清空，畫完原生
    /// 畫格後把擷取的文字列併進 `modernHDText.runs`。
    pub(crate) fn draw_modern_hd_preparation_roster(
        &mut self,
        screen: &mut Picture,
        capture: Option<&ModernHDIndexedText>,
    ) -> bool {
        let Some(plan) = self.prepare_modern_hd_preparation_roster() else {
            return false;
        };
        let town = self.prep_town_source.clone();
        let source = self.prep_prompt_source.clone();
        let mut compose = |g: &mut Game, source: &[u8]| g.compose_native_preparation_on_parts(source, false, true);
        if !self.draw_modern_hd_preparation_background(screen, town.as_ref(), &source, &mut compose, capture) {
            if let Some(capture) = capture {
                capture.lock().runs.clear();
            }
            let (frame, ok) = self.compose_native_preparation_stable_frame_parts(false, true);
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
    /// 簽名改寫：產生 `AboveGame` 圖層（取代直接畫到最終畫面）。每位成員一張 144×144 的 HD 圖貼到 48×48 的邏輯矩形
    /// （Go `Scale(1/3)`＋`Translate(rect.Min/3)`，線性濾鏡）；沒出戰的成員乘 `ColorScale(0.55, 0.55, 0.6, 1)`，外殼只有
    /// 一致亮度，所以先在 CPU 乘好（`FacilityLayerCache::tinted`）。隱藏條件照 Go：整備選人階段以外、確認、記錄槽、
    /// 有轉場工作、暫時介面或玩家狀態窗開著都不畫。`plan.theme != g.modernStoryPortraits` 改成逐張比人物圖的 `Arc` 位址。
    pub(crate) fn append_preparation_roster_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let (Some(plan), Some(set)) = (self.preparation_roster_hd.as_ref(), self.modern_story_portraits.as_ref())
        else {
            return;
        };
        if !self.prep_selecting
            || self.prep_confirm
            || self.prep_record_slots
            || self.native_class_ui_job.is_some()
            || self.transient_ui
            || self.native_player_status.is_some()
        {
            return;
        }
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
        let brightness = brightness.clamp(0.0, 1.0);
        for (unit, picture) in plan.units.iter().zip(&plan.pictures) {
            // 邏輯座標是 HD 座標的三分之一；名冊格都落在整數邏輯像素（`x * 6 / 3`）。
            let (x, y) = (unit.rect.min.x / 3, unit.rect.min.y / 3);
            let image = if unit.palette_band {
                self.modern_hd_layer_cache.tinted(picture, [0.55, 0.55, 0.6])
            } else {
                picture.clone()
            };
            layers.push(WindowLayer {
                image,
                source: None,
                rect: rect(x, y, x + 48, y + 48),
                band: WindowLayerBand::AboveGame,
                brightness,
            });
        }
    }
}
