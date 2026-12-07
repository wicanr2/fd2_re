//! Go 來源：`remake/cmd/fd2/modern_hd_heal_map.go`（455 行）。
//!
//! 骨架：Go 檔的 9 個函式中產生 0 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。
//!
//! #332 第二片：放射狀重新著色（`modernHDRadialCounts`、`healHDCountAt`、`modernHDRadialMapSpec`、`prepareModernHDRadialMap`）
//! 供索引轉場與治療的前段使用，以及治療的整組幀（`hasHealHDBank`、`validateHealHDBanks`、`prepareModernHDHeal`）。
//!
//! 治療在 Rust 與 Go 的製作時機不同（Rust 的 `NativeFrameInput` 借用素材，不能存進工作）：Go 在演出開始時準備交易前的
//! 幀（放射前段、效果、遮罩），交易之後的 `buildNativeCommandHealDigitFrames` 以交易後的世界再準備一次整組（數字幀與
//! 保持用的靜止幀）。Rust 的演出開始時已經用 `post` 狀態合成交易後的原生畫格，所以兩組一次準備好，存在同一個
//! `ModernHDHealFrames`：交易前各段取 `front`／`effects`／`mask`／`steady`／`event`，數字段取 `digits`，數字保持取
//! `steady_post`（KNOWN_DIFFERENCES `heal-hd-post-frames-at-start`）。Go 的 `freezeModernHDHealScene`、`modernHealSourceDigest`、
//! `validateModernHDHealSource`（凍結來源的簽章比對）、`freezeHealHDInput`（`freezeNativeCommand9MapInput` 的包裝）與
//! `prepareModernHDRadialStage`（第 23 章整張舞台）不移植，原因同 `modern_hd_steady_world.rs` 與 `modern_hd_indexed_transition.rs`。
//!
//! 偏離 Go 的地方（輸出逐位元相同，只省製作成本）：
//! - 地形圖格依 `(地形畫格, 是否經 LUT)` 記下四個放射計數的著色圖（Go 每個圖格都重算；`TerrainMap::shade` 只留最近三張，
//!   四個計數輪流用會每次都落空）。整張 144×144 的放射計數相同時，直接沿用那張著色圖的 `Arc`（Go 逐像素複製同樣的值）。
//! - 第 23 章整張舞台的 HD 底圖（`tile.Stage`、`prepareModernHDRadialStage`）屬 #334：Rust 的 `ModernHDTerrainDraw` 沒有 `Stage`
//!   欄位，`prepare_modern_hd_map_frame` 也不產生舞台圖格，所以這一支不存在。

use std::collections::HashMap;

use super::modern_hd_terrain::{ColourWeights, TerrainColourContext, TerrainPalette, TerrainRgb};
use super::*;

/// Go：`modern_hd_heal_map.go:13`，`type modernHDHealFrames struct`
///
/// `Front` 是治療前段 16 張放射幀，`Effects`、`Digits` 是尾段的效果與數字幀，`Steady`、`Event`、`Mask` 是靜止、事件與遮罩幀。
/// 幀都以 `Arc` 保存：外殼與圖層快取以位址辨認，同一張幀不重傳。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDHealFrames {
    pub(crate) front: Vec<Arc<ModernHDMapFrame>>,
    pub(crate) effects: Vec<Arc<ModernHDMapFrame>>,
    pub(crate) digits: Vec<Arc<ModernHDMapFrame>>,
    pub(crate) steady: Option<Arc<ModernHDMapFrame>>,
    pub(crate) event: Option<Arc<ModernHDMapFrame>>,
    pub(crate) mask: Option<Arc<ModernHDMapFrame>>,
    /// 交易之後的靜止世界（數字保持用；Go 在交易後重新準備的 `Steady`）。
    pub(crate) steady_post: Option<Arc<ModernHDMapFrame>>,
}

/// Go：`modern_hd_heal_map.go:22`，`func healHDCounts(pass fdother.IndexedTransitionPass) ([]byte, []byte, error)`
pub(crate) fn heal_hd_counts(pass: &fdother::IndexedTransitionPass) -> Result<(Vec<u8>, Vec<u8>)> {
    modern_hd_radial_counts(pass, 0)
}

/// WorkOffset is explicit: heal applies its pass to the full buffer, while unit-present applies the same geometry
/// primitives to work+0x8088. 回傳 `(地形計數, 物件計數)`：地形吃三次處理（兩次放射狀、一次矩形），物件只吃後兩次。
///
/// Go：`modern_hd_heal_map.go:28`，`func modernHDRadialCounts(pass fdother.IndexedTransitionPass, workOffset int) ([]byte, []byte, error)`
pub(crate) fn modern_hd_radial_counts(
    pass: &fdother::IndexedTransitionPass,
    work_offset: i64,
) -> Result<(Vec<u8>, Vec<u8>)> {
    let size = indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE;
    if !(0..size).contains(&work_offset) {
        return Err(game_err!("modern HD radial: invalid work offset"));
    }
    let (mut terrain, mut objects) = (vec![0u8; size as usize], vec![0u8; size as usize]);
    let add: Vec<u8> = (0..256usize).map(|i| (i + 1) as u8).collect();
    let at = work_offset as usize;
    fdother::apply_radial_lut_remap(&mut terrain[at..], 456, &add, pass.first_radial)?;
    for dst in [&mut terrain, &mut objects] {
        fdother::apply_radial_lut_remap(&mut dst[at..], 456, &add, pass.second_radial)?;
        fdother::apply_centered_rect_lut_remap(&mut dst[at..], 456, &add, pass.final_rect)?;
    }
    Ok((terrain, objects))
}

