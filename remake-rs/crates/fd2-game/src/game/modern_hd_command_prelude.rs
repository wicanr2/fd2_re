//! Go 來源：`remake/cmd/fd2/modern_hd_commands10_12_map.go:204`（`prepareModernHDCommandPrelude`）與
//! `modern_hd_commands1012_source.go:86`（`validateModernHDCommandPreludeSource`）。
//!
//! #334 A 片：指令 11、12 的 0x2189A 圓形 LUT 前奏的 HD 幀。十段每一段把穩定世界的單位與前景沿用事件幀，地形依該段的放射
//! 範圍（以 LUT 重映射前後的顏色）重新著色，第十一幀是穩定世界本身。第 23 章整張舞台底圖（`terrain.Stage`）以同樣的方式處理。
//!
//! 偏離 Go：製作來源（凍結的輸入、基準場景與穩定場景）在 `start_native_2189a` 內以同一份借用輸入一氣呵成，不存進工作
//! （見 `modern_hd_compound_map_source.rs`），所以 Go 的 `commandPreludeSourceDigest` 簽章比對不移植；原生十段的重新合成與
//! 最後穩定畫面的重建比對照 Go 保留。`ModernHDTerrainDraw` 沒有 `Stage` 欄位：整張舞台底圖永遠是 `terrain[0]`，以
//! `ModernHDMapFrame::stage_art` 標記。

use super::modern_hd_terrain::TerrainColourContext;
use super::*;

/// 前奏的 HD 製作來源（Go 從 `native2189AJob` 與指令 10 到 12 的工作取）。
pub(crate) struct ModernHDPreludeSource<'a> {
    /// 轉場輸入轉成的幾何輸入（Go `hdInput`，沒有選取覆蓋層）。
    pub(crate) input: &'a indexedmap::NativeFrameInput<'a>,
    /// 第 23 章的暫存狀態（其他章是 `None`）。
    pub(crate) stage: Option<&'a NativeCh23AdapterState>,
    /// 演出開始時的原生暫存緩衝與 VGA 畫格（Go `hdScene.work`、`hdScene.vga`）。
    pub(crate) scene_work: &'a [u8],
    pub(crate) scene_vga: &'a [u8],
    pub(crate) palette: &'a [ColorRgba],
    /// 十段共用的地形快照（Go `hdTerrain`）、每段的放射範圍與 LUT。
    pub(crate) terrain: &'a [u8],
    pub(crate) radial: &'a [fdother::RadialLUTRemap],
    pub(crate) luts: &'a [Vec<u8>],
    /// 十段加最後穩定畫面的原生暫存緩衝與 VGA 畫格。
    pub(crate) work_frames: &'a [Vec<u8>],
    pub(crate) vga_frames: &'a [Vec<u8>],
}

/// 前奏 HD 製作來源的擁有版本（Go 存在 `native2189AJob` 的 `hdInput`、`hdScene`、`hdTerrain`、`hdRadial`、`hdLUTs`）。
#[derive(Debug, Clone)]
pub(crate) struct ModernHDPreludeOwned {
    pub(crate) input: FrozenCompoundMapInput,
    pub(crate) scene_work: Vec<u8>,
    pub(crate) scene_vga: Vec<u8>,
    pub(crate) terrain: Vec<u8>,
    pub(crate) radial: Vec<fdother::RadialLUTRemap>,
    pub(crate) luts: Vec<Vec<u8>>,
}

impl Game {
    /// 以工作持有的擁有來源重新準備前奏的 11 張 HD 幀（換主題或換介面）。
    pub(crate) fn prepare_modern_hd_prelude_owned(
        &self,
        job: &Native2189AJob,
        set: &ModernStoryPortraitSet,
    ) -> Result<Vec<Arc<ModernHDMapFrame>>> {
        let (Some(owned), Some(assets)) = (job.hd_source.as_ref(), self.native_map_assets.as_ref()) else {
            return Err(game_err!("modern HD prelude: frozen source absent"));
        };
        owned.input.with_input(assets, |input| {
            let source = ModernHDPreludeSource {
                input,
                stage: job.map_stage.as_ref(),
                scene_work: &owned.scene_work,
                scene_vga: &owned.scene_vga,
                palette: &job.palette,
                terrain: &owned.terrain,
                radial: &owned.radial,
                luts: &owned.luts,
                work_frames: &job.work_frames,
                vga_frames: &job.vga_frames,
            };
            self.prepare_modern_hd_command_prelude(&source, set)
        })
    }

