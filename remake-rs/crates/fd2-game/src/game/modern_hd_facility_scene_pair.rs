//! Go 來源：`remake/cmd/fd2/modern_hd_facility_scene_pair.go`（157 行）。
//!
//! #330 第一片：HD 設施場景與店員、神官頭像的配對檢查，以及酒店／教會的 HD 場景呈現（`drawModernHDStableFacilityScene`）。

use super::*;

/// A facility face is a patch of its full illustration. Freeze both decoded
/// image identities only after checking every pixel of the exact crop.
///
/// Go：`modern_hd_facility_scene_pair.go:17`，`func validateModernFacilityPortraitScenePairs(set *modernStoryPortraitSet) error`
///
/// 簽名改寫：`set` 可寫（Go 把核對過的影像身分記在 `scene.paired*`）。Go 比指標，Rust 比 `Arc` 位址。
pub(crate) fn validate_modern_facility_portrait_scene_pairs(set: &mut ModernStoryPortraitSet) -> Result<()> {
    let ModernStoryPortraitSet { facility_scenes, portraits, .. } = set;
    for (resource, speaker) in [(13, 129), (14, 131)] {
        let (scene, portrait) = (facility_scenes.get_mut(&resource), portraits.get(&speaker));
        if scene.is_none() && portrait.is_none() {
            continue;
        }
        let incomplete = || game_err!("modern facility {resource}: incomplete scene/portrait pair");
        let (Some(scene), Some(portrait)) = (scene, portrait) else {
            return Err(incomplete());
        };
        let (Some(image), Some(head)) = (portrait.image.as_ref(), portrait.hd_image.as_ref()) else {
            return Err(incomplete());
        };
        if (image.width, image.height) != (80, 80)
            || (head.width, head.height) != (480, 480)
            || (scene.image.width, scene.image.height) != (MODERN_HD_WIDTH, MODERN_HD_HEIGHT)
        {
            return Err(incomplete());
        }
        let offset = if resource == 13 { 0x6ab } else { 0x576 };
        let (x, y) = (offset % 320 * 6, offset / 320 * 6);
        for sy in 0..480 {
            let from = (((y + sy) * MODERN_HD_WIDTH + x) * 4) as usize;
            let scene_row = &scene.image.pix[from..from + 480 * 4];
            let head_row = &head.pix[(sy * 480 * 4) as usize..((sy + 1) * 480 * 4) as usize];
            if scene_row != head_row || scene_row.as_chunks::<4>().0.iter().any(|px| px[3] != 255) {
                return Err(game_err!("modern facility {resource}: portrait crop does not join scene"));
            }
        }
        let scene = Arc::make_mut(scene);
        scene.paired_portrait = Some(speaker);
        scene.paired_scene_image = Some(scene.image.clone());
        scene.paired_head_image = Some(head.clone());
    }
    Ok(())
}

/// Go：`modern_hd_facility_scene_pair.go:44`
///
/// Go 另存 `background`、`originals`，只在 `modernStableFacilitySource` 內核對，之後沒有讀取端，Rust 不保存。
#[derive(Debug, Clone, Default)]
pub(crate) struct ModernStableFacilitySource {
    pub(crate) resource: i64,
    pub(crate) speaker: i64,
    pub(crate) scene: Option<Arc<ModernFacilityScene>>,
}

impl Game {
    /// Go：`modern_hd_facility_scene_pair.go:51`，`func (g *Game) modernStableFacilitySource() *modernStableFacilitySource`
    pub(crate) fn modern_stable_facility_source(&self) -> Option<ModernStableFacilitySource> {
        let set = self.modern_story_portraits.as_ref()?;
        let class_ui = self.native_class_ui.as_ref()?;
        let node = self.camp.as_ref()?.node()?;
        if self.native_class_ui_job.is_some()
            || self.native_church_ui_job.is_some()
            || self.native_shop_ui_job.is_some()
        {
            return None;
        }
        let mut s = ModernStableFacilitySource::default();
        let (background, originals): (&[u8], &[dato::Frame]) = match node.r#type.as_str() {
            "hotel" => {
                let hotel = self.native_hotel_ui.as_ref()?;
                if hotel.assets.is_none() || self.native_hotel_mode.is_empty() {
                    return None;
                }
                (s.resource, s.speaker) = (13, 129);
                (&hotel.assets.as_ref()?.background, &hotel.portraits)
            }
            "church" => {
                if self.church_mode.is_empty() {
                    return None;
                }
                (s.resource, s.speaker) = (14, 131);
                let a = &class_ui.portrait;
                let found = class_ui.portraits.iter().any(|f| a.width == 80 && a.height == 80 && a.pixels == f.pixels);
                if !found {
                    return None;
                }
                (&class_ui.background, &class_ui.portraits)
            }
            _ => return None,
        };
        if background.len() != 64000 || !native_facility_portrait_frames_match(s.speaker, originals) {
            return None;
        }
        let expected = if s.resource == 13 {
            "c281de5e5346bbff5e6e860ad980d12e4cf50dc70630063ed12f2327bdc93c32"
        } else {
            "1f93961908efeff46c529c22dba6bee2d224180a862d3ae6ecfc014d1dbbdcc2"
        };
        if sha256_hex(background) != expected {
            return None;
        }
        s.scene = self.modern_facility(s.resource).cloned();
        let portrait = set.portraits.get(&s.speaker)?;
        let scene = s.scene.as_ref()?;
        let same = |a: &Option<Arc<Picture>>, b: &Arc<Picture>| a.as_ref().is_some_and(|a| Arc::ptr_eq(a, b));
        if scene.paired_portrait != Some(s.speaker)
            || !same(&scene.paired_scene_image, &scene.image)
            || !portrait.hd_image.as_ref().is_some_and(|head| same(&scene.paired_head_image, head))
        {
            return None;
        }
        Some(s)
    }
}

