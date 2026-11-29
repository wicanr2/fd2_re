//! Go 來源：`remake/cmd/fd2/modern_hd_sky_key.go`（218 行）。
//!
//! #334 B 片：第 20 章天空之鑰（0x24336）的 HD 幀。移植 `modernSkyKeyWorld`（`digest`）、`freezeModernSkyKeyWorld`、
//! `prepareModernHDSkyKey`（捲動、FDOTHER #34 首段與尾段、ANI #0、白閃與還原各階段）與 `modernSkyKeyPair`、`preflightModernSkyKey`、
//! `skyKeyPaletteMatches`（`modern_hd_sky_key_assets.go`）。
//!
//! 偏離 Go 的地方（Rust 的 `NativeFrameInput` 借用素材與戰場狀態，不能存進工作，見 `modern_hd_compound_map_source.rs`）：
//! - 凍結的世界存凍結輸入（[`FrozenCompoundMapInput`]，取最近一次穩定合成記下的）、`work`、`vga` 與簽章；要準備幀時以目前的素材庫借出
//!   輸入，簽章核對（Go 同：凍結來源改變就失敗）。
//! - 世界與 Go 一樣在每個捲動步與首段無條件凍結（原版模式也凍結，結果只給 HD 讀；失敗是潛伏的錯誤 `hd_input_err`，
//!   只有主題與圖庫都在時才回報）。演出途中打開 F2 或換主題時用目前這一段凍結的世界重做（解除 `sky-key-world-frozen-with-theme`）。
//! - 換主題或換介面時重新準備目前這一格的 HD 幀（Go `stageModernHDSkyKey`，[`Game::stage_modern_hd_sky_key`]，`recheck = true`
//!   重新核對圖庫的檔案與每一張原生畫格），解除 `sky-key-no-restage`。

use sha2::{Digest as _, Sha256};

use super::modern_hd_terrain::TerrainColourContext;
use super::*;

/// The world is frozen at the same native compose that supplies FDOTHER's base.
/// HD drawing consumes this snapshot without another clock or selector step.
///
/// Go：`modern_hd_sky_key.go:16`
///
/// 以凍結輸入取代 Go 的整份輸入（見模組說明）。
#[derive(Debug, Clone)]
pub(crate) struct ModernSkyKeyWorld {
    pub(crate) input: Arc<FrozenCompoundMapInput>,
    pub(crate) work: Vec<u8>,
    pub(crate) vga: Vec<u8>,
    pub(crate) map_index: i64,
    pub(crate) signature: [u8; 32],
}

impl ModernSkyKeyWorld {
    /// 凍結來源的摘要：輸入身分（地形格、控制位元組、LUT、單位與選擇器鍵、地圖寬、鏡頭、動畫週期、視差）、HUD 輸入、範圍模式、
    /// 游標、輔助相位、地圖編號、`work` 與 `vga`。
    ///
    /// Go：`modern_hd_sky_key.go:24`，`func (s *modernSkyKeyWorld) digest() ([32]byte, error)`
    pub(crate) fn digest(&self, g: &Game) -> Result<[u8; 32]> {
        let assets = g
            .native_map_assets
            .as_ref()
            .ok_or_else(|| game_err!("modern sky key: immutable world producer changed"))?;
        // 輸入身分、HUD 輸入、範圍模式、游標與輔助相位都在凍結輸入的摘要裡。
        let mut digest = Sha256::new();
        digest.update(self.input.digest(assets)?);
        digest.update(self.map_index.to_le_bytes());
        digest.update(&self.work);
        digest.update(&self.vga);
        Ok(digest.finalize().into())
    }
}

/// Go：`modern_hd_sky_key_assets.go` 的 `skyKeyPaletteMatches`。
fn sky_key_palette_matches(dac: &[u8], want: &[ColorRgba]) -> bool {
    fdother::vga_palette_from_dac(dac).is_ok_and(|palette| color_palette_from_nrgba(&palette) == want)
}