/// 視窗座標 `(x, y)`（312×192）的放射計數；視窗外是 0。
///
/// Go：`modern_hd_heal_map.go:51`，`func healHDCountAt(counts []byte, x, y int) byte`
pub(crate) fn heal_hd_count_at(counts: &[u8], x: i64, y: i64) -> u8 {
    if !(0..312).contains(&x) || !(0..192).contains(&y) {
        return 0;
    }
    counts[(0x8088 + y * 456 + x) as usize]
}

/// HD 世界像素 `(x, y)` 的放射計數。演出畫格的視窗與穩定地圖同在 (4,4)，HD 世界座標先減 24 換成視窗相對座標
/// （截斷除法，與換算前逐像素相同）。
///
/// Go：`modern_hd_heal_map.go`，`func healHDCountAtWorld(counts []byte, x, y int) byte`
pub(crate) fn heal_hd_count_at_world(counts: &[u8], x: i64, y: i64) -> u8 {
    heal_hd_count_at(counts, (x - NATIVE_EVENT_HD_ORIGIN.x) / 6, (y - NATIVE_EVENT_HD_ORIGIN.y) / 6)
}

/// Go：`modern_hd_heal_map.go:96`，`type modernHDRadialGroundLayer struct`（0x22253 單位登場用的地面層）
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDRadialGroundLayer {
    pub(crate) image: Option<Arc<Picture>>,
    pub(crate) native: Option<fdother::LMI1Entry>,
    pub(crate) rect: Rectangle,
}

/// Go：`modern_hd_heal_map.go:102`，`type modernHDRadialMapSpec struct`
///
/// 欄位改寫：`Stage` 不移植（見模組說明）；`Input` 與 `Palette`、`LUT`、`Background` 改成借用；`Pass` 是值。
pub(crate) struct ModernHDRadialMapSpec<'a> {
    pub(crate) input: &'a indexedmap::NativeFrameInput<'a>,
    pub(crate) palette: &'a [ColorRgba],
    pub(crate) pass: fdother::IndexedTransitionPass,
    pub(crate) lut: &'a [u8],
    pub(crate) work_offset: i64,
    pub(crate) background: Option<&'a [u8]>,
    pub(crate) ground: Vec<ModernHDRadialGroundLayer>,
    /// 第 23 章的暫存狀態（Go `Stage`）；穩定世界帶整張舞台底圖時必須有。
    pub(crate) stage: Option<&'a NativeCh23AdapterState>,
}

/// Go `color.NRGBAModel.Convert(color.RGBA)`：預乘值還原成非預乘（16 位元的整數除法，再取高 8 位元）。
pub(crate) fn go_nrgba_from_rgba(c: ColorRgba) -> ColorNrgba {
    let [r, g, b, a] = [c.r, c.g, c.b, c.a].map(|v| u32::from(v) * 0x101);
    if a == 0xffff {
        return ColorNrgba { r: (r >> 8) as u8, g: (g >> 8) as u8, b: (b >> 8) as u8, a: 0xff };
    }
    if a == 0 {
        return ColorNrgba::default();
    }
    let back = |v: u32| ((v * 0xffff / a) >> 8) as u8;
    ColorNrgba { r: back(r), g: back(g), b: back(b), a: (a >> 8) as u8 }
}

/// 依放射計數把一張圖重新著色（Go `prepareModernHDRadialMap` 內的 `shade` 閉包）：來源以最近鄰縮到 `rect` 的大小，
/// 計數不是 0 的像素往「計數次 LUT 之後的調色盤色」推。
struct RadialRecolour<'a> {
    base: &'a TerrainPalette,
    targets: [TerrainPalette; 4],
    weights: &'a mut HashMap<u32, ColourWeights>,
    colours: Vec<u8>,
}

impl RadialRecolour<'_> {
    fn shade(&mut self, source: &Picture, rect: Rectangle, band: bool, counts: &[u8]) -> Picture {
        let (width, height) = (rect.max.x - rect.min.x, rect.max.y - rect.min.y);
        let mut out = Picture::new_image(width, height);
        let pixels = source.read_pixels();
        let data = out.pixels_mut();
        for y in 0..height {
            for x in 0..width {
                let (sx, sy) = (x * source.width / width, y * source.height / height);
                let at = ((sy * source.width + sx) * 4) as usize;
                let mut v = go_nrgba_from_rgba(ColorRgba {
                    r: pixels[at],
                    g: pixels[at + 1],
                    b: pixels[at + 2],
                    a: pixels[at + 3],
                });
                if v.a == 0 {
                    continue;
                }
                if band {
                    v.r = (f64::from(v.r) * 0.55).round() as u8;
                    v.g = (f64::from(v.g) * 0.55).round() as u8;
                    v.b = (f64::from(v.b) * 0.6).round() as u8;
                }
                let count = heal_hd_count_at_world(counts, rect.min.x + x, rect.min.y + y);
                if count != 0 {
                    let rgb: TerrainRgb = [v.r, v.g, v.b];
                    let key = u32::from(v.r) << 16 | u32::from(v.g) << 8 | u32::from(v.b);
                    let weights =
                        self.weights.entry(key).or_insert_with(|| ColourWeights::new(rgb, &self.colours, self.base));
                    let [r, g, b] = weights.apply(rgb, self.base, &self.targets[usize::from(count)]);
                    (v.r, v.g, v.b) = (r, g, b);
                }
                let c = v.premultiplied();
                let to = ((y * width + x) * 4) as usize;
                data[to..to + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
            }
        }
        out
    }
}

