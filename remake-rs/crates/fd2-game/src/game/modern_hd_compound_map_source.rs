//! Go 來源：`remake/cmd/fd2/modern_hd_compound_map_source.go`（192 行）。
//!
//! #334 A 片：複合地圖場景的凍結來源、簽章與驗證。
//!
//! Go 的場景持有 `indexedmap.NativeFrameInput` 值（借用素材庫的指標欄位）。Rust 的 [`indexedmap::NativeFrameInput`] 借用素材，
//! 不能存進 `Game`，所以場景持有 [`FrozenCompoundMapInput`]：擁有輸入的可變部分（格子、單位、HUD、選擇器快取、凍結的選取覆蓋層），
//! 素材庫的 bank 與視差面在使用當下（[`FrozenCompoundMapInput::with_input`]）從目前的 `NativeMapAssets` 借用。Go 的
//! `s.input.Frame.TerrainBank != g.nativeMapAssets.Terrain` 位址比對改成 `map_index` 比對（同一張地圖的素材庫在整場演出中不換）。
//!
//! 簽章與驗證：Go 以 `json.Marshal` 取摘要；Rust 以 SHA-256 餵入同一批值（`Debug` 文字與原始位元組），摘要只用來偵測場景或
//! 畫格來源在封印後被改動（測試以直接改欄位模擬）。

use sha2::{Digest, Sha256};

use super::*;

/// 凍結的地圖輸入：Go `freezeCompoundMapInput` 的結果。選取覆蓋層（callback）已換成固定的寫入清單。
#[derive(Debug, Clone, Default)]
pub(crate) struct FrozenCompoundMapInput {
    /// 輸入所屬的地圖（Go 比對輸入裡的 bank 指標與目前素材庫相同）。
    pub(crate) map_index: i64,
    cells: Vec<fdicon::NativeTerrainCell>,
    controls: Vec<u8>,
    lut: Vec<u8>,
    map_width: i64,
    camera_x: i64,
    camera_y: i64,
    flip: i64,
    terrain_cycle: i64,
    idle_cycle: i64,
    moving_cycle: i64,
    pixel_shift: i64,
    range_mode: i64,
    cursor_x: i64,
    cursor_y: i64,
    units: Vec<fdicon::NativeUnitLayerEntry>,
    foreground_units: Vec<fdicon::NativeForegroundLayerEntry>,
    parallax_scroll_x: i64,
    parallax_scroll_y: i64,
    chapter_aux_phase: i64,
    selector_cache: Option<fdicon::NativeSelectorCache>,
    /// `None` 且 `hud_cache_shared` 為真：HUD 與畫面共用同一份選擇器快取（Go `in.HUDCache == in.Frame.SelectorCache`）。
    hud_cache: Option<fdicon::NativeSelectorCache>,
    hud_cache_shared: bool,
    hud: indexedmap::NativeMapHUDInput,
    /// 選取覆蓋層的固定寫入（位置、值）；`None` 是沒有覆蓋層。
    selection: Option<Vec<(usize, u8)>>,
}

/// 選取覆蓋層探針的基底位移（Go `NativeUnitPresentStripLayoutFor(0,0,0,0).WorkOffset`）。
fn selection_probe_base() -> i64 {
    indexedmap::native_unit_present_strip_layout_for(0, 0, 0, 0).work_offset
}

