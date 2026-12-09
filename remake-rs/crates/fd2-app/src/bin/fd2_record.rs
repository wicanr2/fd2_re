//! 推廣片離線錄影（2026-12-09 新增，給 v.2.0.0 推廣片以 Rust 版重錄用；不隨發行包出貨，發行包只帶 `fd2`）。
//!
//! 不開視窗、不經 Bevy：以 [`PlayerRunner`] 逐顯示幀推進，照外殼（`shell.rs`）一般模式的圖層、擺放與深度，把 HD 世界、
//! HD 圖層、640×400 原版畫格、對話頭像與設定面板在 CPU 上合成成 1920×1200 的視窗畫面（倍率 3，畫格剛好填滿）。
//!
//! 為什麼要另外一支：一般視窗在 Xvfb 軟體繪製下每秒只有 1 到 8 幀（`tools/rust_r6_theme_window.sh` 的實測註記），
//! 幀間隔超過 5/60 秒時時鐘每幀只跑一次 Update，遊戲跟著變慢，不能即時錄影；外殼的腳本模式（`FD2_APP_SCRIPT`）只畫
//! 640×400 原版畫格，不含 HD 圖層。這裡每個顯示幀固定跑 `ticks_per_second / 60` 次 Update，與牆鐘無關，結果可重現。
//!
//! 用法：`fd2_record <影格輸出> [音訊輸出目錄]`。環境變數同外殼（`FD2_CAMPAIGN` 要明確設定）。影格輸出是原始 RGB24
//! （1920×1200，每幀 6912000 位元組），通常是交給 ffmpeg 的 FIFO。
//!
//! 音訊：外殼以 [`VoiceSync`] 播放 `fd2-game` 的播放請求，一次性播放自然結束時把 `playing` 設回 `false`，遊戲再回收。
//! 這裡以虛擬後端代替 Bevy：用 [`decode_pcm`]（與外殼同一條 Go 移植解碼鏈）取得 44.1 kHz 雙聲道樣本，每個顯示幀推進
//! 735 個樣本（1/60 秒），播完就回報結束，所以遊戲看到的播放狀態與即時播放相同。給了音訊輸出目錄時，擷取的幀對應的
//! 樣本另寫成兩條 s16le 雙聲道音軌：`bgm.s16le`（BGM 槽）與 `sfx.s16le`（其餘三槽），以及 `audio-events.jsonl`
//! （每個播放請求的開始、結束、停止，含顯示幀、擷取幀序號、槽與來源）。音量照外殼一律 1.0。
//!
//! 協定：stdin 每行一個 JSON 指令，stdout 對每個指令回一行 JSON。
//!
//! - `{"keys": ["Enter"], "updates": 1, "capture": true, "cursor": [x, y], "mouse_left": false, "focused": true}`：按住
//!   `keys`（[`Key`] 的名稱）跑一個顯示幀。`updates` 省略時是 `ticks_per_second / 60`；`capture` 為真時把這一幀的合成結果
//!   寫到影格輸出。`cursor` 是 640×400 邏輯座標，省略時是 (-1, -1)（外殼在滑鼠不在視窗內時的值）；`focused` 省略時為真。外殼每個顯示幀都會畫，這裡也是：不擷取的幀照樣呼叫繪圖與圖層函式，只省略合成。
//! - `{"still": "<路徑>"}`：不推進遊戲，把上一個顯示幀的畫面合成後寫成 PPM（P6）。
//! - `{"quit": true}`：結束。
//!
//! 回覆：`{"frame", "game_frame", "title_phase", "node", "tps", "captured", "hd_world", "layers", "portrait", "panel"}`；
//! 遊戲結束時 `"terminated": true`，指令錯誤時 `"error"`。
//!
//! 合成規則（對照 `shell.rs` 的 `drive`、`place_*` 與 `setup`）：
//!
//! - 底色黑（`ClearColor(Color::BLACK)`）。深度：HD 世界 −1、圖層依 [`window_layer_depths`]、原版畫格 0、對話頭像
//!   [`WINDOW_PORTRAIT_DEPTH`]、設定面板與工具列 [`WINDOW_PANEL_DEPTH`]；同深度依加入順序。
//! - 貼圖都是 `Rgba8UnormSrgb`：取樣與混色在線性光空間（sRGB 解碼後），混色是直接 alpha 的 `src*a + dst*(1-a)`。
//!   外殼把預乘 alpha 的畫面換成直接 alpha（`straight_alpha`）再上傳，這裡照做。
//! - 原版畫格以最近鄰放大（`ImagePlugin::default_nearest`）；HD 世界與畫格不透明（`opaque_rgba`）。原版畫格在有 HD 世界或
//!   `BelowGame` 圖層時是透明的，否則強制不透明。
//! - HD 世界、對話頭像、HD 圖層、設定面板用線性取樣（`ImageSampler::linear`，沒有 mipmap，邊緣夾住）。圖層的 `source`
//!   子範圍以整張貼圖的座標取樣（雙線性在子範圍邊緣會取到範圍外的像素，與 GPU 相同）。圖層亮度是精靈顏色
//!   `Color::srgb(v, v, v)`，在線性空間乘上 `srgb→linear(v)`；對話頭像的亮度在上傳前已由 `WindowPortrait::rgba` 套用。
//! - 外殼每一次混色後把結果存回 8 位元 sRGB 目標；這裡全程用浮點，只在輸出時編碼一次，半透明邊緣可能差 1。
//! - 海報（寬視窗兩側）沒有實作：`poster_side_width()` 不是 0 時回錯誤並結束，不輸出少了海報的畫面。

