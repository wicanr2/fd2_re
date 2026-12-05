//! Go 來源：`remake/cmd/fd2/modern_hd_compound.go`（327 行）。
//!
//! 複合指令（28、32 到 35）與一般指令（0、1、2、3、5、6、7、8、9 AI）的 HD 畫格共用部分：把每一格已驗證的原生來源綁成
//! `modernHDBattleSources`，演出建立時一次預備 HD 素材，繪製時交給 `publishModernHDBattlePlan`。
//!
//! 複合地圖尾段（`hdMap`、`drawModernHDCompoundMapFrame`、`bindModernHDCompoundMap`）在 `modern_hd_compound_map.rs`（#334 A 片）；
//! 畫格帶 `hd_map` 時 `draw_modern_hd_compound_frame` 交給它。
//!
//! Go 的 `sourceFrames()` 回傳指向實際來源的值複本；Rust 的畫格直接持有來源，所以以 [`ModernHDCommandBank`] 的
//! `source_frames` 與 `source_frames_mut` 取得。

use std::collections::BTreeSet;

use super::*;

/// 一組畫格庫裡的畫格群組（Go 的 `prelude`、`actor`、`pulse`、`handler`／`targets`／`target`、`tail`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModernHDGroup {
    Prelude,
    Actor,
    Pulse,
    /// Go 的 `handler`（指令 2 的 `targets`、指令 1 的 `targets`、指令 0 的 `target`）。
    Handler,
    Tail,
}

/// Go：`modern_hd_compound.go:296`，`type modernHDCommandBankSource interface`
pub(crate) trait ModernHDCommandBank {
    /// 群組的畫格表；這個庫沒有該群組時回 `None`。
    fn group_mut(&mut self, group: ModernHDGroup) -> Option<&mut Vec<NativeCompoundPresentedFrame>>;

    /// [`ModernHDCommandBank::group_mut`] 的唯讀版（輸入稽核用，稽核只有 `&self`）。
    fn group(&self, group: ModernHDGroup) -> Option<&Vec<NativeCompoundPresentedFrame>>;

    /// Go `sourceFrames()` 的順序：prelude、actor、pulse、handler、tail。
    fn source_frames(&self) -> Vec<&NativeCompoundPresentedFrame>;

    fn source_frames_mut(&mut self) -> Vec<&mut NativeCompoundPresentedFrame>;

    /// Go：`modern_hd_command0.go:219`、`modern_hd_command1.go:61`、`modern_hd_command5.go:51`、`modern_hd_ordinary.go:72` 的
    /// `resources()`（四個畫格庫各一份，內容都是 `modernCompoundFigureResources(f.sourceFrames())`）：這個庫用到的 FIGANI 資源。
    fn resources(&self) -> Vec<i64> {
        modern_compound_figure_resources(&self.source_frames())
    }
}

/// 持有畫格庫的演出工作（Go 各 `nativeCommandNPresentationJob.modernFrame()`）。
pub(crate) trait ModernHDFrameJob {
    type Bank: ModernHDCommandBank;

    fn hd_bank_mut(&mut self) -> Option<&mut Self::Bank>;

    /// [`ModernHDFrameJob::hd_bank_mut`] 的唯讀版。
    fn hd_bank(&self) -> Option<&Self::Bank>;

    /// Go `modernFrame()`：目前階段與畫格序號對應的畫格；沒有或越界回 `None`。
    fn modern_frame_slot(&self) -> Option<(ModernHDGroup, usize)>;

    /// Go `modernFrame()` 的唯讀結果（輸入稽核讀 `hdPhase` 與 `hdSources`）。
    fn modern_frame_ref(&self) -> Option<&NativeCompoundPresentedFrame> {
        let (group, index) = self.modern_frame_slot()?;
        self.hd_bank()?.group(group)?.get(index)
    }
}

// `modern_hd_command_frame`／`modern_hd_command_figure`（Go `modern_hd_command0.go:35`、`38`）在 `native_command28_presentation.rs`。

/// Go：`modern_hd_compound.go:262`，`func modernCompoundFigureResources(frames []nativeCompoundPresentedFrame) []int`
pub(crate) fn modern_compound_figure_resources(frames: &[&NativeCompoundPresentedFrame]) -> Vec<i64> {
    modern_compound_archive_resources(frames, "FIGANI.DAT")
}