impl Game {
    /// HD 地形的圖格集（Go `set.terrainHDMap(g.nativeMapAssets.MapIndex)`）。主題沒有這張地圖的 HD 地形時回 `None`。
    pub(crate) fn hd_terrain_map(
        &self,
        theme: &ModernStoryPortraitSet,
    ) -> Result<Option<Arc<modern_hd_terrain::TerrainMap>>> {
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD terrain: native assets missing"))?;
        match (&theme.terrain_hd, &assets.terrain, u8::try_from(assets.map_index)) {
            (Some(pack), Some(bank), Ok(id)) => pack.map(id, bank),
            _ => Ok(None),
        }
    }

    /// 以放射狀 LUT 通過的幾何準備一張放射幀：地形、單位與前景依 `pass` 的計數重新著色，地面層（單位登場用）同樣處理。
    /// `normal` 是同一個輸入的穩定世界（`prepare_modern_hd_command_steady`），提供地形圖格、單位與前景的位置。
    ///
    /// Go：`modern_hd_heal_map.go:155`，`func (g *Game) prepareModernHDRadialMap(spec modernHDRadialMapSpec, set *modernStoryPortraitSet, normal *modernHDMapFrame, weights map[uint32]modernTerrainColourWeights) (*modernHDMapFrame, error)`
    ///
    /// 簽名改寫：`weights` 是 `Option<&mut HashMap<..>>`，`None` 用呼叫內的暫存表（Go 傳 `nil` 時同樣新建）。
    pub(crate) fn prepare_modern_hd_radial_map(
        &self,
        spec: &ModernHDRadialMapSpec<'_>,
        set: &ModernStoryPortraitSet,
        normal: &ModernHDMapFrame,
        weights: Option<&mut HashMap<u32, ColourWeights>>,
    ) -> Result<ModernHDMapFrame> {
        let (input, palette, lut) = (spec.input, spec.palette, spec.lut);
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD radial: native assets missing"))?;
        let (tc, oc) = modern_hd_radial_counts(&spec.pass, spec.work_offset)?;
        let vga: Vec<u8> = match spec.background {
            Some(vga) if vga.len() as i64 == indexedmap::NATIVE_MAP_VGA_SIZE => vga.to_vec(),
            Some(_) => return Err(game_err!("modern HD radial: invalid source background")),
            None => {
                if spec.work_offset != 0 {
                    return Err(game_err!("modern HD radial: offset source requires its own background producer"));
                }
                let mut transition = native_transition_input(input);
                (transition.units, transition.foreground_units) = (Vec::new(), Vec::new());
                let mut work = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
                let mut vga = vec![0u8; indexedmap::NATIVE_MAP_VGA_SIZE as usize];
                indexedmap::compose_native_transition_frame(&mut work, &mut vga, &transition, spec.pass, lut)?;
                vga
            }
        };
        let mut f = command_hd_object_frame(normal, &vga, palette);
        // 計數次 LUT 之後的索引（Go `luts[count][n]`）。
        let luts: [[u8; 256]; 4] =
            std::array::from_fn(|count| std::array::from_fn(|n| (0..count).fold(n as u8, |v, _| lut[usize::from(v)])));
        let frame = &input.frame;
        let terrain_map = self.hd_terrain_map(set)?;
        let mut shades: HashMap<(i64, bool), [Arc<Picture>; 4]> = HashMap::new();
        for (tile_index, tile) in normal.terrain.iter().enumerate() {
            let rect = tile.rect;
            // 第 23 章整張舞台底圖（Go `tile.Stage`）：四個放射計數各著色一次，依計數逐像素取。
            if normal.stage_art && tile_index == 0 {
                let picture = self.prepare_modern_hd_radial_stage(spec, set, &tc, &luts)?;
                f.terrain.push(ModernHDTerrainDraw {
                    image: Arc::new(picture),
                    rect,
                    frame: 0,
                    work_offset: 0,
                    scale_to_rect: false,
                });
                f.stage_art = true;
                continue;
            }
            // Normal rectangles include the native four-pixel inset.
            let (col, row) = ((tile.rect.min.x - 24) / 144, (tile.rect.min.y - 24) / 144);
            let at = (frame.camera_y + row) * frame.map_width + frame.camera_x + col;
            if at < 0 || at >= frame.cells.len() as i64 {
                return Err(game_err!("modern HD heal: terrain cell absent"));
            }
            let cell = frame.cells[at as usize];
            let ordinary = cell.blit_mode != 0xff;
            let key = (tile.frame, ordinary);
            let four = match shades.entry(key) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let map = terrain_map.as_ref().ok_or_else(|| game_err!("modern HD heal: terrain art absent"))?;
                    let id = u16::try_from(tile.frame)
                        .map_err(|_| game_err!("modern HD heal: terrain frame outside bank"))?;
                    let mut set_of_four = Vec::with_capacity(4);
                    for lut_of_count in &luts {
                        let mut mapped = lut_of_count.to_vec();
                        if ordinary {
                            for (n, value) in mapped.iter_mut().enumerate() {
                                *value = lut_of_count[usize::from(frame.lut[n])];
                            }
                        }
                        let ctx = TerrainColourContext::new(assets.map_index as u8, &assets.palette, palette, &mapped)?;
                        set_of_four.push(
                            map.shade(id, &ctx, false)?
                                .ok_or_else(|| game_err!("modern HD heal: terrain frame absent"))?,
                        );
                    }
                    entry.insert(set_of_four.try_into().unwrap_or_else(|_| unreachable!()))
                }
            };
            let side = 144;
            let counts: Vec<u8> = (0..side * side)
                .map(|at| heal_hd_count_at_world(&tc, rect.min.x + at % side, rect.min.y + at / side))
                .collect();
            let first = counts[0];
            let image = if counts.iter().all(|&c| c == first) {
                // 整張圖的計數相同：逐像素複製同一張著色圖，等於沿用它。
                four[usize::from(first)].clone()
            } else {
                let mut picture = Picture::new_image(side, side);
                let data = picture.pixels_mut();
                for (at, &c) in counts.iter().enumerate() {
                    data[at * 4..at * 4 + 4].copy_from_slice(&four[usize::from(c)].read_pixels()[at * 4..at * 4 + 4]);
                }
                Arc::new(picture)
            };
            f.terrain.push(ModernHDTerrainDraw {
                image,
                rect,
                frame: tile.frame,
                work_offset: tile.work_offset,
                scale_to_rect: false,
            });
        }
        // Use existing HD foreground images for recoloured units, preserving the original order: all units, then the
        // actual foreground. No GPU API changes.
        f.units = Vec::new();
        f.foreground = Vec::new();
        let ctx = TerrainColourContext::new(0, palette, palette, lut)?;
        let mut local = HashMap::new();
        let weights = weights.unwrap_or(&mut local);
        let targets: [TerrainPalette; 4] = std::array::from_fn(|count| {
            std::array::from_fn(|n| {
                let c = palette[usize::from(luts[count][n])];
                [c.r, c.g, c.b]
            })
        });
        let base = *ctx.base();
        let mut recolour = RadialRecolour { base: &base, targets, weights, colours: (0..=255u8).collect() };
        for layer in &spec.ground {
            let picture = match &layer.native {
                None => {
                    let image = layer
                        .image
                        .as_ref()
                        .filter(|image| {
                            (image.width, image.height)
                                == (layer.rect.max.x - layer.rect.min.x, layer.rect.max.y - layer.rect.min.y)
                        })
                        .ok_or_else(|| game_err!("modern HD radial: invalid HD ground layer"))?;
                    recolour.shade(image, layer.rect, false, &tc)
                }
                Some(entry) => {
                    if entry.width * 6 != layer.rect.max.x - layer.rect.min.x
                        || entry.height * 6 != layer.rect.max.y - layer.rect.min.y
                        || entry.pixels.len() as i64 != entry.width * entry.height
                    {
                        return Err(game_err!("modern HD radial: invalid indexed ground layer"));
                    }
                    let (width, height) = (entry.width * 6, entry.height * 6);
                    let mut picture = Picture::new_image(width, height);
                    let data = picture.pixels_mut();
                    for y in 0..height {
                        for x in 0..width {
                            let v = entry.pixels[(y / 6 * entry.width + x / 6) as usize];
                            if v == 0 {
                                continue;
                            }
                            let count = heal_hd_count_at_world(&tc, layer.rect.min.x + x, layer.rect.min.y + y);
                            let c = palette[usize::from(luts[usize::from(count)][usize::from(v)])];
                            let to = ((y * width + x) * 4) as usize;
                            data[to..to + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                        }
                    }
                    picture
                }
            };
            f.terrain.push(ModernHDTerrainDraw {
                image: Arc::new(picture),
                rect: layer.rect,
                frame: 0,
                work_offset: 0,
                scale_to_rect: false,
            });
        }
        for u in &normal.units {
            let rect = set.map_sprite_visual_rect(u.group, u.frame, u.rect);
            let source = set
                .map_sprites_hd
                .get(&u.group)
                .and_then(|frames| frames.get(u.frame as usize))
                .and_then(Option::as_ref)
                .ok_or_else(|| game_err!("modern HD radial: unit picture absent"))?;
            let picture = Arc::new(recolour.shade(source, rect, u.palette_band, &oc));
            f.foreground.push(ModernHDMapForegroundDraw {
                image: picture.clone(),
                rect,
                source_frame: 0,
                work_offset: 0,
                blit_mode: 0,
                hd_image: Some(picture),
            });
        }
        for fg in &normal.foreground {
            let rect = fg.rect;
            let picture = match &fg.hd_image {
                Some(hd) => recolour.shade(hd, rect, false, &oc),
                None => {
                    let bank =
                        frame.foreground_bank.ok_or_else(|| game_err!("modern HD radial: foreground bank absent"))?;
                    let sprite = bank
                        .sprites
                        .get(fg.source_frame as usize)
                        .ok_or_else(|| game_err!("modern HD radial: foreground frame absent"))?;
                    let mut picture = Picture::new_image(144, 144);
                    let data = picture.pixels_mut();
                    for y in 0..144i64 {
                        for x in 0..144i64 {
                            let at = (y / 6 * 24 + x / 6) as usize;
                            if sprite.mask[at] == 0 {
                                continue;
                            }
                            let mut v = sprite.pixels[at];
                            if fg.blit_mode != 0xff {
                                v = frame.lut[usize::from(v)];
                            }
                            let count = heal_hd_count_at_world(&oc, rect.min.x + x, rect.min.y + y);
                            let c = palette[usize::from(luts[usize::from(count)][usize::from(v)])];
                            let to = ((y * 144 + x) * 4) as usize;
                            data[to..to + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                        }
                    }
                    picture
                }
            };
            let picture = Arc::new(picture);
            f.foreground.push(ModernHDMapForegroundDraw {
                image: picture.clone(),
                rect,
                source_frame: fg.source_frame,
                work_offset: fg.work_offset,
                blit_mode: fg.blit_mode,
                hd_image: Some(picture),
            });
        }
        Ok(f)
    }
}

