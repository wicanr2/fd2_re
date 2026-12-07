//! Go 來源：`remake/cmd/fd2/modern_hd_player9_map.go`（251 行）。
//!
//! 骨架：Go 檔的 3 個函式中產生 1 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//!
//! #332 第二片：移植 `modernPlayer9EventFrame`（索引轉場、治療與事件 61 的 HD 幀都由它把穩定世界轉成「不含介面的事件幀」）。
//! #334 B 片：移植 `modernHDPlayer9Frames`、`freezeNativeCommand9MapInput` 與 `prepareModernHDPlayer9Frames`（玩家指令 9 的 HD 幀）。
//!
//! 偏離 Go（Rust 的 `NativeFrameInput` 借用素材與戰場狀態，不能存進工作，見 `modern_hd_compound_map_source.rs`）：
//! - `freezeNativeCommand9MapInput` 回傳凍結輸入（[`FrozenCompoundMapInput`]，取最近一次穩定合成記下的），不是借用的整份輸入；檢查照
//!   Go：選取覆蓋層不得依目的緩衝而變（凍結時以兩種背景探針檢查）、凍結輸入合成出的 VGA 必須等於目前的原生畫格
//!   （`typed input differs from frozen VGA snapshot`）。
//! - 複合場景（`newModernHDCompoundMapScene`、`scene.validate`）用 A 片的實作，在建立當下封印並驗證；Go 的 `probe.digest`（以工作持有的
//!   輸入、基準緩衝重算摘要）在 Rust 的輸入就是剛凍結的那份，沒有可變動的空間，不另算。
//! - 只有 HD 主題開著時才凍結（Go 在原版模式也凍結，錯誤只存進 `hdInputErr`，結果只給 HD 讀）。
//! - 第 23 章的暫存底層（`scene.stage`）由場景持有，`prepare_modern_hd_command_steady_stage` 依它畫整張 HD 舞台底圖。

use super::*;

/// 玩家指令 9 的 HD 幀：八段調色盤閃爍、27 張效果、22 張結果與保持段（Go `modernHDPlayer9Frames`）。
///
/// Go：`modern_hd_player9_map.go:14`
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDPlayer9Frames {
    pub(crate) palette: Vec<Arc<ModernHDMapFrame>>,
    pub(crate) effects: Vec<Arc<ModernHDMapFrame>>,
    pub(crate) results: Vec<Arc<ModernHDMapFrame>>,
    pub(crate) hold: Option<Arc<ModernHDMapFrame>>,
    pub(crate) uses_hd_effects: bool,
}

impl Game {
    /// Capture the input published with the actual steady snapshot. Legacy direct
    /// fixtures may supply a reconstructed input only if its complete VGA matches.
    ///
    /// Go：`modern_hd_player9_map.go:22`，`func (g *Game) freezeNativeCommand9MapInput() (indexedmap.NativeFrameInput, error)`
    ///
    /// 回傳凍結輸入（見模組說明）。沒有穩定合成的輸入時照 Go 退回 `nativeCh28PostFrameInput(g.st)`：HUD 輸入重算，沒有選取覆蓋層與輔助相位。
    pub(crate) fn freeze_native_command9_map_input(&mut self) -> Result<Arc<FrozenCompoundMapInput>> {
        let frozen = match self.steady_input() {
            Some(input) => input?,
            None => {
                let (hud, ok) = self.native_map_hud_input();
                if !ok {
                    return Err(game_err!("native ch28 post: HUD provenance unavailable"));
                }
                let assets =
                    self.native_map_assets.as_ref().ok_or_else(|| game_err!("native map frame: incomplete assets"))?;
                let input = build_native_map_frame_input(
                    Some(assets),
                    self.m.as_ref(),
                    self.st.as_ref(),
                    NativeMapFrameRuntime { hud, ..Default::default() },
                )?;
                Arc::new(freeze_compound_map_input(assets.map_index, &input)?)
            }
        };
        let assets = self.native_map_assets.as_ref().ok_or_else(|| game_err!("native map frame: incomplete assets"))?;
        let (mut work, mut vga) = (self.native_map_work.clone(), self.native_map_vga.clone());
        if assets.map_index == 23 {
            // 第 23 章的暫存底層：播種是原生合成的一部分。
            let Some(stage) = self.native_ch23_state.as_ref() else {
                return Err(game_err!("modern HD player9: same-compose stage absent"));
            };
            indexedmap::seed_native_ch23_staging(&mut work, &stage.staging)?;
        }
        frozen.with_input(assets, |input| Ok(indexedmap::compose_native_frame(&mut work, &mut vga, input)?))?;
        if vga != self.native_map_vga {
            return Err(game_err!("modern HD player9: typed input differs from frozen VGA snapshot"));
        }
        Ok(frozen)
    }
}

