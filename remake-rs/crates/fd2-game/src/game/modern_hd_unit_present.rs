//! Go 來源：`remake/cmd/fd2/modern_hd_unit_present.go`（488 行）。
//!
//! #332 第二片：移植索引轉場與治療的製作鏈要用的 `unitPresentHDBase`、`unitPresentHDInput`、`unitPresentHDBorder`。
//! R6 開關前：移植 0x22253 單位登場本身：凍結來源（`freezeModernHDUnitPresentSource`、`signature`）、驗證
//! （`validateModernHDUnitPresentSource`）、HD 圖格宣告檢查（`unitPresentHDBank`）、地面層（`unitPresentHDGround`）、
//! 準備（`prepareModernHDUnitPresent`）、逐列條帶（`rasterUnitPresentHDRegion`、`unitPresentHDStripRows`）與換主題時的
//! 重新準備（`stageModernHDUnitPresent`）。
//!
//! 偏離 Go 的地方（Rust 的 `NativeFrameInput` 借用素材，不能存進工作）：
//! - Go 的來源持有兩份 `indexedmap.NativeFrameInput`（凍結前後的地圖輸入）。Rust 持有 [`FrozenCompoundMapInput`]（擁有輸入的
//!   可變部分，素材庫的 bank 在使用當下從目前的 `NativeMapAssets` 借出，見 `modern_hd_compound_map_source.rs`），所以來源可以
//!   存進工作，換主題時用同一份來源重新準備，不需要原生畫格以外的資料。
//! - Go 的簽章是 JSON 的 SHA-256；Rust 以 `Debug` 文字與原始位元組餵 SHA-256（同 `FrozenCompoundMapInput::digest`）。
//! - 來源在原版模式（沒有 HD 美術）也照 Go 無條件凍結，失敗是潛伏的：原版模式的工作不因凍結失敗而不建立（Go 的失敗只可能來自
//!   同一份輸入，原版 30 章重播沒有發生過），錯誤留到有主題要準備或換主題時才回報。

use std::collections::HashMap;

use sha2::{Digest, Sha256};

use super::modern_hd_terrain::ColourWeights;
use super::*;

/// Go：`modern_hd_unit_present.go:19`，`type modernHDUnitPresentSource struct`
///
/// 欄位改寫：`Before`／`After` 是擁有的凍結輸入；`Cursor` 是 `image.Point`；`Entries` 是 FDOTHER #6 的 114 到 124 共 11 格。
#[derive(Debug, Clone)]
pub(crate) struct ModernHDUnitPresentSource {
    pub(crate) stage: Option<NativeCh23AdapterState>,
    pub(crate) call: fdother::NativeUnitPresentCall,
    pub(crate) cursor: (i64, i64),
    pub(crate) map_index: i64,
    pub(crate) before: FrozenCompoundMapInput,
    pub(crate) after: FrozenCompoundMapInput,
    pub(crate) terrain: Vec<u8>,
    pub(crate) snapshot: Vec<u8>,
    pub(crate) initial_vga: Vec<u8>,
    pub(crate) entries: Vec<fdother::LMI1Entry>,
    pub(crate) passes: Vec<fdother::UnitPresentLUTFrame>,
    pub(crate) luts: Vec<Vec<u8>>,
    pub(crate) bridge_lut: Vec<u8>,
}

/// Go：`modern_hd_unit_present.go:16`，`const unitPresentHDBase = 0x8088`
pub(crate) const UNIT_PRESENT_HD_BASE: i64 = 0x8088;

/// 一次準備的結果：每一個原生畫格一張 HD 幀，加上橋接段的放射幀（Go 的 `hdCachedBridge`）。
pub(crate) struct PreparedUnitPresent {
    pub(crate) frames: Vec<Arc<ModernHDMapFrame>>,
    pub(crate) bridge: Option<Arc<ModernHDMapFrame>>,
}

