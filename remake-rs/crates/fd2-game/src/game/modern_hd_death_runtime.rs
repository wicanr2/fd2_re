//! Go 來源：`remake/cmd/fd2/modern_hd_death_runtime.go`（108 行）。
//!
//! #334 B 片：0x1DB65 死亡演出（第 28 章戰後與一般死亡事件）的 HD 幀。移植 `prepareModernHDDeathFrames`：26 幀（13 個姿勢、
//! 兩段各六幀的 FDOTHER #5 圖層、最後的穩定重繪）依凍結的原生輸入、工作緩衝與 VGA 重新準備 HD 世界，A 組與 B 組的圖層累積在
//! 事件世界之上。
//!
//! 偏離 Go：Go 把每幀的 `NativeFrameInput` 存在工作（`hdInputs`）；Rust 在演出建立時以狀態快照重組（見
//! `modern_hd_death_stage.rs`），HD 幀與驗證都在建立當下一氣呵成。第 23 章的整張舞台底圖（A 片的 `prepareModernHDMapStage`）
//! 由 `prepare_modern_hd_map_frame_stage_layout` 畫在每一幀的地形之下，播種的暫存底層取自凍結的 `hd_stage`。

use super::*;

impl Game {
    /// 換主題或換介面時替進行中的第 28 章死亡（與一般死亡）演出重新準備 26 張 HD 幀（主題沒有死亡圖格組時清空）。
    ///
    /// Go：`player_shortcuts.go` 的 `applyTheme`：`hasModernHDDeathBank(set) && g.nativeCh28PostPresent != nil` 時
    /// `prepareModernHDDeathFrames(g.nativeCh28PostPresent, set)`，發布 `job.hdFrames, job.hdTheme = deathFrames, set`。
    pub(crate) fn stage_modern_hd_death(&self) -> Result<StagedAction> {
        let Some(job) = self.native_ch28_post_present.as_ref() else { return Ok(Box::new(|_| {})) };
        let set = self.modern_story_portraits.as_ref().filter(|set| has_modern_hd_death_bank(Some(set)));
        let frames = match set {
            Some(set) => {
                let inputs = self.rebuild_modern_hd_death_inputs(&job.state_frames, &job.hd_huds)?;
                self.prepare_modern_hd_death_frames(job, &inputs, set)?
            }
            None => Vec::new(),
        };
        let token = self.modern_theme_token();
        Ok(Box::new(move |g: &mut Game| {
            if let Some(job) = g.native_ch28_post_present.as_mut() {
                (job.hd_frames, job.hd_theme) = (frames, token);
            }
        }))
    }

