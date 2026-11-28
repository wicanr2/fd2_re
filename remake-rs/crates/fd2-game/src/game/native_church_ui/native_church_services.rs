//! 教會輸入與服務交易。
//!
//! Go 來源：`native_church_input.go`（五個 typed 輸入處理與 `applyNativeChurchTransfer`），以及 `main.go` 的
//! `campInput` 教會分支與教會名冊、候選、復活、轉職等 helper。順序與 Go 相同：先播目前面板的收框，
//! 在 `after` 裡換模式、做交易，再開下一個面板；收框做不出來時同步執行同一個延續。

use super::*;

/// Go：`native_church_input.go:12`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct NativeChurchMenuInput {
    pub(crate) delta: i64,
    pub(crate) enter: bool,
    pub(crate) escape: bool,
}

/// Go：`native_church_input.go:18`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct NativeChurchStatusInput {
    pub(crate) delta: i64,
    pub(crate) enter: bool,
    pub(crate) escape: bool,
}

/// Go：`native_church_input.go:24`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct NativeChurchTransferInput {
    pub(crate) delta: i64,
    pub(crate) enter: bool,
    pub(crate) escape: bool,
}

/// Go：`native_church_input.go:30`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct NativeChurchReviveInput {
    pub(crate) delta: i64,
    pub(crate) enter: bool,
    pub(crate) escape: bool,
}

/// Go：`native_church_input.go:36`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct NativeChurchClassInput {
    pub(crate) delta: i64,
    pub(crate) enter: bool,
    pub(crate) escape: bool,
}

impl Game {
    /// `campInput` 的教會分支：任一教會轉場進行中就不收輸入，其餘依模式轉成 typed 輸入。
    ///
    /// Go：`main.go:5124..5240`（`campInput` 的 `church` 分支）
    /// 與 Go 相同，復活候選清單的 Escape 由通用的 Escape 分支直接回主選單，不經清單收框。
    pub(crate) fn handle_native_church_input(&mut self, input: &TickInput, enter: bool) {
        if self.native_class_ui_blocks_input() || self.native_church_ui_blocks_input() {
            return;
        }
        let just = |key| input.is_just_pressed(key);
        let escape = just(Key::Escape);
        let horizontal = if just(Key::ArrowLeft) {
            -1
        } else if just(Key::ArrowRight) {
            1
        } else {
            0
        };
        let two_column = if horizontal != 0 {
            horizontal
        } else if just(Key::ArrowUp) {
            -2
        } else if just(Key::ArrowDown) {
            2
        } else {
            0
        };
        match self.church_mode.as_str() {
            "menu" => {
                self.handle_native_church_menu_input(NativeChurchMenuInput { delta: horizontal, enter, escape });
            }
            "status_roster" => {
                self.handle_native_church_status_input(NativeChurchStatusInput { delta: two_column, enter, escape });
            }
            "status_view" | "status_commands" => {
                let ack = enter || escape || just(Key::Backspace);
                self.handle_native_church_status_input(NativeChurchStatusInput { enter: ack, ..Default::default() });
            }
            "transfer_full" => {
                self.handle_native_church_transfer_input(NativeChurchTransferInput {
                    enter,
                    escape,
                    ..Default::default()
                });
            }
            "transfer_source" | "transfer_item" | "transfer_dest" => {
                self.handle_native_church_transfer_input(NativeChurchTransferInput {
                    delta: two_column,
                    enter,
                    escape,
                });
            }
            "revive_confirm" => {
                self.handle_native_church_revive_input(NativeChurchReviveInput { delta: horizontal, enter, escape });
            }
            "revive_empty" | "revive_insufficient" => {
                self.handle_native_church_revive_input(NativeChurchReviveInput { enter, escape, ..Default::default() });
            }
            "class" | "class_confirm" => {
                let delta = if just(Key::ArrowLeft) || just(Key::ArrowUp) {
                    -1
                } else if just(Key::ArrowRight) || just(Key::ArrowDown) {
                    1
                } else {
                    0
                };
                self.handle_native_church_class_input(NativeChurchClassInput { delta, enter, escape });
            }
            _ if escape => self.return_to_native_church_menu(),
            "revive" => {
                let delta = if just(Key::ArrowUp) {
                    -1
                } else if just(Key::ArrowDown) {
                    1
                } else {
                    0
                };
                self.handle_native_church_revive_input(NativeChurchReviveInput { delta, enter, escape });
            }
            _ => {}
        }
    }