    /// Go：`modern_hd_commands1012_source.go:86`，`func (g *Game) validateModernHDCommandPreludeSource(j *native2189AJob) error`
    ///
    /// 簽章比對不移植（見模組說明）。重新合成地形快照、十段放射重映射與最後的穩定畫面，與原生製作逐位元比對。
    pub(crate) fn validate_modern_hd_command_prelude_source(&self, source: &ModernHDPreludeSource<'_>) -> Result<()> {
        if source.work_frames.len() != 11 {
            return Err(game_err!("modern HD prelude: work frames absent"));
        }
        let mut work = source.scene_work.to_vec();
        if let Some(stage) = source.stage {
            indexedmap::seed_native_ch23_staging(&mut work, &stage.staging)?;
        }
        let transition = native_transition_input(source.input);
        indexedmap::compose_native_unit_present_terrain_snapshot(&mut work, &transition)?;
        if work != source.terrain {
            return Err(game_err!("modern HD prelude: terrain snapshot changed"));
        }
        for (i, spec) in source.radial.iter().enumerate() {
            let (mut frame, mut vga) = (work.clone(), source.scene_vga.to_vec());
            fdother::apply_radial_lut_remap(&mut frame[0x8088..], 456, &source.luts[i], *spec)?;
            indexedmap::redraw_native_unit_present_objects(&mut frame, &transition)?;
            indexedmap::copy_native_unit_present_viewport(&mut vga, &frame)?;
            if frame != source.work_frames[i] || vga != source.vga_frames[i] {
                return Err(game_err!("modern HD prelude: native pass changed"));
            }
        }
        let (mut work, mut vga) = (source.scene_work.to_vec(), source.scene_vga.to_vec());
        if let Some(stage) = source.stage {
            indexedmap::seed_native_ch23_staging(&mut work, &stage.staging)?;
        }
        let mut input = source.input.clone();
        indexedmap::compose_native_frame(&mut work, &mut vga, &mut input)?;
        if work != source.work_frames[10] || vga != source.vga_frames[10] {
            return Err(game_err!("modern HD prelude: final redraw changed"));
        }
        Ok(())
    }

