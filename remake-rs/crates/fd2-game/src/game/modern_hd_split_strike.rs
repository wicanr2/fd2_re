//! Go 來源：`remake/cmd/fd2/modern_hd_split_strike.go`（333 行）。
//!
//! 指令 24、29、30（分割打擊）的 HD 畫格庫與暫存；#333 第二片移植，見 `PORTING.md`。

use super::*;

/// Go：`modern_hd_split_strike.go:140`，`type modernHDSplitStrikeTarget`
#[derive(Debug, Clone)]
pub(crate) struct ModernHDSplitStrikeTarget {
    pub(crate) before: Vec<u8>,
    pub(crate) after: Vec<u8>,
    pub(crate) idle: figani::Animation,
    pub(crate) idle_id: i64,
    pub(crate) transitions: Vec<NativeCompoundPresentedFrame>,
    pub(crate) scenery: Vec<ModernHDBattleSource>,
}

/// 消費既有24／29 owner的索引及乾淨base，不寫入排程或交易。
///
/// Go：`modern_hd_split_strike.go:107`，`type modernHDSplitStrike`。`sourceOverride` 只有測試用，不移植。
#[derive(Debug, Clone)]
pub(crate) struct ModernHDSplitStrike {
    pub(crate) panel_text: Option<Vec<ModernBattlePanelText>>,
    pub(crate) prelude: Vec<NativeCompoundPresentedFrame>,
    pub(crate) effect: figani::Animation,
    pub(crate) effect_id: i64,
    pub(crate) actor_before: Vec<u8>,
    pub(crate) actor_after: Vec<u8>,
    pub(crate) actor_impact: i64,
    pub(crate) target_start: i64,
    pub(crate) impact: i64,
    pub(crate) palette: ColorPalette,
    pub(crate) targets: Vec<ModernHDSplitStrikeTarget>,
    pub(crate) actor_scenery: Vec<ModernHDBattleSource>,
}

/// Go：`modern_hd_split_strike.go:149`，`func bindModernHDSplitStrike(prelude battlepresent.NativeCommandPreludeInput, presents []battlepresent.NativeCommand24PreludeFrame, actorIdleID int, effect *figani.Animation, effectID, actorImpact, targetStart, impact int, before, after []byte, palette color.Palette, scenery ...modernHDBattleSource) (*modernHDSplitStrike, error)`
#[allow(clippy::too_many_arguments)]
pub(crate) fn bind_modern_hd_split_strike(
    prelude: &battlepresent::NativeCommandPreludeInput<'_>,
    presents: &[battlepresent::NativeCommand24PreludeFrame],
    actor_idle_id: i64,
    effect: Option<&figani::Animation>,
    effect_id: i64,
    actor_impact: i64,
    target_start: i64,
    impact: i64,
    before: &[u8],
    after: &[u8],
    palette: &ColorPalette,
    scenery: &[ModernHDBattleSource],
) -> Result<ModernHDSplitStrike> {
    let unavailable = || game_err!("modern HD split strike: native inputs unavailable");
    let effect = effect
        .filter(|effect| {
            actor_impact >= 0
                && actor_impact < target_start
                && target_start > 0
                && target_start < effect.frames.len() as i64
                && impact >= target_start
                && impact < effect.frames.len() as i64
        })
        .ok_or_else(unavailable)?;
    if before.len() != 64000 || after.len() != 64000 || palette.len() != 256 || actor_idle_id < 0 || effect_id < 0 {
        return Err(unavailable());
    }
    let mut hd = ModernHDSplitStrike {
        panel_text: None,
        prelude: vec![NativeCompoundPresentedFrame::default(); presents.len()],
        effect: effect.clone(),
        effect_id,
        actor_before: before.to_vec(),
        actor_after: after.to_vec(),
        actor_impact,
        target_start,
        impact,
        palette: palette.clone(),
        targets: Vec::new(),
        actor_scenery: scenery.to_vec(),
    };
    bind_modern_hd_compound_prelude(&mut hd.prelude, presents, prelude, actor_idle_id)?;
    for base in [&mut hd.actor_before, &mut hd.actor_after] {
        let mut source = ModernHDBattleSources { base: std::mem::take(base), ..Default::default() };
        bind_modern_physical_base_scenery(Some(&mut source), &mut scenery.to_vec())?;
        *base = source.base;
    }
    for frame in &mut hd.prelude {
        let source = frame.hd_sources.as_mut().expect("bindModernHDCompoundPrelude 設好來源");
        for layer in scenery {
            if layer.archive == "BG.DAT" {
                source.base_scenery.push(layer.clone());
            }
            if layer.archive == "TAI.DAT" && prelude.raw_side != 0 {
                // bindModernHDCompoundPrelude 明示先放 platform，再放 actor。
                if source.layers.len() != 2 || source.layers[0].resource != -1 {
                    return Err(game_err!("modern HD split strike: prelude platform differs"));
                }
                let mut layer = layer.clone();
                layer.dx = source.layers[0].dx;
                source.layers[0] = layer;
            }
        }
    }
    Ok(hd)
}

