//! Go 來源：`remake/cmd/fd2/native_player_movement.go`（175 行）。
//!
//! 骨架：Go 檔的 8 個函式中產生 5 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。

use super::*;

impl Game {
    /// Go：`native_player_movement.go:11`，`func (g *Game) prepareNativePlayerMovement(u *battle.Unit) error`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn prepare_native_player_movement(&mut self, u: UnitIdx) -> Result<()> {
        let ready = self.st.as_ref().is_some_and(|st| st.native_tile_blit_modes.len() as i64 == st.w * st.h);
        if !ready || self.native_ui_palette.len() != 256 {
            return Err(game_err!("native player movement: renderer provenance unavailable"));
        }
        let plan = self.st.as_ref().unwrap().plan_native_player_movement(Some(u))?;
        let assets = battle::load_native_item_panel_data_assets(&separated_asset_path(""))?;
        let record = battle::native_battle_panel_record_for_unit(Some(&self.st.as_ref().unwrap().units[u]))?;
        let mut pixels = vec![0u8; 320 * 200];
        let mut collected: Vec<ModernBattlePanelText> = Vec::new();
        let collect = self.font.as_ref().is_some_and(|f| f.sf.is_some()) && self.locale_entities.is_some();
        self.render_battle_panel_text(&assets, &record, &mut pixels, 0, 0, collect.then_some(&mut collected))?;
        let (x, y) = battle::native_battle_panel_origin(&record, 0, 0)?;
        let mut panel = indexed_frame(149, 42, &vec![0u8; 149 * 42], self.native_ui_palette.clone());
        for row in 0..42i64 {
            let src = ((y + row) * 320 + x) as usize;
            panel.pix[(row * 149) as usize..(row * 149 + 149) as usize].copy_from_slice(&pixels[src..src + 149]);
        }
        let source_image = Arc::new(picture_from_indexed(&panel));
        let mut panel_x = 9;
        if self.st.as_ref().unwrap().native_map_view_state.visible_cursor_x < 7 {
            panel_x = 160;
        }
        let hd = self.freeze_modern_hd_movement_panel(
            Some(u),
            Some(&plan),
            Some(&source_image),
            &record,
            &panel.pix,
            panel_x,
            &collected,
        )?;
        if self.modern_hd_interface_enabled() && hd.is_none() {
            return Err(game_err!("modern HD movement panel: verified name/font unavailable"));
        }
        (self.native_move_panel, self.native_move_panel_x, self.movement_panel_hd) = (Some(source_image), panel_x, hd);
        self.reach = plan.reach.clone();
        go_copy(&mut self.st.as_mut().unwrap().native_tile_blit_modes, &plan.field);
        self.native_move_plan = Some(plan);
        // 0x18B84 等鍵迴圈每個 tick 的 0x18C2C 0x1ACF3：選定單位（0x18890 每次進入，含指令環 ESC 退回後
        // 0x1194D 的重呼）當下的可見游標與閘門評估 HUD anchor。迴圈裡兩者都不變，每圈同值，只評一次。
        // 進迴圈時鍵盤緩衝已有按鍵就不畫也不評，重製端沒有這層緩衝，照常評估。
        self.redraw_native_map_hud();
        Ok(())
    }

    /// Go：`native_player_movement.go:64`，`func (g *Game) clearNativePlayerMovement()`
    pub(crate) fn clear_native_player_movement(&mut self) {
        if self.native_move_plan.is_some() {
            self.reset_native_target_field();
        }
        (self.native_move_plan, self.native_move_panel) = (None, None);
        (self.movement_panel_hd, self.movement_panel_draw) = (None, None);
    }

    /// Go：`native_player_movement.go:72`，`func (g *Game) restorePlayerMovementCursor()`（`r8`，隨 `ringInput` 的
    /// ESC 分支補移植）。
    pub(crate) fn restore_player_movement_cursor(&mut self) {
        if let Some(st) = self.st.as_mut().filter(|st| st.has_native_map_view_state) {
            while st.native_map_view_state.cursor_x != self.sel_orig_x {
                let delta = if st.native_map_view_state.cursor_x > self.sel_orig_x { -1 } else { 1 };
                let (moved, ok) = st.move_native_map_cursor(delta, 0);
                if !ok || !moved {
                    break;
                }
            }
            while st.native_map_view_state.cursor_y != self.sel_orig_y {
                let delta = if st.native_map_view_state.cursor_y > self.sel_orig_y { -1 } else { 1 };
                let (moved, ok) = st.move_native_map_cursor(0, delta);
                if !ok || !moved {
                    break;
                }
            }
            self.sync_native_map_view();
            return;
        }
        (self.cur_x, self.cur_y) = (self.sel_orig_x, self.sel_orig_y);
    }

    /// beginPlayerAttackTargeting 是指令環攻擊收合後的共同入口（0x18f22 分支）：
    /// 標記射程、提示選目標。重播測試也走這裡，不另抄一份。
    ///
    /// Go：`native_player_movement.go:122`，`func (g *Game) beginPlayerAttackTargeting()`
    pub(crate) fn begin_player_attack_targeting(&mut self) {
        // 0x18F2F..0x18F3D：選目標前存下目前的游標，取消時 0x18FA4 走回這裡。
        let cursor = self
            .st
            .as_ref()
            .filter(|st| st.has_native_map_view_state)
            .map(|st| battle::Cell { x: st.native_map_view_state.cursor_x, y: st.native_map_view_state.cursor_y });
        self.native_attack_saved_cursor = self.sel.zip(cursor);
        let marked = self.mark_native_player_attack_field();
        if let (message, true) = self.locale_message("battle.attack.choose_target", &[]) {
            self.publish_action_result_message(message);
        }
        // 0x18F76：0x115B6(0, 數量, buf) 開頭聚焦第一個候選。欄位沒寫成時不聚焦。
        if marked {
            self.native_target_candidate_focus(NativeTargetOwner::Attack, 0);
        } else {
            self.native_target_candidates = None;
        }
    }

    /// 0x18F76以targetCode0進0x115B6。未通過確認仍留在目標選擇，不能提交待機。
    ///
    /// Go：`native_player_movement.go:130`，`func (g *Game) nativePhysicalAttackConfirmationAllowed() bool`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn native_physical_attack_confirmation_allowed(&mut self) -> bool {
        let Some(st) = self.st.as_ref() else {
            return false;
        };
        if self.sel.is_none()
            || self.cur_x < 0
            || self.cur_x >= st.w
            || self.cur_y < 0
            || self.cur_y >= st.h
            || st.native_tile_blit_modes.len() as i64 != st.w * st.h
        {
            return false;
        }
        let result = battle::native_cursor_confirmation_allowed(
            battle::Cell { x: self.cur_x, y: self.cur_y },
            st.native_tile_blit_modes[(self.cur_y * st.w + self.cur_x) as usize],
            st.native_map_range_mode,
            0,
            &st.units,
        );
        match result {
            Ok(allowed) => allowed,
            Err(err) => {
                self.load_err = err.message().to_string();
                false
            }
        }
    }

    /// 選目標時按 Esc：清掉目標標記，回到指令環原本的選項（該選項不可選時重開整個指令環）。
    ///
    /// Go：`native_player_movement.go:148`，`func (g *Game) returnPlayerAttackTargetToRing() bool`
    pub(crate) fn return_player_attack_target_to_ring(&mut self) -> bool {
        if self.st.is_none() || self.sel.is_none() || !self.moved {
            return false;
        }
        self.reset_native_target_field();
        // 0x18FA4：0x12CEA 走回選攻擊時存下的游標，回傳 0 後 0x18890 才重進 0x18D8C 開環（原點是走回後的
        // 可見游標）。證據見 docs/data/ida/fd2_player_target_focus_20261208.json 的 18fa4-attack-cancel-return。
        let saved = self.native_attack_saved_cursor.take().filter(|&(actor, _)| Some(actor) == self.sel);
        if let Some((_, target)) = saved
            && self.st.as_ref().is_some_and(|st| st.has_native_map_view_state)
        {
            self.native_cursor_walk = Some(NativeCursorWalk {
                target,
                then: Some(Box::new(|g: &mut Game| g.reopen_ring_after_attack_cancel())),
                ..Default::default()
            });
            self.msg.clear();
            return true;
        }
        self.reopen_ring_after_attack_cancel();
        true
    }

    /// 回到指令環原本的選項；該選項不可選時重開整個指令環。
    fn reopen_ring_after_attack_cancel(&mut self) {
        let availability = self.action_overlay_availability();
        if fdother::action_overlay_accepts_direction(availability, self.ring_sel) {
            self.begin_action_overlay_open(self.ring_sel);
        } else {
            self.begin_battle_action_overlay();
        }
        self.msg.clear();
    }

    /// 推進玩家階段的 0x12CEA 逐格聚焦（物理攻擊取消 0x18FA4、道具傳送 0x2219D）：第一次先 0x12D01 的
    /// 0x11CAC(0)，再先 X 後 Y 逐格移游標。當下 range mode 不是 0 也不是 6 時，每一步之後（含最後一步）等一個
    /// BIOS tick；否則同一次 update 接著走。走完、等完才執行接續。每格等一個整 tick 是與其他 0x17AA9(1)
    /// 消費端相同的近似。游標走不動時寫 `load_err`，仍執行接續，由接續自己檢查游標。
    ///
    /// R8 新增，沒有 Go 對應。
    pub(crate) fn step_native_cursor_walk(&mut self, now: GameInstant) {
        let Some(mut job) = self.native_cursor_walk.take() else {
            return;
        };
        if !job.started {
            job.started = true;
            self.redraw_native_map_hud();
        }
        loop {
            if let Some(start) = job.wait_from {
                if now - start < NATIVE_BIOS_TICK_PERIOD {
                    self.native_cursor_walk = Some(job);
                    return;
                }
                job.wait_from = None;
            }
            let Some(before) =
                self.st.as_ref().filter(|st| st.has_native_map_view_state).map(|st| st.native_map_view_state)
            else {
                break;
            };
            let (dx, dy) = if before.cursor_x != job.target.x {
                ((job.target.x - before.cursor_x).signum(), 0)
            } else if before.cursor_y != job.target.y {
                (0, (job.target.y - before.cursor_y).signum())
            } else {
                break;
            };
            let (moved, ok) = self.st.as_mut().unwrap().move_native_map_cursor(dx, dy);
            if !ok || !moved {
                self.load_err = String::from("native cursor walk: cursor step rejected");
                break;
            }
            self.sync_native_map_view();
            let after = self.st.as_ref().unwrap().native_map_view_state;
            self.native_cursor_step_hud(before, after);
            if !matches!(self.st.as_ref().unwrap().native_map_range_mode, 0 | 6) {
                job.wait_from = Some(now);
            }
        }
        if let Some(then) = job.then.take() {
            then(self);
        }
    }

    /// markNativePlayerAttackField 在指令環選攻擊收合後，把 0x18f6a 那次 0x14818 的
    /// 標記寫進 NativeTileBlitModes；選目標期間整幀就會照原版染出武器射程。舊版
    /// JSON 戰場沒有原版物品表時維持不標記。
    ///
    /// Go：`native_player_movement.go:165`，`func (g *Game) markNativePlayerAttackField()`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    /// Rust 回傳是否寫入欄位，讓 #340 的候選聚焦只用這次寫好的欄位。
    pub(crate) fn mark_native_player_attack_field(&mut self) -> bool {
        let Some(st) = self.st.as_ref() else {
            return false;
        };
        let Some(sel) = self.sel else {
            return false;
        };
        if st.native_tile_blit_modes.len() as i64 != st.w * st.h {
            return false;
        }
        let Ok(field) = st.native_player_attack_target_field(Some(sel)) else {
            return false;
        };
        go_copy(&mut self.st.as_mut().unwrap().native_tile_blit_modes, &field);
        true
    }
}