/// Go：`modern_hd_compound.go:266`，`func modernCompoundEffectResources(frames []nativeCompoundPresentedFrame) []int`
pub(crate) fn modern_compound_effect_resources(frames: &[&NativeCompoundPresentedFrame]) -> Vec<i64> {
    modern_compound_archive_resources(frames, "FDOTHER.DAT")
}

/// Go：`modern_hd_compound.go:270`，`func modernCompoundArchiveResources(frames []nativeCompoundPresentedFrame, archive string) []int`
fn modern_compound_archive_resources(frames: &[&NativeCompoundPresentedFrame], archive: &str) -> Vec<i64> {
    let mut seen = BTreeSet::new();
    for frame in frames {
        let Some(sources) = &frame.hd_sources else {
            continue;
        };
        for layer in &sources.layers {
            let source = if layer.archive.is_empty() { "FIGANI.DAT" } else { layer.archive.as_str() };
            if layer.resource >= 0 && source == archive {
                seen.insert(layer.resource);
            }
        }
    }
    seen.into_iter().collect()
}

/// Go：`modern_hd_compound.go:298`，`func prepareModernHDCommandBanks(set *modernStoryPortraitSet, source modernHDCommandBankSource) error`
pub(crate) fn prepare_modern_hd_command_banks(set: &ModernStoryPortraitSet, bank: &dyn FrameSource) -> Result<()> {
    let frames = bank.frames();
    for frame in &frames {
        let Some(sources) = &frame.hd_sources else {
            continue;
        };
        for layer in sources.base_scenery.iter().chain(sources.layers.iter()) {
            if layer.archive == "BG.DAT" || layer.archive == "TAI.DAT" {
                prepare_modern_battle_surface_source(set, layer)?;
            }
        }
    }
    set.prepare_battle_hd_banks(&modern_compound_figure_resources(&frames), &modern_compound_effect_resources(&frames))
}

/// `prepare_modern_hd_command_banks` 的輸入：只讀的畫格清單（庫或複合指令的 `frames`）。
pub(crate) trait FrameSource {
    fn frames(&self) -> Vec<&NativeCompoundPresentedFrame>;
}

impl<T: ModernHDCommandBank> FrameSource for T {
    fn frames(&self) -> Vec<&NativeCompoundPresentedFrame> {
        self.source_frames()
    }
}

impl FrameSource for Vec<NativeCompoundPresentedFrame> {
    fn frames(&self) -> Vec<&NativeCompoundPresentedFrame> {
        self.iter().collect()
    }
}

impl FrameSource for [NativeCompoundPresentedFrame] {
    fn frames(&self) -> Vec<&NativeCompoundPresentedFrame> {
        self.iter().collect()
    }
}

/// Go：`modern_hd_battle_panel.go:44`，`func bindModernBattlePanelFrames(panels []*modernBattlePanelText, groups ...[]nativeCompoundPresentedFrame)`
pub(crate) fn bind_modern_battle_panel_frames(
    panels: &[ModernBattlePanelText],
    frames: Vec<&mut NativeCompoundPresentedFrame>,
) {
    for frame in frames {
        bind_modern_battle_panel_text(panels, frame.hd_sources.as_mut());
    }
}

/// Go：`modern_hd_battle_panel.go:52`，`func bindModernBattlePanelBank(panels []*modernBattlePanelText, bank modernHDCommandBankSource)`
pub(crate) fn bind_modern_battle_panel_bank(panels: &[ModernBattlePanelText], bank: &mut dyn ModernHDCommandBank) {
    bind_modern_battle_panel_frames(panels, bank.source_frames_mut());
}