impl ModernHDSplitStrike {
    /// Go：`modern_hd_split_strike.go:234`，`func (h *modernHDSplitStrike) sourceFrames() []nativeCompoundPresentedFrame`
    ///
    /// 這個分割打擊用到的畫格清單（前奏、施放者起始、每個目標的轉場與起始畫格），給換主題時預備戰鬥庫用
    /// （`prepare_modern_hd_command_banks`）。Go 對每一格套 `withPanelSources`，只改面板文字綁定，不影響庫的預備，不移植。
    pub(crate) fn source_frames(&self) -> Vec<NativeCompoundPresentedFrame> {
        let mut frames = self.prelude.clone();
        let mut frame = modern_hd_command_frame(
            &self.actor_before,
            vec![modern_hd_command_figure(&self.effect, self.effect_id, 0)],
            &self.palette,
            "actor",
        );
        if let Some(sources) = frame.hd_sources.as_mut() {
            sources.base_scenery = self.actor_scenery.clone();
        }
        frames.push(frame);
        for target in &self.targets {
            frames.extend(target.transitions.iter().cloned());
            let mut frame = modern_hd_command_frame(
                &target.before,
                vec![modern_hd_command_figure(&target.idle, target.idle_id, 0)],
                &self.palette,
                "target",
            );
            if let Some(sources) = frame.hd_sources.as_mut() {
                sources.base_scenery = target.scenery.clone();
            }
            frames.push(frame);
        }
        frames
    }

    /// Go：`modern_hd_split_strike.go:120`，`func (h *modernHDSplitStrike) bindPanelText(panels *[]*modernBattlePanelText)`
    ///
    /// Go 持有指向收集器的指標；Rust 收的是演出建立完成時的複本（之後不再增加）。
    pub(crate) fn bind_panel_text(&mut self, panels: &[ModernBattlePanelText]) {
        self.panel_text = Some(panels.to_vec());
        let panels = panels.to_vec();
        for frame in &mut self.prelude {
            bind_modern_battle_panel_text(&panels, frame.hd_sources.as_mut());
        }
    }

    /// Go：`modern_hd_split_strike.go:127`，`func (h *modernHDSplitStrike) withPanelSources(sources *modernHDBattleSources) *modernHDBattleSources`
    pub(crate) fn with_panel_sources(&self, mut sources: ModernHDBattleSources) -> ModernHDBattleSources {
        if let Some(panels) = &self.panel_text {
            bind_modern_battle_panel_text(panels, Some(&mut sources));
        }
        sources
    }

    fn with_panel_frame(&self, mut frame: NativeCompoundPresentedFrame) -> NativeCompoundPresentedFrame {
        if let (Some(panels), Some(sources)) = (&self.panel_text, frame.hd_sources.as_mut()) {
            bind_modern_battle_panel_text(panels, Some(sources));
        }
        frame
    }