impl FrozenCompoundMapInput {
    /// 以 `map_index` 與借用輸入建立凍結輸入。Go `freezeCompoundMapInput`：選取覆蓋層換成私有的固定寫入（兩種全填背景的探針
    /// 結果相同的位置才算固定寫入；只有 `0 → 255` 的位置視為沒寫；其餘是目的端相依，拒收），選擇器快取複製一份。
    pub(crate) fn capture(map_index: i64, input: &indexedmap::NativeFrameInput<'_>) -> Result<Self> {
        let f = &input.frame;
        // Go 先清掉選取覆蓋層再凍結幾何（`freezeModernHDCommandGeometry` 拒收有覆蓋層的輸入），覆蓋層另行處理。
        let selection = match f.selection_overlay {
            None => None,
            Some(overlay) => {
                let size = indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize;
                let base = selection_probe_base();
                let (mut a, mut b) = (vec![0u8; size], vec![255u8; size]);
                overlay(&mut a, fdicon::NATIVE_MAP_STRIDE, base).map_err(GameError::from)?;
                overlay(&mut b, fdicon::NATIVE_MAP_STRIDE, base).map_err(GameError::from)?;
                let mut writes = Vec::new();
                for (at, (&value, &other)) in a.iter().zip(&b).enumerate() {
                    if value == other {
                        writes.push((at, value));
                    } else if value != 0 || other != 255 {
                        return Err(game_err!("modern HD compound map: destination-dependent selection"));
                    }
                }
                Some(writes)
            }
        };
        let hud_cache_shared = match (input.hud_cache, f.selector_cache) {
            (Some(hud), Some(frame)) => std::ptr::eq(hud, frame),
            (None, None) => true,
            _ => false,
        };
        Ok(Self {
            map_index,
            cells: f.cells.clone(),
            controls: f.controls.to_vec(),
            lut: f.lut.to_vec(),
            map_width: f.map_width,
            camera_x: f.camera_x,
            camera_y: f.camera_y,
            flip: f.flip,
            terrain_cycle: f.terrain_cycle,
            idle_cycle: f.idle_cycle,
            moving_cycle: f.moving_cycle,
            pixel_shift: f.pixel_shift,
            range_mode: f.range_mode,
            cursor_x: f.cursor_x,
            cursor_y: f.cursor_y,
            units: f.units.clone(),
            foreground_units: f.foreground_units.clone(),
            parallax_scroll_x: f.parallax_scroll_x,
            parallax_scroll_y: f.parallax_scroll_y,
            chapter_aux_phase: f.chapter_aux_phase,
            selector_cache: f.selector_cache.cloned(),
            hud_cache: if hud_cache_shared { None } else { input.hud_cache.cloned() },
            hud_cache_shared,
            hud: input.hud,
            selection,
        })
    }

    /// 鏡頭 X（單位格）。
    pub(crate) fn camera_x(&self) -> i64 {
        self.camera_x
    }

    /// 鏡頭 Y（單位格）。
    pub(crate) fn camera_y(&self) -> i64 {
        self.camera_y
    }

    /// 單位的待機動畫週期（Go `in.Frame.IdleCycle`）。
    pub(crate) fn idle_cycle(&self) -> i64 {
        self.idle_cycle
    }

    /// 選擇器快取（Go `in.Frame.SelectorCache`）。
    pub(crate) fn selector_cache(&self) -> Option<&fdicon::NativeSelectorCache> {
        self.selector_cache.as_ref()
    }

    /// 凍結的選取覆蓋層寫入（沒有覆蓋層是 `None`）。
    pub(crate) fn selection_writes(&self) -> Option<&[(usize, u8)]> {
        self.selection.as_deref()
    }