use std::io::{BufRead as _, Write as _};
use std::sync::Arc;

use std::collections::BTreeMap;

use fd2_app::audio::{AudioBackend, Fd2Sound, VoiceSync, decode_pcm};
use fd2_app::script::key_by_name;
use fd2_app::video::{LOGICAL_H, LOGICAL_W};
use fd2_game::game::{
    Picture, RawInputState, VoiceSlot, WINDOW_PANEL_DEPTH, WINDOW_PORTRAIT_DEPTH, WindowLayerBand, window_layer_depths,
};
use fd2_game::{PlayerRunner, RunnerStep};
use serde_json::{Value, json};

const SCALE: u32 = 3;
const OUT_W: usize = (LOGICAL_W * SCALE) as usize;
const OUT_H: usize = (LOGICAL_H * SCALE) as usize;

/// 取樣方式。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    Nearest,
    Linear,
}

/// 一張要疊上去的貼圖（直接 alpha、sRGB 編碼的 RGBA）。
struct Quad {
    depth: f32,
    width: usize,
    height: usize,
    rgba: Vec<u8>,
    /// 取圖範圍（貼圖像素）：x0、y0、寬、高。
    source: (f64, f64, f64, f64),
    /// 視窗上的範圍（實體像素）：x0、y0、寬、高。
    dest: (f64, f64, f64, f64),
    filter: Filter,
    /// 線性空間的顏色倍率。
    tint: f32,
    flip_x: bool,
}

struct Lut {
    decode: [f32; 256],
    /// 線性值 0..=1 分成 4096 格的 sRGB 編碼。
    encode: Vec<u8>,
}

impl Lut {
    fn new() -> Lut {
        let mut decode = [0f32; 256];
        for (i, v) in decode.iter_mut().enumerate() {
            *v = srgb_to_linear(i as f32 / 255.0);
        }
        let encode = (0..=4095)
            .map(|i| {
                let l = i as f32 / 4095.0;
                let s = if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
                (s * 255.0 + 0.5).clamp(0.0, 255.0) as u8
            })
            .collect();
        Lut { decode, encode }
    }

    fn enc(&self, l: f32) -> u8 {
        self.encode[(l.clamp(0.0, 1.0) * 4095.0 + 0.5) as usize]
    }
}

fn srgb_to_linear(s: f32) -> f32 {
    if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
}

/// 預乘 alpha → 直接 alpha（外殼 `straight_alpha`）。
fn straight_alpha(pix: &[u8]) -> Vec<u8> {
    let mut out = pix.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        let a = px[3] as u32;
        if a != 0 && a != 255 {
            for c in &mut px[..3] {
                *c = ((*c as u32 * 255 + a / 2) / a).min(255) as u8;
            }
        }
    }
    out
}

