//! Go 來源：`remake/cmd/fd2/player_shortcuts.go` 的 `applyTheme`（F2 美術、F11 介面共用）對進行中的演出重新準備 HD 素材。
//!
//! R6 開關前：Go 的 `applyTheme(set)` 先替每一種進行中的工作「階段式準備」（`stageModernHD*`、`prepareModernHD*`，任何一個失敗
//! 整個切換失敗，什麼都沒發布），全部成功才安裝新主題並依序發布。Go 的 F11 `setInterfaceMode` 以 `candidate := *g` 的複本
//! 套用同一個 `applyTheme(g.modernStoryPortraits)`，成功才 `*g = candidate`。
//!
//! Rust 的 `Game` 不能複製，所以改成：呼叫端先把目標主題與介面模式暫時裝上（`modern_story_portraits`、`modern_opening`、
//! `modern_theme_epoch`、`interface_mode`），[`Game::stage_modern_hd_jobs`] 以這個狀態準備每一種進行中的工作並回傳發布函式；
//! 失敗時呼叫端還原暫時裝上的狀態，什麼都沒改變。
//!
//! 進行中的工作種類（Go `applyTheme` 的順序）：系統確認框、狀態到期框、天空之鑰、第 23 章迴圈、列震動、索引轉場、事件 61、
//! 單位登場（含修飾演出與對焦工作排隊的）、完整獎勵提示、獎勵訊息、複合地圖尾段（指令 32 到 35、道具、修飾）、治療、指令 10 到 12
//! 與前奏、玩家指令 9、各指令演出庫（指令 0、1、2、3、5、6、7、8、9 敵方、24、29、複合指令的效果資源、物理戰鬥場景）、死亡演出。

use super::*;

/// 換主題或換介面時發布準備好的結果的函式（Go `stage*` 回傳的 `func()`）。
pub(crate) type StagedAction = Box<dyn FnOnce(&mut Game)>;

impl Game {
    /// 以目前（暫時裝上的）主題與介面模式替每一種進行中的 HD 工作重新準備。全部成功才回傳發布函式。
    ///
    /// Go：`player_shortcuts.go:49`，`func (g *Game) applyTheme(set *modernStoryPortraitSet) error` 中 `stage*`／`prepare*` 與發布的部分。
    /// 戰場資訊、單位狀態與道具面板、故事對白與故事地圖世界不在這裡（`install_modern_theme_art` 與 `set_interface_mode` 自己準備）。
    pub(crate) fn stage_modern_hd_jobs(&mut self) -> Result<StagedAction> {
        let mut actions: Vec<StagedAction> = vec![
            self.stage_modern_hd_system_confirmation()?,
            self.stage_modern_hd_transient_expiry()?,
            self.stage_modern_hd_sky_key()?,
            self.stage_modern_hd_ch23()?,
            self.stage_modern_hd_row_shake()?,
            self.stage_modern_hd_indexed_transition()?,
            self.stage_modern_hd_field_event61()?,
            self.stage_modern_hd_unit_present()?,
            self.stage_modern_hd_full_reward()?,
            self.stage_modern_hd_reward_message()?,
            self.stage_modern_hd_compound_map_jobs()?,
            self.stage_modern_hd_heal()?,
            self.stage_modern_hd_command_1012()?,
            self.stage_modern_hd_player9()?,
        ];
        self.validate_modern_hd_command_banks()?;
        actions.push(self.stage_modern_hd_death()?);
        Ok(Box::new(move |g: &mut Game| {
            // Go `g.modernHDBattleGPU.cameraActive = false`：換主題或介面後鏡頭重新開始。
            if let Some(gpu) = g.modern_hd_battle_gpu.as_mut() {
                gpu.camera_active = false;
            }
            for action in actions {
                action(g);
            }
        }))
    }

    /// 換主題或換介面時替進行中的第 23 章迴圈重新準備這一次 draw 的 HD 世界。
    ///
    /// Go：`modern_hd_ch23.go:104`，`func (g *Game) stageModernHDCh23(set *modernStoryPortraitSet) (func(), error)`
    pub(crate) fn stage_modern_hd_ch23(&self) -> Result<StagedAction> {
        if self.native_ch23_loop.is_none() {
            return Ok(Box::new(|_| {}));
        }
        let frame = self.prepare_modern_hd_ch23()?;
        let token = self.modern_theme_token();
        Ok(Box::new(move |g: &mut Game| {
            if let Some(job) = g.native_ch23_loop.as_mut() {
                (job.hd_frame, job.hd_theme) = (frame, token);
            }
        }))
    }