impl Game {
    /// 第 23 章整張舞台底圖的放射重新著色：四個計數各以「計數次 LUT 之後的調色盤」著色一張舞台圖，輸出的每個像素取該位置的計數
    /// 對應的那一張。
    ///
    /// Go：`modern_hd_heal_source.go:94`，`func (g *Game) prepareModernHDRadialStage(spec modernHDRadialMapSpec, set *modernStoryPortraitSet, counts []byte, luts [4][]byte) (*image.RGBA, error)`
    pub(crate) fn prepare_modern_hd_radial_stage(
        &self,
        spec: &ModernHDRadialMapSpec<'_>,
        set: &ModernStoryPortraitSet,
        counts: &[u8],
        luts: &[[u8; 256]; 4],
    ) -> Result<Picture> {
        if spec.stage.is_none() {
            return Err(game_err!("modern HD radial: whole stage source absent"));
        }
        let mut shades: Vec<Picture> = Vec::with_capacity(4);
        for lut in luts {
            let palette: Vec<ColorRgba> = lut.iter().map(|&index| spec.palette[usize::from(index)]).collect();
            let picture = self
                .prepare_modern_hd_map_stage(&spec.input.frame, &palette, -1, spec.stage, set)?
                .filter(|picture| (picture.width, picture.height) == (1872, 1152))
                .ok_or_else(|| game_err!("modern HD radial: whole stage art absent"))?;
            shades.push(picture);
        }
        let mut out = Picture::new_image(1872, 1152);
        let data = out.pixels_mut();
        for y in 0..1152i64 {
            for x in 0..1872i64 {
                let count = heal_hd_count_at(counts, x / 6, y / 6);
                if count > 3 {
                    return Err(game_err!("modern HD radial: stage remap count outside contract"));
                }
                let at = ((y * 1872 + x) * 4) as usize;
                data[at..at + 4].copy_from_slice(&shades[usize::from(count)].read_pixels()[at..at + 4]);
            }
        }
        Ok(out)
    }
}