/// 玩家階段的 0x12CEA 逐格聚焦工作，見 [`Game::step_native_cursor_walk`]。
///
/// R8 新增，沒有 Go 對應。不 derive `Debug`／`Clone`：接續是 `Box<dyn FnOnce>`。
#[derive(Default)]
pub(crate) struct NativeCursorWalk {
    /// 要走到的格（物理攻擊取消是 0x18F2F 存下的游標）。
    pub(crate) target: battle::Cell,
    /// 開頭的 0x11CAC(0) 已經做過。
    pub(crate) started: bool,
    /// 上一步之後開始等 tick 的時間；沒有在等時是 None。
    pub(crate) wait_from: Option<GameInstant>,
    /// 走完、等完之後的接續。
    pub(crate) then: Option<Box<dyn FnOnce(&mut Game) + Send>>,
}

/// Go 內建 `copy(dst, src)`：複製兩者較短的長度，回傳複製的元素數。
pub(crate) fn go_copy<T: Copy>(dst: &mut [T], src: &[T]) -> usize {
    let n = dst.len().min(src.len());
    dst[..n].copy_from_slice(&src[..n]);
    n
}

// ---- R5 階段 1 骨架（tools/rust_r5_skeleton.sh 產生；本體由 R5 階段 2 移植）----