    /// 主選單：左右換服務；Escape 收框後離開教會；Enter 收框後開所選的服務（0x2D7BD 選擇迴圈、0x3072F 分派）。
    ///
    /// Go：`native_church_input.go:42`，`func (g *Game) handleNativeChurchMenuInput(input nativeChurchMenuInput) bool`
    pub(crate) fn handle_native_church_menu_input(&mut self, input: NativeChurchMenuInput) -> bool {
        if self.church_mode != "menu" || self.native_church_ui_blocks_input() {
            return false;
        }
        if input.delta != 0 {
            self.church_sel = campaign::advance_native_church_service_selection(self.church_sel, input.delta);
            self.reset_native_church_ui_pulse();
            return true;
        }
        if input.escape {
            self.church_close_then(Game::begin_native_church_menu_closing, |g: &mut Game| g.leave_church());
            return true;
        }
        if !input.enter {
            return true;
        }
        let selected = self.church_sel;
        self.church_close_then(Game::begin_native_church_menu_closing, move |g: &mut Game| {
            g.open_native_church_service(selected);
        });
        true
    }

    /// Go `handleNativeChurchMenuInput` 的區域閉包 `openService`（`native_church_input.go:62`）。
    fn open_native_church_service(&mut self, selected: i64) {
        match selected {
            // 0x2FFA5 caller-owned roster → 0x17AED(actor)
            0 => {
                self.church_mode = String::from("status_roster");
                self.church_ids = self.church_roster_ids();
                self.church_sel = 0;
                self.church_roster_start = 0;
                self.begin_native_church_roster_opening();
            }
            // 0x2F8EA raw source→destination inventory transfer
            1 => {
                self.church_mode = String::from("transfer_source");
                self.church_ids = self.church_transfer_source_ids();
                self.church_sel = 0;
                self.church_roster_start = 0;
                self.native_church_text_index = 512;
                self.begin_native_church_roster_opening();
            }
            // 0x30DC3 revive / 0x31385 class-change
            2 | 3 => {
                self.church_mode = String::from(if selected == 2 { "revive" } else { "class" });
                self.church_ids = self.church_candidates(&self.church_mode.clone());
                self.church_sel = 0;
                self.church_vertical_start = 0;
                if self.church_mode == "class" {
                    self.begin_native_class_list_opening();
                } else if self.church_ids.is_empty() {
                    self.open_native_church_revive_empty();
                } else {
                    self.native_church_text_index = 589;
                    self.begin_native_church_revive_list_opening();
                }
            }
            _ => {}
        }
    }