fn opaque_rgba(pix: &[u8]) -> Vec<u8> {
    let mut out = pix.to_vec();
    for px in out.as_chunks_mut::<4>().0 {
        px[3] = 255;
    }
    out
}

/// 640×400 邏輯範圍 → 視窗實體像素範圍。
fn dest_of(min_x: i64, min_y: i64, max_x: i64, max_y: i64) -> (f64, f64, f64, f64) {
    let s = f64::from(SCALE);
    (min_x as f64 * s, min_y as f64 * s, (max_x - min_x) as f64 * s, (max_y - min_y) as f64 * s)
}

fn whole(p: &Picture) -> (f64, f64, f64, f64) {
    (0.0, 0.0, p.width as f64, p.height as f64)
}

/// 把一張貼圖疊到線性光的累積畫面上（`acc` 是第 `row0` 列起的一段列）。
fn draw_quad(acc: &mut [[f32; 3]], row0: usize, q: &Quad, lut: &Lut) {
    let rows = acc.len() / OUT_W;
    let (dx, dy, dw, dh) = q.dest;
    if dw <= 0.0 || dh <= 0.0 || q.width == 0 || q.height == 0 {
        return;
    }
    let (sx, sy, sw, sh) = q.source;
    let x_start = dx.max(0.0).floor() as usize;
    let x_end = ((dx + dw).min(OUT_W as f64)).ceil().max(0.0) as usize;
    let y_start = (dy.max(0.0).floor() as usize).max(row0);
    let y_end = (((dy + dh).min(OUT_H as f64)).ceil().max(0.0) as usize).min(row0 + rows);
    let texel = |x: i64, y: i64| -> [f32; 4] {
        let x = x.clamp(0, q.width as i64 - 1) as usize;
        let y = y.clamp(0, q.height as i64 - 1) as usize;
        let p = &q.rgba[(y * q.width + x) * 4..][..4];
        [lut.decode[p[0] as usize], lut.decode[p[1] as usize], lut.decode[p[2] as usize], p[3] as f32 / 255.0]
    };
    let alpha_at = |x: i64, y: i64| -> u8 {
        let x = x.clamp(0, q.width as i64 - 1) as usize;
        let y = y.clamp(0, q.height as i64 - 1) as usize;
        q.rgba[(y * q.width + x) * 4 + 3]
    };
    let blend = |dst: &mut [f32; 3], c: [f32; 4]| {
        let alpha = c[3];
        if alpha >= 1.0 {
            *dst = [c[0] * q.tint, c[1] * q.tint, c[2] * q.tint];
        } else if alpha > 0.0 {
            for i in 0..3 {
                dst[i] = c[i] * q.tint * alpha + dst[i] * (1.0 - alpha);
            }
        }
    };
    // 1:1 且對齊整數像素、沒有鏡射：每個視窗像素剛好落在貼圖像素中心，雙線性與最近鄰都等於直接取那一格。
    let exact = !q.flip_x
        && sw == dw
        && sh == dh
        && dx.fract() == 0.0
        && dy.fract() == 0.0
        && sx.fract() == 0.0
        && sy.fract() == 0.0;
    for py in y_start..y_end {
        let cy = py as f64 + 0.5;
        if cy < dy || cy >= dy + dh {
            continue;
        }
        let line = &mut acc[(py - row0) * OUT_W..][..OUT_W];
        if exact {
            let ty = (sy + (py as f64 - dy)) as i64;
            for (px, dst) in (x_start..x_end).zip(&mut line[x_start..x_end]) {
                let tx = (sx + (px as f64 - dx)) as i64;
                if alpha_at(tx, ty) != 0 {
                    blend(dst, texel(tx, ty));
                }
            }
            continue;
        }
        let v = (cy - dy) / dh;
        let ty = sy + v * sh;
        for (px, dst) in (x_start..x_end).zip(&mut line[x_start..x_end]) {
            let cx = px as f64 + 0.5;
            if cx < dx || cx >= dx + dw {
                continue;
            }
            let mut u = (cx - dx) / dw;
            if q.flip_x {
                u = 1.0 - u;
            }
            let tx = sx + u * sw;
            let c = match q.filter {
                Filter::Nearest => {
                    let (x, y) = (tx.floor() as i64, ty.floor() as i64);
                    if alpha_at(x, y) == 0 {
                        continue;
                    }
                    texel(x, y)
                }
                Filter::Linear => {
                    let (fx, fy) = (tx - 0.5, ty - 0.5);
                    let (x0, y0) = (fx.floor(), fy.floor());
                    let (wx, wy) = ((fx - x0) as f32, (fy - y0) as f32);
                    let (x0, y0) = (x0 as i64, y0 as i64);
                    if wx == 0.0 && wy == 0.0 {
                        texel(x0, y0)
                    } else {
                        let (a, b, c, d) = (texel(x0, y0), texel(x0 + 1, y0), texel(x0, y0 + 1), texel(x0 + 1, y0 + 1));
                        let mut out = [0f32; 4];
                        for i in 0..4 {
                            let top = a[i] + (b[i] - a[i]) * wx;
                            let bottom = c[i] + (d[i] - c[i]) * wx;
                            out[i] = top + (bottom - top) * wy;
                        }
                        out
                    }
                }
            };
            blend(dst, c);
        }
    }
}

