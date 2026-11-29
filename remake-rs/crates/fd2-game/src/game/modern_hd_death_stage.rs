//! Go 來源：`remake/cmd/fd2/modern_hd_death_stage.go`（151 行）。
//!
//! 骨架：Go 檔的 4 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

use super::*;

/// This source belongs to the native 1DB65 producer, including pixel themes.
/// It is separate from a compound scene: the first 25 copies start at VGA zero
/// and A accumulates LMI writes over the final visible pose.
///
/// Go：`modern_hd_death_stage.go:17`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDDeathStageSource {
    pub(crate) stage: Option<NativeCh23AdapterState>,
    pub(crate) baseline_work: Vec<u8>,
    pub(crate) baseline_vga: Vec<u8>,
    pub(crate) signature: [u8; 32],
    pub(crate) sealed: bool,
}

impl ModernHDDeathStageSource {
    /// Go：`modern_hd_death_stage.go:24`，`func (s *modernHDDeathStageSource) seed(work []byte) error`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    ///
    /// R4 B 組：Go 對 nil 接收者回 nil；Rust 的呼叫端以 `Option` 判斷，`None` 不呼叫（同樣不做事）。
    pub(crate) fn seed(&self, work: &mut [u8]) -> Result<()> {
        let Some(stage) = self.stage.as_ref() else {
            return Err(GameError::new("native death: same-compose stage unavailable"));
        };
        Ok(indexedmap::seed_native_ch23_staging(work, &stage.staging)?)
    }
}

/// 第 `index` 幀的 HD 輸入由哪個狀態快照與哪個 HUD 輸入重組：前 13 幀各自的姿勢；A 組（13..19）保留最後一個可見姿勢（快照 12，
/// 雖然發布的狀態已經是 inactive）；B 組（19..25）是標記 inactive 之後；最後一幀是 `0x1DEAE` 重繪之後。
/// 回傳（`state_frames` 索引、HUD 輸入索引）；HUD 輸入共 15 個：13 個姿勢、標記之後、最後一次重繪之後。
///
/// Rust 新增：Go 把每幀的 `NativeFrameInput` 存在 `hdInputs`；Rust 的輸入借用素材與戰場狀態，不能存進工作，
/// 改存 `state_frames` 的快照（工作本來就有）與 HUD 輸入，要用時重組（`rebuild_modern_hd_death_inputs`）。
pub(crate) fn modern_hd_death_input_source(index: usize) -> (usize, usize) {
    match index {
        0..=12 => (index, index),
        13..=18 => (12, 12),
        19..=24 => (19, 13),
        _ => (25, 14),
    }
}

/// Go `modernHDDeathInput`：前 25 幀不帶範圍模式、選取覆蓋層與輔助章節寫入（原生的地形與物件階段沿用先前的輔助種子，只有最後的
/// 穩定合成才再叫一次輔助寫入）。
///
/// Go：`modern_hd_death_stage.go:35`，`func modernHDDeathInput(in indexedmap.NativeFrameInput, index int) indexedmap.NativeFrameInput`
pub(crate) fn modern_hd_death_input(
    mut input: indexedmap::NativeFrameInput<'_>,
    index: usize,
) -> indexedmap::NativeFrameInput<'_> {
    if index < 25 {
        input.frame.range_mode = 0;
        input.frame.selection_overlay = None;
        input.frame.chapter_aux = None;
    }
    input
}

