//! 原版 `0x115B6` 開頭的第一候選聚焦與 Z／數字鍵 5 輪替（#340）。
//!
//! `0x115B6(模式, 數量, buf)` 在模式不是 6 且數量非 0 時，`0x115F6..0x1161C` 取 `buf[0]` 的單位，+7 不是 0x79 就經
//! `0x12D7B` → `0x12CEA` 讓游標走到它；`0x1176B..0x11788` 的 Z（0x2C）與數字鍵 5（0x4C）先把索引加 1、到尾端回 0，
//! 再做同樣的 +7 檢查與聚焦。`buf` 是同一次 `0x14818` 依記錄順序填的候選。帶數量的呼叫端只有物理攻擊 `0x18F76`、
//! 道具使用 `0x1BD54`、交付 `0x1BEDB`、指令 `0x1D1DA` 與 `0x1D2E3`；目的地選擇（模式 6）與記錄 +3 為 0 的指令
//! （`0x1D3AC` 傳數量 0）都不聚焦、不輪替。證據見 `docs/data/ida/fd2_battle_item_subring_20261208.json` 的
//! `115b6-first-candidate-focus`，規格見 56「2026-12-08 選目標開頭聚焦第一個候選」。
//!
//! R8 新增，沒有 Go 對應。

use super::*;

/// 哪一個選目標入口建了候選清單；Z 只在同一個選擇器還開著時輪替。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeTargetOwner {
    /// 物理攻擊，`0x18F76`，模式 0。
    Attack,
    /// 道具使用第一段，`0x1BD54`，模式是道具記錄 +0x15。
    Item,
    /// 交付選對象，`0x1BEDB`，模式 3。
    Give,
    /// 指令第一段，`0x1D1DA`／`0x1D2E3`，模式是指令記錄 +6。
    Command,
}

/// `0x115B6` 的 `buf`、數量（`ebp`）與目前索引（`esi`）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeTargetCandidates {
    pub(crate) owner: NativeTargetOwner,
    pub(crate) units: Vec<UnitIdx>,
    pub(crate) index: usize,
}

impl Game {
    /// 選擇器剛寫好欄位之後呼叫：照 `0x14940..0x149EB` 從欄位取候選，有候選就聚焦第一個。
    /// 欄位不完整時不建清單、不聚焦，游標留在原地。
    pub(crate) fn native_target_candidate_focus(&mut self, owner: NativeTargetOwner, target_code: i64) {
        self.native_target_candidates = None;
        let Some(st) = self.st.as_ref() else {
            return;
        };
        let Ok(units) =
            battle::native_field_target_candidates(st.w, st.h, &st.native_tile_blit_modes, target_code, &st.units)
        else {
            return;
        };
        let Some(&first) = units.first() else {
            return;
        };
        self.native_target_candidates = Some(NativeTargetCandidates { owner, units, index: 0 });
        self.focus_native_target_candidate(first);
    }

    /// 目前開著的選擇器；目的地選擇（模式 6）沒有候選清單。
    pub(crate) fn native_target_owner_now(&self) -> Option<NativeTargetOwner> {
        if self.native_item_relocating {
            return None;
        }
        if self.native_item_give_targeting {
            return Some(NativeTargetOwner::Give);
        }
        if self.native_item_targeting {
            return Some(NativeTargetOwner::Item);
        }
        if self.native_command0_targeting {
            return Some(NativeTargetOwner::Command);
        }
        if self.cast_sp.is_none()
            && self.sel.is_some()
            && self.moved
            && !self.ring
            && !self.item_open
            && !self.native_command_open
            && self.native_item_subring.is_none()
        {
            return Some(NativeTargetOwner::Attack);
        }
        None
    }

    /// Z 或數字鍵 5：`0x11779..0x1177E` 索引加 1、等於數量時回 0，再聚焦。回傳是否吃掉這個鍵。
    pub(crate) fn cycle_native_target_candidate(&mut self) -> bool {
        let owner = self.native_target_owner_now();
        let Some(candidates) = self.native_target_candidates.as_mut().filter(|c| Some(c.owner) == owner) else {
            return false;
        };
        candidates.index += 1;
        if candidates.index == candidates.units.len() {
            candidates.index = 0;
        }
        let unit = candidates.units[candidates.index];
        self.focus_native_target_candidate(unit);
        true
    }

    /// `0x115FD..0x1161C`：+7（`battle_fig`）是 0x79 時不動；否則 `0x12D7B` 取單位 +0／+1 交給 `0x12CEA` 逐格走，
    /// 每步是否等 tick 由當下的範圍模式決定。沒有 +7 原始值時失敗即關閉，不聚焦。
    fn focus_native_target_candidate(&mut self, unit: UnitIdx) {
        let target = self
            .st
            .as_ref()
            .and_then(|st| st.units.get(unit))
            .filter(|u| u.has_battle_fig && u.battle_fig != 0x79)
            .map(|u| battle::Cell { x: u.x, y: u.y });
        if let Some(target) = target {
            self.native_cursor_walk = Some(NativeCursorWalk { target, ..Default::default() });
        }
    }
}