/// 合成用的執行緒數（`FD2_RECORD_THREADS`，預設 4）。
fn threads() -> usize {
    std::env::var("FD2_RECORD_THREADS")
        .ok()
        .and_then(|v| v.parse().ok())
        .filter(|&n| (1..=32).contains(&n))
        .unwrap_or(4)
}

/// 一個顯示幀的繪圖結果（外殼一般模式每幀取的那幾樣）。
struct FrameLayers {
    ui: Picture,
    world: Option<Arc<Picture>>,
    layers: Vec<fd2_game::game::WindowLayer>,
    portrait: Option<fd2_game::game::WindowPortrait>,
    panel: Option<Picture>,
}

/// 照外殼一般模式畫一個顯示幀：`draw_window_layers`、`window_layers`、`window_portrait`、`controls_panel_surface`、
/// 海報。海報作用中時回錯誤。
fn draw_frame(runner: &mut PlayerRunner) -> Result<FrameLayers, String> {
    let mut ui = Picture::new_image(i64::from(LOGICAL_W), i64::from(LOGICAL_H));
    let world = runner.draw_window_layers(&mut ui);
    let layers = runner.window_layers();
    let portrait = runner.window_portrait();
    let panel = runner.controls_panel_surface().map(|(_, s)| s.clone());
    if runner.poster_side_width() != 0 || runner.poster_scenery().is_some() || runner.poster_sides().is_some() {
        return Err("海報作用中：錄影程式沒有實作海報合成".into());
    }
    Ok(FrameLayers { ui, world, layers, portrait, panel })
}

