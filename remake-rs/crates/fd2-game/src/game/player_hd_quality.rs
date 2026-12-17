//! Go 來源：`remake/cmd/fd2/player_hd_quality.go`（117 行）。
//!
//! 依 61「貼圖品質選項」保留 HD6 計畫座標，世界圖與其來源貼圖才換密度。

use super::*;

/// Go：`player_hd_quality.go:10`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct HdTextureQuality(pub(crate) u8);

/// Go 原式：`iota`
pub(crate) const HD_TEXTURE_FULL: HdTextureQuality = HdTextureQuality(0);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const HD_TEXTURE_BALANCED: HdTextureQuality = HdTextureQuality(1);

/// Go：沿用上一個常數的式子（`iota` 序列）。
pub(crate) const HD_TEXTURE_LIGHT: HdTextureQuality = HdTextureQuality(2);

/// Go：`player_hd_quality.go:18`，`func parseHDTextureQuality(name string) hdTextureQuality`
pub(crate) fn parse_hd_texture_quality(name: &str) -> HdTextureQuality {
    match name {
        "full" => HD_TEXTURE_FULL,
        "light" => HD_TEXTURE_LIGHT,
        _ => HD_TEXTURE_BALANCED,
    }
}

impl HdTextureQuality {
    pub(crate) fn scale(self) -> i64 {
        match self {
            HD_TEXTURE_FULL => 6,
            HD_TEXTURE_LIGHT => 3,
            _ => 4,
        }
    }

    pub(crate) fn density(self) -> f64 {
        self.scale() as f64 / 6.0
    }

    pub(crate) fn raster_rect(self, r: Rectangle) -> Rectangle {
        let floor = |v: i64| (v * self.scale()).div_euclid(6);
        rect(floor(r.min.x), floor(r.min.y), -floor(-r.max.x), -floor(-r.max.y))
    }

    pub(crate) fn world(self) -> Picture {
        Picture::new_image(320 * self.scale(), 200 * self.scale())
    }

    pub(crate) fn for_world(world: &Picture) -> Self {
        match (world.width, world.height) {
            (1280, 800) => HD_TEXTURE_BALANCED,
            (960, 600) => HD_TEXTURE_LIGHT,
            _ => HD_TEXTURE_FULL,
        }
    }

    fn resize(self, source: &Picture) -> Picture {
        let width = (source.width * self.scale() / 6).max(1);
        let height = (source.height * self.scale() / 6).max(1);
        let input = image::ImageBuffer::<image::Rgba<u8>, _>::from_raw(
            source.width as u32,
            source.height as u32,
            source.read_pixels(),
        )
        .expect("已驗證的 HD RGBA 貼圖");
        let mut pix =
            image::imageops::resize(&input, width as u32, height as u32, image::imageops::FilterType::CatmullRom)
                .into_raw();
        // 三次濾波在透明邊緣可能過衝，維持預乘 RGB 不超過 alpha。
        for [r, g, b, a] in pix.as_chunks_mut::<4>().0 {
            *r = (*r).min(*a);
            *g = (*g).min(*a);
            *b = (*b).min(*a);
        }
        Picture { width, height, pix }
    }

    /// Go：`player_hd_quality.go:29`，`func (q hdTextureQuality) name() string`
    /// Go 值接收者：本體對接收者的改寫只影響副本。
    pub(crate) fn name(&self) -> String {
        match *self {
            HD_TEXTURE_FULL => "full",
            HD_TEXTURE_LIGHT => "light",
            _ => "balanced",
        }
        .to_string()
    }
}

/// 來源 Arc 仍在時才重用縮圖。強參照保證位址不會被另一張來源重用。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct HdTextureCache {
    entries: BTreeMap<usize, (Arc<Picture>, Arc<Picture>)>,
}

impl HdTextureCache {
    pub(crate) fn trim(&mut self) {
        self.entries.retain(|_, (source, _)| Arc::strong_count(source) > 1);
    }

