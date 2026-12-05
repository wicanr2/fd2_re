//! Go 來源：`remake/cmd/fd2/modern_hd_movement_panel.go`（119 行）。
//!
//! 骨架：Go 檔的 5 個函式中產生 2 個（階段 0 清單），其餘標 `r8`，見 `PORTING.json`。
//! HD 檔：型別只保留第一章忠實模式執行到的欄位，其餘欄位與函式在 R6。

use super::*;

/// Go：`modern_hd_movement_panel.go:17`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernHDMovementPanel {
    pub(crate) actor: Option<UnitIdx>,
    pub(crate) plan: Option<battle::NativePlayerMovement>,
    pub(crate) source_image: Option<Arc<Picture>>,
    pub(crate) record: Vec<u8>,
    pub(crate) raw: Vec<u8>,
    pub(crate) palette: Vec<u8>,
    pub(crate) x: i64,
    pub(crate) locale: String,
    pub(crate) primary: Option<Font>,
    pub(crate) font: Option<Font>,
    pub(crate) primary_sf: Option<Arc<SfntFont>>,
    pub(crate) font_sf: Option<Arc<SfntFont>>,
    pub(crate) recipe: Option<ModernBattlePanelText>,
    pub(crate) seal: [u8; 32],
    /// Go `gpu`／`gpuIdentity`：畫好文字的 894×252 面板（共用把手，外殼依位址決定要不要重傳貼圖）。
    pub(crate) gpu: Option<Arc<Picture>>,
    /// Go `pictureKey`：目前 `gpu` 對應的點陣快取鍵（`panel-text/<SHA-256>`）。
    pub(crate) picture_key: String,
}

/// Go：`modern_hd_movement_panel.go:32`
///
/// HD 型別：只保留第一章忠實模式下執行到的函式用到的欄位（120「階段 1 骨架的對應規則」），其餘欄位在 R6 補上。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ModernHDMovementPanelDraw {
    /// Go `image`：HD 面板圖（`hd` 為真時才有）。
    pub(crate) image: Option<Arc<Picture>>,
    pub(crate) rect: Rectangle,
    pub(crate) hd: bool,
    pub(crate) art_hd: bool,
    pub(crate) key: String,
}

/// Go：`modern_hd_movement_panel.go:39`，`func movementPanelSourceSeal(h *modernHDMovementPanel) [32]byte`
///
/// Go 以 `json.Marshal` 序列化一個異質陣列後取 SHA-256；Rust 以 serde_json 寫出同形狀的陣列（`[]byte` 用
/// base64、`[2]byte` 是數字陣列、`NativeBattlePanelValues` 是沒有 JSON 標籤的欄位名）。這個值只和自己比對。
pub(crate) fn movement_panel_source_seal(h: Option<&ModernHDMovementPanel>) -> [u8; 32] {
    let Some(h) = h else {
        return [0; 32];
    };
    let Some(p) = h.recipe.as_ref() else {
        return [0; 32];
    };
    use base64::Engine;
    let b64 = |b: &[u8]| serde_json::Value::from(base64::engine::general_purpose::STANDARD.encode(b));
    let c = &p.chrome;
    let v = &p.values;
    let raw = serde_json::json!([
        b64(&h.record),
        b64(&h.raw),
        b64(&h.palette),
        h.x,
        h.locale,
        p.native.x,
        p.native.y,
        p.native.width,
        p.native.height,
        b64(&p.native.pixels),
        b64(&p.native.mask),
        p.name,
        {"Level": v.level, "HP": v.hp, "MaxHP": v.max_hp, "MP": v.mp, "MaxMP": v.max_mp},
        p.background,
        p.digit_ink,
        c.ready,
        c.border,
        c.track,
        c.ink,
        c.width,
    ]);
    use sha2::Digest;
    sha2::Sha256::digest(serde_json::to_vec(&raw).unwrap()).into()
}