impl Game {
    /// 把 0x24618 轉場輸入轉成不含選取覆蓋層與 HUD 的 `NativeFrameInput`（HD 製作用）。
    ///
    /// Go：`modern_hd_unit_present.go:32`，`func (g *Game) unitPresentHDInput(in indexedmap.NativeTransitionFrameInput) (indexedmap.NativeFrameInput, error)`
    ///
    /// 簽名改寫：回傳值借用 `in` 與素材庫的資源（Go 是指標）。Go 的 `in.SelectorCache.Clone()` 在 Rust 是借用同一份快取（唯讀）。
    pub(crate) fn unit_present_hd_input<'a>(
        &'a self,
        r#in: &indexedmap::NativeTransitionFrameInput<'a>,
    ) -> Result<indexedmap::NativeFrameInput<'a>> {
        let assets = self.native_map_assets.as_ref().ok_or_else(|| game_err!("native map assets unavailable"))?;
        let frame = indexedmap::FrameInput {
            terrain_bank: r#in.terrain_bank,
            range_bank: assets.range.as_ref(),
            unit_bank: r#in.unit_bank,
            foreground_bank: r#in.foreground_bank,
            selector_cache: r#in.selector_cache,
            cells: r#in.cells.clone(),
            controls: r#in.controls,
            lut: r#in.terrain_lut,
            map_width: r#in.map_width,
            camera_x: r#in.camera_x,
            camera_y: r#in.camera_y,
            flip: r#in.flip,
            terrain_cycle: r#in.terrain_cycle,
            idle_cycle: r#in.idle_cycle,
            moving_cycle: r#in.moving_cycle,
            pixel_shift: r#in.pixel_shift,
            units: r#in.units.clone(),
            foreground_units: r#in.foreground_units.clone(),
            parallax: r#in.parallax,
            parallax_scroll_x: r#in.parallax_scroll_x,
            parallax_scroll_y: r#in.parallax_scroll_y,
            ..Default::default()
        };
        freeze_modern_hd_command_geometry(&indexedmap::NativeFrameInput { frame, ..Default::default() })
    }

    /// 凍結 0x22253 的 HD 製作來源：呼叫參數、可見游標、前後兩份地圖輸入、地形快照、LUT 快照、初始 VGA、FDOTHER #6 的
    /// 114 到 124 共 11 格、十六次 LUT 通過與各自的 LUT、橋接 LUT，以及第 23 章的暫存狀態。
    ///
    /// Go：`modern_hd_unit_present.go:51`，`func (g *Game) freezeModernHDUnitPresentSource(call fdother.NativeUnitPresentCall, view battle.NativeMapViewState, before, after indexedmap.NativeTransitionFrameInput, terrain, snapshot, initialVGA []byte, passes []fdother.UnitPresentLUTFrame, bridgeLUT []byte, stage *nativeCh23AdapterState) (*modernHDUnitPresentSource, error)`
    ///
    /// 簽名改寫：回傳擁有的來源（見模組說明）；`view` 只取可見游標。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn freeze_modern_hd_unit_present_source(
        &self,
        call: fdother::NativeUnitPresentCall,
        view: &battle::NativeMapViewState,
        before: &indexedmap::NativeTransitionFrameInput<'_>,
        after: &indexedmap::NativeTransitionFrameInput<'_>,
        terrain: &[u8],
        snapshot: &[u8],
        initial_vga: &[u8],
        passes: &[fdother::UnitPresentLUTFrame],
        bridge_lut: &[u8],
        stage: Option<&NativeCh23AdapterState>,
    ) -> Result<ModernHDUnitPresentSource> {
        let assets = self.native_map_assets.as_ref().ok_or_else(|| game_err!("native map assets unavailable"))?;
        let a = self.unit_present_hd_input(before)?;
        let b = self.unit_present_hd_input(after)?;
        let mut source = ModernHDUnitPresentSource {
            stage: stage.cloned(),
            call,
            cursor: (view.visible_cursor_x, view.visible_cursor_y),
            map_index: assets.map_index,
            before: freeze_compound_map_input(assets.map_index, &a)?,
            after: freeze_compound_map_input(assets.map_index, &b)?,
            terrain: terrain.to_vec(),
            snapshot: snapshot.to_vec(),
            initial_vga: initial_vga.to_vec(),
            entries: Vec::with_capacity(11),
            passes: passes.to_vec(),
            luts: Vec::with_capacity(passes.len()),
            bridge_lut: bridge_lut.to_vec(),
        };
        for index in 114..=124usize {
            let entry =
                assets.fdother6.get(index).ok_or_else(|| game_err!("modern HD unit present: LMI source absent"))?;
            source.entries.push(entry.clone());
        }
        for pass in passes {
            let lut = usize::try_from(pass.lut_index)
                .ok()
                .and_then(|index| assets.luts.get(index))
                .ok_or_else(|| game_err!("modern HD unit present: LUT source absent"))?;
            source.luts.push(lut.clone());
        }
        Ok(source)
    }

    /// 以凍結來源重新合成 0x22253 的每一個原生畫格，必須與工作保存的逐位元組相同；簽章、地圖、遞延邊界與 LUT 時程也要相同。
    ///
    /// Go：`modern_hd_unit_present.go:111`，`func (g *Game) validateModernHDUnitPresentSource(j *nativeUnitPresentJob) error`
    pub(crate) fn validate_modern_hd_unit_present_source(&self, j: &NativeUnitPresentJob) -> Result<()> {
        let incomplete = || game_err!("modern HD unit present: incomplete frozen producer");
        let assets = self.native_map_assets.as_ref().ok_or_else(incomplete)?;
        let Some(s) = j.hd_source.as_ref() else { return Err(incomplete()) };
        if s.map_index != assets.map_index
            || s.entries.len() != 11
            || s.passes.len() != 16
            || s.luts.len() != 16
            || s.bridge_lut.len() != 256
            || s.initial_vga.len() as i64 != indexedmap::NATIVE_MAP_VGA_SIZE
            || j.palette.len() != 256
        {
            return Err(incomplete());
        }
        if s.signature(assets, &j.palette).ok() != Some(j.hd_signature) {
            return Err(game_err!("modern HD unit present: frozen source changed"));
        }
        if s.call.unit_slot != j.unit_slot
            || i64::from(s.call.new_x) != j.new_x
            || i64::from(s.call.new_y) != j.new_y
            || j.mutation_at != 17
        {
            return Err(game_err!("modern HD unit present: mutation boundary changed"));
        }
        let passes = fdother::native_unit_present_lut_frames(s.cursor.0, s.cursor.1)?;
        for (i, pass) in passes.iter().enumerate() {
            if pass != &s.passes[i] || s.luts[i].len() != 256 {
                return Err(game_err!("modern HD unit present: LUT schedule changed"));
            }
        }
        s.before.with_input(assets, |before| {
            s.after.with_input(assets, |after| self.recompose_unit_present(j, s, assets, before, after, &passes))
        })
    }

    fn recompose_unit_present(
        &self,
        j: &NativeUnitPresentJob,
        s: &ModernHDUnitPresentSource,
        assets: &NativeMapAssets,
        before: &indexedmap::NativeFrameInput<'_>,
        after: &indexedmap::NativeFrameInput<'_>,
        passes: &[fdother::UnitPresentLUTFrame],
    ) -> Result<()> {
        let (before, after) = (native_transition_input(before), native_transition_input(after));
        let (visual_x, visual_y) = (i64::from(s.call.visual_x), i64::from(s.call.visual_y));
        let mut terrain = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
        if s.map_index == 23 {
            let Some(stage) = s.stage.as_ref() else {
                return Err(game_err!("modern HD unit present: frozen stage absent"));
            };
            indexedmap::seed_native_ch23_staging(&mut terrain, &stage.staging)?;
        }
        indexedmap::compose_native_unit_present_terrain_snapshot(&mut terrain, &before)?;
        if terrain != s.terrain {
            return Err(game_err!("modern HD unit present: terrain snapshot changed"));
        }
        let mut snapshot = vec![0u8; terrain.len()];
        indexedmap::compose_native_unit_present_lut_snapshot(
            &mut snapshot,
            &terrain,
            &before,
            &s.entries[10],
            visual_x,
            visual_y,
        )?;
        if snapshot != s.snapshot {
            return Err(game_err!("modern HD unit present: LMI snapshot changed"));
        }
        let layout =
            indexedmap::native_unit_present_strip_layout_for(visual_x, visual_y, before.camera_x, before.camera_y);
        let count = (27 + layout.rows) as usize;
        if j.work_frames.len() != count || j.vga_frames.len() != count || j.waits.len() != count {
            return Err(game_err!("modern HD unit present: native frame count changed"));
        }
        let mut index = 0usize;
        let mut check = |work: &[u8], vga: &[u8], wait: i64| -> Result<()> {
            if index >= count || work != j.work_frames[index] || vga != j.vga_frames[index] || j.waits[index] != wait {
                return Err(game_err!("modern HD unit present: native frame {index} changed"));
            }
            index += 1;
            Ok(())
        };
        let mut work = vec![0u8; terrain.len()];
        let mut vga = s.initial_vga.clone();
        for entry in &s.entries {
            indexedmap::compose_native_unit_present_intro_frame(
                &mut work, &mut vga, &terrain, &before, entry, visual_x, visual_y,
            )?;
            check(&work, &vga, 3)?;
        }
        for (i, pass) in passes[..6].iter().enumerate() {
            indexedmap::compose_native_unit_present_lut_frame(
                &mut work, &mut vga, &snapshot, &s.luts[i], &before, pass,
            )?;
            check(&work, &vga, native_delay_ticks(pass.delay_ms) + pass.delay_ticks * 3)?;
        }
        let mut rows: Vec<Vec<u8>> = Vec::new();
        let mut capture = |_row: i64, vga: &[u8]| -> indexedmap::Result<()> {
            rows.push(vga.to_vec());
            Ok(())
        };
        indexedmap::compose_native_unit_present_strip_bridge(
            &mut work,
            &mut vga,
            &snapshot,
            &s.bridge_lut,
            &after,
            visual_x,
            visual_y,
            s.cursor.0,
            s.cursor.1,
            Some(&mut capture),
        )?;
        for row in rows {
            check(&work, &row, native_delay_ticks(10))?;
        }
        for (i, pass) in passes[6..].iter().enumerate() {
            indexedmap::compose_native_unit_present_lut_frame(
                &mut work,
                &mut vga,
                &snapshot,
                &s.luts[i + 6],
                &after,
                pass,
            )?;
            check(&work, &vga, pass.delay_ticks * 3)?;
        }
        let _ = assets;
        Ok(())
    }

    /// 這一組 FDOTHER #6 的 114 到 124 在主題裡有沒有 HD 重繪（宣告了或有圖）。宣告了就逐格核對來源與尺寸，部分宣告或來源
    /// 改變是錯誤。
    ///
    /// Go：`modern_hd_unit_present.go:171`，`func unitPresentHDBank(j *nativeUnitPresentJob, set *modernStoryPortraitSet) (bool, error)`
    pub(crate) fn unit_present_hd_bank(
        &self,
        j: &NativeUnitPresentJob,
        set: Option<&ModernStoryPortraitSet>,
    ) -> Result<bool> {
        let Some(set) = set else { return Ok(false) };
        if !has_heal_hd_bank(set.map_effects.as_ref(), 114, 124) {
            return Ok(false);
        }
        let Some(source) = j.hd_source.as_ref().filter(|s| s.entries.len() == 11) else {
            return Err(game_err!("modern HD unit present: incomplete native LMI source"));
        };
        let bank = set.map_effects.as_ref().expect("has_heal_hd_bank 檢查過");
        for n in 114..=124i64 {
            let entry = &source.entries[(n - 114) as usize];
            let ok =
                bank.frames.get(&n).is_some_and(|frame| frame.rect == rect(0, 0, entry.width * 6, entry.height * 6))
                    && bank.native.get(&n) == Some(&modern_lmi_hd_description(n, entry));
            if !ok {
                return Err(game_err!("modern HD unit present: partial or changed declared LMI group"));
            }
        }
        Ok(true)
    }

    /// 一格 LMI 的地面層：主題宣告了就用它的 HD 圖，沒有宣告就把原生圖格放大六倍（索引 0 透明，其餘取調色盤）。
    ///
    /// Go：`modern_hd_unit_present.go:190`，`func unitPresentHDGround(s *modernHDUnitPresentSource, set *modernStoryPortraitSet, palette color.Palette, index int, has bool) modernHDRadialGroundLayer`
    pub(crate) fn unit_present_hd_ground(
        s: &ModernHDUnitPresentSource,
        set: &ModernStoryPortraitSet,
        palette: &[ColorRgba],
        index: i64,
        has: bool,
    ) -> Result<ModernHDRadialGroundLayer> {
        let entry = &s.entries[(index - 114) as usize];
        let origin = fdother::native_unit_present_byte_origin(
            i64::from(s.call.visual_x),
            i64::from(s.call.visual_y),
            s.before.camera_x(),
            s.before.camera_y(),
        );
        let (x, y) = (origin % 456 - UNIT_PRESENT_HD_BASE % 456, origin / 456 - UNIT_PRESENT_HD_BASE / 456);
        // 視窗相對座標貼到 HD 世界的視窗原點（原版 (4,4)）。
        let at = native_event_hd_point(x, y);
        let mut layer = ModernHDRadialGroundLayer {
            rect: rect(at.x, at.y, at.x + entry.width * 6, at.y + entry.height * 6),
            ..Default::default()
        };
        if has {
            let frame = set
                .map_effects
                .as_ref()
                .and_then(|bank| bank.frames.get(&index))
                .ok_or_else(|| game_err!("modern HD unit present: declared LMI source absent"))?;
            layer.image = Some(Arc::new(picture_from_go_rgba(frame)));
            return Ok(layer);
        }
        layer.native = Some(entry.clone());
        let (width, height) = (entry.width * 6, entry.height * 6);
        let mut picture = Picture::new_image(width, height);
        let data = picture.pixels_mut();
        for yy in 0..height {
            for xx in 0..width {
                let v = entry.pixels[(yy / 6 * entry.width + xx / 6) as usize];
                if v != 0 {
                    let c = palette[usize::from(v)];
                    let to = ((yy * width + xx) * 4) as usize;
                    data[to..to + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
        layer.image = Some(Arc::new(picture));
        Ok(layer)
    }

    /// 準備 0x22253 的整組 HD 幀：十一張開場、六張收縮、逐列條帶與十張釋放。主題沒有 HD 世界時回 `None`（Go 的 `nil, nil`）。
    /// 同一個主題已經準備過（快取）時沿用，但仍重新驗證來源與舞台底圖。
    ///
    /// Go：`modern_hd_unit_present.go:216`，`func (g *Game) prepareModernHDUnitPresent(j *nativeUnitPresentJob, set *modernStoryPortraitSet) ([]*modernHDMapFrame, error)`
    ///
    /// 簽名改寫：多回傳橋接的放射幀（Go 寫進 `j.hdCachedBridge`）；`set` 是呼叫端指定的主題（`None` 是 Go 的 `nil`）。
    pub(crate) fn prepare_modern_hd_unit_present(
        &self,
        j: &NativeUnitPresentJob,
        set: Option<&ModernStoryPortraitSet>,
        token: u64,
    ) -> Result<Option<PreparedUnitPresent>> {
        let Some(set) = set else { return Ok(None) };
        let Some(s) = j.hd_source.as_ref() else {
            return match j.hd_source_err.as_deref() {
                Some(err) => Err(game_err!("modern HD unit present: frozen source unavailable: {err}")),
                None => Err(game_err!("modern HD unit present: owner absent")),
            };
        };
        let has = self.unit_present_hd_bank(j, Some(set))?;
        if set.map_sprites_hd.len() != 125 {
            if has {
                return Err(game_err!("modern HD unit present: declared effects without HD world"));
            }
            return Ok(None);
        }
        self.validate_modern_hd_unit_present_source(j)?;
        let assets = self.native_map_assets.as_ref().ok_or_else(|| game_err!("native map assets unavailable"))?;
        for input in [&s.before, &s.after] {
            input.with_input(assets, |input| {
                let plans = build_modern_hd_map_unit_plan(&input.frame, UNIT_PRESENT_HD_BASE, &set.map_sprites_hd)?;
                for plan in &plans {
                    let source = set.map_sprites_hd.get(&plan.group).and_then(|frames| frames.get(plan.frame as usize));
                    if !source
                        .and_then(Option::as_ref)
                        .is_some_and(|source| (source.width, source.height) == (144, 144))
                    {
                        return Err(game_err!("modern HD unit present: selected HD world unit absent or wrong size"));
                    }
                }
                Ok(())
            })?;
        }
        s.before
            .with_input(assets, |before| {
                s.after
                    .with_input(assets, |after| self.prepare_unit_present_frames(j, s, set, token, has, before, after))
            })
            .map(Some)
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_unit_present_frames(
        &self,
        j: &NativeUnitPresentJob,
        s: &ModernHDUnitPresentSource,
        set: &ModernStoryPortraitSet,
        token: u64,
        has: bool,
        before_input: &indexedmap::NativeFrameInput<'_>,
        after_input: &indexedmap::NativeFrameInput<'_>,
    ) -> Result<PreparedUnitPresent> {
        let palette = &j.palette;
        let before = self.prepare_modern_hd_command_steady_stage(
            before_input,
            &s.terrain,
            &s.initial_vga,
            palette,
            set,
            s.stage.as_ref(),
        )?;
        let after = self.prepare_modern_hd_command_steady_stage(
            after_input,
            &s.terrain,
            &s.initial_vga,
            palette,
            set,
            s.stage.as_ref(),
        )?;
        // Validate the stage even when the frame set is already cached.
        if token != 0
            && j.hd_cached_theme == token
            && j.hd_cached.len() == j.vga_frames.len()
            && let Some(bridge) = j.hd_cached_bridge.clone()
        {
            return Ok(PreparedUnitPresent { frames: j.hd_cached.clone(), bridge: Some(bridge) });
        }
        let mut terrain_vga = s.initial_vga.clone();
        indexedmap::copy_native_unit_present_viewport(&mut terrain_vga, &s.terrain)?;
        let mut frames: Vec<Arc<ModernHDMapFrame>> = Vec::with_capacity(j.vga_frames.len());
        for index in 114..=124i64 {
            let mut f = command_hd_object_frame(&before, &terrain_vga, palette);
            f.terrain.extend(before.terrain.iter().cloned());
            let layer = Self::unit_present_hd_ground(s, set, palette, index, has)?;
            f.terrain.push(ModernHDTerrainDraw {
                image: layer.image.ok_or_else(|| game_err!("modern HD unit present: ground layer absent"))?,
                rect: layer.rect,
                frame: 0,
                work_offset: 0,
                scale_to_rect: false,
            });
            frames.push(Arc::new(unit_present_hd_border(&f, &j.vga_frames[frames.len()], palette)));
        }
        let mut weights = HashMap::new();
        let ground = Self::unit_present_hd_ground(s, set, palette, 124, has)?;
        let radial = |input: &indexedmap::NativeFrameInput<'_>,
                      normal: &ModernHDMapFrame,
                      pass: &fdother::UnitPresentLUTFrame,
                      lut: &[u8],
                      weights: &mut HashMap<u32, ColourWeights>|
         -> Result<ModernHDMapFrame> {
            let mut transition = native_transition_input(input);
            (transition.units, transition.foreground_units) = (Vec::new(), Vec::new());
            let mut work = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
            let mut vga = s.initial_vga.clone();
            indexedmap::compose_native_unit_present_lut_frame(&mut work, &mut vga, &s.terrain, lut, &transition, pass)?;
            let spec = ModernHDRadialMapSpec {
                input,
                palette,
                pass: pass.pass,
                lut,
                work_offset: UNIT_PRESENT_HD_BASE,
                background: Some(&vga),
                ground: vec![ground.clone()],
                stage: s.stage.as_ref(),
            };
            self.prepare_modern_hd_radial_map(&spec, set, normal, Some(weights))
        };
        for (i, pass) in s.passes[..6].iter().enumerate() {
            frames.push(Arc::new(radial(before_input, &before, pass, &s.luts[i], &mut weights)?));
        }
        let bridge_pass = fdother::native_unit_present_lut_pass(s.cursor.0 * 24 + 12, s.cursor.1 * 24 + 15, 0)?;
        let bridge = Arc::new(radial(
            after_input,
            &after,
            &fdother::UnitPresentLUTFrame { pass: bridge_pass, ..Default::default() },
            &s.bridge_lut,
            &mut weights,
        )?);
        let layout = indexedmap::native_unit_present_strip_layout_for(
            i64::from(s.call.visual_x),
            i64::from(s.call.visual_y),
            before_input.frame.camera_x,
            before_input.frame.camera_y,
        );
        let at = usize::try_from(j.mutation_at).map_err(|_| game_err!("modern HD unit present: mutation boundary"))?;
        let rows = unit_present_hd_strip_rows(&bridge, &layout, &j.work_frames[at], palette)?;
        let contract = frames.last().expect("收縮段已建立").clone();
        let mut overlays: Vec<ModernHDMapOverlayDraw> = Vec::new();
        for (n, row) in rows.into_iter().enumerate() {
            overlays.extend(row);
            let mut f = unit_present_hd_border(&contract, &j.vga_frames[at + n], palette);
            f.overlays = overlays.clone();
            frames.push(Arc::new(f));
        }
        for (i, pass) in s.passes[6..].iter().enumerate() {
            frames.push(Arc::new(radial(after_input, &after, pass, &s.luts[i + 6], &mut weights)?));
        }
        if frames.len() != j.vga_frames.len() {
            return Err(game_err!("modern HD unit present: incomplete HD schedule"));
        }
        Ok(PreparedUnitPresent { frames, bridge: Some(bridge) })
    }

    /// 單位登場工作的根：進行中的 0x22253、修飾演出排隊的重定位工作、對焦工作排隊的登場工作。每個根沿 `hd_next` 接下一段。
    fn unit_present_roots(&self) -> Vec<UnitPresentRoot> {
        let mut roots = Vec::new();
        if self.native_unit_present.is_some() {
            roots.push(UnitPresentRoot::Active);
        }
        if self.native_modifier_presentation.as_ref().is_some_and(|j| j.unit_present.is_some()) {
            roots.push(UnitPresentRoot::Modifier);
        }
        if self.focus_job.as_ref().is_some_and(|j| j.unit_present.is_some()) {
            roots.push(UnitPresentRoot::Focus);
        }
        roots
    }

    /// 換主題或換介面時替所有單位登場工作重新準備 HD 幀。全部成功才回傳發布函式，任何一個失敗整個切換失敗。
    ///
    /// Go：`modern_hd_unit_present.go:461`，`func (g *Game) stageModernHDUnitPresent(set *modernStoryPortraitSet) (func(), error)`
    ///
    /// 簽名改寫：目標主題取目前的 `modern_story_portraits`（呼叫端暫時裝上，失敗時還原）與 [`Game::modern_theme_token`]。
    pub(crate) fn stage_modern_hd_unit_present(&self) -> Result<StagedAction> {
        let (set, token) = (self.modern_story_portraits.as_ref(), self.modern_theme_token());
        let mut staged: Vec<(UnitPresentRoot, usize, Option<PreparedUnitPresent>)> = Vec::new();
        for root in self.unit_present_roots() {
            let mut depth = 0;
            let mut job = root.job(self);
            while let Some(j) = job {
                let prepared = self.prepare_modern_hd_unit_present(j, set, token)?;
                staged.push((root, depth, prepared));
                depth += 1;
                job = j.hd_next.as_deref();
            }
        }
        Ok(Box::new(move |g: &mut Game| {
            for (root, depth, prepared) in staged {
                let Some(j) = root.job_mut(g, depth) else { continue };
                match prepared {
                    Some(prepared) => {
                        j.hd_cached = prepared.frames.clone();
                        j.hd_cached_theme = token;
                        j.hd_cached_bridge = prepared.bridge;
                        j.hd_frames = prepared.frames;
                    }
                    None => j.hd_frames = Vec::new(),
                }
                j.hd_theme = token;
            }
        }))
    }
}

/// 單位登場工作的根（Go `stageModernHDUnitPresent` 的 `roots`）。
#[derive(Clone, Copy)]
enum UnitPresentRoot {
    Active,
    Modifier,
    Focus,
}

impl UnitPresentRoot {
    fn job(self, g: &Game) -> Option<&NativeUnitPresentJob> {
        match self {
            Self::Active => g.native_unit_present.as_ref(),
            Self::Modifier => g.native_modifier_presentation.as_ref().and_then(|j| j.unit_present.as_ref()),
            Self::Focus => g.focus_job.as_ref().and_then(|j| j.unit_present.as_ref()),
        }
    }

    fn job_mut(self, g: &mut Game, depth: usize) -> Option<&mut NativeUnitPresentJob> {
        let mut job = match self {
            Self::Active => g.native_unit_present.as_mut(),
            Self::Modifier => g.native_modifier_presentation.as_mut().and_then(|j| j.unit_present.as_mut()),
            Self::Focus => g.focus_job.as_mut().and_then(|j| j.unit_present.as_mut()),
        };
        for _ in 0..depth {
            job = job?.hd_next.as_deref_mut();
        }
        job
    }
}

impl ModernHDUnitPresentSource {
    /// 來源與調色盤的簽章：兩份輸入的身分、呼叫、游標、地圖、暫存狀態、11 格 LMI、十六次通過、各自的 LUT、橋接 LUT、調色盤，
    /// 加上地形快照、LUT 快照與初始 VGA 的原始位元組。
    ///
    /// Go：`modern_hd_unit_present.go:80`，`func (s *modernHDUnitPresentSource) signature(palette color.Palette) ([32]byte, error)`
    ///
    /// 簽名改寫：需要素材庫取輸入身分（視差像素），見 [`FrozenCompoundMapInput::digest`]。
    pub(crate) fn signature(&self, assets: &NativeMapAssets, palette: &[ColorRgba]) -> Result<[u8; 32]> {
        let mut hash = Sha256::new();
        hash.update(self.before.digest(assets)?);
        hash.update(self.after.digest(assets)?);
        hash.update(format!(
            "{:?}|{:?}|{}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}",
            self.call,
            self.cursor,
            self.map_index,
            self.stage.as_ref().map(|s| (&s.staging, s.row_shift, s.latch, s.tick_snapshot, s.initial_complete)),
            self.entries,
            self.passes,
            self.luts,
            self.bridge_lut,
            palette,
        ));
        hash.update(&self.terrain);
        hash.update(&self.snapshot);
        hash.update(&self.initial_vga);
        Ok(hash.finalize().into())
    }
}

/// 把幀的外圈（312×192 視窗以外）改畫原生 VGA 畫格；背景是複本，不改原幀。
///
/// Go：`modern_hd_unit_present.go:235`，`func unitPresentHDBorder(frame *modernHDMapFrame, vga []byte, palette color.Palette) *modernHDMapFrame`
///
/// 事件幀的視窗與穩定地圖同在 (4,4)（見 [`modern_player9_event_frame`]），所以邊框是 312×192 窗格外的四邊。
pub(crate) fn unit_present_hd_border(frame: &ModernHDMapFrame, vga: &[u8], palette: &[ColorRgba]) -> ModernHDMapFrame {
    let mut out = frame.clone();
    if let Some(background) = frame.background.as_ref() {
        let mut copy = (**background).clone();
        let data = copy.pixels_mut();
        for y in 0..200usize {
            for x in 0..320usize {
                if !native_event_viewport_contains(x, y) {
                    let c = palette[usize::from(vga[y * 320 + x])];
                    data[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                }
            }
        }
        out.background = Some(Arc::new(copy));
    }
    out
}

/// 一塊 CPU 光柵化的區域：座標是絕對的 HD 像素（Go `image.NewRGBA(region)` 的 `Rect.Min` 不是 0）。
pub(crate) struct RasteredRegion {
    pub(crate) region: Rectangle,
    data: Vec<u8>,
}

impl RasteredRegion {
    /// Go `RGBAAt(x, y)`：預乘的 RGBA。
    fn at(&self, x: i64, y: i64) -> [u8; 4] {
        let width = self.region.max.x - self.region.min.x;
        let at = (((y - self.region.min.y) * width + (x - self.region.min.x)) * 4) as usize;
        [self.data[at], self.data[at + 1], self.data[at + 2], self.data[at + 3]]
    }
}

/// Only the bounded, UI-free after-world patch is rastered on the CPU. The normal GPU renderer still owns every full frame
/// and final presentation.
///
/// Go：`modern_hd_unit_present.go:326`，`func rasterUnitPresentHDRegion(frame *modernHDMapFrame, region image.Rectangle) (*image.RGBA, error)`
pub(crate) fn raster_unit_present_hd_region(frame: &ModernHDMapFrame, region: Rectangle) -> Result<RasteredRegion> {
    if !frame.units.is_empty()
        || frame.range.is_some()
        || frame.hud_unit.is_some()
        || frame.hud_panel.is_some()
        || !frame.overlays.is_empty()
    {
        return Err(game_err!("modern HD unit present: unsupported strip plane"));
    }
    if let Some(ui) = frame.ui.as_ref()
        && ui.read_pixels().as_chunks::<4>().0.iter().any(|pixel| pixel[3] != 0)
    {
        return Err(game_err!("modern HD unit present: strip source contains UI"));
    }
    let bounds = modern_hd_map_viewport();
    let region = Rectangle {
        min: Point { x: region.min.x.max(bounds.min.x), y: region.min.y.max(bounds.min.y) },
        max: Point { x: region.max.x.min(bounds.max.x), y: region.max.y.min(bounds.max.y) },
    };
    let (width, height) = ((region.max.x - region.min.x).max(0), (region.max.y - region.min.y).max(0));
    let mut out = RasteredRegion { region, data: vec![0; (width * height * 4) as usize] };
    let mut paint = |source: &Picture, area: Rectangle| {
        let (dx, dy) = (area.max.x - area.min.x, area.max.y - area.min.y);
        if dx <= 0 || dy <= 0 {
            return;
        }
        let at = Rectangle {
            min: Point { x: area.min.x.max(region.min.x), y: area.min.y.max(region.min.y) },
            max: Point { x: area.max.x.min(region.max.x), y: area.max.y.min(region.max.y) },
        };
        let pixels = source.read_pixels();
        for y in at.min.y..at.max.y {
            for x in at.min.x..at.max.x {
                let (sx, sy) = ((x - area.min.x) * source.width / dx, (y - area.min.y) * source.height / dy);
                let from = ((sy * source.width + sx) * 4) as usize;
                let v = &pixels[from..from + 4];
                if v[3] == 0 {
                    continue;
                }
                let to = (((y - region.min.y) * width + (x - region.min.x)) * 4) as usize;
                let a = 255 - i64::from(v[3]);
                for (c, &value) in v.iter().enumerate() {
                    let d = i64::from(out.data[to + c]);
                    out.data[to + c] = (i64::from(value) + (d * a + 127) / 255).min(255) as u8;
                }
            }
        }
    };
    if let Some(background) = frame.background.as_ref() {
        paint(background, rect(0, 0, 1920, 1200));
    }
    for terrain in &frame.terrain {
        paint(&terrain.image, terrain.rect);
    }
    for foreground in &frame.foreground {
        paint(foreground.hd_image.as_ref().unwrap_or(&foreground.image), foreground.rect);
    }
    Ok(out)
}

/// 逐列條帶：橋接段每一列把 24 個工作位元組（視窗內取 HD 光柵化的世界，視窗外取原生調色盤色）畫成 6 倍高的覆蓋層。回傳每一列
/// 的覆蓋層清單。
///
/// Go：`modern_hd_unit_present.go:380`，`func unitPresentHDStripRows(after *modernHDMapFrame, layout indexedmap.NativeUnitPresentStripLayout, work []byte, palette color.Palette) ([][]modernHDMapOverlayDraw, error)`
pub(crate) fn unit_present_hd_strip_rows(
    after: &ModernHDMapFrame,
    layout: &indexedmap::NativeUnitPresentStripLayout,
    work: &[u8],
    palette: &[ColorRgba],
) -> Result<Vec<Vec<ModernHDMapOverlayDraw>>> {
    let in_view = |p: Point| (0..312).contains(&p.x) && (0..192).contains(&p.y);
    let position =
        |index: i64| Point { x: index % 456 - UNIT_PRESENT_HD_BASE % 456, y: index / 456 - UNIT_PRESENT_HD_BASE / 456 };
    let mut source: Option<Rectangle> = None;
    for row in 0..layout.rows {
        for col in 0..24 {
            let p = position(layout.work_offset + row * 456 + col);
            if in_view(p) {
                let one = rect(p.x, p.y, p.x + 1, p.y + 1);
                source = Some(match source {
                    None => one,
                    Some(union) => Rectangle {
                        min: Point { x: union.min.x.min(one.min.x), y: union.min.y.min(one.min.y) },
                        max: Point { x: union.max.x.max(one.max.x), y: union.max.y.max(one.max.y) },
                    },
                });
            }
        }
    }
    let source = source.unwrap_or_default();
    // `source` 是視窗相對的原生座標；HD 世界的視窗原點在 (24,24)。
    let (from, to) =
        (native_event_hd_point(source.min.x, source.min.y), native_event_hd_point(source.max.x, source.max.y));
    let area = Rectangle { min: from, max: to };
    let picture = raster_unit_present_hd_region(after, area)?;
    let mut result = Vec::with_capacity(layout.rows as usize);
    for row in 0..layout.rows {
        let mut overlays = Vec::new();
        let mut col = 0;
        while col < 24 {
            let dst = layout.vga_offset + row * 320 + col;
            let (x, y) = (dst % 320, dst / 320);
            let width = (24 - col).min(320 - x);
            let mut patch = Picture::new_image(width * 6, 6);
            let data = patch.pixels_mut();
            for n in 0..width {
                let index = layout.work_offset + row * 456 + col + n;
                if index < 0 || index >= work.len() as i64 {
                    return Err(game_err!("modern HD unit present: strip source outside work"));
                }
                let p = position(index);
                for yy in 0..6 {
                    for xx in 0..6 {
                        let pixel = if in_view(p) {
                            let at = native_event_hd_point(p.x, p.y);
                            picture.at(at.x + xx, at.y + yy)
                        } else {
                            let c = palette[usize::from(work[index as usize])];
                            [c.r, c.g, c.b, c.a]
                        };
                        if pixel[3] != 255 {
                            return Err(game_err!("modern HD unit present: strip background not opaque"));
                        }
                        let to = ((yy * width * 6 + n * 6 + xx) * 4) as usize;
                        data[to..to + 4].copy_from_slice(&pixel);
                    }
                }
            }
            overlays.push(ModernHDMapOverlayDraw {
                entry: -1,
                image: Some(Arc::new(patch)),
                rect: rect(x * 6, y * 6, (x + width) * 6, (y + 1) * 6),
                scale_to_rect: false,
            });
            col += width;
        }
        result.push(overlays);
    }
    Ok(result)
}

#[cfg(test)]
#[path = "modern_hd_unit_present_test.rs"]
mod tests;