    /// 狀態名冊與狀態檢視：名冊選人後收框開狀態頁；能力值頁確認時捲到指令頁，否則收框回名冊。
    ///
    /// Go：`native_church_input.go:98`，`func (g *Game) handleNativeChurchStatusInput(input nativeChurchStatusInput) bool`
    pub(crate) fn handle_native_church_status_input(&mut self, input: NativeChurchStatusInput) -> bool {
        if self.native_church_ui_blocks_input() || self.native_class_ui_blocks_input() {
            return false;
        }
        match self.church_mode.as_str() {
            "status_roster" => {
                let list_len = self.church_ids.len() as i64;
                if input.delta != 0 {
                    self.church_sel =
                        campaign::advance_native_two_column_selection(self.church_sel, list_len, input.delta);
                }
                (self.church_roster_start, _) =
                    campaign::native_two_column_window(list_len, self.church_sel, self.church_roster_start);
                if input.escape {
                    self.church_close_then(Game::begin_native_church_roster_closing, |g: &mut Game| {
                        g.return_to_native_church_menu();
                    });
                    return true;
                }
                if !input.enter {
                    return true;
                }
                if list_len == 0 || self.church_sel < 0 || self.church_sel >= list_len {
                    return true;
                }
                let id = self.church_ids[self.church_sel as usize];
                self.church_close_then(Game::begin_native_church_roster_closing, move |g: &mut Game| {
                    if !g.begin_native_church_status(id) {
                        g.msg = String::from("角色缺少原版 status/command panel provenance");
                        g.return_to_native_status_roster();
                    }
                });
                true
            }
            "status_view" | "status_commands" => {
                if !input.enter && !input.escape {
                    return true;
                }
                if self.church_mode == "status_view" && !self.church_command_panel.is_empty() {
                    if !self.begin_native_church_status_command_transition() {
                        let panel = self.church_status_panel.clone();
                        self.close_native_church_status(&panel);
                    }
                    return true;
                }
                let panel = if self.church_mode == "status_commands" {
                    self.church_command_panel.clone()
                } else {
                    self.church_status_panel.clone()
                };
                self.close_native_church_status(&panel);
                true
            }
            _ => false,
        }
    }

    /// 物品轉讓：來源名冊、物品清單、對象名冊與「物品欄已滿」提示；每一步都先收目前的框再開下一個。
    ///
    /// Go：`native_church_input.go:157`，`func (g *Game) handleNativeChurchTransferInput(input nativeChurchTransferInput) bool`
    pub(crate) fn handle_native_church_transfer_input(&mut self, input: NativeChurchTransferInput) -> bool {
        if self.native_church_ui_blocks_input() || self.native_class_ui_blocks_input() {
            return false;
        }
        if self.church_mode == "transfer_full" {
            if input.enter || input.escape {
                self.church_close_then(Game::begin_native_church_transfer_full_closing, |g: &mut Game| {
                    g.return_to_native_transfer_source();
                });
            }
            return true;
        }
        if !matches!(self.church_mode.as_str(), "transfer_source" | "transfer_item" | "transfer_dest") {
            return false;
        }
        let item_mode = self.church_mode == "transfer_item";
        let list_len = if item_mode { self.church_transfer_items.len() } else { self.church_ids.len() } as i64;
        if input.delta != 0 {
            self.church_sel = campaign::advance_native_two_column_selection(self.church_sel, list_len, input.delta);
        }
        if item_mode {
            (self.church_item_start, _) =
                campaign::native_two_column_window(list_len, self.church_sel, self.church_item_start);
        } else {
            (self.church_roster_start, _) =
                campaign::native_two_column_window(list_len, self.church_sel, self.church_roster_start);
        }
        if input.escape {
            match self.church_mode.as_str() {
                "transfer_source" => {
                    self.church_close_then(Game::begin_native_church_roster_closing, |g: &mut Game| {
                        g.return_to_native_church_menu();
                    })
                }
                "transfer_item" => {
                    self.church_close_then(Game::begin_native_church_transfer_item_closing, |g: &mut Game| {
                        g.return_to_native_transfer_source();
                    })
                }
                "transfer_dest" => self.church_close_then(Game::begin_native_church_roster_closing, |g: &mut Game| {
                    g.return_to_native_transfer_source();
                }),
                _ => {}
            }
            return true;
        }
        if !input.enter || list_len == 0 || self.church_sel < 0 || self.church_sel >= list_len {
            return true;
        }
        let selection = self.church_sel as usize;
        match self.church_mode.as_str() {
            "transfer_source" => {
                let source_id = self.church_ids[selection];
                let items = self.church_transfer_item_slots(source_id);
                if items.is_empty() {
                    let (message, ok) = self.locale_message("church.transfer.empty", &[]);
                    if ok {
                        self.msg = message;
                    }
                    return true;
                }
                self.church_close_then(Game::begin_native_church_roster_closing, move |g: &mut Game| {
                    (g.church_transfer_source, g.church_transfer_items) = (source_id, items);
                    (g.church_mode, g.church_sel, g.church_item_start) = (String::from("transfer_item"), 0, 0);
                    g.begin_native_church_transfer_item_opening();
                });
            }
            "transfer_item" => {
                let item_slot = self.church_transfer_items[selection];
                self.church_close_then(Game::begin_native_church_transfer_item_closing, move |g: &mut Game| {
                    g.church_transfer_item = item_slot;
                    g.church_ids = g.church_transfer_destination_ids(g.church_transfer_source);
                    (g.church_mode, g.church_sel, g.church_roster_start) = (String::from("transfer_dest"), 0, 0);
                    g.native_church_text_index = 510;
                    g.begin_native_church_roster_opening();
                });
            }
            "transfer_dest" => {
                let destination_id = self.church_ids[selection];
                self.church_close_then(Game::begin_native_church_roster_closing, move |g: &mut Game| {
                    g.apply_native_church_transfer(destination_id);
                });
            }
            _ => {}
        }
        true
    }