/// 先以原生來源重組每個 base，再一次發布整批背景 metadata。地圖尾段由 `hdMap` 獨立呈現，不參與這條戰鬥背景路徑。
///
/// Go：`modern_hd_compound.go:15`，`func bindModernHDCompoundScenery(frames []nativeCompoundPresentedFrame, background fdother.Frame, selector int, platform *fdother.Frame, set *modernStoryPortraitSet) error`
pub(crate) fn bind_modern_hd_compound_scenery(
    frames: &mut [NativeCompoundPresentedFrame],
    background: &fdother::Frame,
    selector: i64,
    platform: Option<&fdother::Frame>,
    set: Option<&ModernStoryPortraitSet>,
) -> Result<()> {
    let scenery = modern_split_strike_scenery(background, selector, platform)?;
    if scenery.is_empty() {
        return Ok(());
    }
    if let Some(set) = set {
        for source in &scenery {
            set.battle_surface_hd(source)?;
        }
    }
    let mut staged: Vec<Option<ModernHDBattleSources>> = vec![None; frames.len()];
    for (index, frame) in frames.iter().enumerate() {
        let Some(original) = &frame.hd_sources else {
            continue;
        };
        let mut sources = original.clone();
        let mut selected = scenery.clone();
        if frame.hd_phase == "prelude" {
            selected.truncate(1);
            for layer in sources.layers.iter_mut() {
                if layer.resource >= 0 || layer.panel_text.is_some() {
                    continue;
                }
                let differs = scenery.len() != 2
                    || !layer.archive.is_empty()
                    || layer.fill != -1
                    || !same_surface_frame(&layer.frame, &scenery[1].frame);
                if differs {
                    return Err(game_err!("modern HD compound scenery: prelude platform source differs"));
                }
                (layer.archive, layer.resource) = ("TAI.DAT".to_string(), selector);
            }
        }
        bind_modern_physical_base_scenery(Some(&mut sources), &mut selected)?;
        let mut rebuilt = sources.base.clone();
        for source in &sources.base_scenery {
            if source.panel_text.is_none() {
                source.frame.blit_at(&mut rebuilt, 320)?;
            }
        }
        if rebuilt != original.base {
            return Err(game_err!("modern HD compound scenery: native base reconstruction differs"));
        }
        staged[index] = Some(sources);
    }
    for (frame, sources) in frames.iter_mut().zip(staged) {
        if sources.is_some() {
            frame.hd_sources = sources;
        }
    }
    Ok(())
}

/// 兩張原生畫格的位置、尺寸、像素與遮罩全同。
pub(crate) fn same_surface_frame(a: &figani::Frame, b: &figani::Frame) -> bool {
    a.x == b.x && a.y == b.y && a.width == b.width && a.height == b.height && a.pixels == b.pixels && a.mask == b.mask
}

/// 只附加 0x27FC9 已閉合的圖源，不重建或推進任何交易、音效或 present 排程。
///
/// Go：`modern_hd_compound.go:68`，`func bindModernHDCompoundFrames(frames []nativeCompoundPresentedFrame, base []byte, effect *figani.Animation, schedule figani.NativeCompoundPresentationSchedule, phase string, baseline []byte) error`
pub(crate) fn bind_modern_hd_compound_frames(
    frames: &mut [NativeCompoundPresentedFrame],
    base: &[u8],
    effect: Option<&figani::Animation>,
    schedule: &figani::NativeCompoundPresentationSchedule,
    phase: &str,
    baseline: &[u8],
) -> Result<()> {
    let Some(effect) = effect.filter(|effect| base.len() == 64000 && effect.frames.len() >= 2) else {
        return Err(game_err!("modern HD compound: native sources unavailable"));
    };
    let want = figani::build_native_compound_presentation_schedule(schedule.command_id, Some(effect))
        .map_err(|_| game_err!("modern HD compound: native schedule differs"))?;
    if want != *schedule {
        return Err(game_err!("modern HD compound: native schedule differs"));
    }
    let count = match phase {
        "slide" => schedule.effect_slide_frames,
        "main" => schedule.main_frame_count,
        "tail" => schedule.tail_frames,
        _ => return Err(game_err!("modern HD compound: unknown phase")),
    };
    if count == 0 || frames.len() as i64 != count {
        return Err(game_err!("modern HD compound: phase length differs"));
    }
    let palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(baseline)?);
    for (index, frame) in frames.iter_mut().enumerate() {
        let index = index as i64;
        frame.hd_phase = format!("effect-{phase}");
        let mut sources = ModernHDBattleSources { base: base.to_vec(), ..Default::default() };
        (frame.hd_resource, frame.hd_palette) = (schedule.effect_resource, palette.clone());
        let mut layer = |which: i64, dx: i64| {
            sources.layers.push(ModernHDBattleSource {
                archive: "FDOTHER.DAT".to_string(),
                resource: schedule.effect_resource,
                index: which,
                frame: effect.frames[which as usize].clone(),
                dx,
                fill: -1,
                ..Default::default()
            });
        };
        match phase {
            "slide" => layer(0, schedule.effect_slide_step_x * (count - 1 - index)),
            "main" => {
                if schedule.overlay_first_frame {
                    layer(0, 0);
                }
                layer(index + 1, 0);
            }
            _ => {
                layer(effect.frames.len() as i64 - 2 + index % 2, 0);
                let delta = 40 - index * 4;
                let dac = fdother::interpolate_native_compound_dac(baseline, 0, 0xff, delta, schedule.palette_rgb)?;
                frame.hd_palette = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&dac)?);
                frame.hd_mix = 1.0 - delta as f32 / 40.0;
                for (component, raw) in schedule.palette_rgb.into_iter().enumerate() {
                    let raw = i64::from(raw);
                    frame.hd_target[component] = ((raw << 2) | (raw >> 4)) as f32 / 255.0;
                }
            }
        }
        frame.hd_sources = Some(sources);
    }
    Ok(())
}