/// 治療 HD 幀的製作來源（Go 從 `nativeCommandHealPresentationJob` 取，Rust 在演出開始時以同一份借用輸入組出）。
pub(crate) struct ModernHDHealSource<'a> {
    /// 轉場輸入轉成的幾何輸入（Go `hdInput`：目前戰場的單位與前景單位，沒有選取覆蓋層）。
    pub(crate) geometry: &'a indexedmap::NativeFrameInput<'a>,
    /// 交易前的原生暫存緩衝與 VGA 畫格（Go `baselineWork`、`baselineVGA`）。
    pub(crate) baseline_work: &'a [u8],
    pub(crate) baseline_vga: &'a [u8],
    /// 交易後的輸入、暫存緩衝與 VGA 畫格（Go 在交易後重算；Rust 在開始時以 `post` 狀態合成）。
    pub(crate) post_input: &'a indexedmap::NativeFrameInput<'a>,
    pub(crate) post_work: &'a [u8],
    pub(crate) post_vga: &'a [u8],
    pub(crate) palette: &'a [ColorRgba],
    pub(crate) passes: &'a [fdother::IndexedTransitionPass],
    pub(crate) luts: &'a [Vec<u8>],
    pub(crate) effect_sources: &'a [Vec<indexedmap::NativeCommandTailLayer>],
    pub(crate) digit_sources: &'a [Vec<indexedmap::NativeCommandTailLayer>],
    pub(crate) effect_targets: &'a [indexedmap::NativeCommandHealTailTarget],
    pub(crate) mask_index: u8,
    /// 第 23 章的暫存底層（Go `mapStage`）；只用來播種前段的地面合成。
    pub(crate) stage: Option<&'a NativeCh23AdapterState>,
    /// 交易前的靜止世界取這份穩定來源快照（演出開始時的 [`NativeMapHDSteady`]，Go `hdScene`）。
    pub(crate) steady: Option<&'a NativeMapHDSteady>,
}

