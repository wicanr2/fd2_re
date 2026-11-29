//! 教會各模式的穩定畫格合成與呈現。
//!
//! Go 的 `drawNativeChurchStatus`、`drawNativeChurchRoster` 等各模式繪製在 Rust 合成一個依 `church_mode`
//! 分派的 `compose_church_panel`。與 Go 相同，原生教會畫面不另畫 `g.msg`（Go 只在戰場短訊畫它）。

use super::*;

impl Game {
    /// 教會各模式的穩定畫面。
    ///
    /// Go 的 `drawNativeChurchMenu`（`native_church_ui.go:237`）、`drawNativeClassList`（`native_class_ui.go:146`）、
    /// `drawNativeClassConfirmation`（`:199`）、`drawNativeChurchRoster`（`native_church_roster_ui.go:59`）、
    /// `drawNativeChurchTransferItem`／`TransferFull`（`native_church_transfer_ui.go:61`、`:142`）與
    /// `drawNativeChurchReviveList`／`Confirmation`／`Message`（`native_church_revive_ui.go:80`、`:151`、`:260`）都經
    /// `drawModernHDFacilityFrame(screen, compose, true)`：F2 帶配對場景與神官頭像時以 HD 場景呈現（遮罩取原生寫入），
    /// 否則照原版畫格。`status_view`、`status_commands` 是 Go 的 `drawNativeChurchStatus`，不經 HD 場景，先試 `drawModernHDUnitStatus`。
    pub(crate) fn draw_native_church_service(&mut self, screen: &mut Picture) {
        if matches!(
            self.church_mode.as_str(),
            "menu"
                | "class"
                | "class_confirm"
                | "status_roster"
                | "transfer_source"
                | "transfer_dest"
                | "transfer_item"
                | "transfer_full"
                | "revive"
                | "revive_confirm"
                | "revive_empty"
                | "revive_insufficient"
        ) {
            // `compose_church_panel` 失敗時 Go 的 `compose` 回 `false`、`drawModernHDFacilityFrame` 不畫（回 false），
            // 與先前 Rust 在失敗時不畫相同。
            self.draw_modern_hd_facility_frame(
                screen,
                |g: &mut Game| g.compose_church_panel().map_or_else(|_| (Vec::new(), false), |frame| (frame, true)),
                true,
            );
            return;
        }
        if matches!(self.church_mode.as_str(), "status_view" | "status_commands") {
            // Go `drawNativeChurchStatus`：HD 的狀態面板（`drawModernHDUnitStatus`，#331 第一片）成功就不畫原生畫格；
            // 沒有 HD 文字層（只開 HD 美術）時它只疊 HD 頭像並回 false，再畫原生畫格。
            let (source, ok) = self.compose_native_church_source_frame();
            let Some(palette) = self.native_class_ui.as_ref().map(|ui| ui.palette.clone()).filter(|_| ok) else {
                return;
            };
            let commands = self.church_mode == "status_commands";
            let mut data = self.church_status_data.take();
            let hd = self.draw_modern_hd_unit_status(screen, &source, data.as_mut(), commands, &palette);
            self.church_status_data = data;
            if hd {
                return;
            }
        }
        if let Ok(frame) = self.compose_church_panel() {
            self.present_native_class_frame(screen, &frame);
            // 名冊底圖只認 shop／church 的名冊模式（`modernFacilityRosterSource`），這些模式沒有。
            self.draw_modern_hd_facility_roster_underlay(screen, &frame);
        }
    }

    fn church_background(&self) -> Result<Vec<u8>> {
        let (background, valid) = self.compose_native_church_source_frame();
        if !valid {
            return Err(game_err!("缺少教會畫面"));
        }
        Ok(background)
    }