    /// 前奏的 11 張 HD 幀：十段放射幀加穩定世界。主題沒有 125 組 HD 地圖精靈是錯誤（Go 呼叫端先確認指令 10 到 12 已經準備好
    /// HD 幀）。
    ///
    /// Go：`modern_hd_commands10_12_map.go:204`，`func (g *Game) prepareModernHDCommandPrelude(j *native2189AJob, set *modernStoryPortraitSet) ([]*modernHDMapFrame, error)`
    pub(crate) fn prepare_modern_hd_command_prelude(
        &self,
        source: &ModernHDPreludeSource<'_>,
        set: &ModernStoryPortraitSet,
    ) -> Result<Vec<Arc<ModernHDMapFrame>>> {
        if source.radial.len() != 10 || source.luts.len() != 10 || source.vga_frames.len() != 11 {
            return Err(game_err!("modern HD prelude: incomplete producer"));
        }
        if set.map_sprites_hd.len() != 125 {
            return Err(game_err!("modern HD prelude: incomplete HD world"));
        }
        self.validate_modern_hd_command_prelude_source(source)?;
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD prelude: native assets absent"))?;
        let palette = source.palette;
        let normal = Arc::new(self.prepare_modern_hd_command_steady_stage(
            source.input,
            &source.work_frames[10],
            &source.vga_frames[10],
            palette,
            set,
            source.stage,
        )?);
        let tiles = self.hd_terrain_map(set)?;
        let f = &source.input.frame;
        let mut result = Vec::with_capacity(11);
        for (i, spec) in source.radial.iter().enumerate() {
            let (mut work, mut vga) = (source.terrain.to_vec(), source.vga_frames[i].clone());
            fdother::apply_radial_lut_remap(&mut work[0x8088..], 456, &source.luts[i], *spec)?;
            indexedmap::copy_native_unit_present_viewport(&mut vga, &work)?;
            let mut frame = command_hd_object_frame(&normal, &vga, palette);
            let mut mask = vec![0u8; 456 * 192];
            fdother::apply_radial_lut_remap(&mut mask, 456, &[1u8; 256], *spec)?;
            let mut plane = Picture::new_image(312 * 6, 192 * 6);
            for (terrain_index, terrain) in normal.terrain.iter().enumerate() {
                // 取樣面以 312×192 視窗為原點；穩定世界的圖格先換成視窗相對座標。
                let area = rect_add(terrain.rect, Point { x: -NATIVE_EVENT_HD_ORIGIN.x, y: -NATIVE_EVENT_HD_ORIGIN.y });
                // 第 23 章整張舞台底圖（Go `terrain.Stage`）：以該段 LUT 之後的調色盤重新著色，放射範圍內取重映射後的舞台。
                if normal.stage_art && terrain_index == 0 {
                    let stage_palette: Vec<ColorRgba> =
                        source.luts[i].iter().map(|&index| palette[usize::from(index)]).collect();
                    let mapped = self
                        .prepare_modern_hd_map_stage(f, &stage_palette, -1, source.stage, set)?
                        .filter(|mapped| (mapped.width, mapped.height) == (terrain.image.width, terrain.image.height))
                        .ok_or_else(|| game_err!("modern HD prelude: whole stage art absent"))?;
                    let clip = Rectangle {
                        min: Point { x: area.min.x.max(0), y: area.min.y.max(0) },
                        max: Point { x: area.max.x.min(plane.width), y: area.max.y.min(plane.height) },
                    };
                    let (source_pixels, mapped_pixels) = (terrain.image.read_pixels(), mapped.read_pixels());
                    let width = plane.width;
                    let data = plane.pixels_mut();
                    for y in clip.min.y..clip.max.y {
                        for x in clip.min.x..clip.max.x {
                            let from = (((y - area.min.y) * terrain.image.width + (x - area.min.x)) * 4) as usize;
                            let to = ((y * width + x) * 4) as usize;
                            let pixels =
                                if mask[((y / 6) * 456 + x / 6) as usize] != 0 { mapped_pixels } else { source_pixels };
                            data[to..to + 4].copy_from_slice(&pixels[from..from + 4]);
                        }
                    }
                    continue;
                }
                let (col, row) = (area.min.x / 144, area.min.y / 144);
                let cell = usize::try_from((f.camera_y + row) * f.map_width + f.camera_x + col)
                    .ok()
                    .and_then(|at| f.cells.get(at))
                    .ok_or_else(|| game_err!("modern HD prelude: terrain cell absent"))?;
                let lut: Vec<u8> = (0..256usize)
                    .map(|n| {
                        let index = if cell.blit_mode != 0xff { f.lut[n] } else { n as u8 };
                        source.luts[i][usize::from(index)]
                    })
                    .collect();
                let colours = TerrainColourContext::new(assets.map_index as u8, &assets.palette, palette, &lut)?;
                let id =
                    u16::try_from(terrain.frame).map_err(|_| game_err!("modern HD prelude: invalid terrain frame"))?;
                let mapped = match &tiles {
                    Some(tiles) => tiles.shade(id, &colours, false)?,
                    None => None,
                }
                .ok_or_else(|| game_err!("modern HD prelude: mapped terrain art absent"))?;
                // draw.Draw(plane, clip, terrain.Image, ..., Src)：先把穩定世界的圖格複製進去，放射範圍內（遮罩不為 0）改用
                // 重映射後的著色圖。
                let clip = Rectangle {
                    min: Point { x: area.min.x.max(0), y: area.min.y.max(0) },
                    max: Point { x: area.max.x.min(plane.width), y: area.max.y.min(plane.height) },
                };
                let (source_pixels, mapped_pixels) = (terrain.image.read_pixels(), mapped.read_pixels());
                let width = plane.width;
                let data = plane.pixels_mut();
                for y in clip.min.y..clip.max.y {
                    for x in clip.min.x..clip.max.x {
                        let from = (((y - area.min.y) * terrain.image.width + (x - area.min.x)) * 4) as usize;
                        let to = ((y * width + x) * 4) as usize;
                        let pixels =
                            if mask[((y / 6) * 456 + x / 6) as usize] != 0 { mapped_pixels } else { source_pixels };
                        data[to..to + 4].copy_from_slice(&pixels[from..from + 4]);
                    }
                }
            }
            let bounds = rect_add(plane.bounds(), NATIVE_EVENT_HD_ORIGIN);
            frame.terrain = vec![ModernHDTerrainDraw {
                image: Arc::new(plane),
                rect: bounds,
                frame: 0,
                work_offset: 0,
                scale_to_rect: false,
            }];
            result.push(Arc::new(frame));
        }
        result.push(normal);
        Ok(result)
    }
}