impl Game {
    /// Go：`native_player_movement.go:100`，`func (g *Game) drawNativeMovementPanel(screen *ebiten.Image)`
    ///
    /// R5 階段 2 r5h 逐行移植。開場與第一章只走到守門（`nativeMovePanel` 都是 nil）。HD 介面時
    /// `prepareModernHDMovementPanel` 成功就改畫 HD 面板（圖層在 `window_layers`），失敗退回原生像素（#331 第二片）。
    pub(crate) fn draw_native_movement_panel(&mut self, screen: &mut Picture) {
        self.movement_panel_draw = None;
        if self.sel.is_none() || self.native_move_panel.is_none() {
            return;
        }
        let rect = rect(self.native_move_panel_x * 2, 18, self.native_move_panel_x * 2 + 298, 102);
        if self.modern_hd_interface_enabled()
            && let Ok((image, key)) = self.prepare_modern_hd_movement_panel()
        {
            self.movement_panel_draw = Some(ModernHDMovementPanelDraw {
                image: Some(image),
                rect,
                hd: true,
                art_hd: self.modern_story_portraits.is_some(),
                key,
            });
            return;
        }
        let mut op = DrawImageOptions::default();
        op.geo_m.scale(2.0, 2.0);
        op.geo_m.translate((self.native_move_panel_x * 2) as f64, 18.0);
        screen.draw_image(self.native_move_panel.as_ref().unwrap(), &op);
        self.movement_panel_draw = Some(ModernHDMovementPanelDraw {
            image: None,
            rect,
            hd: false,
            art_hd: self.modern_story_portraits.is_some(),
            key: String::new(),
        });
    }
}

#[cfg(test)]
#[path = "native_player_movement/native_player_movement_test.rs"]
mod native_player_movement_test;