impl Game {
    /// 凍結目前的穩定世界（最近一次穩定合成的凍結輸入與 `work`／`vga`）。
    ///
    /// Go：`modern_hd_sky_key.go:48`，`func freezeModernSkyKeyWorld(g *Game) (*modernSkyKeyWorld, error)`
    ///
    /// `freezeModernHDCommandGeometry` 的檢查（輸入帶選取覆蓋層就失敗）：凍結輸入把覆蓋層換成固定寫入，有固定寫入就是帶覆蓋層。
    pub(crate) fn freeze_modern_sky_key_world(&self) -> Result<ModernSkyKeyWorld> {
        let (Some(input), Some(assets)) = (self.steady_input(), self.native_map_assets.as_ref()) else {
            return Err(game_err!("modern sky key: steady producer absent"));
        };
        let input = input?;
        if input.selection_writes().is_some() {
            return Err(game_err!("modern HD command10-12: unexpected sampled selection closure"));
        }
        let mut world = ModernSkyKeyWorld {
            input,
            work: self.native_map_work.clone(),
            vga: self.native_map_vga.clone(),
            map_index: assets.map_index,
            signature: [0; 32],
        };
        world.signature = world.digest(self)?;
        Ok(world)
    }

    /// 天空之鑰兩個圖庫（FDOTHER #34 與 ANI #0）都在、HD 地圖人物完整，而且延後檢查沒有退回原版：回 `true`。沒有主題或沒有這組
    /// 圖庫回 `false`；只有一個圖庫或沒有完整的 HD 地圖人物是錯誤。
    ///
    /// Go：`modern_hd_sky_key_assets.go:439`，`func (g *Game) modernSkyKeyPair(set *modernStoryPortraitSet) (*modernSkyKeyHDBank, *modernSkyKeyHDBank, error)`
    ///
    /// 圖庫在 `Game::modern_opening` 的 `sky_key`（與開場共用 ANI #0，見 `modern_opening.rs`），不在主題集合。
    pub(crate) fn modern_sky_key_active(&self) -> Result<bool> {
        let Some(set) = self.modern_story_portraits.as_ref() else { return Ok(false) };
        let Some(sky_key) = self.modern_opening.as_ref().map(|opening| &opening.sky_key) else { return Ok(false) };
        let (fd34, ani0) = match (&sky_key.fd34, &sky_key.ani0) {
            (None, None) => return Ok(false),
            (Some(fd34), Some(ani0)) if set.map_sprites_hd.len() == 125 => (fd34, ani0),
            _ => return Err(game_err!("modern sky key: incomplete animation or HD world")),
        };
        // 延後檢查已退回原版：整段演出改用原版畫格。
        Ok(!(fd34.is_rejected() || ani0.is_rejected()))
    }

    /// 第二十章使用的原版畫格、遮罩與色盤再次核對。回傳 false 時改走原版演出。
    ///
    /// Go：`modern_hd_sky_key_assets.go:452`，`func (g *Game) preflightModernSkyKey(set *modernStoryPortraitSet, frames []fdother.Frame, clip *afm.Clip) error`
    pub(crate) fn preflight_modern_sky_key(&self, frames: &[fdother::Frame], clip: &afm::Clip) -> Result<bool> {
        if !self.modern_sky_key_active()? {
            return Ok(false);
        }
        self.modern_opening.as_ref().expect("modern_sky_key_active 檢查過").sky_key.preflight(frames, clip)
    }