impl Game {
    /// Go：`modern_hd_movement_panel.go:49`，`func (g *Game) freezeModernHDMovementPanel(actor *battle.Unit, plan *battle.NativePlayerMovement, source *ebiten.Image, record, raw []byte, x int, panels []*modernBattlePanelText) (*modernHDMovementPanel, error)`
    pub(crate) fn freeze_modern_hd_movement_panel(
        &mut self,
        actor: Option<UnitIdx>,
        plan: Option<&battle::NativePlayerMovement>,
        source: Option<&Arc<Picture>>,
        record: &[u8],
        raw: &[u8],
        x: i64,
        panels: &[ModernBattlePanelText],
    ) -> Result<Option<ModernHDMovementPanel>> {
        if panels.is_empty() {
            return Ok(None);
        } // Legacy native-only owners have no verified font/name collector.
        let font_ok = self.font.as_ref().is_some_and(|f| f.sf.is_some());
        let (Some(actor), Some(plan), Some(source)) = (actor, plan, source) else {
            return Err(game_err!("modern HD movement panel: source unavailable"));
        };
        if panels.len() != 1
            || record.len() < 0x48
            || source.width != 149
            || source.height != 42
            || (x != 9 && x != 160)
            || !font_ok
        {
            return Err(game_err!("modern HD movement panel: source unavailable"));
        }
        let p = &panels[0];
        if !p.font.as_ref().is_some_and(|f| f.sf.is_some())
            || p.native.width != 149
            || p.native.height != 42
            || raw.len() != 149 * 42
            || raw != p.native.pixels.as_slice()
        {
            return Err(game_err!("modern HD movement panel: source crop differs"));
        }
        let palette = modern_hd_battle_palette(&self.native_ui_palette)?;
        let primary = self.font.clone().unwrap();
        let mut h = ModernHDMovementPanel {
            actor: Some(actor),
            plan: Some(plan.clone()),
            source_image: Some(Arc::clone(source)),
            record: record.to_vec(),
            raw: raw.to_vec(),
            palette,
            x,
            locale: self.locale_id.clone(),
            primary_sf: primary.sf.clone(),
            primary: Some(primary),
            font_sf: p.font.as_ref().unwrap().sf.clone(),
            font: p.font.clone(),
            recipe: Some(p.clone()),
            seal: [0; 32],
            gpu: None,
            picture_key: String::new(),
        };
        h.seal = movement_panel_source_seal(Some(&h));
        Ok(Some(h))
    }