/// Go：`modern_hd_compound.go:174`，`func bindModernHDCompoundPrelude(frames []nativeCompoundPresentedFrame, prelude []battlepresent.NativeCommand24PreludeFrame, in battlepresent.NativeCommandPreludeInput, resource int) error`
pub(crate) fn bind_modern_hd_compound_prelude(
    frames: &mut [NativeCompoundPresentedFrame],
    prelude: &[battlepresent::NativeCommand24PreludeFrame],
    input: &battlepresent::NativeCommandPreludeInput<'_>,
    resource: i64,
) -> Result<()> {
    if frames.len() != 9
        || prelude.len() != frames.len()
        || input.base.len() != 64000
        || input.mode != 1
        || (input.raw_side != 0 && input.platform.is_none())
    {
        return Err(game_err!("modern HD compound: prelude contract differs"));
    }
    for (index, frame) in frames.iter_mut().enumerate() {
        let original = &prelude[index];
        if original.stage != 8 - index as i64 {
            return Err(game_err!("modern HD compound: prelude stage differs"));
        }
        let palette = color_palette_from_nrgba(&fdother::parse_vga_palette(&original.dac)?);
        let mut sources = ModernHDBattleSources { base: input.base.to_vec(), ..Default::default() };
        let mut actor = ModernHDBattleSource {
            frame: input.actor_idle.clone(),
            resource,
            fill: -1,
            dx: -original.stage * 10,
            ..Default::default()
        };
        if input.raw_side != 0 {
            let platform = input.platform.expect("上面檢查過");
            sources.layers.push(ModernHDBattleSource {
                resource: -1,
                fill: -1,
                dx: original.stage * 10,
                frame: figani::Frame {
                    x: 164,
                    y: 157,
                    width: platform.width,
                    height: platform.height,
                    pixels: platform.indexed.clone(),
                    mask: platform.mask.clone(),
                    ..Default::default()
                },
                ..Default::default()
            });
            actor.dx = original.stage * 10;
        }
        sources.layers.push(actor);
        frame.hd_sources = Some(sources);
        frame.hd_palette = palette;
        frame.hd_subtract = (original.stage * 6) as f32 / 63.0;
        frame.hd_phase = "prelude".to_string();
    }
    Ok(())
}

/// Go：`modern_hd_compound.go:206`，`func bindModernHDCompoundActor(frames []nativeCompoundPresentedFrame, presents []battlepresent.NativeCompoundActorPresent, base []byte, actor, target *figani.Animation, rawSide byte, actorResource, targetResource int, dac []byte) error`
#[allow(clippy::too_many_arguments)]
pub(crate) fn bind_modern_hd_compound_actor(
    frames: &mut [NativeCompoundPresentedFrame],
    presents: &[battlepresent::NativeCompoundActorPresent],
    base: &[u8],
    actor: Option<&figani::Animation>,
    target: Option<&figani::Animation>,
    raw_side: u8,
    actor_resource: i64,
    target_resource: i64,
    dac: &[u8],
) -> Result<()> {
    let (Some(actor), Some(target)) = (actor, target) else {
        return Err(game_err!("modern HD compound: actor contract differs"));
    };
    if base.len() != 64000 || frames.is_empty() || frames.len() != presents.len() {
        return Err(game_err!("modern HD compound: actor contract differs"));
    }
    let palette = color_palette_from_nrgba(&fdother::parse_vga_palette(dac)?);
    for (frame, present) in frames.iter_mut().zip(presents) {
        if present.actor_index < 0
            || present.actor_index >= actor.frames.len() as i64
            || present.target_index < 0
            || present.target_index >= target.frames.len() as i64
        {
            return Err(game_err!("modern HD compound: source index differs"));
        }
        let a = ModernHDBattleSource {
            frame: actor.frames[present.actor_index as usize].clone(),
            resource: actor_resource,
            index: present.actor_index,
            fill: -1,
            ..Default::default()
        };
        let b = ModernHDBattleSource {
            frame: target.frames[present.target_index as usize].clone(),
            resource: target_resource,
            index: present.target_index,
            fill: -1,
            ..Default::default()
        };
        let layers = if raw_side == 0 { vec![b, a] } else { vec![a, b] };
        frame.hd_sources = Some(ModernHDBattleSources { base: base.to_vec(), layers, ..Default::default() });
        (frame.hd_palette, frame.hd_phase) = (palette.clone(), "actor".to_string());
    }
    Ok(())
}