/// 把穩定世界轉成事件幀。原版演出與穩定地圖都把 312×192 視窗抄到 VGA (4,4)
/// （docs/data/ida/fd2_present_viewport_destination_20261207.json），所以事件幀沿用穩定世界的幾何與視窗：
/// 背景在窗格外四邊改畫原生 VGA 畫格，介面與範圍層只留窗格內，覆蓋層畫在介面之上。
///
/// Go：`modern_hd_player9_map.go:56`，`func modernPlayer9EventFrame(normal *modernHDMapFrame, pixels []byte, palette color.Palette) *modernHDMapFrame`
///
/// 簽名改寫：回傳值不是指標（`ModernHDMapFrame` 是值）；`palette` 是 [`ColorRgba`] 切片（Go `color.Palette`）。`normal` 的
/// 背景與介面必須存在（Go 在 nil 時 panic，Rust 的製作端先檢查過，所以這裡也 panic 不會發生；缺少時直接當成全透明）。
pub(crate) fn modern_player9_event_frame(
    normal: &ModernHDMapFrame,
    pixels: &[u8],
    palette: &[ColorRgba],
) -> ModernHDMapFrame {
    let mut frame = normal.clone();
    let window = |source: Option<&Arc<Picture>>| {
        let mut picture = Picture::new_image(320, 200);
        if let Some(source) = source {
            let (width, from) = (source.width as usize, source.read_pixels());
            let to = picture.pixels_mut();
            for y in NATIVE_EVENT_Y0..NATIVE_EVENT_Y1 {
                let (src, dst) = ((y * width + NATIVE_EVENT_X0) * 4, (y * 320 + NATIVE_EVENT_X0) * 4);
                to[dst..dst + 312 * 4].copy_from_slice(&from[src..src + 312 * 4]);
            }
        }
        picture
    };
    let mut background = window(normal.background.as_ref());
    let to = background.pixels_mut();
    for y in 0..200usize {
        for x in 0..320usize {
            if !native_event_viewport_contains(x, y) {
                let c = palette[usize::from(pixels[y * 320 + x])];
                to[(y * 320 + x) * 4..(y * 320 + x) * 4 + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
            }
        }
    }
    frame.background = Some(Arc::new(background));
    frame.ui = Some(Arc::new(window(normal.ui.as_ref())));
    if normal.range.is_some() {
        frame.range = Some(Arc::new(window(normal.range.as_ref())));
    }
    frame.overlays_above_ui = true;
    frame
}

/// 演出畫格裡 312×192 視窗在 VGA 的範圍（左閉右開），與穩定地圖相同。
pub(crate) const NATIVE_EVENT_X0: usize = indexedmap::NATIVE_MAP_VIEWPORT_X0 as usize;
pub(crate) const NATIVE_EVENT_Y0: usize = indexedmap::NATIVE_MAP_VIEWPORT_Y0 as usize;
pub(crate) const NATIVE_EVENT_X1: usize = indexedmap::NATIVE_MAP_VIEWPORT_X1 as usize + 1;
pub(crate) const NATIVE_EVENT_Y1: usize = indexedmap::NATIVE_MAP_VIEWPORT_Y1 as usize + 1;
/// 視窗相對的原生座標換成 HD 世界座標時要加的位移（(4,4) 乘 6）。
pub(crate) const NATIVE_EVENT_HD_ORIGIN: Point =
    Point { x: indexedmap::NATIVE_MAP_VIEWPORT_X0 * 6, y: indexedmap::NATIVE_MAP_VIEWPORT_Y0 * 6 };

/// 視窗相對的原生座標 `(x, y)` 在 HD 世界的位置。
pub(crate) fn native_event_hd_point(x: i64, y: i64) -> Point {
    Point { x: NATIVE_EVENT_HD_ORIGIN.x + x * 6, y: NATIVE_EVENT_HD_ORIGIN.y + y * 6 }
}

pub(crate) fn native_event_viewport_contains(x: usize, y: usize) -> bool {
    (NATIVE_EVENT_X0..NATIVE_EVENT_X1).contains(&x) && (NATIVE_EVENT_Y0..NATIVE_EVENT_Y1).contains(&y)
}

impl Game {
    /// 演出建立時凍結玩家指令 9 的 HD 地圖場景（Go `job.hdInput, job.hdInputErr = g.freezeNativeCommand9MapInput()`，
    /// `job.hdScene = g.newModernHDCompoundMapScene(...)`）：無條件做，原版模式的失敗是潛伏的（回傳錯誤，呼叫端存進
    /// `hd_input_err`）。
    pub(crate) fn freeze_modern_hd_player9_scene(
        &mut self,
        baseline_work: &[u8],
        baseline_vga: &[u8],
    ) -> Result<Arc<ModernHDCompoundMapScene>> {
        let frozen = self.freeze_native_command9_map_input()?;
        let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&self.native_map_dac)?);
        Ok(self.new_modern_hd_compound_map_scene(Ok(frozen), baseline_work, baseline_vga, &palette))
    }

    /// 換主題或換介面時替進行中的玩家指令 9 重新準備整組 HD 幀。
    ///
    /// Go：`player_shortcuts.go` 的 `applyTheme` 對 `g.nativeCmd9Player` 的 `prepareModernHDPlayer9Frames(…, set)` 與發布。
    pub(crate) fn stage_modern_hd_player9(&self) -> Result<StagedAction> {
        let Some(job) = self.native_cmd9_player.as_ref() else { return Ok(Box::new(|_| {})) };
        let frames = match self.modern_story_portraits {
            Some(_) => self.prepare_modern_hd_player9_frames(job)?,
            None => None,
        };
        let token = self.modern_theme_token();
        Ok(Box::new(move |g: &mut Game| {
            if let Some(job) = g.native_cmd9_player.as_mut() {
                (job.hd_frames, job.hd_theme) = (frames, token);
            }
        }))
    }

    /// 玩家指令 9 整組 HD 幀。主題沒有完整的 HD 地圖人物（只有人物頭像的舊主題）回 `None`；主題宣告了效果或結果圖格卻沒有完整人物
    /// 是錯誤。
    ///
    /// Go：`modern_hd_player9_map.go:104`，`func (g *Game) prepareModernHDPlayer9Frames(job *nativeCommand9PlayerJob, set *modernStoryPortraitSet) (*modernHDPlayer9Frames, error)`
    ///
    /// 簽名改寫：凍結（Go `job.hdInput`、`job.hdScene`，[`Game::freeze_modern_hd_player9_scene`]）在演出建立時無條件做好並存進
    /// 工作；這個函式讀工作持有的場景，換主題或換介面時也用同一份重新準備。場景缺少時回報凍結的錯誤（Go `hdInputErr`）。
    pub(crate) fn prepare_modern_hd_player9_frames(
        &self,
        job: &NativeCommand9PlayerJob,
    ) -> Result<Option<ModernHDPlayer9Frames>> {
        let Some(set) = self.modern_story_portraits.as_ref() else {
            return Err(game_err!("modern HD player9: owner/theme absent"));
        };
        if set.map_sprites_hd.len() != 125 {
            if set.map_effects.is_some() || set.map_overlays.as_ref().is_some_and(|bank| bank.frames.contains_key(&94))
            {
                return Err(game_err!("modern HD player9: registered effects require the complete HD world"));
            }
            // Legacy portrait-only themes.
            return Ok(None);
        }
        let scene = match (&job.hd_scene, &job.hd_input_err) {
            (Some(scene), _) => scene.clone(),
            (None, Some(err)) => return Err(game_err!("modern HD player9: frozen source unavailable: {err}")),
            (None, None) => return Err(game_err!("modern HD player9: owner absent")),
        };
        let set = self.modern_story_portraits.as_ref().expect("上面檢查過");
        if job.palettes.len() != 8
            || job.effect_frames.len() != 27
            || job.result_frames.len() != 22
            || job.effect_sources.len() != 27
            || job.result_sources.len() != 22
        {
            return Err(game_err!("modern HD player9: incomplete native producer"));
        }
        let assets =
            self.native_map_assets.as_ref().ok_or_else(|| game_err!("modern HD player9: native assets absent"))?;
        let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&self.native_map_dac)?);
        // Go `scene := job.hdScene; scene.validate(g)`：場景封印後重新合成並核對；第 23 章的暫存底層由場景持有。
        scene.validate(self)?;
        let scene_input = scene.input.as_ref().ok_or_else(|| game_err!("modern HD player9: scene input absent"))?;
        let has_effects = set.map_effects.is_some();
        let has_results = set.map_overlays.as_ref().is_some_and(|bank| bank.frames.contains_key(&94));
        if has_effects != has_results {
            return Err(game_err!("modern HD player9: partial registered effect/result group"));
        }
        if has_effects {
            for (resource, count) in [(5, 13), (6, 27)] {
                let (bank, entries) = if resource == 6 {
                    (set.map_effects.as_ref(), &assets.fdother6)
                } else {
                    (set.map_overlays.as_ref(), &assets.command_heal_digits)
                };
                let bank = bank.ok_or_else(|| game_err!("modern HD player9: incomplete native bank"))?;
                for index in modern_map_overlay_hd_indices(resource, count) {
                    let entry = usize::try_from(index).ok().and_then(|at| entries.get(at));
                    let Some(entry) =
                        entry.filter(|e| bank.native.get(&index) == Some(&modern_lmi_hd_description(index, e)))
                    else {
                        return Err(game_err!("modern HD player9: incomplete native bank"));
                    };
                    if !bank.frames.get(&index).is_some_and(|f| f.rect == rect(0, 0, entry.width * 6, entry.height * 6))
                    {
                        return Err(game_err!("modern HD player9: incomplete registered bank"));
                    }
                }
            }
        }
        scene_input.with_input(assets, |input| {
            let prepare = |p: &[ColorRgba]| -> Result<Arc<ModernHDMapFrame>> {
                Ok(Arc::new(self.prepare_modern_hd_command_steady_stage(
                    input,
                    &scene.work,
                    &job.baseline_vga,
                    p,
                    set,
                    scene.stage.as_ref(),
                )?))
            };
            let mut frames = ModernHDPlayer9Frames { uses_hd_effects: has_effects, ..Default::default() };
            for p in &job.palettes {
                frames.palette.push(prepare(p)?);
            }
            let hold = prepare(&palette)?;
            let base = modern_player9_event_frame(&hold, &job.baseline_vga, &palette);
            frames.hold = Some(hold);
            let mut native_fallback: BTreeMap<[i64; 2], Arc<Picture>> = BTreeMap::new();
            let mut layers = |sources: &[indexedmap::NativeCommandTailLayer]| -> Result<Arc<ModernHDMapFrame>> {
                let mut frame = base.clone();
                for source in sources {
                    let (bank, entries) = match source.resource {
                        6 => (set.map_effects.as_ref(), &assets.fdother6),
                        5 => (set.map_overlays.as_ref(), &assets.command_heal_digits),
                        _ => return Err(game_err!("modern HD player9: unknown LMI source")),
                    };
                    let entry = usize::try_from(source.entry)
                        .ok()
                        .and_then(|at| entries.get(at))
                        .ok_or_else(|| game_err!("modern HD player9: source entry absent"))?;
                    let picture = if has_effects {
                        let changed = || {
                            game_err!("modern HD player9: native source {}/{} changed", source.resource, source.entry)
                        };
                        let bank = bank.ok_or_else(changed)?;
                        if bank.native.get(&source.entry) != Some(&modern_lmi_hd_description(source.entry, entry)) {
                            return Err(changed());
                        }
                        match bank.frames.get(&source.entry) {
                            Some(frame) if frame.rect == rect(0, 0, entry.width * 6, entry.height * 6) => {
                                Arc::new(picture_from_go_rgba(frame))
                            }
                            _ => return Err(game_err!("modern HD player9: registered source absent")),
                        }
                    } else {
                        native_fallback
                            .entry([source.resource, source.entry])
                            .or_insert_with(|| {
                                let mut picture = Picture::new_image(entry.width * 6, entry.height * 6);
                                let data = picture.pixels_mut();
                                for y in 0..entry.height * 6 {
                                    for x in 0..entry.width * 6 {
                                        let value = entry.pixels[(y / 6 * entry.width + x / 6) as usize];
                                        if value != 0 {
                                            let c = palette[usize::from(value)];
                                            let at = ((y * entry.width * 6 + x) * 4) as usize;
                                            data[at..at + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                                        }
                                    }
                                }
                                Arc::new(picture)
                            })
                            .clone()
                    };
                    frame.overlays.push(ModernHDMapOverlayDraw {
                        entry: source.entry,
                        rect: rect_add(picture.bounds(), native_event_hd_point(source.x, source.y)),
                        image: Some(picture),
                        scale_to_rect: false,
                    });
                }
                Ok(Arc::new(frame))
            };
            for sources in &job.effect_sources {
                frames.effects.push(layers(sources)?);
            }
            for sources in &job.result_sources {
                frames.results.push(layers(sources)?);
            }
            Ok(Some(frames))
        })
    }
}

#[cfg(test)]
#[path = "modern_hd_player9_map_test.rs"]
mod tests;