    /// Go：`modern_hd_movement_panel.go:69`，`func (g *Game) prepareModernHDMovementPanel() (*modernHDMovementPanel, error)`
    ///
    /// 簽名改寫：回傳畫好的 894×252 面板圖與它的點陣快取鍵（Go 回傳 `h`，呼叫端讀 `h.gpu`、`h.pictureKey`）。
    /// 指標相等的比對：`actor`、`plan`、`sourceImage` 與 `x` 照比；`g.font`／`h.primary` 與 `h.recipe.font`／`h.font`
    /// 在 Rust 是字型複本，改比 TTF 的 `Arc`（`sf`，同一份字型）。畫布以 `raster_painted` 畫字
    /// （Go 的 `raster` 本來就畫字；戰鬥面板的預檢版只量字級，見 `ModernBattlePanelText::painted`）。
    pub(crate) fn prepare_modern_hd_movement_panel(&mut self) -> Result<(Arc<Picture>, String)> {
        let changed = || game_err!("modern HD movement panel: changed source or owner");
        let same_sf = |a: Option<&Arc<SfntFont>>, b: Option<&Arc<SfntFont>>| match (a, b) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        };
        let Some(h) = self.movement_panel_hd.as_mut() else {
            return Err(changed());
        };
        let font_sf = self.font.as_ref().and_then(|f| f.sf.as_ref());
        let owner_ok = self.sel.is_some()
            && h.actor == self.sel
            && h.plan.is_some()
            && h.plan.as_ref() == self.native_move_plan.as_ref()
            && h.source_image.as_ref().zip(self.native_move_panel.as_ref()).is_some_and(|(a, b)| Arc::ptr_eq(a, b))
            && h.x == self.native_move_panel_x
            && same_sf(font_sf, h.primary_sf.as_ref())
            && h.font_sf.is_some()
            && h.recipe
                .as_ref()
                .is_some_and(|recipe| same_sf(recipe.font.as_ref().and_then(|f| f.sf.as_ref()), h.font_sf.as_ref()))
            && same_sf(h.font.as_ref().and_then(|f| f.sf.as_ref()), h.font_sf.as_ref())
            && h.seal == movement_panel_source_seal(Some(h));
        if !owner_ok {
            return Err(changed());
        }
        let palette = modern_hd_battle_palette(&self.native_ui_palette)
            .map_err(|_| game_err!("modern HD movement panel: changed palette"))?;
        if palette != h.palette {
            return Err(game_err!("modern HD movement panel: changed palette"));
        }
        // Go 的 `h.recipe.font` 與 `g.font`（或其區域字型）是同一個指標，字級倍率（`applyFontScale`）改變時面板跟著重畫；
        // Rust 的配方存字型複本，這裡把現行字型的倍率同步過去再取點陣。
        let live = self.font.as_ref().map(|f| f.hd_fonts.get(&h.locale).unwrap_or(f));
        if let (Some(live), Some(font)) = (live, h.recipe.as_mut().and_then(|r| r.font.as_mut())) {
            font.user_scale = live.user_scale;
            if let (Some(heavy), Some(live_heavy)) = (font.hd_heavy.as_mut(), live.hd_heavy.as_ref()) {
                heavy.user_scale = live_heavy.user_scale;
            }
        }
        let (picture, key) = h.recipe.as_mut().unwrap().raster_painted(&self.native_ui_palette)?;
        use sha2::Digest;
        let valid = picture.as_ref().is_some_and(|picture| {
            picture.width == 894
                && picture.height == 252
                && key
                    == format!(
                        "panel-text/{}",
                        sha2::Sha256::digest(picture.read_pixels())
                            .iter()
                            .map(|b| format!("{b:02x}"))
                            .collect::<String>()
                    )
        });
        let Some(picture) = picture.filter(|_| valid) else {
            return Err(game_err!("modern HD movement panel: changed raster cache"));
        };
        if h.gpu.as_ref().is_none_or(|gpu| !Arc::ptr_eq(gpu, &picture)) || h.picture_key != key {
            h.gpu = Some(picture.clone());
            h.picture_key = key.clone();
        }
        Ok((picture, key))
    }

    /// Go：`modern_hd_movement_panel.go:99`，`func (g *Game) preflightModernHDMovementPanel() error`
    ///
    /// `setInterfaceMode` 切到 HD 介面前的預檢；Rust 的介面切換由 #331、#332 完成後接線（`interface_mode` 目前固定原版）。
    pub(crate) fn preflight_modern_hd_movement_panel(&mut self) -> Result<()> {
        if !self.title_phase.is_empty() || self.sel.is_none() || self.native_move_panel.is_none() {
            return Ok(());
        }
        self.prepare_modern_hd_movement_panel().map(|_| ())
    }

    /// Go `drawModernHDMovementPanel`（`modern_hd_movement_panel.go:107`）的圖層版：`d.hd` 為真時把 894×252 的面板圖貼在
    /// `d.rect`（比例剛好 1/3，線性濾鏡）。
    pub(crate) fn append_modern_hd_movement_panel_layers(&self, layers: &mut Vec<WindowLayer>, brightness: f32) {
        let Some(d) = self.movement_panel_draw.as_ref().filter(|d| d.hd) else {
            return;
        };
        let Some(image) = d.image.clone() else {
            return;
        };
        layers.push(WindowLayer {
            image,
            source: None,
            rect: d.rect,
            band: WindowLayerBand::BelowPortrait,
            brightness,
        });
    }
}

#[cfg(test)]
#[path = "modern_hd_movement_panel_test.rs"]
mod tests;