    /// 轉讓交易：對象物品欄已滿（0x1b8a6 數到八格）就開提示框且不動任何人；成功後回來源名冊。
    ///
    /// Go：`native_church_input.go:244`，`func (g *Game) applyNativeChurchTransfer(destinationID int)`
    /// Go 以 `*Unit` 指向同一角色處理轉給自己；Rust 的 `transfer_native_inventory_item` 收同一陣列的索引。
    pub(crate) fn apply_native_church_transfer(&mut self, destination_id: i64) {
        let source_id = self.church_transfer_source;
        let mut source = self.party_roster.get(&source_id).cloned().unwrap_or_default();
        if self.church_transfer_item < 0 || self.church_transfer_item >= source.inventory.len() as i64 {
            self.msg = String::from("來源角色物品索引已失效");
            self.return_to_native_transfer_source();
            return;
        }
        let item_id = source.inventory[self.church_transfer_item as usize];
        let (success_message, ok) = self.locale_message("church.transfer.success", &[item_id.into()]);
        if !ok {
            self.return_to_native_transfer_source();
            return;
        }
        let destination = self.party_roster.get(&destination_id).cloned().unwrap_or_default();
        let count = match battle::native_inventory_available_count(&destination.native_inventory_flags) {
            Ok(count) => count,
            Err(err) => {
                self.msg = format!("目的角色缺少原版 8-byte 物品欄旗標：{}", err.message());
                self.return_to_native_transfer_source();
                return;
            }
        };
        if count == 8 {
            (self.church_transfer_dest, self.church_mode) = (destination_id, String::from("transfer_full"));
            if !self.begin_native_church_transfer_full_opening() {
                self.msg = String::from("無法還原原版物品欄已滿提示");
                self.return_to_native_transfer_source();
            }
            return;
        }
        if destination_id == source_id {
            let mut units = vec![source];
            match battle::transfer_native_inventory_item(&mut units, Some(0), self.church_transfer_item, Some(0)) {
                Err(err) => self.msg = err.message().to_string(),
                Ok(()) => {
                    source = units.remove(0);
                    campaign::recompute_equipment(Some(&mut source), &self.shop_item_stats);
                    self.party_roster.insert(source_id, source);
                    self.msg = success_message;
                }
            }
        } else {
            let mut units = vec![source, destination];
            match battle::transfer_native_inventory_item(&mut units, Some(0), self.church_transfer_item, Some(1)) {
                Err(err) => self.msg = err.message().to_string(),
                Ok(()) => {
                    let destination = units.pop().unwrap();
                    let mut source = units.pop().unwrap();
                    campaign::recompute_equipment(Some(&mut source), &self.shop_item_stats);
                    self.party_roster.insert(source_id, source);
                    self.party_roster.insert(destination_id, destination);
                    self.msg = success_message;
                }
            }
        }
        self.return_to_native_transfer_source();
    }