fn compose(frame: &FrameLayers, lut: &Lut) -> Vec<u8> {
    let mut quads: Vec<Quad> = Vec::new();
    let full = dest_of(0, 0, i64::from(LOGICAL_W), i64::from(LOGICAL_H));
    if let Some(world) = &frame.world {
        quads.push(Quad {
            depth: -1.0,
            width: world.width as usize,
            height: world.height as usize,
            rgba: opaque_rgba(world.read_pixels()),
            source: whole(world),
            dest: full,
            filter: Filter::Linear,
            tint: 1.0,
            flip_x: false,
        });
    }
    let depths = window_layer_depths(&frame.layers);
    for (layer, depth) in frame.layers.iter().zip(depths) {
        let source = layer.source.map_or_else(
            || whole(&layer.image),
            |r| (r.min.x as f64, r.min.y as f64, (r.max.x - r.min.x) as f64, (r.max.y - r.min.y) as f64),
        );
        quads.push(Quad {
            depth,
            width: layer.image.width as usize,
            height: layer.image.height as usize,
            rgba: straight_alpha(layer.image.read_pixels()),
            source,
            dest: dest_of(layer.rect.min.x, layer.rect.min.y, layer.rect.max.x, layer.rect.max.y),
            filter: Filter::Linear,
            tint: srgb_to_linear(layer.brightness.clamp(0.0, 1.0)),
            flip_x: false,
        });
    }
    let transparent =
        frame.world.is_some() || frame.layers.iter().any(|layer| layer.band == WindowLayerBand::BelowGame);
    quads.push(Quad {
        depth: 0.0,
        width: LOGICAL_W as usize,
        height: LOGICAL_H as usize,
        rgba: if transparent { straight_alpha(&frame.ui.pix) } else { opaque_rgba(&frame.ui.pix) },
        source: whole(&frame.ui),
        dest: full,
        filter: Filter::Nearest,
        tint: 1.0,
        flip_x: false,
    });
    if let Some(portrait) = &frame.portrait {
        let r = portrait.rect;
        quads.push(Quad {
            depth: WINDOW_PORTRAIT_DEPTH,
            width: portrait.image.width as usize,
            height: portrait.image.height as usize,
            rgba: straight_alpha(&portrait.rgba()),
            source: whole(&portrait.image),
            dest: dest_of(r.min.x, r.min.y, r.max.x, r.max.y),
            filter: Filter::Linear,
            tint: 1.0,
            flip_x: portrait.mirror_x,
        });
    }
    if let Some(panel) = &frame.panel {
        quads.push(Quad {
            depth: WINDOW_PANEL_DEPTH,
            width: panel.width as usize,
            height: panel.height as usize,
            rgba: straight_alpha(&panel.pix),
            source: whole(panel),
            dest: full,
            filter: Filter::Linear,
            tint: 1.0,
            flip_x: false,
        });
    }
    // 同深度依加入順序（穩定排序）。
    quads.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    let mut acc = vec![[0f32; 3]; OUT_W * OUT_H];
    let mut out = vec![0u8; OUT_W * OUT_H * 3];
    let band = OUT_H.div_ceil(threads());
    std::thread::scope(|scope| {
        for (index, (acc, out)) in acc.chunks_mut(band * OUT_W).zip(out.chunks_mut(band * OUT_W * 3)).enumerate() {
            let quads = &quads;
            scope.spawn(move || {
                for q in quads {
                    draw_quad(acc, index * band, q, lut);
                }
                for (px, o) in acc.iter().zip(out.as_chunks_mut::<3>().0) {
                    o.copy_from_slice(&[lut.enc(px[0]), lut.enc(px[1]), lut.enc(px[2])]);
                }
            });
        }
    });
    out
}

/// 每個顯示幀的樣本數（44100 / 60，雙聲道各一份）。
const SAMPLES_PER_FRAME: usize = 735;

struct Playing {
    pcm: Arc<Vec<i16>>,
    /// 下一個要播的交錯樣本位置。
    pos: usize,
    looping: bool,
}

/// 虛擬播放後端：不出聲，只照樣本數推進。
#[derive(Default)]
struct VirtualAudio {
    pcm: BTreeMap<Arc<[u8]>, Arc<Vec<i16>>>,
    next: u64,
    voices: BTreeMap<u64, Playing>,
}

impl AudioBackend for VirtualAudio {
    type Handle = u64;

    fn start(&mut self, sound: Fd2Sound, looping: bool) -> u64 {
        // VoiceSync 只對 open_stream 成功的位元組呼叫 start；整檔解碼再失敗時當成空音檔（外殼同樣不出聲）。
        let pcm = self
            .pcm
            .entry(sound.encoded.clone())
            .or_insert_with(|| Arc::new(decode_pcm(&sound.encoded).unwrap_or_default()))
            .clone();
        self.next += 1;
        self.voices.insert(self.next, Playing { pcm, pos: 0, looping });
        self.next
    }

    fn stop(&mut self, handle: &u64) {
        self.voices.remove(handle);
    }

    fn finished(&self, handle: &u64) -> bool {
        self.voices.get(handle).is_some_and(|p| !p.looping && p.pos >= p.pcm.len())
    }
}

impl VirtualAudio {
    /// 推進一個顯示幀，回傳 BGM 與其餘音軌（交錯 i32 累加值）。
    fn advance(&mut self, bgm_handles: &std::collections::BTreeSet<u64>) -> (Vec<i32>, Vec<i32>) {
        let n = SAMPLES_PER_FRAME * 2;
        let (mut bgm, mut sfx) = (vec![0i32; n], vec![0i32; n]);
        for (handle, p) in &mut self.voices {
            let out = if bgm_handles.contains(handle) { &mut bgm } else { &mut sfx };
            for slot in out.iter_mut() {
                if p.pos >= p.pcm.len() {
                    if p.looping && !p.pcm.is_empty() {
                        p.pos = 0;
                    } else {
                        break;
                    }
                }
                *slot += i32::from(p.pcm[p.pos]);
                p.pos += 1;
            }
        }
        (bgm, sfx)
    }
}