    /// Go：`modern_hd_death_runtime.go:15`，`func (g *Game) prepareModernHDDeathFrames(job *nativeCh28PostPresentJob, set *modernStoryPortraitSet) ([]*modernHDMapFrame, error)`
    ///
    /// 簽名改寫：多收重組的 26 幀輸入（`rebuild_modern_hd_death_inputs`）。Go 以 `view := *g; view.modernStoryPortraits = set`
    /// 換候選主題，Rust 的準備函式是 `&self`，明確傳入 `set`。
    pub(crate) fn prepare_modern_hd_death_frames(
        &self,
        job: &NativeCh28PostPresentJob,
        inputs: &[indexedmap::NativeFrameInput<'_>],
        set: &ModernStoryPortraitSet,
    ) -> Result<Vec<ModernHDMapFrame>> {
        let (Some(bank), Some(assets)) = (set.map_overlays.as_ref(), self.native_map_assets.as_ref()) else {
            return Err(game_err!("modern HD death: incomplete sources"));
        };
        if inputs.len() != 26 || job.work_frames.len() != 26 || job.vga_frames.len() != 26 {
            return Err(game_err!("modern HD death: incomplete sources"));
        }
        self.validate_modern_hd_death_stage_source(job, inputs)?;
        // 第 23 章的整張舞台：每幀的種子先播暫存底層，版面依它畫 HD 舞台底圖（Go `stage = job.hdStage.stage`）。
        let stage_source = job.hd_stage.as_ref().filter(|source| source.stage.is_some());
        let stage = stage_source.and_then(|source| source.stage.as_ref());
        let mut overlays = BTreeMap::new();
        for index in 68..=79 {
            let entry = usize::try_from(index)
                .ok()
                .and_then(|at| assets.command_heal_digits.get(at))
                .ok_or_else(|| game_err!("modern HD death: native LMI entry absent"))?;
            let want = modern_lmi_hd_description(index, entry);
            let picture = bank.frames.get(&index).filter(|frame| {
                bank.native.get(&index) == Some(&want) && frame.rect == rect(0, 0, want.width * 6, want.height * 6)
            });
            let Some(picture) = picture else {
                return Err(game_err!("modern HD death: entry {index} differs from native source"));
            };
            overlays.insert(index, Arc::new(picture_from_go_rgba(picture)));
        }
        let palette = &job.palette;
        let mut frames = Vec::with_capacity(26);
        for (i, input) in inputs.iter().enumerate() {
            // 前 25 幀的原生地形與物件階段沿用先前的輔助種子：`modern_hd_death_input` 已清掉範圍模式、選取覆蓋層與輔助章節寫入。
            let mut seed = job.work_frames[i].clone();
            if let Some(source) = stage_source {
                source.seed(&mut seed)?;
            }
            let mut frame = self
                .prepare_modern_hd_map_frame_stage_layout(input, &seed, palette, set, stage)
                .map_err(|err| game_err!("modern HD death frame {i}: {}", err.message()))?;
            // Existing event copies start at VGA offset zero. The final steady
            // compose alone returns to (4,4). Preserve every uncopied VGA byte.
            let normal =
                frame.background.clone().ok_or_else(|| game_err!("modern HD death frame {i}: no background"))?;
            let mut background = Picture::new_image(320, 200);
            {
                let (from, to) = (normal.read_pixels(), background.pixels_mut());
                for y in 0..200usize {
                    for x in 0..320usize {
                        let at = (y * 320 + x) * 4;
                        if i < 25 && x < 312 && y < 192 {
                            let source = ((y + 4) * 320 + x + 4) * 4;
                            to[at..at + 4].copy_from_slice(&from[source..source + 4]);
                        } else if i == 25 && (4..316).contains(&x) && (4..196).contains(&y) {
                            to[at..at + 4].copy_from_slice(&from[at..at + 4]);
                        } else {
                            let c = palette[usize::from(job.vga_frames[i][y * 320 + x])];
                            to[at..at + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
                        }
                    }
                }
            }
            frame.background = Some(Arc::new(background));
            if i < 25 {
                frame.ui = Some(Arc::new(Picture::new_image(320, 200)));
                frame.hud_unit = None;
                frame.hud_panel = None;
                frame.viewport = rect(0, 0, 312 * 6, 192 * 6);
                let shift = Point { x: -24, y: -24 };
                for unit in &mut frame.units {
                    unit.rect = rect_add(unit.rect, shift);
                }
                for terrain in &mut frame.terrain {
                    terrain.rect = rect_add(terrain.rect, shift);
                }
                for foreground in &mut frame.foreground {
                    foreground.rect = rect_add(foreground.rect, shift);
                }
            }
            if (13..25).contains(&i) {
                // A 組：68 起逐幀累積一格；B 組：74 起每幀換一格。
                let (first, last) =
                    if i >= 19 { (74 + i as i64 - 19, 74 + i as i64 - 19) } else { (68, 68 + i as i64 - 13) };
                for entry in first..=last {
                    for target in &job.hd_targets {
                        let stride = fdother::NATIVE_CH28_POST_STRIDE;
                        let base = fdother::NATIVE_CH28_POST_VIEW_BASE;
                        let x = (target.origin % stride - base % stride) * 6;
                        let y = (target.origin / stride - base / stride) * 6;
                        let picture = overlays[&entry].clone();
                        frame.overlays.push(ModernHDMapOverlayDraw {
                            entry,
                            rect: rect_add(picture.bounds(), Point { x, y }),
                            image: Some(picture),
                            scale_to_rect: false,
                        });
                    }
                }
            }
            frames.push(frame);
        }
        Ok(frames)
    }
}

#[cfg(test)]
#[path = "modern_hd_death_test.rs"]
mod tests;