    /// Go：`modern_hd_split_strike.go:191`，`func (h *modernHDSplitStrike) actorEndSources() *modernHDBattleSources`
    pub(crate) fn actor_end_sources(&self) -> ModernHDBattleSources {
        self.with_panel_sources(ModernHDBattleSources {
            base: self.actor_after.clone(),
            base_scenery: self.actor_scenery.clone(),
            layers: vec![modern_hd_command_figure(&self.effect, self.effect_id, self.target_start - 1)],
            ..Default::default()
        })
    }

    /// Go：`modern_hd_split_strike.go:196`，`func (h *modernHDSplitStrike) addTarget(before, after []byte, idle *figani.Animation, idleID int, source *modernHDBattleSources, presents []battlepresent.NativeCommand24BackgroundPresent, bg [3]fdother.Frame, scenery ...modernHDBattleSource) error`
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn add_target(
        &mut self,
        before: &[u8],
        after: &[u8],
        idle: &figani::Animation,
        idle_id: i64,
        source: &ModernHDBattleSources,
        presents: &[battlepresent::NativeCommand24BackgroundPresent],
        bg: &[fdother::Frame; 3],
        scenery: &[ModernHDBattleSource],
    ) -> Result<()> {
        if before.len() != 64000 || after.len() != 64000 || idle.frames.is_empty() || idle_id < 0 {
            return Err(game_err!("modern HD split strike: target unavailable"));
        }
        let mut clean_before = ModernHDBattleSources { base: before.to_vec(), ..Default::default() };
        let mut clean_after = ModernHDBattleSources { base: after.to_vec(), ..Default::default() };
        bind_modern_physical_base_scenery(Some(&mut clean_before), &mut scenery.to_vec())?;
        bind_modern_physical_base_scenery(Some(&mut clean_after), &mut scenery.to_vec())?;
        let clean_before = self.with_panel_sources(clean_before);
        let sources =
            modern_hd_battle_scroll_scenery_sources(presents, source, &clean_before, &idle.frames[0], idle_id, bg)?;
        let mut target = ModernHDSplitStrikeTarget {
            before: clean_before.base.clone(),
            after: clean_after.base,
            idle: idle.clone(),
            idle_id,
            transitions: Vec::new(),
            scenery: scenery.to_vec(),
        };
        for (value, present) in sources.into_iter().zip(presents) {
            let phase = if present.incoming {
                format!("transition-in-{}", self.targets.len())
            } else {
                format!("transition-out-{}", self.targets.len())
            };
            target.transitions.push(modern_hd_command_frame(&value.base, value.layers, &self.palette, &phase));
        }
        self.targets.push(target);
        Ok(())
    }

    /// Go：`modern_hd_split_strike.go:226`，`func (h *modernHDSplitStrike) targetEndSources(targetIndex, idleFrame int) *modernHDBattleSources`
    pub(crate) fn target_end_sources(&self, target_index: usize, idle_frame: i64) -> ModernHDBattleSources {
        let t = &self.targets[target_index];
        self.with_panel_sources(ModernHDBattleSources {
            base: t.after.clone(),
            base_scenery: t.scenery.clone(),
            layers: vec![
                modern_hd_command_figure(&t.idle, t.idle_id, idle_frame),
                modern_hd_command_figure(&self.effect, self.effect_id, self.effect.frames.len() as i64 - 1),
            ],
            ..Default::default()
        })
    }