/// Go：`modern_hd_compound.go:233`，`func bindModernHDCompoundActorSlide(frames []nativeCompoundPresentedFrame, base []byte, actor figani.Frame, resource int, schedule figani.NativeCompoundPresentationSchedule, dac []byte) error`
pub(crate) fn bind_modern_hd_compound_actor_slide(
    frames: &mut [NativeCompoundPresentedFrame],
    base: &[u8],
    actor: &figani::Frame,
    resource: i64,
    schedule: &figani::NativeCompoundPresentationSchedule,
    dac: &[u8],
) -> Result<()> {
    if base.len() != 64000
        || frames.len() as i64 != schedule.actor_slide_frames
        || schedule.actor_slide_frames != 8
        || schedule.actor_slide_step_x != 20
    {
        return Err(game_err!("modern HD compound: actor slide contract differs"));
    }
    let palette = color_palette_from_nrgba(&fdother::parse_vga_palette(dac)?);
    for (index, frame) in frames.iter_mut().enumerate() {
        let layer = ModernHDBattleSource {
            frame: actor.clone(),
            resource,
            fill: -1,
            dx: 20 * index as i64,
            ..Default::default()
        };
        frame.hd_sources =
            Some(ModernHDBattleSources { base: base.to_vec(), layers: vec![layer], ..Default::default() });
        (frame.hd_palette, frame.hd_phase) = (palette.clone(), "actor-slide".to_string());
    }
    Ok(())
}

impl Game {
    /// Go：`modern_hd_compound.go:156`，`func (g *Game) drawModernHDCompoundFrame(screen *ebiten.Image, frame *nativeCompoundPresentedFrame) (bool, error)`
    ///
    /// `screen` 為 `None` 是沒有畫面的呈現回報（章重播）：只有真的要畫 HD 時才用丟棄的畫布，原版模式什麼都不做。
    pub(crate) fn draw_modern_hd_compound_frame(
        &mut self,
        screen: Option<&mut Picture>,
        frame: &mut NativeCompoundPresentedFrame,
    ) -> Result<bool> {
        if frame.hd_map.is_some() {
            return self.draw_modern_hd_compound_map_frame(screen, frame);
        }
        if frame.hd_sources.is_none() || !self.hd_presentation_enabled() {
            return Ok(false);
        }
        let interface = self.modern_hd_interface_enabled();
        let wanted = {
            let sources = frame.hd_sources.as_ref().expect("上面檢查過");
            let set = self.modern_story_portraits.as_ref();
            sources.base_scenery.iter().chain(sources.layers.iter()).any(|layer| {
                if layer.panel_text.is_some() && interface {
                    return true;
                }
                let Some(set) = set.filter(|_| layer.resource >= 0) else {
                    return false;
                };
                match layer.archive.as_str() {
                    "BG.DAT" | "TAI.DAT" => set.battle_surface(&layer.archive, layer.resource).is_some(),
                    "FDOTHER.DAT" => set.battle_effect(layer.resource).is_some(),
                    _ => set.battle_animation(layer.resource).is_some(),
                }
            })
        };
        if !wanted {
            return Ok(false);
        }
        let mut scratch = None;
        let screen = match screen {
            Some(screen) => screen,
            None => scratch.insert(Picture::new_image(LOGICAL_W, LOGICAL_H)),
        };
        let (palette, subtract) = (frame.hd_palette.clone(), frame.hd_subtract);
        let mut plan =
            self.modern_hd_battle_plan(frame.hd_sources.as_mut().expect("上面檢查過"), &palette, subtract)?;
        (plan.hd_mix, plan.hd_target) = (frame.hd_mix, frame.hd_target);
        self.publish_modern_hd_battle_plan(screen, plan)?;
        Ok(true)
    }

