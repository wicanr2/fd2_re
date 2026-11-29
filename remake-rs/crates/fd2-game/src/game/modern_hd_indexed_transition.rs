//! Go 來源：`remake/cmd/fd2/modern_hd_indexed_transition.go`（198 行）。
//!
//! #332 第二片：0x24618 圓形轉場的 HD 幀。HD 美術（F2）開著時，轉場啟動時同步準備 41 張幀：九張放射幀（每張依該段 LUT
//! 通過的放射計數，把地形、單位與前景重新著色），第九張之後的 32 個調色盤相加步驟共用第九張的畫面，只改 `palette_add6`。
//!
//! 移植的 Go：`indexedHDInputIdentity`、`freezeModernHDIndexedTransition`、`validateModernHDIndexedTransition`、
//! `prepareModernHDIndexedTransition`；`modernHDSignature` 以 [`indexed_hd_input_identity`] 的位元組摘要取代 JSON 摘要。
//!
//! 偏離 Go 的地方（Rust 的 `NativeFrameInput` 借用素材，不能存進工作，見 `modern_hd_steady_world.rs`）：
//! - 凍結來源（Go `modernHDIndexedTransitionSource.Input`）與簽章不存進 `NativeIndexedTransitionJob`：凍結、驗證與準備在
//!   `start_native_indexed_transition` 內以同一份借用輸入一氣呵成，來源不可能在中間被改寫，所以 Go 在準備前重算簽章的
//!   「凍結來源改變」比對只在凍結當下做一次（凍結輸入與工作輸入的身分相同、素材庫相同、九段重新合成相同）。
//! - `stageModernHDIndexedTransition`（換主題或換介面時替進行中的工作重做 HD 幀）由 `Game::stage_modern_hd_indexed_transition`
//!   移植（R6 開關前，`modern_hd_restage.rs`）：工作持有的原生幀就是凍結來源，重新準備 41 張並連同主題序號
//!   （[`Game::modern_theme_token`]）一起發布。沒有走重新準備而序號不符時（測試直接改序號），`draw_native_indexed_transition`
//!   退回原生索引畫格。Go 的 `hdCached` 快取是為了重新套用同一主題，Rust 不需要。

use sha2::{Digest, Sha256};

use super::*;

/// Go：`modern_hd_indexed_transition.go:16`，`type modernHDIndexedTransitionSource struct`
///
/// 不含 Go 的 `Input` 欄位（見模組說明）：它隨 [`Game::freeze_modern_hd_indexed_transition`] 一起回傳。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDIndexedTransitionSource {
    pub(crate) map_index: i64,
    pub(crate) palette: ColorPalette,
    pub(crate) luts: Vec<Vec<u8>>,
    pub(crate) passes: Vec<fdother::IndexedTransitionPass>,
    pub(crate) backgrounds: Vec<Vec<u8>>,
}

/// 轉場輸入的身分：地形格、控制位元組、LUT、單位與前景單位、每個單位的選擇器鍵、地圖寬、鏡頭、動畫週期、像素位移、
/// 視差捲動與視差像素。素材庫的 bank 由呼叫端另以位址比對（Go 同：簽章不含 bank）。
///
/// Go：`modern_hd_indexed_transition.go:25`，`func indexedHDInputIdentity(in indexedmap.NativeTransitionFrameInput) ([]any, error)`
///
/// 簽名改寫：Go 回傳要丟進 `json.Marshal` 的值清單；Rust 回傳同一批值的 SHA-256（以 `Debug` 文字與原始位元組餵入）。
pub(crate) fn indexed_hd_input_identity(r#in: &indexedmap::NativeTransitionFrameInput<'_>) -> Result<[u8; 32]> {
    let Some(cache) = r#in.selector_cache else {
        return Err(game_err!("modern HD indexed transition: selector cache absent"));
    };
    let keys = r#in
        .units
        .iter()
        .map(|unit| cache.key_for_slot(unit.slot).map_err(|err| game_err!("{err}")))
        .collect::<Result<Vec<_>>>()?;
    let mut digest = Sha256::new();
    digest.update(format!(
        "{:?}|{:?}|{:?}|{:?}|{:?}|{keys:?}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        r#in.cells,
        r#in.controls,
        r#in.terrain_lut,
        r#in.units,
        r#in.foreground_units,
        r#in.map_width,
        r#in.camera_x,
        r#in.camera_y,
        r#in.flip,
        r#in.terrain_cycle,
        r#in.idle_cycle,
        r#in.moving_cycle,
        r#in.pixel_shift,
        r#in.parallax_scroll_x,
        r#in.parallax_scroll_y,
    ));
    if let Some(parallax) = r#in.parallax {
        digest.update(&parallax.pixels);
    }
    Ok(digest.finalize().into())
}