/// 治療 HD 幀製作來源的擁有版本（Go 存在 `nativeCommandHealPresentationJob` 的 `hdInput`、`hdBefore`、`hdPasses`、`hdLUTs`、
/// `effectSources`、`digitSources`、`effectTargets`、`hdScene` 等）：凍結的輸入（素材庫的 bank 在使用當下借出）加上製作用的
/// 通過幾何、LUT、圖層來源與穩定來源快照。演出開始時無條件凍結，換主題或換介面時用它重新準備。
#[derive(Debug, Clone)]
pub(crate) struct ModernHDHealOwned {
    pub(crate) geometry: FrozenCompoundMapInput,
    pub(crate) post_input: FrozenCompoundMapInput,
    pub(crate) passes: Vec<fdother::IndexedTransitionPass>,
    pub(crate) luts: Vec<Vec<u8>>,
    pub(crate) effect_sources: Vec<Vec<indexedmap::NativeCommandTailLayer>>,
    pub(crate) digit_sources: Vec<Vec<indexedmap::NativeCommandTailLayer>>,
    pub(crate) effect_targets: Vec<indexedmap::NativeCommandHealTailTarget>,
    pub(crate) mask_index: u8,
    pub(crate) stage: Option<NativeCh23AdapterState>,
    pub(crate) steady: Option<NativeMapHDSteady>,
}

/// 演出開始時的原生畫格（Go `baselineWork`、`baselineVGA`、`postWork`、`postVGA`、`palette`）。
pub(crate) struct HealNativeFrames<'a> {
    pub(crate) baseline_work: &'a [u8],
    pub(crate) baseline_vga: &'a [u8],
    pub(crate) post_work: &'a [u8],
    pub(crate) post_vga: &'a [u8],
    pub(crate) palette: &'a [ColorRgba],
}

/// 這一組圖格有沒有 HD 重繪（宣告了或有圖）。
///
/// Go：`modern_hd_heal_map.go:60`，`func hasHealHDBank(bank *modernMapOverlayHDResource, first, last int) bool`
pub(crate) fn has_heal_hd_bank(bank: Option<&ModernMapOverlayHDResource>, first: i64, last: i64) -> bool {
    let Some(bank) = bank else { return false };
    (first..=last).any(|index| bank.frames.contains_key(&index) || bank.native.contains_key(&index))
}

impl Game {
    /// 效果組（FDOTHER #6 的 57..63）與數字組（#5 的 105..114）必須同時宣告或同時缺席；宣告了就逐格核對來源與尺寸。
    /// 回傳是否有 HD 重繪。
    ///
    /// Go：`modern_hd_heal_map.go:69`，`func validateHealHDBanks(g *Game, set *modernStoryPortraitSet) (bool, error)`
    pub(crate) fn validate_heal_hd_banks(&self, set: &ModernStoryPortraitSet) -> Result<bool> {
        let effects = has_heal_hd_bank(set.map_effects.as_ref(), 57, 63);
        let digits = has_heal_hd_bank(set.map_overlays.as_ref(), 105, 114);
        if effects != digits {
            return Err(game_err!("modern HD heal: partial declared group"));
        }
        if !effects {
            return Ok(false);
        }
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD heal: native assets missing"))?;
        for (resource, first, last) in [(6, 57, 63), (5, 105, 114)] {
            let (bank, entries) = if resource == 5 {
                (set.map_overlays.as_ref(), &assets.command_heal_digits)
            } else {
                (set.map_effects.as_ref(), &assets.fdother6)
            };
            let bank = bank.ok_or_else(|| game_err!("modern HD heal: declared LMI source unavailable or changed"))?;
            for index in first..=last {
                let ok = entries.get(index as usize).is_some_and(|entry| {
                    bank.native.get(&index) == Some(&modern_lmi_hd_description(index, entry))
                        && bank
                            .frames
                            .get(&index)
                            .is_some_and(|frame| frame.rect == rect(0, 0, entry.width * 6, entry.height * 6))
                });
                if !ok {
                    return Err(game_err!("modern HD heal: declared LMI source unavailable or changed"));
                }
            }
        }
        Ok(true)
    }