    /// 復活：候選清單、是／否確認、金錢不足與沒有候選的提示；確認「是」只收是／否，再演成功或接 FDTXT 504。
    ///
    /// Go：`native_church_input.go:290`，`func (g *Game) handleNativeChurchReviveInput(input nativeChurchReviveInput) bool`
    pub(crate) fn handle_native_church_revive_input(&mut self, input: NativeChurchReviveInput) -> bool {
        if self.native_church_ui_blocks_input() || self.native_class_ui_blocks_input() {
            return false;
        }
        match self.church_mode.as_str() {
            "revive" => {
                if input.escape {
                    self.church_close_then(Game::begin_native_church_revive_list_closing, |g: &mut Game| {
                        g.return_to_native_church_menu();
                    });
                    return true;
                }
                if input.delta < 0 && self.church_sel > 0 {
                    self.church_sel -= 1;
                } else if input.delta > 0 && self.church_sel + 1 < self.church_ids.len() as i64 {
                    self.church_sel += 1;
                }
                (self.church_vertical_start, _) = campaign::native_three_row_window(
                    self.church_ids.len() as i64,
                    self.church_sel,
                    self.church_vertical_start,
                );
                if !input.enter || self.church_ids.is_empty() || self.church_sel >= self.church_ids.len() as i64 {
                    return true;
                }
                let id = self.church_ids[self.church_sel as usize];
                let (fee, ok) = self.native_revive_fee_for_unit(self.party_roster.get(&id));
                if !ok {
                    self.msg = String::from("缺少原版復活費率資料");
                    return true;
                }
                self.church_close_then(Game::begin_native_church_revive_list_closing, move |g: &mut Game| {
                    (g.church_revive_id, g.church_revive_fee) = (id, fee);
                    (g.church_mode, g.church_sel) = (String::from("revive_confirm"), 0);
                    g.begin_native_church_revive_confirmation_opening();
                });
                true
            }
            "revive_confirm" => {
                if input.escape {
                    self.church_close_then(Game::begin_native_church_revive_confirmation_closing, |g: &mut Game| {
                        g.return_to_native_revive_list();
                    });
                    return true;
                }
                if input.delta != 0 {
                    self.church_sel = campaign::advance_native_class_confirmation(self.church_sel, input.delta);
                }
                if !input.enter {
                    return true;
                }
                if self.church_sel != 0 {
                    self.church_close_then(Game::begin_native_church_revive_confirmation_closing, |g: &mut Game| {
                        g.return_to_native_revive_list();
                    });
                    return true;
                }
                self.church_close_then(Game::begin_native_church_revive_choice_closing, |g: &mut Game| {
                    g.apply_native_church_revive();
                });
                true
            }
            "revive_empty" | "revive_insufficient" => {
                if input.enter || input.escape {
                    if self.church_mode == "revive_empty" {
                        self.church_close_then(Game::begin_native_church_revive_message_closing, |g: &mut Game| {
                            g.return_to_native_church_menu();
                        });
                    } else {
                        self.church_close_then(Game::begin_native_church_revive_message_closing, |g: &mut Game| {
                            g.return_to_native_revive_list();
                        });
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// Go `handleNativeChurchReviveInput` 確認「是」的區域閉包 `apply`（`native_church_input.go:347`）：
    /// 金錢不足時只換成 FDTXT 504 提示（畫在問句上，沒有開框）；成功時播復活音樂與成功演出，演完回候選清單。
    fn apply_native_church_revive(&mut self) {
        if self.gold < self.church_revive_fee {
            self.church_mode = String::from("revive_insufficient");
            return;
        }
        if !self.revive_church_unit(self.church_revive_id) {
            self.return_to_native_revive_list();
            return;
        }
        let success = campaign::plan_native_church_revive_success();
        self.play_bgm_count(&format!("FDMUS_{:03}", success.start_music_track), success.music_loop_count);
        let (track, loops) = (success.return_music_track, success.music_loop_count);
        let after = move |g: &mut Game| {
            g.play_bgm_count(&format!("FDMUS_{track:03}"), loops);
            g.return_to_native_revive_list();
        };
        if !self.begin_native_church_revive_success(Some(Box::new(after))) {
            after(self);
        }
    }

    /// 轉職：候選清單與是／否確認；確認「是」播完整關框後才轉職，再重開候選清單。
    ///
    /// Go：`native_church_input.go:386`，`func (g *Game) handleNativeChurchClassInput(input nativeChurchClassInput) bool`
    pub(crate) fn handle_native_church_class_input(&mut self, input: NativeChurchClassInput) -> bool {
        if self.native_church_ui_blocks_input() || self.native_class_ui_blocks_input() {
            return false;
        }
        match self.church_mode.as_str() {
            "class" => {
                if input.escape {
                    self.church_close_then(Game::begin_native_class_list_closing, |g: &mut Game| {
                        g.return_to_native_church_menu();
                    });
                    return true;
                }
                if input.delta < 0 && self.church_sel > 0 {
                    self.church_sel -= 1;
                } else if input.delta > 0 && self.church_sel + 1 < self.church_ids.len() as i64 {
                    self.church_sel += 1;
                }
                (self.church_vertical_start, _) = campaign::native_three_row_window(
                    self.church_ids.len() as i64,
                    self.church_sel,
                    self.church_vertical_start,
                );
                if !input.enter || self.church_ids.is_empty() || self.church_sel >= self.church_ids.len() as i64 {
                    return true;
                }
                let id = self.church_ids[self.church_sel as usize];
                let (target, ok) =
                    campaign::native_class_change_target(self.party_roster.get(&id), &self.class_change_table);
                if !ok {
                    self.msg = String::from("缺少原版轉職目標資料");
                    return true;
                }
                self.church_close_then(Game::begin_native_class_list_closing, move |g: &mut Game| {
                    g.church_class_id = id;
                    g.church_branches = vec![target];
                    (g.church_mode, g.church_sel) = (String::from("class_confirm"), 0);
                    g.begin_native_class_confirmation_opening();
                });
                true
            }
            "class_confirm" => {
                if input.escape {
                    self.church_close_then(Game::begin_native_class_confirmation_closing, |g: &mut Game| {
                        g.return_to_native_class_list();
                    });
                    return true;
                }
                if input.delta != 0 {
                    self.church_sel = campaign::advance_native_class_confirmation(self.church_sel, input.delta);
                }
                if !input.enter {
                    return true;
                }
                if self.church_sel != 0 {
                    self.church_close_then(Game::begin_native_class_confirmation_closing, |g: &mut Game| {
                        g.return_to_native_class_list();
                    });
                    return true;
                }
                self.church_close_then(Game::begin_native_class_confirmation_closing, |g: &mut Game| {
                    if g.apply_church_class_change(0) {
                        g.begin_native_class_list_opening();
                        return;
                    }
                    g.return_to_native_class_list();
                });
                true
            }
            _ => false,
        }
    }

    /// 有一格以上可轉讓物品的隊員（原版只排除 0x80 保留格，已裝備的 0x40 格也算）。
    ///
    /// Go：`main.go:4838`，`func (g *Game) churchTransferSourceIDs() []int`
    pub(crate) fn church_transfer_source_ids(&self) -> Vec<i64> {
        self.party_join_order
            .iter()
            .copied()
            .filter(|id| !self.church_transfer_item_slots_or_empty(*id, true).is_empty())
            .collect()
    }

    /// 加入順序中仍在名冊裡的隊員。
    ///
    /// Go：`main.go:4874`，`func (g *Game) churchRosterIDs() []int`
    pub(crate) fn church_roster_ids(&self) -> Vec<i64> {
        self.party_join_order.iter().copied().filter(|id| self.party_roster.contains_key(id)).collect()
    }

    /// 角色可轉讓的物品格（緊湊索引）。
    ///
    /// Go：`main.go:4884`，`func (g *Game) churchTransferItemSlots(id int) []int`
    pub(crate) fn church_transfer_item_slots(&self, id: i64) -> Vec<i64> {
        self.church_transfer_item_slots_or_empty(id, false)
    }

    /// `churchTransferSourceIDs` 與 `churchTransferItemSlots` 共用的逐格判斷。Rust 新增的共用段：
    /// 兩者在旗標檢查出錯時不同，來源名冊（`skip_errors`）把該格當成不可轉讓、繼續看下一格，
    /// 物品清單則整份作廢。來源名冊只要求至少一格，結果相同。
    fn church_transfer_item_slots_or_empty(&self, id: i64, skip_errors: bool) -> Vec<i64> {
        let Some(u) = self.party_roster.get(&id) else {
            return Vec::new();
        };
        if u.equipped.len() != u.inventory.len() {
            return Vec::new();
        }
        let mut slots = Vec::new();
        for i in 0..u.inventory.len() {
            let mut eligible = !u.equipped[i];
            if u.native_inventory_flags.len() == 8 && u.inventory_slots.len() == 8 {
                match battle::native_inventory_compact_eligible(&u.native_inventory_flags, &u.inventory_slots, i as i64)
                {
                    Ok(value) => eligible = value,
                    Err(_) if skip_errors => eligible = false,
                    Err(_) => return Vec::new(),
                }
            }
            if eligible {
                slots.push(i as i64);
            }
        }
        slots
    }

    /// 轉讓對象：加入順序中仍在名冊裡的全部隊員（含來源本人）。
    ///
    /// Go：`main.go:4912`，`func (g *Game) churchTransferDestinationIDs(_ int) []int`
    pub(crate) fn church_transfer_destination_ids(&self, _source: i64) -> Vec<i64> {
        self.church_roster_ids()
    }

    /// 復活或轉職的候選名單。
    ///
    /// Go：`main.go:4922`，`func (g *Game) churchCandidates(mode string) []int`
    pub(crate) fn church_candidates(&self, mode: &str) -> Vec<i64> {
        if mode == "revive" {
            return self
                .party_join_order
                .iter()
                .copied()
                .filter(|id| self.party_roster.get(id).is_some_and(|u| campaign::can_revive(Some(u))))
                .collect();
        }
        campaign::class_change_candidates(&self.party_roster, &self.party_join_order)
    }

    /// 復活費用：原版職業費率乘等級，必須落在 0..=0xffff。
    ///
    /// Go：`native_church_revive_ui.go:12`，`func (g *Game) nativeReviveFeeForUnit(unit battle.Unit) (int, bool)`
    /// Go 收值；Rust 收借用，角色不存在（Go 的零值單位）時同樣回 `false`。
    pub(crate) fn native_revive_fee_for_unit(&self, unit: Option<&battle::Unit>) -> (i64, bool) {
        let Some(unit) = unit.filter(|u| u.has_native_record_class) else {
            return (0, false);
        };
        let class_id = i64::from(unit.native_record_class);
        if class_id < 0 || class_id >= self.revive_fee_rates.len() as i64 || unit.lv < 0 {
            return (0, false);
        }
        let fee = self.revive_fee_rates[class_id as usize] * unit.lv;
        (fee, (0..=0xffff).contains(&fee))
    }

    /// 復活交易：費率與候選資料明確，未知職業列失敗即關閉；成功後重算候選名單。
    ///
    /// Go：`main.go:5520`，`func (g *Game) reviveChurchUnit(id int) bool`
    pub(crate) fn revive_church_unit(&mut self, id: i64) -> bool {
        let Some(mut u) = self.party_roster.get(&id).cloned() else {
            self.msg = format!("復活角色不存在 id={id}");
            return false;
        };
        if !u.has_native_record_class || usize::from(u.native_record_class) >= self.revive_fee_rates.len() {
            self.msg = format!("復活費率缺少 raw class={}", u.native_record_class);
            return false;
        }
        let (expected_cost, ok) = self.native_revive_fee_for_unit(Some(&u));
        if !ok {
            self.msg = format!("復活費率缺少 raw class={}", u.native_record_class);
            return false;
        }
        let (success_message, ok) =
            self.locale_message("church.revive.success", &[u.name.clone().into(), expected_cost.into()]);
        if !ok {
            return false;
        }
        let rate = self.revive_fee_rates[usize::from(u.native_record_class)];
        let (gold, cost, result) = campaign::revive_unit(self.gold, Some(&mut u), rate);
        if let Err(err) = result {
            self.msg = format!("復活費用 {cost} G：{}", err.message());
            return false;
        }
        self.gold = gold;
        self.party_roster.insert(id, u);
        self.msg = success_message;
        self.church_ids = self.church_candidates("revive");
        if self.church_sel >= self.church_ids.len() as i64 {
            self.church_sel = 0;
        }
        true
    }

    /// 轉職交易：0x31793 每個候選只預選一個目標；未知成長列在動名冊前失敗即關閉。
    ///
    /// Go：`main.go:5459`，`func (g *Game) applyChurchClassChange(branchIndex int) bool`
    pub(crate) fn apply_church_class_change(&mut self, branch_index: i64) -> bool {
        if self.church_class_id < 0 || branch_index < 0 || branch_index >= self.church_branches.len() as i64 {
            self.msg = String::from("缺少有效轉職目標");
            return false;
        }
        let id = self.church_class_id;
        let Some(mut u) = self.party_roster.get(&id).cloned() else {
            self.msg = format!("轉職角色不存在 id={id}");
            return false;
        };
        let branch = self.church_branches[branch_index as usize].clone();
        let Some(row) = self.class_change_growth.get(&branch.portrait).cloned() else {
            self.msg = format!("缺少轉職成長列 portrait={:02X}h", branch.portrait);
            return false;
        };
        // Go 對 nil 目錄回 `nil locale entity catalog`。
        let Some(catalog) = self.locale_entities.as_ref() else {
            self.load_err = String::from("class change: nil locale entity catalog");
            return false;
        };
        let class_name = match catalog.class_name(branch.class_id) {
            Ok(name) => name,
            Err(err) => {
                self.load_err = format!("class change: {}", err.message());
                return false;
            }
        };
        let mut display_name = u.name.clone();
        if u.has_native_identity {
            match catalog.character_name(u.native_identity) {
                Ok(name) => display_name = name,
                Err(err) => {
                    self.load_err = format!("class change: {}", err.message());
                    return false;
                }
            }
        }
        let (success_message, ok) =
            self.locale_message("church.class_change.success", &[display_name.into(), class_name.clone().into()]);
        if !ok {
            return false;
        }
        let rng = self.rng.as_mut().map(|rng| rng as &mut dyn battle::GoRand);
        if let Err(err) = campaign::apply_class_change(
            Some(&mut u),
            branch.portrait,
            branch.class_id,
            branch.mobility_increment,
            row,
            rng,
            branch.inventory_index,
        ) {
            self.msg = err.message().to_string();
            return false;
        }
        u.cls_name = class_name;
        campaign::recompute_after_class_change(Some(&mut u), &self.shop_item_stats);
        self.party_roster.insert(id, u);
        self.msg = success_message;
        (self.church_mode, self.church_branches) = (String::from("class"), Vec::new());
        self.church_ids = self.church_candidates("class");
        self.church_sel = 0;
        self.church_vertical_start = 0;
        true
    }
}