impl Game {
    /// 凍結轉場的 HD 製作來源：`NativeFrameInput`、基準調色盤，以及九段各自的 LUT、通過幾何與「只畫地面」的背景 VGA。
    /// 背景以前一段完整的暫存緩衝為底（第 `i` 段的地面合成是接在第 `i - 1` 段的結果上，目的地相依的寫入才會一致）。
    ///
    /// Go：`modern_hd_indexed_transition.go:81`，`func (g *Game) freezeModernHDIndexedTransition(j *nativeIndexedTransitionJob) error`
    ///
    /// 簽名改寫：回傳 `(輸入, 來源)`，不寫進工作（見模組說明）；`input` 是工作輸入借用素材庫後的結果。
    pub(crate) fn freeze_modern_hd_indexed_transition<'a>(
        &'a self,
        job: &NativeIndexedTransitionJob,
        input: &indexedmap::NativeTransitionFrameInput<'a>,
    ) -> Result<(indexedmap::NativeFrameInput<'a>, ModernHDIndexedTransitionSource)> {
        let assets = self.native_map_assets.as_ref().ok_or_else(|| game_err!("native map assets unavailable"))?;
        let frozen = self.unit_present_hd_input(input)?;
        let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&job.baseline)?);
        let mut source = ModernHDIndexedTransitionSource { map_index: assets.map_index, palette, ..Default::default() };
        let mut ground = native_transition_input(&frozen);
        (ground.units, ground.foreground_units) = (Vec::new(), Vec::new());
        for (i, frame) in job.schedule.frames.iter().enumerate() {
            let lut = fdother::native_indexed_transition_lut(&assets.luts, frame.lut_index)?;
            let pass = fdother::build_native_indexed_transition_pass(
                job.spec.tile_x,
                job.spec.tile_y,
                frame.radius,
                job.spec.start_y,
                job.spec.end_y,
            )?;
            let mut work = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
            if i > 0 {
                work.copy_from_slice(&job.frame_work[i - 1]);
            }
            let mut vga = vec![0u8; indexedmap::NATIVE_MAP_VGA_SIZE as usize];
            indexedmap::compose_native_transition_frame(&mut work, &mut vga, &ground, pass, &lut)?;
            source.passes.push(pass);
            source.luts.push(lut);
            source.backgrounds.push(vga);
        }
        Ok((frozen, source))
    }

    /// 核對凍結來源與工作的原生製作完全一致：九段與 32 步都在、素材庫相同、凍結輸入的身分與工作輸入相同、素材 bank 相同，
    /// 以凍結輸入重新合成的九段暫存緩衝與 VGA 與工作保存的逐位元組相同。任何一項不符都不發布。
    ///
    /// Go：`modern_hd_indexed_transition.go:116`，`func (g *Game) validateModernHDIndexedTransition(j *nativeIndexedTransitionJob) error`
    ///
    /// 簽名改寫：多收凍結輸入與工作輸入（Go 從工作取）；Go 比對整份來源的 JSON 簽章，Rust 比對輸入身分（簽章其餘欄位是
    /// 準備函式剛從同一份工作算出的值，沒有可變動的空間）。
    pub(crate) fn validate_modern_hd_indexed_transition(
        &self,
        job: &NativeIndexedTransitionJob,
        source: &ModernHDIndexedTransitionSource,
        frozen: &indexedmap::NativeFrameInput<'_>,
        input: &indexedmap::NativeTransitionFrameInput<'_>,
    ) -> Result<()> {
        let incomplete = || game_err!("modern HD indexed transition: incomplete producer");
        let assets = self.native_map_assets.as_ref().ok_or_else(incomplete)?;
        if source.map_index != assets.map_index
            || [job.frame_work.len(), job.frame_vga.len(), source.passes.len(), source.luts.len()] != [9; 4]
            || source.backgrounds.len() != 9
            || job.schedule.frames.len() != 9
            || job.schedule.palette_deltas.len() != 32
        {
            return Err(incomplete());
        }
        let frozen_input = native_transition_input(frozen);
        if indexed_hd_input_identity(&frozen_input)? != indexed_hd_input_identity(input)? {
            return Err(game_err!("modern HD indexed transition: frozen source changed"));
        }
        let same = |a: Option<&fdicon::Bank>, b: Option<&fdicon::Bank>| {
            a.map(|bank| bank as *const fdicon::Bank) == b.map(|bank| bank as *const fdicon::Bank)
        };
        if !same(frozen_input.terrain_bank, input.terrain_bank)
            || !same(frozen_input.unit_bank, input.unit_bank)
            || !same(frozen_input.foreground_bank, input.foreground_bank)
        {
            return Err(game_err!("modern HD indexed transition: immutable bank source changed"));
        }
        let mut work = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
        let mut vga = vec![0u8; indexedmap::NATIVE_MAP_VGA_SIZE as usize];
        for (i, pass) in source.passes.iter().enumerate() {
            indexedmap::compose_native_transition_frame(&mut work, &mut vga, &frozen_input, *pass, &source.luts[i])?;
            if work != job.frame_work[i] || vga != job.frame_vga[i] {
                return Err(game_err!("modern HD indexed transition: native pass {i} changed"));
            }
        }
        if work != job.work {
            return Err(GameError::new("modern HD indexed transition: final work changed"));
        }
        Ok(())
    }

    /// 準備 41 張 HD 幀（九張放射幀加 32 個調色盤相加步驟）。主題沒有 HD 地圖人物時回空；只有部分人物是錯誤。
    ///
    /// Go：`modern_hd_indexed_transition.go:145`，`func (g *Game) prepareModernHDIndexedTransition(j *nativeIndexedTransitionJob, set *modernStoryPortraitSet) ([]*modernHDMapFrame, error)`
    ///
    /// 簽名改寫：多收凍結來源與輸入（見模組說明），驗證由呼叫端先做（[`Game::validate_modern_hd_indexed_transition`]）；
    /// 幀以 `Arc` 保存。
    pub(crate) fn prepare_modern_hd_indexed_transition(
        &self,
        job: &NativeIndexedTransitionJob,
        source: &ModernHDIndexedTransitionSource,
        frozen: &indexedmap::NativeFrameInput<'_>,
        set: &ModernStoryPortraitSet,
    ) -> Result<Vec<Arc<ModernHDMapFrame>>> {
        if set.map_sprites_hd.is_empty() {
            return Ok(Vec::new());
        }
        if set.map_sprites_hd.len() != 125 {
            return Err(game_err!("modern HD indexed transition: partial HD world"));
        }
        let units = build_modern_hd_map_unit_plan(&frozen.frame, UNIT_PRESENT_HD_BASE, &set.map_sprites_hd)?;
        for unit in &units {
            let picture = set.map_sprites_hd.get(&unit.group).and_then(|frames| frames.get(unit.frame as usize));
            if !picture.and_then(Option::as_ref).is_some_and(|picture| (picture.width, picture.height) == (144, 144)) {
                return Err(game_err!("modern HD indexed transition: selected HD unit absent or wrong size"));
            }
        }
        let seed = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
        let normal = self.prepare_modern_hd_command_steady(frozen, &seed, &job.frame_vga[0], &source.palette, set)?;
        let mut frames = Vec::with_capacity(41);
        let mut weights = std::collections::HashMap::new();
        for (i, pass) in source.passes.iter().enumerate() {
            let spec = ModernHDRadialMapSpec {
                input: frozen,
                palette: &source.palette,
                pass: *pass,
                lut: &source.luts[i],
                work_offset: 0,
                background: Some(&source.backgrounds[i]),
                ground: Vec::new(),
                stage: None,
            };
            let frame = self.prepare_modern_hd_radial_map(&spec, set, &normal, Some(&mut weights))?;
            frames.push(Arc::new(unit_present_hd_border(&frame, &job.frame_vga[i], &source.palette)));
        }
        for &delta in &job.schedule.palette_deltas {
            let mut frame = (*frames[8]).clone();
            frame.palette_add6 = u8::try_from(delta)
                .ok()
                .filter(|&add| add <= 63)
                .ok_or_else(|| game_err!("modern HD indexed transition: palette addition outside 0..63"))?;
            frames.push(Arc::new(frame));
        }
        Ok(frames)
    }

    /// 轉場啟動時準備 HD 幀（Go `startNativeIndexedTransition` 的 `freeze`＋`prepare`）。沒有主題或主題沒有 HD 地圖人物時
    /// 回空，原版模式不做任何事。回傳 `(幀, 主題序號)`。
    pub(crate) fn prepare_native_indexed_transition_hd(
        &self,
        job: &NativeIndexedTransitionJob,
    ) -> Result<(Vec<Arc<ModernHDMapFrame>>, u64)> {
        let Some(set) = self.modern_story_portraits.as_ref().filter(|set| !set.map_sprites_hd.is_empty()) else {
            return Ok((Vec::new(), 0));
        };
        let assets = self.native_map_assets.as_ref().ok_or_else(|| game_err!("native map assets unavailable"))?;
        let input = job.input.input(assets);
        let (frozen, source) = self.freeze_modern_hd_indexed_transition(job, &input)?;
        if set.map_sprites_hd.len() != 125 {
            return Err(game_err!("modern HD indexed transition: partial HD world"));
        }
        self.validate_modern_hd_indexed_transition(job, &source, &frozen, &input)?;
        let frames = self.prepare_modern_hd_indexed_transition(job, &source, &frozen, set)?;
        Ok((frames, self.modern_theme_token()))
    }
}

#[cfg(test)]
#[path = "modern_hd_indexed_transition_test.rs"]
pub(crate) mod tests;