    /// 治療演出的整組 HD 幀：交易前的放射前段 16 張、效果 7 張、遮罩一張，交易後的數字幀與兩張靜止世界。
    /// 沒有 HD 地圖人物回 `None`（只有主題宣告了效果圖格而沒有完整人物是錯誤）。
    ///
    /// Go：`modern_hd_heal_map.go:386`，`func (g *Game) prepareModernHDHeal(j *nativeCommandHealPresentationJob, set *modernStoryPortraitSet) (*modernHDHealFrames, error)`，
    /// 另含 `healHDFront`（`:134`）與 `layers` 閉包。
    ///
    /// 簽名改寫：Go 從工作取來源並在交易後重做一次；Rust 收 [`ModernHDHealSource`]，一次準備交易前後兩組（見模組說明）。
    /// 交易前的靜止世界取 `compose_native_map_frame` 記下的穩定世界（[`Game::freeze_modern_hd_steady_world`]）。
    pub(crate) fn prepare_modern_hd_heal(
        &self,
        source: &ModernHDHealSource<'_>,
        set: &ModernStoryPortraitSet,
    ) -> Result<Option<ModernHDHealFrames>> {
        let has = self.validate_heal_hd_banks(set)?;
        if set.map_sprites_hd.len() != 125 {
            if has {
                return Err(game_err!("modern HD heal: incomplete HD world"));
            }
            return Ok(None);
        }
        if source.passes.len() != 16 || source.luts.len() != 16 || source.effect_sources.len() != 7 {
            return Err(game_err!("modern HD heal: incomplete producer"));
        }
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD heal: native assets missing"))?;
        let palette = source.palette;
        let steady = match source.steady {
            Some(scene) => self.steady_world_from(scene, source.baseline_vga)?,
            None => return Err(game_err!("modern HD compound map: frozen source absent")),
        };
        let objects = self.prepare_modern_hd_command_steady_stage(
            source.geometry,
            source.baseline_work,
            source.baseline_vga,
            palette,
            set,
            source.stage,
        )?;
        let event = Arc::new(modern_player9_event_frame(&steady, source.baseline_vga, palette));
        let post_steady = Arc::new(self.prepare_modern_hd_command_steady(
            source.post_input,
            source.post_work,
            source.post_vga,
            palette,
            set,
        )?);
        let post_event = modern_player9_event_frame(&post_steady, source.post_vga, palette);
        let mut frames = ModernHDHealFrames {
            steady: Some(steady.clone()),
            event: Some(event.clone()),
            steady_post: Some(post_steady),
            ..Default::default()
        };
        // healHDFront：每段的地面背景以零暫存緩衝合成（第 23 章先播種暫存底層），再依該段的放射計數重新著色。
        let mut weights = std::collections::HashMap::new();
        let mut ground = native_transition_input(source.geometry);
        (ground.units, ground.foreground_units) = (Vec::new(), Vec::new());
        for (pass, lut) in source.passes.iter().zip(source.luts) {
            let mut work = vec![0u8; indexedmap::NATIVE_UNIT_PRESENT_WORK_SIZE as usize];
            let mut vga = vec![0u8; indexedmap::NATIVE_MAP_VGA_SIZE as usize];
            if let Some(stage) = source.stage {
                indexedmap::seed_native_ch23_staging(&mut work, &stage.staging)?;
            }
            indexedmap::compose_native_transition_frame(&mut work, &mut vga, &ground, *pass, lut)?;
            let spec = ModernHDRadialMapSpec {
                input: source.geometry,
                palette,
                pass: *pass,
                lut,
                work_offset: 0,
                background: Some(&vga),
                ground: Vec::new(),
                stage: source.stage,
            };
            frames.front.push(Arc::new(self.prepare_modern_hd_radial_map(&spec, set, &objects, Some(&mut weights))?));
        }
        let layers = |base: &ModernHDMapFrame,
                      sources: &[indexedmap::NativeCommandTailLayer]|
         -> Result<Arc<ModernHDMapFrame>> {
            let mut f = base.clone();
            for layer in sources {
                let (bank, entries) = match layer.resource {
                    6 => (set.map_effects.as_ref(), &assets.fdother6),
                    5 => (set.map_overlays.as_ref(), &assets.command_heal_digits),
                    _ => return Err(game_err!("modern HD heal: unknown LMI source")),
                };
                let entry = usize::try_from(layer.entry)
                    .ok()
                    .and_then(|index| entries.get(index))
                    .ok_or_else(|| game_err!("modern HD heal: source absent"))?;
                let picture = if has {
                    let bank = bank.ok_or_else(|| game_err!("modern HD heal: bound source changed"))?;
                    match bank.frames.get(&layer.entry) {
                        Some(frame)
                            if bank.native.get(&layer.entry)
                                == Some(&modern_lmi_hd_description(layer.entry, entry)) =>
                        {
                            picture_from_go_rgba(frame)
                        }
                        _ => return Err(game_err!("modern HD heal: bound source changed")),
                    }
                } else {
                    let mut picture = Picture::new_image(entry.width * 6, entry.height * 6);
                    let data = picture.pixels_mut();
                    for y in 0..entry.height * 6 {
                        for x in 0..entry.width * 6 {
                            let v = entry.pixels[(y / 6 * entry.width + x / 6) as usize];
                            if v != 0 {
                                let c = palette[usize::from(v)];
                                let to = ((y * entry.width * 6 + x) * 4) as usize;
                                data[to..to + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                            }
                        }
                    }
                    picture
                };
                let area = rect_add(picture.bounds(), native_event_hd_point(layer.x, layer.y));
                f.overlays.push(ModernHDMapOverlayDraw {
                    entry: layer.entry,
                    image: Some(Arc::new(picture)),
                    rect: area,
                    scale_to_rect: false,
                });
            }
            Ok(Arc::new(f))
        };
        for sources in source.effect_sources {
            frames.effects.push(layers(&event, sources)?);
        }
        for sources in source.digit_sources {
            frames.digits.push(layers(&post_event, sources)?);
        }
        // 遮罩幀：每個視窗內的目標在它的 HD 單位圖上蓋一層遮罩色（沿用單位圖的 alpha）。
        let mut mask = (*event).clone();
        let frame = &source.geometry.frame;
        let cycle = if frame.idle_cycle == 3 { 2 } else { frame.idle_cycle };
        let cache = frame.selector_cache.ok_or_else(|| game_err!("modern HD heal: selector cache absent"))?;
        let ink = palette
            .get(usize::from(source.mask_index))
            .ok_or_else(|| game_err!("modern HD heal: mask colour absent"))?;
        for target in source.effect_targets {
            let group = cache.key_for_slot(target.selector_slot).map_err(|err| game_err!("{err}"))?;
            let images = set.map_sprites_hd.get(&group).map(Vec::as_slice).unwrap_or(&[]);
            let image = usize::try_from(cycle)
                .ok()
                .and_then(|cycle| images.get(cycle))
                .and_then(Option::as_ref)
                .ok_or_else(|| game_err!("modern HD heal: mask selector absent"))?;
            let mut picture = Picture::new_image(144, 144);
            let data = picture.pixels_mut();
            for (to, from) in data.as_chunks_mut::<4>().0.iter_mut().zip(image.read_pixels().as_chunks::<4>().0) {
                let flat = ColorNrgba { r: ink.r, g: ink.g, b: ink.b, a: from[3] }.premultiplied();
                *to = [flat.r, flat.g, flat.b, flat.a];
            }
            let (x, y) = ((target.x - frame.camera_x) * 24, (target.y - frame.camera_y) * 24 - 6);
            let area = theme_visual_rect(set, group, cycle, rect_add(picture.bounds(), native_event_hd_point(x, y)));
            mask.overlays.push(ModernHDMapOverlayDraw {
                entry: -1,
                image: Some(Arc::new(picture)),
                rect: area,
                scale_to_rect: true,
            });
        }
        frames.mask = Some(Arc::new(mask));
        Ok(Some(frames))
    }
}

impl Game {
    /// 以擁有的來源重新準備治療的整組 HD 幀（沒有主題回 `None`），演出開始與換主題或換介面共用。
    ///
    /// Go：`modern_hd_heal_map.go:386` 的 `prepareModernHDHeal` 對工作持有的來源。
    pub(crate) fn prepare_modern_hd_heal_owned(
        &self,
        owned: &ModernHDHealOwned,
        native: &HealNativeFrames<'_>,
        set: Option<&ModernStoryPortraitSet>,
    ) -> Result<Option<ModernHDHealFrames>> {
        let Some(set) = set else { return Ok(None) };
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD heal: native assets missing"))?;
        owned.geometry.with_input(assets, |geometry| {
            owned.post_input.with_input(assets, |post_input| {
                let source = ModernHDHealSource {
                    geometry,
                    baseline_work: native.baseline_work,
                    baseline_vga: native.baseline_vga,
                    post_input,
                    post_work: native.post_work,
                    post_vga: native.post_vga,
                    palette: native.palette,
                    passes: &owned.passes,
                    luts: &owned.luts,
                    effect_sources: &owned.effect_sources,
                    digit_sources: &owned.digit_sources,
                    effect_targets: &owned.effect_targets,
                    mask_index: owned.mask_index,
                    stage: owned.stage.as_ref(),
                    steady: owned.steady.as_ref(),
                };
                self.prepare_modern_hd_heal(&source, set)
            })
        })
    }