    /// Go 各 `if hd := j.modernFrame(); hd != nil { drawModernHDCompoundFrame ... }` 的共同部分：把目前畫格暫時從工作裡取出
    /// （Go 是指標，Rust 的畫格由工作持有，畫的時候要同時借用 `self`），畫完放回。工作要留在 `self` 裡，擁有者與鏡頭才不會被
    /// 當成換了演出。
    ///
    /// 回傳 `Ok(true)` 表示已畫成 HD，`Ok(false)` 表示沒有 HD 畫格或畫格不要 HD（呼叫端接著畫原生畫格）。
    pub(crate) fn draw_modern_hd_job_frame<J: ModernHDFrameJob>(
        &mut self,
        screen: Option<&mut Picture>,
        job: fn(&mut Game) -> Option<&mut J>,
    ) -> Result<bool> {
        let Some(job_ref) = job(self) else {
            return Ok(false);
        };
        let Some((group, index)) = job_ref.modern_frame_slot() else {
            return Ok(false);
        };
        let Some(slot) =
            job_ref.hd_bank_mut().and_then(|bank| bank.group_mut(group)).and_then(|frames| frames.get_mut(index))
        else {
            return Ok(false);
        };
        let mut frame = std::mem::take(slot);
        let result = self.draw_modern_hd_compound_frame(screen, &mut frame);
        if let Some(slot) = job(self)
            .and_then(|job| job.hd_bank_mut())
            .and_then(|bank| bank.group_mut(group))
            .and_then(|frames| frames.get_mut(index))
        {
            *slot = frame;
        }
        result
    }
}

/// 各指令 `present_native_commandN` 開頭的 HD 嘗試（Go 的 `if hd := j.modernFrame(); hd != nil { drawModernHDCompoundFrame ... }`）。
/// 工作沒有 HD 畫格庫時什麼都不做；畫成 HD 就標記已呈現並返回，失敗則取消演出並返回，其餘落到原生畫格。
macro_rules! draw_modern_hd_frame_or_continue {
    ($game:ident, $screen:ident, $job:ident, $fail:ident) => {
        if $game.$job.as_ref().is_some_and(|job| job.hd.is_some()) {
            match $game.draw_modern_hd_job_frame($screen.as_deref_mut(), |g| g.$job.as_mut()) {
                Err(err) => {
                    $game.$fail(&err);
                    return;
                }
                Ok(true) => {
                    $game.$job.as_mut().expect("上面檢查過").drawn = true;
                    return;
                }
                Ok(false) => {}
            }
        }
    };
}
pub(crate) use draw_modern_hd_frame_or_continue;

/// Go 各 `startNativeCommand3xPresentation` 開頭的 `g.modernStoryPortraits.stageBattleHDBanks(figures, effects)`：沒有主題時
/// （Go 的接收者是 nil）什麼都不做；其餘先檢查並暫存，最後 `publish` 才釋放未被要求的資源。
pub(crate) fn stage_modern_battle_hd_banks(
    set: Option<&ModernStoryPortraitSet>,
    figures: &[i64],
    effects: &[i64],
) -> Result<Option<ModernBattleHDStaged>> {
    set.map(|set| set.stage_battle_hd_banks(figures, effects)).transpose()
}

/// 指令 32 到 35 的 `drawNativeCommand3xPresentation`：先確認目前畫格有原生畫面（Go：沒有就回 false），再試 HD 畫格。
macro_rules! draw_modern_hd_compound_or_continue {
    ($game:ident, $screen:ident, $job:ident, $fail:ident) => {
        let Some(index) = $game.$job.as_ref().and_then(|job| {
            usize::try_from(job.frame).ok().filter(|&index| job.frames.get(index).is_some_and(|f| f.image.is_some()))
        }) else {
            return false;
        };
        let mut frame = std::mem::take(&mut $game.$job.as_mut().expect("上面檢查過").frames[index]);
        let result = $game.draw_modern_hd_compound_frame($screen.as_deref_mut(), &mut frame);
        $game.$job.as_mut().expect("演出不會在繪製中被取消").frames[index] = frame;
        match result {
            Err(err) => {
                $game.$fail(&err);
                return true;
            }
            Ok(true) => {
                $game.$job.as_mut().expect("演出不會在繪製中被取消").drawn = true;
                return true;
            }
            Ok(false) => {}
        }
    };
}
pub(crate) use draw_modern_hd_compound_or_continue;