    /// 取目前素材庫組出借用的 [`indexedmap::NativeFrameInput`]，交給 `f` 使用。凍結的選取覆蓋層在這裡變回 callback，
    /// 幾何（緩衝大小、stride、基底）與凍結時不同就失敗。素材庫與凍結時不是同一張地圖時失敗（Go：bank 指標不同）。
    pub(crate) fn with_input<R>(
        &self,
        assets: &NativeMapAssets,
        f: impl FnOnce(&mut indexedmap::NativeFrameInput<'_>) -> Result<R>,
    ) -> Result<R> {
        if assets.map_index != self.map_index {
            return Err(game_err!("modern HD compound map: immutable producer changed"));
        }
        let base = selection_probe_base();
        let writes = self.selection.as_deref();
        let overlay = move |dst: &mut [u8], stride: i64, origin: i64| -> indexedmap::Result<()> {
            if dst.len() as i64 != indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE
                || stride != fdicon::NATIVE_MAP_STRIDE
                || origin != base
            {
                return Err(indexedmap::Error::new("modern HD compound map: frozen selection geometry changed"));
            }
            for &(at, value) in writes.unwrap_or(&[]) {
                dst[at] = value;
            }
            Ok(())
        };
        let frame = indexedmap::FrameInput {
            terrain_bank: assets.terrain.as_deref(),
            range_bank: assets.range.as_ref(),
            unit_bank: assets.units.as_ref(),
            foreground_bank: assets.terrain.as_deref(),
            selector_cache: self.selector_cache.as_ref(),
            cells: self.cells.clone(),
            controls: &self.controls,
            lut: &self.lut,
            map_width: self.map_width,
            camera_x: self.camera_x,
            camera_y: self.camera_y,
            flip: self.flip,
            terrain_cycle: self.terrain_cycle,
            idle_cycle: self.idle_cycle,
            moving_cycle: self.moving_cycle,
            pixel_shift: self.pixel_shift,
            range_mode: self.range_mode,
            cursor_x: self.cursor_x,
            cursor_y: self.cursor_y,
            units: self.units.clone(),
            foreground_units: self.foreground_units.clone(),
            parallax: assets.parallax.as_ref(),
            parallax_scroll_x: self.parallax_scroll_x,
            parallax_scroll_y: self.parallax_scroll_y,
            chapter_aux: assets.chapter_aux.as_ref(),
            chapter_aux_phase: self.chapter_aux_phase,
            selection_overlay: writes.is_some().then_some(&overlay as indexedmap::SelectionOverlay<'_>),
        };
        let mut input = indexedmap::NativeFrameInput {
            frame,
            hud: self.hud,
            frames: assets.frames.clone(),
            hud_terrain: assets.terrain.as_deref(),
            hud_units: assets.units.as_ref(),
            hud_cache: if self.hud_cache_shared { self.selector_cache.as_ref() } else { self.hud_cache.as_ref() },
        };
        f(&mut input)
    }

    /// 輸入身分的摘要（Go `indexedHDInputIdentity(nativeTransitionInput(input))` 加 HUD、range、游標、輔助相位與選取覆蓋層
    /// 兩種探針的摘要）。需要素材庫取視差像素。
    pub(crate) fn digest(&self, assets: &NativeMapAssets) -> Result<[u8; 32]> {
        let identity = self.with_input(assets, |input| indexed_hd_input_identity(&native_transition_input(input)))?;
        let mut hash = Sha256::new();
        hash.update(identity);
        hash.update(format!(
            "{:?}|{}|{}|{}|{}",
            self.hud, self.range_mode, self.cursor_x, self.cursor_y, self.chapter_aux_phase
        ));
        if let Some(writes) = &self.selection {
            // Go 對全 0 與全 255 兩種緩衝各取一個摘要。
            for fill in [0u8, 255] {
                let mut pixels = vec![fill; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
                for &(at, value) in writes {
                    pixels[at] = value;
                }
                hash.update(Sha256::digest(&pixels));
            }
        }
        Ok(hash.finalize().into())
    }
}

/// Selection callbacks become private constant writes before a scene is sealed.
/// Two different backgrounds reject destination-dependent operations.
///
/// Go：`modern_hd_compound_map_source.go:16`，`func freezeCompoundMapInput(in indexedmap.NativeFrameInput) (indexedmap.NativeFrameInput, error)`
///
/// 簽名改寫：回傳 [`FrozenCompoundMapInput`]（擁有的凍結輸入，見模組說明）；`map_index` 是輸入所屬的地圖。
pub(crate) fn freeze_compound_map_input(
    map_index: i64,
    r#in: &indexedmap::NativeFrameInput<'_>,
) -> Result<FrozenCompoundMapInput> {
    FrozenCompoundMapInput::capture(map_index, r#in)
}

impl ModernHDCompoundMapScene {
    /// Go：`modern_hd_compound_map_source.go:64`，`func (s *modernHDCompoundMapScene) digest() ([32]byte, error)`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    ///
    /// 簽名改寫：需要素材庫取輸入身分（視差像素）。
    pub(crate) fn digest(&self, assets: &NativeMapAssets) -> Result<[u8; 32]> {
        let Some(input) = self.input.as_ref() else {
            return Err(game_err!("modern HD compound map: frozen source unavailable"));
        };
        let mut hash = Sha256::new();
        hash.update(input.digest(assets)?);
        hash.update(self.map_index.to_le_bytes());
        hash.update(&self.work);
        hash.update(&self.vga);
        for c in &self.palette {
            hash.update([c.r, c.g, c.b, c.a]);
        }
        if let Some(stage) = &self.stage {
            hash.update(&stage.staging);
            hash.update(format!(
                "{}|{}|{}|{}",
                stage.row_shift, stage.latch, stage.tick_snapshot, stage.initial_complete
            ));
        }
        Ok(hash.finalize().into())
    }

    /// Go：`modern_hd_compound_map_source.go:95`，`func (s *modernHDCompoundMapScene) seal()`
    ///
    /// 簽名改寫：需要素材庫（見 [`ModernHDCompoundMapScene::digest`]）。
    pub(crate) fn seal(&mut self, assets: &NativeMapAssets) {
        if self.err.is_some() {
            return;
        }
        match self.digest(assets) {
            Ok(signature) => (self.signature, self.sealed) = (signature, true),
            Err(err) => (self.err, self.sealed) = (Some(err), false),
        }
    }
}

impl ModernHDCompoundMapSource {
    /// Go：`modern_hd_compound_map_source.go:103`，`func (s *modernHDCompoundMapSource) digest() ([32]byte, error)`
    pub(crate) fn digest(&self) -> Result<[u8; 32]> {
        let Some(scene) = self.scene.as_ref() else {
            return Err(game_err!("modern HD compound map: frame source absent"));
        };
        let mut hash = Sha256::new();
        hash.update(scene.signature);
        hash.update(&self.pixels);
        hash.update(format!(
            "{:?}|{:?}|{}|{}|{}|{:?}|{}|{:?}|{}|{}",
            self.layers,
            self.mask_targets,
            self.mask_index,
            self.event,
            self.mix.to_bits(),
            self.target.map(f32::to_bits),
            self.damage,
            self.damage_targets,
            self.damage_blend,
            self.damage_base
        ));
        Ok(hash.finalize().into())
    }

    /// Go：`modern_hd_compound_map_source.go:115`，`func (s *modernHDCompoundMapSource) seal() error`
    pub(crate) fn seal(&mut self) -> Result<()> {
        match self.digest() {
            Ok(signature) => {
                (self.signature, self.sealed) = (signature, true);
                Ok(())
            }
            Err(err) => {
                self.sealed = false;
                Err(err)
            }
        }
    }

    /// Go：`modern_hd_compound_map_source.go:122`，`func (s *modernHDCompoundMapSource) validate() error`
    pub(crate) fn validate(&self) -> Result<()> {
        let digest = self.digest()?;
        if !self.sealed || digest != self.signature {
            return Err(game_err!("modern HD compound map: frame source changed"));
        }
        Ok(())
    }
}

impl Game {
    /// The post-transaction producer composes from the same stage seed. It does not
    /// advance the native stage clock while assembling private command frames.
    ///
    /// Go：`modern_hd_compound_map_source.go:135`，`func (g *Game) newModernHDCompoundMapScene(in indexedmap.NativeFrameInput, work, vga []byte, palette color.Palette, inputErr error) *modernHDCompoundMapScene`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    ///
    /// 簽名改寫：輸入已經凍結（[`Game::freeze_compound_map_scene_input`] 或穩定畫格記下的凍結輸入），`input` 是凍結的結果，
    /// 失敗時是 Go `inputErr`；回傳 `Arc`（Go 的場景指標由多個畫格共用）。
    pub(crate) fn new_modern_hd_compound_map_scene(
        &self,
        input: Result<Arc<FrozenCompoundMapInput>>,
        work: &[u8],
        vga: &[u8],
        palette: &[ColorRgba],
    ) -> Arc<ModernHDCompoundMapScene> {
        let mut scene = new_modern_hd_compound_map_scene(input, work, vga, palette, self.native_map_assets.as_ref());
        let Some(assets) = self.native_map_assets.as_ref() else {
            scene.err = Some(game_err!("modern HD compound map: native assets absent"));
            return Arc::new(scene);
        };
        scene.map_index = assets.map_index;
        if scene.map_index == 23 {
            scene.stage = self.native_ch23_state.clone();
            if scene.stage.is_none() {
                scene.err = Some(game_err!("modern HD compound map: same-compose stage absent"));
            }
        }
        scene.seal(assets);
        if scene.err.is_none()
            && self.modern_hd_compound_map_validates_now()
            && let Err(err) = scene.validate(self)
        {
            scene.err = Some(err);
        }
        Arc::new(scene)
    }

    /// 凍結借用的輸入給場景（Go 的呼叫端把 `postInput` 直接交給 `newModernHDCompoundMapScene`，由它凍結）。
    pub(crate) fn freeze_compound_map_scene_input(
        &self,
        input: &indexedmap::NativeFrameInput<'_>,
    ) -> Result<Arc<FrozenCompoundMapInput>> {
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD compound map: native assets absent"))?;
        freeze_compound_map_input(assets.map_index, input).map(Arc::new)
    }

    /// 場景要不要建立：Go 無條件建立（`stageModernHDCompoundMap` 在 `set == nil` 或沒有地圖精靈時回空函式，結果不被讀，
    /// 但演出途中才開 F2 或換主題時要用它重新準備），Rust 同樣無條件建立與綁定（R6 開關前）。原版模式（沒有 HD 地圖美術）
    /// 建立時不做 Go 白做的重新合成驗證（見 [`Game::new_modern_hd_compound_map_scene`]），驗證留到準備世界時
    /// （`prepare_modern_hd_compound_map` 對每個場景都 `validate`）。
    pub(crate) fn modern_hd_compound_map_wanted(&self) -> bool {
        true
    }

    /// 建立場景時要不要立刻重新合成驗證：主題登錄了 HD 地圖精靈才需要（Go 在原版模式驗證了但結果從不被讀）。
    fn modern_hd_compound_map_validates_now(&self) -> bool {
        self.modern_story_portraits.as_ref().is_some_and(|set| !set.map_sprites_hd.is_empty())
    }
}

impl ModernHDCompoundMapScene {
    /// Go：`modern_hd_compound_map_source.go:155`，`func (s *modernHDCompoundMapScene) validate(g *Game) error`
    /// Go 檢查接收者是否為 nil；Rust 的 `self` 不會是 null，該分支不移植。
    pub(crate) fn validate(&self, g: &Game) -> Result<()> {
        if let Some(err) = &self.err {
            return Err(game_err!("modern HD compound map: frozen source unavailable: {}", err.message()));
        }
        let Some(assets) = g.native_map_assets.as_ref() else {
            return Err(game_err!("modern HD compound map: immutable producer changed"));
        };
        let Some(input) = self.input.as_ref() else {
            return Err(game_err!("modern HD compound map: frozen source absent"));
        };
        if self.map_index != assets.map_index
            || self.palette.len() != 256
            || self.work.len() as i64 != indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE
            || self.vga.len() as i64 != indexedmap::NATIVE_MAP_VGA_SIZE
            || input.map_index != assets.map_index
        {
            return Err(game_err!("modern HD compound map: immutable producer changed"));
        }
        let digest = self.digest(assets);
        if digest.is_err() || !self.sealed || digest.is_ok_and(|digest| digest != self.signature) {
            return Err(game_err!("modern HD compound map: frozen source changed"));
        }
        let (mut work, mut vga) = (self.work.clone(), self.vga.clone());
        if let Some(stage) = &self.stage {
            if self.map_index != 23 {
                return Err(game_err!("modern HD compound map: stage on wrong map"));
            }
            indexedmap::seed_native_ch23_staging(&mut work, &stage.staging)?;
        }
        input.with_input(assets, |frozen| {
            indexedmap::compose_native_frame(&mut work, &mut vga, frozen)?;
            Ok(())
        })?;
        if vga != self.vga || self.stage.is_some() && work != self.work {
            return Err(game_err!("modern HD compound map: native snapshot reconstruction differs"));
        }
        Ok(())
    }
}