fn s16le(samples: &[i32]) -> Vec<u8> {
    samples.iter().flat_map(|&s| (s.clamp(i16::MIN.into(), i16::MAX.into()) as i16).to_le_bytes()).collect()
}

struct AudioOut {
    bgm: std::io::BufWriter<std::fs::File>,
    sfx: std::io::BufWriter<std::fs::File>,
    events: std::io::BufWriter<std::fs::File>,
}

fn keys_of(v: &Value) -> Result<std::collections::BTreeSet<fd2_game::game::Key>, String> {
    let mut keys = std::collections::BTreeSet::new();
    if let Some(list) = v.get("keys") {
        for k in list.as_array().ok_or("keys 不是陣列")? {
            let name = k.as_str().ok_or("keys 的元素不是字串")?;
            keys.insert(key_by_name(name).ok_or(format!("不認得的鍵 {name}"))?);
        }
    }
    Ok(keys)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert!(args.len() == 2 || args.len() == 3, "用法：fd2_record <影格輸出（原始 RGB24 1920×1200）> [音訊輸出目錄]");
    assert!(std::env::var_os("FD2_CAMPAIGN").is_some(), "FD2_CAMPAIGN 要明確設定（外殼由 bin/fd2 補預設值）");
    let mut video = std::io::BufWriter::with_capacity(1 << 24, std::fs::File::create(&args[1]).expect("開啟影格輸出"));
    let mut audio_out = args.get(2).map(|dir| {
        let dir = std::path::Path::new(dir);
        std::fs::create_dir_all(dir).expect("建立音訊輸出目錄");
        let open = |name: &str| std::io::BufWriter::new(std::fs::File::create(dir.join(name)).expect("開啟音訊輸出"));
        AudioOut { bgm: open("bgm.s16le"), sfx: open("sfx.s16le"), events: open("audio-events.jsonl") }
    });
    let mut sync: VoiceSync<u64> = VoiceSync::default();
    let mut backend = VirtualAudio::default();
    let lut = Lut::new();
    let mut runner = PlayerRunner::load();
    if !runner.load_error().is_empty() {
        eprintln!("loadGame：{}", runner.load_error());
    }
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let mut frame_index: u64 = 0;
    let mut captured: u64 = 0;
    let mut last: Option<FrameLayers> = None;
    for line in std::io::stdin().lock().lines() {
        let line = line.expect("讀指令");
        if line.trim().is_empty() {
            continue;
        }
        let reply = (|| -> Result<Value, String> {
            let cmd: Value = serde_json::from_str(&line).map_err(|e| format!("指令 JSON：{e}"))?;
            if cmd.get("quit").is_some() {
                return Ok(json!({"quit": true}));
            }
            if let Some(path) = cmd.get("still") {
                let path = path.as_str().ok_or("still 不是字串")?;
                let frame = last.as_ref().ok_or("還沒有畫過任何一幀")?;
                let rgb = compose(frame, &lut);
                let mut file = std::fs::File::create(path).map_err(|e| format!("{path}：{e}"))?;
                write!(file, "P6\n{OUT_W} {OUT_H}\n255\n").map_err(|e| e.to_string())?;
                file.write_all(&rgb).map_err(|e| e.to_string())?;
                return Ok(json!({"still": path, "frame": frame_index}));
            }
            let keys = keys_of(&cmd)?;
            // 預設是有焦點的視窗、滑鼠在視窗外（外殼在游標不在視窗內時給 (-1, -1)），即只用鍵盤的玩家。
            let cursor = match cmd.get("cursor") {
                Some(c) => (c[0].as_i64().ok_or("cursor[0]")?, c[1].as_i64().ok_or("cursor[1]")?),
                None => (-1, -1),
            };
            let raw = RawInputState {
                keys,
                cursor,
                mouse_left: cmd.get("mouse_left").and_then(Value::as_bool).unwrap_or(false),
                devices: fd2_game::game::RawDevices {
                    focused: cmd.get("focused").and_then(Value::as_bool).unwrap_or(true),
                    ..Default::default()
                },
                ..Default::default()
            };
            let tps = runner.ticks_per_second();
            let updates = match cmd.get("updates") {
                Some(u) => u.as_u64().ok_or("updates 不是正整數")?,
                None => u64::try_from(tps / 60).map_err(|_| format!("ticks_per_second {tps}"))?.max(1),
            };
            let t0 = std::time::Instant::now();
            for _ in 0..updates {
                match runner.update(&raw)? {
                    RunnerStep::Continue => {}
                    RunnerStep::Terminated => return Ok(json!({"terminated": true, "frame": frame_index})),
                }
            }
            let _ = runner.take_fullscreen_request();
            let t1 = std::time::Instant::now();
            let frame = draw_frame(&mut runner)?;
            let t2 = std::time::Instant::now();
            let capture = cmd.get("capture").and_then(Value::as_bool).unwrap_or(false);
            // 外殼的音訊同步在 Update 之後；新請求從這一幀開始發聲。
            let sources: BTreeMap<u64, String> =
                runner.audio_voices_mut().iter().map(|(_, v)| (v.serial, v.source.clone())).collect();
            let report = sync.sync(runner.audio_voices_mut(), &mut backend);
            let bgm_handles = sync.active.values().filter(|a| a.slot == VoiceSlot::Bgm).map(|a| a.handle).collect();
            let (bgm, sfx) = backend.advance(&bgm_handles);
            if let Some(out) = audio_out.as_mut() {
                let at = json!({"frame": frame_index, "captured_index": if capture { Some(captured) } else { None }});
                for (slot, serial) in &report.started {
                    let row = json!({"event": "start", "at": at, "slot": format!("{slot:?}"), "serial": serial,
                        "source": sources.get(serial)});
                    writeln!(out.events, "{row}").map_err(|e| e.to_string())?;
                }
                for (kind, list) in [("finish", &report.finished), ("stop", &report.stopped)] {
                    for serial in list {
                        writeln!(out.events, "{}", json!({"event": kind, "at": at, "serial": serial}))
                            .map_err(|e| e.to_string())?;
                    }
                }
                for (serial, err) in &report.rejected {
                    let row = json!({"event": "rejected", "at": at, "serial": serial, "error": err,
                        "source": sources.get(serial)});
                    writeln!(out.events, "{row}").map_err(|e| e.to_string())?;
                }
                if capture {
                    out.bgm.write_all(&s16le(&bgm)).map_err(|e| e.to_string())?;
                    out.sfx.write_all(&s16le(&sfx)).map_err(|e| e.to_string())?;
                }
            }
            let mut compose_ms = 0.0;
            let mut write_ms = 0.0;
            if capture {
                let t3 = std::time::Instant::now();
                let rgb = compose(&frame, &lut);
                let t4 = std::time::Instant::now();
                video.write_all(&rgb).map_err(|e| format!("寫影格：{e}"))?;
                compose_ms = (t4 - t3).as_secs_f64() * 1e3;
                write_ms = t4.elapsed().as_secs_f64() * 1e3;
                captured += 1;
            }
            let progress = runner.progress();
            let state = json!({
                "frame": frame_index, "game_frame": runner.game_frame(), "title_phase": progress.0, "node": progress.1,
                "tps": tps, "captured": captured, "hd_world": frame.world.is_some(), "layers": frame.layers.len(),
                "portrait": frame.portrait.is_some(), "panel": frame.panel.is_some(),
                "ms": [(t1 - t0).as_secs_f64() * 1e3, (t2 - t1).as_secs_f64() * 1e3, compose_ms, write_ms],
            });
            frame_index += 1;
            last = Some(frame);
            Ok(state)
        })();
        let (reply, stop) = match reply {
            Ok(v) => {
                let stop = v.get("quit").is_some() || v.get("terminated").is_some();
                (v, stop)
            }
            Err(e) => (json!({"error": e}), false),
        };
        writeln!(out, "{reply}").expect("寫回覆");
        out.flush().expect("寫回覆");
        if stop {
            break;
        }
    }
    video.flush().expect("寫影格");
    if let Some(mut out) = audio_out {
        for w in [&mut out.bgm, &mut out.sfx, &mut out.events] {
            w.flush().expect("寫音訊");
        }
    }
}