    /// 換主題或換介面時替進行中的 0x24618 索引轉場重新準備 41 張 HD 幀。
    ///
    /// Go：`modern_hd_indexed_transition.go:183`，`func (g *Game) stageModernHDIndexedTransition(set *modernStoryPortraitSet) (func(), error)`
    pub(crate) fn stage_modern_hd_indexed_transition(&self) -> Result<StagedAction> {
        let Some(job) = self.indexed_transition.as_ref() else { return Ok(Box::new(|_| {})) };
        let (frames, token) = self.prepare_native_indexed_transition_hd(job)?;
        Ok(Box::new(move |g: &mut Game| {
            if let Some(job) = g.indexed_transition.as_mut() {
                (job.hd_frames, job.hd_theme) = (frames, token);
            }
        }))
    }

    /// 各指令演出庫、複合指令的效果資源與物理戰鬥場景在新主題下仍要備齊：缺的整個切換失敗，不發布任何東西。
    ///
    /// Go：`applyTheme` 中的 `prepareModernHDCommandBanks(set, g.nativeCmd*Presentation.hd)`、
    /// `set.prepareBattleHDBanks(g.modernCompoundFigureResources(), []int{resource})` 與
    /// `set.validatePhysicalScenery`、`set.prepareBattleHDResources(g.atk.nativeScene.modernResources()...)`。
    pub(crate) fn validate_modern_hd_command_banks(&self) -> Result<()> {
        let Some(set) = self.modern_story_portraits.as_ref() else { return Ok(()) };
        if let Some(hd) = self.native_cmd24_presentation.as_ref().and_then(|job| job.hd.as_ref()) {
            prepare_modern_hd_command_banks(set, &hd.source_frames())?;
        }
        if let Some(hd) = self.native_cmd29_presentation.as_ref().and_then(|job| job.hd.as_ref()) {
            prepare_modern_hd_command_banks(set, &hd.source_frames())?;
        }
        if let Some(hd) = self.native_cmd5_presentation.as_ref().and_then(|job| job.hd.as_ref()) {
            prepare_modern_hd_command_banks(set, hd)?;
        }
        if let Some(hd) = self.native_cmd0_presentation.as_ref().and_then(|job| job.hd.as_ref()) {
            prepare_modern_hd_command_banks(set, hd)?;
        }
        if let Some(hd) = self.native_cmd1_presentation.as_ref().and_then(|job| job.hd.as_ref()) {
            prepare_modern_hd_command_banks(set, hd)?;
        }
        for hd in [
            self.native_cmd2_presentation.as_ref().and_then(|job| job.hd.as_ref()),
            self.native_cmd3_presentation.as_ref().and_then(|job| job.hd.as_ref()),
            self.native_cmd6_presentation.as_ref().and_then(|job| job.hd.as_ref()),
            self.native_cmd7_presentation.as_ref().and_then(|job| job.hd.as_ref()),
            self.native_cmd8_presentation.as_ref().and_then(|job| job.hd.as_ref()),
        ]
        .into_iter()
        .flatten()
        {
            prepare_modern_hd_command_banks(set, hd)?;
        }
        // 複合指令與指令 9 的 owner 各自預備，不共用資源索引。
        let effect = self.modern_compound_effect_resource();
        if effect >= 0 {
            set.prepare_battle_hd_banks(&self.modern_compound_figure_resources(), &[effect])?;
        }
        if let Some(hd) = self.native_cmd9_ai_presentation.as_ref().and_then(|job| job.hd.as_ref()) {
            prepare_modern_hd_command_banks(set, hd)?;
        }
        if let Some(scene) = self.atk.as_ref().and_then(|atk| atk.native_scene.as_ref()) {
            set.validate_physical_scenery(Some(scene))?;
            set.prepare_battle_hd_resources(&scene.modern_resources())?;
        }
        Ok(())
    }

    /// Go：`modern_hd_compound.go:142`，`func (g *Game) modernCompoundEffectResource() int`
    pub(crate) fn modern_compound_effect_resource(&self) -> i64 {
        if self.native_cmd32_presentation.is_some() {
            65
        } else if self.native_cmd33_presentation.is_some() {
            66
        } else if self.native_cmd34_presentation.is_some() {
            67
        } else if self.native_cmd35_presentation.is_some() {
            68
        } else {
            -1
        }
    }

    /// Go：`modern_hd_compound.go:315`，`func (g *Game) modernCompoundFigureResources() []int`
    pub(crate) fn modern_compound_figure_resources(&self) -> Vec<i64> {
        let frames: Vec<&NativeCompoundPresentedFrame> = if let Some(job) = self.native_cmd32_presentation.as_ref() {
            job.frames.iter().collect()
        } else if let Some(job) = self.native_cmd33_presentation.as_ref() {
            job.frames.iter().collect()
        } else if let Some(job) = self.native_cmd34_presentation.as_ref() {
            job.frames.iter().collect()
        } else if let Some(job) = self.native_cmd35_presentation.as_ref() {
            job.frames.iter().collect()
        } else {
            return Vec::new();
        };
        modern_compound_figure_resources(&frames)
    }
}

#[cfg(test)]
#[path = "modern_hd_restage_test.rs"]
pub(crate) mod tests;