impl Game {
    /// 重組 26 幀的 HD 輸入（`hdInputs`，已經過 `modernHDDeathInput` 與 `freezeCompoundMapInput`）。
    ///
    /// `freezeCompoundMapInput` 的選取覆蓋層凍結不需要：`nativeCh28PostFrameInput` 組的輸入不掛覆蓋層（覆蓋層只在合成路徑掛），
    /// 它只剩 `freezeModernHDCommandGeometry` 的檢查（有覆蓋層就失敗）。
    pub(crate) fn rebuild_modern_hd_death_inputs<'a>(
        &'a self,
        states: &'a [battle::State],
        huds: &[indexedmap::NativeMapHUDInput],
    ) -> Result<Vec<indexedmap::NativeFrameInput<'a>>> {
        if states.len() != 26 || huds.len() != 15 {
            return Err(game_err!("modern HD death: incomplete frozen stage"));
        }
        (0..26)
            .map(|index| {
                let (state, hud) = modern_hd_death_input_source(index);
                let input = build_native_map_frame_input(
                    self.native_map_assets.as_ref(),
                    self.m.as_ref(),
                    Some(&states[state]),
                    NativeMapFrameRuntime { hud: huds[hud], ..Default::default() },
                )?;
                freeze_modern_hd_command_geometry(&modern_hd_death_input(input, index))
            })
            .collect()
    }

    /// 凍結的第 23 章死亡演出的摘要：兩份基準緩衝、26 幀各自的來源摘要、目標、等待與音效幀。
    ///
    /// Go：`modern_hd_death_stage.go:41`，`func (j *nativeCh28PostPresentJob) deathStageDigest() ([32]byte, error)`
    ///
    /// 每幀的摘要是 Go `modernHDCompoundMapScene.digest()`：輸入身分、HUD 輸入、範圍模式、游標、輔助相位、地圖編號（23）、`work`、
    /// `vga`、色盤與第 23 章暫存狀態。Go 的摘要是 JSON 的 SHA-256，Rust 以同一批值的位元組摘要取代（只比較同一份來源的兩次計算）。
    pub(crate) fn modern_hd_death_stage_digest(
        &self,
        job: &NativeCh28PostPresentJob,
        inputs: &[indexedmap::NativeFrameInput<'_>],
    ) -> Result<[u8; 32]> {
        use sha2::{Digest as _, Sha256};
        let stage = match job.hd_stage.as_ref().and_then(|s| s.stage.as_ref().map(|stage| (s, stage))) {
            Some((source, stage))
                if inputs.len() == 26 && job.work_frames.len() == 26 && job.vga_frames.len() == 26 =>
            {
                (source, stage)
            }
            _ => return Err(game_err!("modern HD death: incomplete frozen stage")),
        };
        let (source, stage) = stage;
        let mut digest = Sha256::new();
        digest.update(&source.baseline_work);
        digest.update(&source.baseline_vga);
        for (i, input) in inputs.iter().enumerate() {
            let mut frame = Sha256::new();
            frame.update(indexed_hd_input_identity(&native_transition_input(input))?);
            frame.update(format!(
                "{:?}|{}|{}|{}|{}|{}|{:?}|{:?}",
                input.hud,
                input.frame.range_mode,
                input.frame.cursor_x,
                input.frame.cursor_y,
                input.frame.chapter_aux_phase,
                23,
                job.palette,
                stage
            ));
            frame.update(&job.work_frames[i]);
            frame.update(&job.vga_frames[i]);
            digest.update(frame.finalize());
        }
        digest.update(format!("{:?}|{:?}|{}", job.hd_targets, job.waits, job.sfx_at));
        Ok(digest.finalize().into())
    }

    /// 第 23 章的死亡演出：凍結的來源與原生 26 幀逐位元相同。其他地圖不帶第 23 章暫存，也不檢查。
    ///
    /// Go：`modern_hd_death_stage.go:63`，`func (g *Game) validateModernHDDeathStageSource(j *nativeCh28PostPresentJob) error`
    ///
    /// 簽名改寫：多收重組的 26 幀輸入（Go 從工作取）。素材 bank 的位址比對（Go 比指標）在 Rust 是同一份 `native_map_assets` 的借用，
    /// 這裡以位址比對。
    pub(crate) fn validate_modern_hd_death_stage_source(
        &self,
        job: &NativeCh28PostPresentJob,
        inputs: &[indexedmap::NativeFrameInput<'_>],
    ) -> Result<()> {
        let Some(assets) = self.native_map_assets.as_ref() else {
            return Err(game_err!("modern HD death: native assets unavailable"));
        };
        if assets.map_index != 23 {
            if job.hd_stage.is_some() {
                return Err(game_err!("modern HD death: stage attached to another map"));
            }
            return Ok(());
        }
        let Some(source) = job.hd_stage.as_ref() else {
            return Err(game_err!("modern HD death: frozen stage absent"));
        };
        let digest = self.modern_hd_death_stage_digest(job, inputs);
        if digest.is_err() || !source.sealed || digest.ok() != Some(source.signature) {
            return Err(game_err!("modern HD death: frozen source changed"));
        }
        if source.baseline_work.len() as i64 != indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE
            || source.baseline_vga.len() != 64000
            || job.palette.len() != 256
        {
            return Err(game_err!("modern HD death: baseline geometry changed"));
        }
        let same_bank = |a: Option<&fdicon::Bank>, b: Option<&fdicon::Bank>| match (a, b) {
            (Some(a), Some(b)) => std::ptr::eq(a, b),
            (None, None) => true,
            _ => false,
        };
        for input in inputs {
            let f = &input.frame;
            if !same_bank(f.terrain_bank, assets.terrain.as_deref())
                || !same_bank(f.unit_bank, assets.units.as_ref())
                || !same_bank(f.foreground_bank, assets.terrain.as_deref())
                || !same_bank(f.range_bank, assets.range.as_ref())
            {
                return Err(game_err!("modern HD death: immutable bank changed"));
            }
        }
        let (mut work, mut vga) = (source.baseline_work.clone(), source.baseline_vga.clone());
        let check = |index: usize, work: &[u8], vga: &[u8]| {
            if work != job.work_frames[index] || vga != job.vga_frames[index] {
                return Err(game_err!("modern HD death: native frame{index} reconstruction differs"));
            }
            Ok(())
        };
        for (i, input) in inputs.iter().enumerate().take(13) {
            let transition = native_transition_input(input);
            source.seed(&mut work)?;
            indexedmap::compose_native_unit_present_terrain_snapshot(&mut work, &transition)?;
            indexedmap::redraw_native_unit_present_objects(&mut work, &transition)?;
            indexedmap::copy_native_unit_present_viewport(&mut vga, &work)?;
            check(i, &work, &vga)?;
        }
        let mut staged = vec![0u8; work.len()];
        let transition = native_transition_input(&inputs[19]);
        source.seed(&mut staged)?;
        indexedmap::compose_native_unit_present_terrain_snapshot(&mut staged, &transition)?;
        indexedmap::redraw_native_unit_present_objects(&mut staged, &transition)?;
        for (i, frame) in fdother::native_ch28_post_overlay_frames().iter().enumerate() {
            if frame.phase == "overlay_b" {
                work.copy_from_slice(&staged);
            }
            let entry = usize::try_from(frame.entry)
                .ok()
                .and_then(|entry| assets.command_heal_digits.get(entry))
                .ok_or_else(|| game_err!("modern HD death: native LMI entry absent"))?;
            for target in &job.hd_targets {
                fdother::blit_native_ch28_post_overlay(entry, &mut work, target.origin)?;
            }
            indexedmap::copy_native_unit_present_viewport(&mut vga, &work)?;
            check(13 + i, &work, &vga)?;
        }
        source.seed(&mut work)?;
        let mut steady = freeze_modern_hd_command_geometry(&inputs[25])?;
        indexedmap::compose_native_frame(&mut work, &mut vga, &mut steady)?;
        check(25, &work, &vga)
    }
}