    pub(crate) fn compose_church_panel(&mut self) -> Result<Vec<u8>> {
        let mut background = self.church_background()?;
        let a = self.native_class_ui.as_ref().ok_or_else(|| game_err!("缺少教會素材"))?;
        let strings = a.strings.as_ref().ok_or_else(|| game_err!("缺少教會文字素材"))?;
        let font = a.font.as_ref().ok_or_else(|| game_err!("缺少教會字型"))?;
        let selected = self.church_sel;
        match self.church_mode.as_str() {
            "menu" => Ok(campaign::compose_native_church_menu_frame(
                &background,
                &a.entries,
                selected,
                self.native_church_ui_pulse / 2,
            )?),
            "status_roster" | "transfer_source" | "transfer_dest" if !self.church_ids.is_empty() => {
                let (start, visible) = campaign::native_two_column_window(
                    self.church_ids.len() as i64,
                    selected,
                    self.church_roster_start,
                );
                let icons = a.units.as_ref().ok_or_else(|| game_err!("缺少角色圖示"))?;
                let mut identities = Vec::new();
                let rows = self.church_ids[start as usize..(start + visible) as usize]
                    .iter()
                    .map(|id| {
                        let unit = self.party_roster.get(id).ok_or_else(|| game_err!("名冊角色不存在"))?;
                        if !unit.has_native_identity || !unit.has_map_selector_key {
                            return Err(game_err!("角色缺少原版名冊資料"));
                        }
                        identities.push(unit.native_identity);
                        Ok(campaign::NativeRosterRow {
                            sprite: icons.sprite_for(unit.map_selector_key, 0, 0)?.clone(),
                            name_text_index: unit.native_identity + 1,
                        })
                    })
                    .collect::<Result<Vec<_>>>()?;
                // Go `composeNativeChurchRosterFrame`（`native_church_roster_ui.go:46`）先清 HD 擷取文字，
                // 只在非繁中語系改畫譯名；教會名冊的條件不看 `modernHDShopText`。
                self.clear_modern_hd_shop_text();
                let a = self.native_class_ui.as_ref().ok_or_else(|| game_err!("缺少教會素材"))?;
                let frame = if !self.locale_id.is_empty() && self.locale_id != "zh-Hant" {
                    let panel = a.panel.clone();
                    self.compose_localized_native_roster(&background, &panel, &rows, &identities, selected - start)?
                } else {
                    campaign::compose_native_roster_frame(
                        &background,
                        &a.panel,
                        &rows,
                        selected - start,
                        a.strings.as_ref(),
                        a.font.as_ref(),
                    )?
                };
                self.church_roster_start = start;
                Ok(frame)
            }
            "status_view" => native_church_panel_frame(&background, &self.church_status_panel, 0),
            "status_commands" => native_church_panel_frame(&background, &self.church_command_panel, 0),
            "transfer_item" => {
                let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("缺少設施物品素材"))?;
                let unit = self
                    .party_roster
                    .get(&self.church_transfer_source)
                    .ok_or_else(|| game_err!("轉讓來源角色不存在"))?;
                let items = self
                    .church_transfer_items
                    .iter()
                    .map(|slot| unit.inventory.get(*slot as usize).copied().ok_or_else(|| game_err!("轉讓物品格無效")))
                    .collect::<Result<Vec<_>>>()?;
                let (start, _) =
                    campaign::native_two_column_window(items.len() as i64, selected, self.church_item_start);
                a.panel.blit_opaque_at(&mut background, 320, 5, 112, false)?;
                battle::render_native_transfer_item_rows(
                    &ui.item_assets,
                    &a.price_cell,
                    &items,
                    start,
                    selected,
                    &ui.effect_rows,
                    &mut background,
                )?;
                self.church_item_start = start;
                Ok(background)
            }
            "revive" | "class" if !self.church_ids.is_empty() => self.compose_church_candidates(background),
            "revive_confirm" | "class_confirm" => {
                let (question, _) = self.church_question(&background)?;
                Ok(campaign::compose_native_confirmation_choices(
                    &question,
                    &a.choices,
                    selected,
                    self.native_class_ui_pulse / 2,
                )?)
            }
            "revive_insufficient" => {
                let (mut question, _) = self.church_question(&background)?;
                Ok(campaign::compose_native_church_text_at(&mut question, strings, font, 504, 157 * 320 + 12)?)
            }
            "revive_empty" | "transfer_full" => {
                let mut dialogue =
                    campaign::compose_native_church_dialogue_overlay(&background, &a.dialogue, &a.portrait)?;
                if self.church_mode == "transfer_full" {
                    let unit =
                        self.party_roster.get(&self.church_transfer_dest).ok_or_else(|| game_err!("轉讓對象不存在"))?;
                    Ok(campaign::compose_native_church_text_with_name_at(
                        &mut dialogue,
                        strings,
                        font,
                        506,
                        unit.native_identity + 1,
                        119 * 320 + 12,
                    )?)
                } else {
                    Ok(campaign::compose_native_church_text_at(&mut dialogue, strings, font, 588, 119 * 320 + 12)?)
                }
            }
            _ => Ok(background),
        }
    }

    fn compose_church_candidates(&mut self, mut background: Vec<u8>) -> Result<Vec<u8>> {
        let a = self.native_class_ui.as_ref().ok_or_else(|| game_err!("缺少教會素材"))?;
        let icons = a.units.as_ref().ok_or_else(|| game_err!("缺少角色圖示"))?;
        let (start, visible) = campaign::native_three_row_window(
            self.church_ids.len() as i64,
            self.church_sel,
            self.church_vertical_start,
        );
        let ids = &self.church_ids[start as usize..(start + visible) as usize];
        let selection = self.church_sel - start;
        let frame = if self.church_mode == "class" {
            let rows = ids
                .iter()
                .map(|id| {
                    let unit = self.party_roster.get(id).ok_or_else(|| game_err!("轉職角色不存在"))?;
                    let (branch, valid) = campaign::native_class_change_target(Some(unit), &self.class_change_table);
                    if !valid || !unit.has_native_identity || !unit.has_map_selector_key {
                        return Err(game_err!("缺少原版轉職名冊資料"));
                    }
                    Ok(campaign::NativeClassListRow {
                        sprite: icons.sprite_for(unit.map_selector_key, 0, 0)?.clone(),
                        name_text_index: unit.native_identity + 1,
                        current_class_text_id: unit.class_id,
                        target_class_text_id: branch.class_id,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            campaign::compose_native_class_list_frame(
                &background,
                &a.panel,
                &rows,
                selection,
                a.strings.as_ref(),
                a.font.as_ref(),
            )?
        } else {
            let rows = ids
                .iter()
                .map(|id| {
                    let unit = self.party_roster.get(id).ok_or_else(|| game_err!("復活角色不存在"))?;
                    let (fee, valid) = self.native_revive_fee_for_unit(Some(unit));
                    if !valid || !unit.has_native_identity || !unit.has_map_selector_key || !unit.has_native_record_race
                    {
                        return Err(game_err!("缺少原版復活名冊資料"));
                    }
                    Ok(battle::NativeReviveRow {
                        sprite: icons.sprite_for(unit.map_selector_key, 0, 0)?.clone(),
                        name_text_index: unit.native_identity + 1,
                        race_text_index: i64::from(unit.native_record_race) + 140,
                        class_text_index: i64::from(unit.native_record_class) + 150,
                        fee,
                    })
                })
                .collect::<Result<Vec<_>>>()?;
            let ui = self.native_shop_ui.as_ref().ok_or_else(|| game_err!("缺少設施物品素材"))?;
            a.panel.blit_opaque_at(&mut background, 320, 5, 112, false)?;
            battle::render_native_revive_rows(&ui.item_assets, &a.price_cell, &rows, selection, &mut background)?;
            background
        };
        self.church_vertical_start = start;
        Ok(frame)
    }

    fn church_question(&self, background: &[u8]) -> Result<(Vec<u8>, &NativeClassUIAssets)> {
        let a = self.native_class_ui.as_ref().ok_or_else(|| game_err!("缺少教會素材"))?;
        let base = campaign::compose_native_church_dialogue_overlay(background, &a.dialogue, &a.portrait)?;
        let strings = a.strings.as_ref();
        let font = a.font.as_ref();
        let question = if self.church_mode == "class_confirm" {
            let unit = self.party_roster.get(&self.church_class_id).ok_or_else(|| game_err!("轉職角色不存在"))?;
            campaign::compose_native_class_confirmation_question(&base, strings, font, unit.portrait + 1)?
        } else {
            let unit = self.party_roster.get(&self.church_revive_id).ok_or_else(|| game_err!("復活角色不存在"))?;
            campaign::compose_native_revive_confirmation_question(
                &base,
                strings,
                font,
                unit.native_identity + 1,
                self.church_revive_fee,
            )?
        };
        Ok((question, a))
    }

    /// 復活成功演出的時間軸：九格動畫、32 格調色盤升、停留、32 格調色盤降、停留，最後是還原頭像的畫格，共 76 步。
    ///
    /// 對應 Go `beginNativeChurchReviveSuccess`（`native_church_revive_ui.go:325`）組時間軸的部分。另回傳
    /// `bindModernFacilitySuccessTimeline` 要的每步階段（`stages`）與白光量（`deltas`）：
    /// 動畫各格依序是 0..8、白光 0；調色盤上升與等待、下降與等待都停在最後一格動畫（上升與下降各以該段最後一個量記等待）；
    /// 最後一格是 -2（Go `native_church_revive_ui.go:393`）。
    pub(super) fn church_revive_timeline_with_stages(
        &self,
    ) -> Result<(Vec<NativeClassUITimelineStep>, Vec<i64>, Vec<i64>)> {
        if self.native_class_ui.as_ref().is_none_or(|a| a.palette_dac.len() != 256 * 3) {
            return Err(game_err!("缺少復活演出的調色盤"));
        }
        let background = self.church_background()?;
        let (question, a) = self.church_question(&background)?;
        let (animation, final_frame) =
            campaign::compose_native_church_revive_success_frames(&question, &a.revive_fx, &a.portrait)?;
        let plan = campaign::plan_native_church_revive_success();
        let delay = GoDuration(plan.animation_delay_bios_ticks * NATIVE_BIOS_TICK_PERIOD.0);
        let animation_count = animation.len() as i64;
        let last = animation.last().ok_or_else(|| game_err!("缺少復活動畫"))?.clone();
        let mut timeline = animation
            .into_iter()
            .map(|frame| NativeClassUITimelineStep {
                frame,
                palette: a.palette.clone(),
                duration: delay,
                ..Default::default()
            })
            .collect::<Vec<_>>();
        let ms = plan.palette_delay_ms * 1_000_000;
        for (deltas, latch) in [
            (&plan.rise_palette_deltas, plan.rise_latch_bios_ticks),
            (&plan.fall_palette_deltas, plan.fall_latch_bios_ticks),
        ] {
            for &delta in deltas {
                let mut dac = a.palette_dac.clone();
                fdother::apply_vga_palette_delta(&mut dac, &a.palette_dac, 0, 255, delta)?;
                let mut palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&dac)?);
                palette[0] = a.palette[0];
                timeline.push(NativeClassUITimelineStep {
                    frame: last.clone(),
                    palette,
                    duration: GoDuration(ms),
                    ..Default::default()
                });
            }
            // Go 在每段調色盤之後另加一格停留，補足 BIOS 計時的等待（`native_church_revive_ui.go:372`、`:385`）。
            let wait = latch * NATIVE_BIOS_TICK_PERIOD.0 - deltas.len() as i64 * ms;
            if wait < 0 {
                return Err(game_err!("復活演出的調色盤等待為負"));
            }
            let palette = timeline.last().expect("palette phase has a last frame").palette.clone();
            timeline.push(NativeClassUITimelineStep {
                frame: last.clone(),
                palette,
                duration: GoDuration(wait),
                ..Default::default()
            });
        }
        timeline.push(NativeClassUITimelineStep {
            frame: final_frame,
            palette: a.palette.clone(),
            ..Default::default()
        });
        let last_stage = animation_count - 1;
        let (mut stages, mut deltas): (Vec<i64>, Vec<i64>) =
            ((0..animation_count).collect(), vec![0; animation_count as usize]);
        for segment in [&plan.rise_palette_deltas, &plan.fall_palette_deltas] {
            let last_delta = *segment.last().ok_or_else(|| game_err!("復活演出的調色盤量為空"))?;
            for &delta in segment {
                stages.push(last_stage);
                deltas.push(delta);
            }
            // 每段之後的停留步驟沿用該段最後一個白光量。
            stages.push(last_stage);
            deltas.push(last_delta);
        }
        // 最後一格是製作端的最後一格（-2），白光 0（Go `native_church_revive_ui.go:393`）。
        stages.push(-2);
        deltas.push(0);
        Ok((timeline, stages, deltas))
    }
}