    /// Go：`modern_hd_split_strike.go:257`，`func (h *modernHDSplitStrike) frame(prelude, transition, target, effect, idle int, damaged bool, shake int) *nativeCompoundPresentedFrame`
    ///
    /// Go 回傳指向庫內畫格的指標；Rust 回傳複本（面板文字已綁）。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn frame(
        &self,
        prelude: i64,
        transition: i64,
        target: i64,
        effect: i64,
        idle: i64,
        damaged: bool,
        shake: i64,
    ) -> Option<NativeCompoundPresentedFrame> {
        if target < 0 || target >= self.targets.len() as i64 || effect < 0 || effect >= self.effect.frames.len() as i64
        {
            return None;
        }
        if prelude >= 0 && prelude < self.prelude.len() as i64 {
            return Some(self.with_panel_frame(self.prelude[prelude as usize].clone()));
        }
        let t = &self.targets[target as usize];
        if transition >= 0 {
            let frame = t.transitions.get(transition as usize)?;
            return Some(self.with_panel_frame(frame.clone()));
        }
        let (mut base, mut phase) = (&self.actor_before, "actor".to_string());
        let mut scenery = &self.actor_scenery;
        let mut layers = Vec::new();
        if effect < self.target_start {
            if effect >= self.actor_impact {
                base = &self.actor_after;
            }
        } else {
            if idle < 0 || idle >= t.idle.frames.len() as i64 {
                return None;
            }
            (base, phase) = (&t.before, format!("target-{target}"));
            scenery = &t.scenery;
            if damaged || effect >= self.impact {
                base = &t.after;
            }
            let mut layer = modern_hd_command_figure(&t.idle, t.idle_id, idle);
            layer.dx = -shake;
            layers.push(layer);
        }
        layers.push(modern_hd_command_figure(&self.effect, self.effect_id, effect));
        let mut frame = modern_hd_command_frame(base, layers, &self.palette, &phase);
        frame.hd_sources.as_mut().expect("modernHDCommandFrame 設好來源").base_scenery = scenery.clone();
        Some(self.with_panel_frame(frame))
    }
}

impl Game {
    /// 在原生 plan 消耗亂數之前檢查 HD，但所有庫維持未發布。
    ///
    /// Go：`modern_hd_split_strike.go:14`，`func (g *Game) stageModernHDSplitStrikeBanks(actor, confirmed *battle.Unit, command int) (func(), error)`
    pub(crate) fn stage_modern_hd_split_strike_banks(
        &self,
        actor: UnitIdx,
        confirmed: UnitIdx,
        command: i64,
    ) -> Result<Option<ModernBattleHDStaged>> {
        if self.modern_story_portraits.is_none() {
            return Ok(None);
        }
        let unavailable = || game_err!("modern HD split strike: command source unavailable");
        let st = self.st.as_ref().ok_or_else(unavailable)?;
        if actor >= st.units.len()
            || st.native_command_book.len() != 36
            || !(0..36).contains(&command)
            || st.native_command_book[command as usize].id != command
        {
            return Err(unavailable());
        }
        let flags = st.native_command_base_flags()?;
        let r = st.native_command_book[command as usize];
        let targets = battle::native_command_effect_targets(
            st.w,
            st.h,
            Some(actor),
            Some(confirmed),
            r.selection_mode,
            r.effect_mode,
            r.target_code,
            &flags,
            &st.units,
        )?;
        self.stage_modern_hd_split_strike_target_banks(actor, &targets)
    }

    /// ID30 supplies its actual four-cell list instead of EffectMode0's cursor unit.
    ///
    /// Go：`modern_hd_split_strike.go:36`，`func (g *Game) stageModernHDSplitStrikeTargetBanks(actor *battle.Unit, targets []*battle.Unit) (func(), error)`
    pub(crate) fn stage_modern_hd_split_strike_target_banks(
        &self,
        actor: UnitIdx,
        targets: &[UnitIdx],
    ) -> Result<Option<ModernBattleHDStaged>> {
        let Some(set) = self.modern_story_portraits.as_ref() else {
            return Ok(None);
        };
        let st = self.st.as_ref().ok_or_else(|| game_err!("modern HD split strike: target source unavailable"))?;
        let actor_unit =
            st.units.get(actor).ok_or_else(|| game_err!("modern HD split strike: target source unavailable"))?;
        let mut resources = vec![actor_unit.battle_fig * 3, actor_unit.battle_fig * 3 + 2];
        for &target in targets {
            let Some(unit) = st.units.get(target).filter(|unit| unit.has_battle_fig) else {
                return Err(game_err!("modern HD split strike: target source unavailable"));
            };
            resources.push(unit.battle_fig * 3);
        }
        let surfaces = separated_asset_path("surfaces");
        for &unit_index in std::iter::once(&actor).chain(targets) {
            let unit = &st.units[unit_index];
            let selector = native_command24_bg_selector(self.m.as_ref(), unit)?;
            let background = fdother::load_separated_single_frame(&surfaces, "BG.DAT", selector)?;
            let platform = if unit_index == actor && actor_unit.native_record_byte6 != 0 {
                Some(fdother::load_separated_single_frame(&surfaces, "TAI.DAT", selector)?)
            } else {
                None
            };
            for source in modern_split_strike_scenery(&background, selector, platform.as_ref())? {
                set.battle_surface_hd(&source)?;
            }
        }
        for source in modern_battle_transition_sources()? {
            set.battle_surface_hd(&source)?;
        }
        Ok(Some(set.stage_battle_hd_banks(&resources, &[])?))
    }
}