    pub(crate) fn texture(&mut self, quality: HdTextureQuality, source: &Arc<Picture>) -> Arc<Picture> {
        if quality == HD_TEXTURE_FULL {
            return source.clone();
        }
        self.entries
            .entry(Arc::as_ptr(source) as usize)
            .or_insert_with(|| (source.clone(), Arc::new(quality.resize(source))))
            .1
            .clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quality_scales_premultiplied_pixels_and_encloses_fractional_edges() {
        let src = Arc::new(Picture::from_nrgba(12, 6, &[[255, 0, 0, 255], [0, 0, 0, 0]].concat().repeat(36)));
        let before = src.read_pixels().to_vec();
        for (q, w, h) in [(HD_TEXTURE_FULL, 12, 6), (HD_TEXTURE_BALANCED, 8, 4), (HD_TEXTURE_LIGHT, 6, 3)] {
            let mut cache = HdTextureCache::default();
            let out = cache.texture(q, &src);
            assert_eq!((out.width, out.height), (w, h));
            assert!(Arc::ptr_eq(&out, &cache.texture(q, &src)));
            assert_eq!(Arc::ptr_eq(&out, &src), q == HD_TEXTURE_FULL);
            for p in out.read_pixels().as_chunks::<4>().0 {
                assert_eq!(p[0], p[3]);
                assert_eq!(&p[1..3], &[0, 0]);
            }
            assert_eq!(src.read_pixels(), before);
        }
        let one = HD_TEXTURE_LIGHT.resize(&Picture::new_image(1, 1));
        assert_eq!((one.width, one.height), (1, 1));
        assert_eq!(HD_TEXTURE_BALANCED.raster_rect(rect(-7, -1, 5, 12)), rect(-5, -1, 4, 8));
        assert_eq!(HD_TEXTURE_LIGHT.raster_rect(rect(-7, -1, 5, 12)), rect(-4, -1, 3, 6));
    }

    #[test]
    fn quality_menu_persists_mouse_and_touch_without_changing_other_settings() {
        let name = "quality_menu_persists_mouse_and_touch_without_changing_other_settings";
        let Some(_) = f_child_env(module_path!(), name, |d| vec![("XDG_DATA_HOME", d.into())]) else { return };
        assert_eq!(load_settings().hd_texture_quality, "balanced");
        for raw in ["{}", r#"{"hd_texture_quality":"unknown"}"#] {
            std::fs::write(settings_path(), raw).unwrap();
            assert_eq!(load_settings().hd_texture_quality, "balanced");
        }
        let mut settings = load_settings();
        settings.game_speed = 2;
        settings.theme_id = MODERN_HANDPAINTED_THEME_ID.into();
        settings.interface_mode = PLAYER_INTERFACE_ORIGINAL.into();
        save_settings(&settings);
        let mut menu = PlayerPosters::default();
        menu.toggle_menu();
        let mut quality = HD_TEXTURE_BALANCED;
        for (x, touch, want) in
            [(374, false, "full"), (542, true, "light"), (538, false, "light"), (458, false, "balanced")]
        {
            let at = (x, 176);
            let input = if touch {
                TickInput { just_pressed_touches: vec![at], touches: vec![(1, x, 176)], ..Default::default() }
            } else {
                TickInput { cursor: at, mouse_left_just_pressed: true, ..Default::default() }
            };
            assert!(menu.update_menu(&input, true, true, &mut quality));
            assert!(menu.menu_open());
            assert_eq!(quality.name(), want);
            settings.hd_texture_quality = want.into();
            assert_eq!(load_settings(), settings);
        }
        assert!(serde_json::to_value(SaveData::default()).unwrap().get("hd_texture_quality").is_none());
    }

    #[test]
    fn hd_texture_quality_names_round_trip_and_default_to_balanced() {
        for q in [HD_TEXTURE_FULL, HD_TEXTURE_BALANCED, HD_TEXTURE_LIGHT] {
            assert_eq!(parse_hd_texture_quality(&q.name()), q);
        }
        assert_eq!(parse_hd_texture_quality(""), HD_TEXTURE_BALANCED);
        assert_eq!(parse_hd_texture_quality("bogus"), HD_TEXTURE_BALANCED);
        assert_eq!(HdTextureQuality(9).name(), "balanced");
    }
}