impl Game {
    /// Marker passes replay the real producer. Only the source-proved main DATO
    /// patch belongs to the HD scene; later UI/party-portrait writes stay foreground.
    ///
    /// Go：`modern_hd_facility_scene_pair.go:103`，`func (g *Game) composeModernFacilityMarker(s *modernStableFacilitySource, fill byte, compose func() ([]byte, bool)) ([]byte, bool)`
    ///
    /// 簽名改寫：`compose` 收 `&mut dyn FnMut(&mut Game)`。Go 暫時換上背景與頭像填滿 `fill` 的素材複本，
    /// `defer` 換回；Rust 照樣換上複本、呼叫後放回原值。
    pub(crate) fn compose_modern_facility_marker(
        &mut self,
        s: &ModernStableFacilitySource,
        fill: u8,
        compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool),
    ) -> (Vec<u8>, bool) {
        let background = vec![fill; 64000];
        let portrait = dato::Frame { width: 80, height: 80, pixels: vec![fill; 6400] };
        if s.resource == 13 {
            // Go 直接解參考 `g.nativeHotelUI` 與 `original.assets`。Go 的複本是淺複製（切片共用），這裡只把要換的兩個
            // 欄位暫時換掉、呼叫後換回，不深複製整份素材。
            let ui = self.native_hotel_ui.as_mut().expect("composeModernFacilityMarker: nativeHotelUI is nil");
            let assets = ui.assets.as_mut().expect("composeModernFacilityMarker: hotel assets are nil");
            let saved_background = std::mem::replace(&mut assets.background, background);
            let saved_portrait = std::mem::replace(&mut ui.portraits[0], portrait);
            let result = compose(self);
            let ui = self.native_hotel_ui.as_mut().expect("composeModernFacilityMarker: nativeHotelUI is nil");
            ui.assets.as_mut().expect("composeModernFacilityMarker: hotel assets are nil").background =
                saved_background;
            ui.portraits[0] = saved_portrait;
            result
        } else {
            // Go 直接解參考 `g.nativeClassUI`；同上，只暫換背景與頭像。
            let ui = self.native_class_ui.as_mut().expect("composeModernFacilityMarker: nativeClassUI is nil");
            let saved_background = std::mem::replace(&mut ui.background, background);
            let saved_portrait = std::mem::replace(&mut ui.portrait, portrait);
            let result = compose(self);
            let ui = self.native_class_ui.as_mut().expect("composeModernFacilityMarker: nativeClassUI is nil");
            (ui.background, ui.portrait) = (saved_background, saved_portrait);
            result
        }
    }

    /// Go：`modern_hd_facility_scene_pair.go:126`，`func (g *Game) drawModernHDStableFacilityScene(screen *ebiten.Image, compose func() ([]byte, bool), capture *modernHDIndexedText) ([]byte, bool)`
    ///
    /// 簽名改寫：`compose` 收 `&mut dyn FnMut(&mut Game)`（同 `compose_modern_facility_marker`），`capture` 是
    /// `Option<&..>` 的共用把手（`ModernHDIndexedText`，Go 的指標）；失敗回 `(Vec::new(), false)`（Go 的 `nil, false`）。
    pub(crate) fn draw_modern_hd_stable_facility_scene(
        &mut self,
        screen: &mut Picture,
        compose: &mut dyn FnMut(&mut Game) -> (Vec<u8>, bool),
        capture: Option<&ModernHDIndexedText>,
    ) -> (Vec<u8>, bool) {
        let Some(source) = self.modern_stable_facility_source() else {
            return (Vec::new(), false);
        };
        let (a, ok_a) = self.compose_modern_facility_marker(&source, 0, compose);
        let (b, ok_b) = self.compose_modern_facility_marker(&source, 255, compose);
        if !ok_a || !ok_b || a.len() != 64000 || b.len() != 64000 {
            if let Some(capture) = capture {
                capture.lock().runs.clear();
            }
            return (Vec::new(), false);
        }
        let mask: Vec<u8> = a.iter().zip(&b).map(|(a, b)| if a == b { 255 } else { 0 }).collect();
        if let Some(capture) = capture {
            capture.lock().runs.clear();
        }
        let (frame, ok) = compose(self);
        if !ok {
            return (Vec::new(), false);
        }
        let palette = self
            .native_class_ui
            .as_ref()
            .expect("drawModernHDStableFacilityScene：nativeClassUI 為 nil")
            .palette
            .clone();
        let overlay = ModernFacilitySceneOverlay {
            scene: source.scene,
            source: rect(0, 0, MODERN_HD_WIDTH, MODERN_HD_HEIGHT),
            ..Default::default()
        };
        if !self.present_modern_facility_frame(screen, &frame, &mask, &palette, Some(overlay)) {
            return (Vec::new(), false);
        }
        (frame, true)
    }
}

#[cfg(test)]
#[path = "modern_hd_facility_scene_pair_test.rs"]
mod tests;