    /// 準備天空之鑰目前這一步的 HD 幀。回 `None`：沒有主題、沒有這組圖庫、延後檢查退回原版，或這一段沒有凍結的世界（見模組說明），
    /// 該步畫原生幀。
    ///
    /// Go：`modern_hd_sky_key.go:62`，`func (g *Game) prepareModernHDSkyKey(j *nativeCh20SkyKeyJob, set *modernStoryPortraitSet, recheck bool) (*modernHDMapFrame, error)`
    ///
    /// 簽名改寫：`&mut self`（按需解碼的圖庫要寫快取）；`recheck` 只有換主題的 `stageModernHDSkyKey` 用 `true`。
    pub(crate) fn prepare_modern_hd_sky_key(
        &mut self,
        j: &NativeCh20SkyKeyJob,
        recheck: bool,
    ) -> Result<Option<ModernHDMapFrame>> {
        if !self.modern_sky_key_active()? {
            return Ok(None);
        }
        if let Some(err) = &j.hd_input_err {
            return Err(err.clone());
        }
        if recheck {
            self.modern_opening.as_ref().expect("modern_sky_key_active 檢查過").sky_key.recheck(
                &j.fd_frames,
                &j.ani_pixels,
                &j.ani_dac,
            )?;
        }
        if !sky_key_palette_matches(&j.dac, &j.palette) {
            return Err(game_err!("modern sky key: published DAC changed"));
        }
        let Some(world) = j.hd_world.as_ref() else { return Ok(None) };
        let map_index = self
            .native_map_assets
            .as_ref()
            .map(|assets| assets.map_index)
            .ok_or_else(|| game_err!("modern sky key: immutable world producer changed"))?;
        if world.map_index != map_index {
            return Err(game_err!("modern sky key: immutable world producer changed"));
        }
        if world.digest(self)? != world.signature {
            return Err(game_err!("modern sky key: frozen world changed"));
        }
        let palette = &j.palette;
        if matches!(j.phase, NATIVE_CH20_SKY_KEY_ANI | NATIVE_CH20_SKY_KEY_FLASH | NATIVE_CH20_SKY_KEY_RESTORE) {
            let index = if j.phase == NATIVE_CH20_SKY_KEY_ANI { j.frame } else { 95 };
            let index = usize::try_from(index)
                .ok()
                .filter(|&i| i < j.ani_pixels.len() && i < j.ani_dac.len())
                .ok_or_else(|| game_err!("modern sky key: ANI index changed"))?;
            let sky_key = &mut self.modern_opening.as_mut().expect("modern_sky_key_active 檢查過").sky_key;
            let ani = sky_key.ani0.as_mut().expect("modern_sky_key_active 檢查過");
            ani.validate_ani_frame(index, &j.ani_pixels[index], &j.ani_dac[index])?;
            if j.vga != j.ani_pixels[index] {
                return Err(game_err!("modern sky key: ANI framebuffer changed"));
            }
            // 這格延後檢查沒通過，圖庫已退回原版。
            let Some(mut picture) = ani.picture(index)? else { return Ok(None) };
            if !sky_key_palette_matches(&j.ani_dac[index], palette) {
                let base = color_palette_from_nrgba(&fdother::vga_palette_from_dac(&j.ani_dac[index])?);
                let ctx = TerrainColourContext::new(map_index as u8, &base, palette, &modern_hd_identity_lut())?;
                let colours = self
                    .modern_opening
                    .as_ref()
                    .and_then(|opening| opening.sky_key.ani0.as_ref())
                    .expect("modern_sky_key_active 檢查過")
                    .source_colours(index)?;
                picture = Arc::new(shade_modern_hd_image(&picture, colours, &ctx)?);
            }
            return Ok(Some(ModernHDMapFrame {
                background: Some(Arc::new(Picture::new_image(320, 200))),
                ui: Some(Arc::new(Picture::new_image(320, 200))),
                viewport: rect(0, 0, 1920, 1200),
                terrain: vec![ModernHDTerrainDraw {
                    rect: picture.bounds(),
                    image: picture,
                    frame: 0,
                    work_offset: 0,
                    scale_to_rect: false,
                }],
                overlays_above_ui: true,
                ..Default::default()
            }));
        }
        // 捲動與 FDOTHER #34 的首段、尾段：凍結的世界（以目前的色盤重新著色），尾段與首段再疊上地板補丁與 FDOTHER 畫格。
        if !matches!(
            j.phase,
            NATIVE_CH20_SKY_KEY_PAN | NATIVE_CH20_SKY_KEY_FIRST_FRAMES | NATIVE_CH20_SKY_KEY_TAIL_FRAMES
        ) {
            return Err(game_err!("modern sky key: phase changed"));
        }
        let fd = if j.phase == NATIVE_CH20_SKY_KEY_PAN {
            None
        } else {
            let frame = usize::try_from(j.frame)
                .ok()
                .filter(|&f| (1..=100).contains(&f) && j.fd_frames.len() == 101)
                .ok_or_else(|| game_err!("modern sky key: FDOTHER index changed"))?;
            let fd34 = self
                .modern_opening
                .as_ref()
                .and_then(|opening| opening.sky_key.fd34.as_ref())
                .expect("modern_sky_key_active 檢查過");
            fd34.validate_fd_frame(0, &j.fd_frames[0])?;
            fd34.validate_fd_frame(frame, &j.fd_frames[frame])?;
            let mut base = world.vga.clone();
            j.fd_frames[0].blit(&mut base, 320, -1)?;
            if base != j.base {
                return Err(game_err!("modern sky key: baseline framebuffer changed"));
            }
            j.fd_frames[frame].blit(&mut base, 320, -1)?;
            if base != j.vga {
                return Err(game_err!("modern sky key: FDOTHER framebuffer changed"));
            }
            let picture = self
                .modern_opening
                .as_mut()
                .and_then(|opening| opening.sky_key.fd34.as_mut())
                .expect("modern_sky_key_active 檢查過")
                .picture(frame)?;
            // 這格延後檢查沒通過，圖庫已退回原版。
            let Some(picture) = picture else { return Ok(None) };
            Some((frame, picture))
        };
        let set = self.modern_story_portraits.as_ref().expect("modern_sky_key_active 檢查過");
        let assets = self.native_map_assets.as_ref().expect("已核對");
        let mut frame = world.input.with_input(assets, |input| {
            let mut frame = self.prepare_modern_hd_command_steady(input, &world.work, &world.vga, palette, set)?;
            self.colour_modern_hd_stage_figures(&mut frame, input, palette, set)?;
            Ok(frame)
        })?;
        let Some((index, picture)) = fd else {
            if j.vga != world.vga {
                return Err(game_err!("modern sky key: pan framebuffer changed"));
            }
            return Ok(Some(frame));
        };
        // Frame zero is the original floor patch. Keep it separate from the new art.
        let d = &j.fd_frames[0];
        let patch = overwrite_layer(64000, palette, |dst| {
            j.fd_frames[0].blit(dst, 320, -1)?;
            Ok(())
        })?;
        let (width, height) = (d.width * 6, d.height * 6);
        let mut floor = Picture::new_image(width, height);
        let data = floor.pixels_mut();
        for y in 0..height {
            for x in 0..width {
                let pixel = patch[((d.y + y / 6) * 320 + d.x + x / 6) as usize];
                let at = ((y * width + x) * 4) as usize;
                data[at..at + 4].copy_from_slice(&pixel);
            }
        }
        frame.overlays.push(ModernHDMapOverlayDraw {
            entry: 0,
            rect: rect_add(floor.bounds(), Point { x: d.x * 6, y: d.y * 6 }),
            image: Some(Arc::new(floor)),
            scale_to_rect: false,
        });
        let ctx = TerrainColourContext::new(map_index as u8, &assets.palette, palette, &modern_hd_identity_lut())?;
        let colours = self
            .modern_opening
            .as_ref()
            .and_then(|opening| opening.sky_key.fd34.as_ref())
            .expect("modern_sky_key_active 檢查過")
            .source_colours(index)?;
        let picture = shade_modern_hd_image(&picture, colours, &ctx)?;
        let d = &j.fd_frames[index];
        frame.overlays.push(ModernHDMapOverlayDraw {
            entry: 0,
            rect: rect_add(picture.bounds(), Point { x: d.x * 6, y: d.y * 6 }),
            image: Some(Arc::new(picture)),
            scale_to_rect: false,
        });
        Ok(Some(frame))
    }
}

impl Game {
    /// 換主題或換介面時替進行中的天空之鑰重新準備目前這一步的 HD 幀（沒有主題或沒有這組圖庫時清空）。
    ///
    /// Go：`modern_hd_sky_key.go:214`，`func (g *Game) stageModernHDSkyKey(set *modernStoryPortraitSet) (func(), error)`
    ///
    /// 簽名改寫：`&mut self`（準備函式要寫圖庫的解碼快取）；工作暫時取出再放回。
    pub(crate) fn stage_modern_hd_sky_key(&mut self) -> Result<StagedAction> {
        let Some(job) = self.native_ch20_sky_key.take() else { return Ok(Box::new(|_| {})) };
        let frame = self.prepare_modern_hd_sky_key(&job, true);
        self.native_ch20_sky_key = Some(job);
        let frame = frame?;
        let token = self.modern_theme_token();
        Ok(Box::new(move |g: &mut Game| {
            if let Some(job) = g.native_ch20_sky_key.as_mut() {
                job.hd_frame = frame;
                job.hd_theme = token;
            }
        }))
    }
}