    /// 換主題或換介面時替進行中的治療演出重新準備整組 HD 幀。
    ///
    /// Go：`player_shortcuts.go` 的 `applyTheme` 對 `g.nativeHealPresentation` 的 `prepareModernHDHeal(…, set)` 與發布。
    pub(crate) fn stage_modern_hd_heal(&self) -> Result<StagedAction> {
        let Some(job) = self.native_heal_presentation.as_ref() else { return Ok(Box::new(|_| {})) };
        let set = self.modern_story_portraits.as_ref();
        let frames = match (set, job.hd_source.as_ref()) {
            (None, _) => None,
            (Some(_), None) => {
                return Err(match job.hd_source_err.as_deref() {
                    Some(err) => game_err!("modern HD heal: frozen source unavailable: {err}"),
                    None => game_err!("modern HD heal: owner absent"),
                });
            }
            (Some(_), Some(owned)) => {
                let native = HealNativeFrames {
                    baseline_work: &job.baseline_work,
                    baseline_vga: &job.baseline_vga,
                    post_work: &job.post_work,
                    post_vga: &job.post_vga,
                    palette: &job.palette,
                };
                self.prepare_modern_hd_heal_owned(owned, &native, set)?
            }
        };
        let token = if frames.is_some() { self.modern_theme_token() } else { 0 };
        Ok(Box::new(move |g: &mut Game| {
            if let Some(job) = g.native_heal_presentation.as_mut() {
                (job.hd_frames, job.hd_theme) = (frames, token);
            }
        }))
    }
}

fn theme_visual_rect(set: &ModernStoryPortraitSet, group: i64, frame: i64, area: Rectangle) -> Rectangle {
    set.map_sprite_visual_rect(group, frame, area)
}

#[cfg(test)]
#[path = "modern_hd_heal_map_test.rs"]
mod tests;