/// 衍生打擊的 BG.DAT 背景（與施放者 TAI 平台）HD 來源。原版路徑也先跑它：背景或平台的幾何不合時整個指令拒絕，
/// 和 Go 一樣在消耗亂數之前失敗。
///
/// Go：`modern_hd_split_strike.go:86`，`func modernSplitStrikeScenery(background fdother.Frame, selector int, platform *fdother.Frame) ([]modernHDBattleSource, error)`
pub(crate) fn modern_split_strike_scenery(
    background: &fdother::Frame,
    selector: i64,
    platform: Option<&fdother::Frame>,
) -> Result<Vec<ModernHDBattleSource>> {
    if !modern_battle_backdrop_geometry(background) {
        return Ok(Vec::new());
    }
    let mut frame = modern_hd_battle_surface_frame(background)?;
    (frame.x, frame.y) = (0, 50);
    let mut sources = vec![ModernHDBattleSource {
        archive: String::from("BG.DAT"),
        resource: selector,
        frame,
        fill: -1,
        ..Default::default()
    }];
    if let Some(platform) = platform {
        sources.push(modern_battle_platform_source(platform, selector)?);
    }
    Ok(sources)
}

impl NativeCommand24PresentationJob {
    /// Go：`modern_hd_split_strike.go:297`，`func (j *nativeCommand24PresentationJob) modernFrame() *nativeCompoundPresentedFrame`
    pub(crate) fn modern_frame(&self) -> Option<NativeCompoundPresentedFrame> {
        let hd = self.hd.as_ref()?;
        let offsets = &self.schedule.shake_offsets;
        let mut shake = 0;
        if self.frame == self.schedule.target_impact_frame && !self.damage_published {
            shake = offsets[5];
        } else if self.damage_published && self.shake_counter >= 0 && (self.shake_counter as usize) < offsets.len() {
            shake = offsets[self.shake_counter as usize];
        }
        hd.frame(
            self.prelude_frame,
            self.transition_frame,
            0,
            self.frame,
            self.target_frame,
            self.damage_published,
            shake,
        )
    }
}

impl NativeCommand29PresentationJob {
    /// Go：`modern_hd_split_strike.go:310`，`func (j *nativeCommand29PresentationJob) modernFrame() *nativeCompoundPresentedFrame`
    ///
    /// 指令 28 的序列由 `present_native_command28` 先處理（Go 的 `drawNativeCommand29Presentation` 同樣先轉給它），這裡只處理分割打擊。
    pub(crate) fn modern_frame(&self) -> Option<NativeCompoundPresentedFrame> {
        let hd = self.hd.as_ref()?;
        let t = usize::try_from(self.target_index).ok().and_then(|index| self.targets.get(index))?;
        let offsets = &self.schedule.shake_offsets;
        let mut shake = 0;
        if self.frame == self.schedule.target_impact_frame && !t.damage_published {
            shake = offsets[5];
        } else if t.damage_published && self.shake_counter >= 0 && (self.shake_counter as usize) < offsets.len() {
            shake = offsets[self.shake_counter as usize];
        }
        let mut frame = hd.frame(
            self.prelude_frame,
            self.transition_frame,
            self.target_index,
            self.frame,
            self.idle_frame,
            t.damage_published,
            shake,
        )?;
        if let Some(tick) = modern_hd_flame_ember_tick(self)
            && let Some(sources) = frame.hd_sources.as_mut()
        {
            sources.flame_embers = Some(ModernHDFlameEmberState { tick });
        }
        Some(frame)
    }
}
