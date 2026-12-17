//! Bevy 外殼（R5 階段 4，r5w）：視窗、畫格呈現與輸入。
//!
//! 每個顯示幀照 Ebiten `updateFrameImpl`（`internal/ui/context.go:93`）：讀一次實體輸入，跑 N 次 `Update`
//! （N 由 [`EbitenClock`] 依 `60 × speed` TPS 算出，每次都用同一份輸入），再畫一次 640×400 CPU 畫格（每幀先清空）。
//! 畫格上傳成貼圖，以整數倍最近鄰放大置中（[`crate::video`]）。
//!
//! 設 `FD2_APP_SCRIPT=<腳本>`、`FD2_APP_OUT=<目錄>` 時改由腳本驅動（[`crate::script`]）：每個顯示幀的 `Update` 次數與
//! 按鍵由腳本決定，按鍵與觸控以 Bevy 的 `KeyboardInput`／`TouchInput` 訊息注入，走與實體鍵盤相同的路徑；每個顯示幀的
//! CPU 畫格雜湊寫到 `frames.jsonl`，腳本的 `shot` 截取視窗並逐像素核對（結果寫到 `shots.jsonl`）。截圖期間不前進遊戲、
//! 不重畫，視窗持續顯示同一張畫格。腳本只有按鍵與觸控，所以腳本模式不讀實體滑鼠與手把（視窗焦點當成沒有），
//! 兩個驅動端的輸入相同。
//!
//! R5 階段 4（r5i）：滑鼠右鍵、滾輪、視窗焦點與手把（Bevy 內建的 gilrs 支援）也放進 [`PhysicalSnapshot`]；F12 設定面板
//! 開著時，把 `fd2-game` 畫好的 1920×1200 疊層以線性濾鏡縮成畫格大小，疊在畫格上（Go `drawControlsPanel` 的最後一步）。
//!
//! R5 階段 5（r5g）：`--renderer=gpu` 或 `FD2_RENDERER=gpu` 時畫格改由 GPU 合成（[`crate::gpu_shell`]），預設 CPU。腳本模式
//! 在 GPU 模式下照樣寫 `frames.jsonl`（雜湊取自 GPU 讀回），另寫 `timing.jsonl`（兩種模式都寫）。

use fd2_formats::platform::Instant;
use std::collections::{BTreeSet, VecDeque};
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use bevy::asset::RenderAssetUsages;
use bevy::audio::{AudioPlayer, AudioSink};
use bevy::image::ImageSampler;
use bevy::input::ButtonState;
use bevy::input::gamepad::{AxisSettings, Gamepad, GamepadAxis, GamepadSettings};
use bevy::input::keyboard::{Key as BevyKey, KeyboardInput, NativeKey};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bevy::window::{MonitorSelection, PresentMode, PrimaryWindow, WindowMode, WindowResolution};
use bevy::winit::{UpdateMode, WinitSettings};
use fd2_game::game::{
    AudioVoice, EngineStats, Key as GameKey, PerformanceSnapshot, PerformanceTrace, Picture, RawDevices, VoiceSlot,
    WINDOW_PANEL_DEPTH, WINDOW_PORTRAIT_DEPTH, WindowLayer, WindowLayerBand, WindowPortrait, display_list,
    performance_report_path, window_layer_depths,
};
use fd2_game::{PlayerRunner, RunnerStep};
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::audio::{Fd2AudioPlugin, Fd2Sound, GameAudioHost};
use crate::clock::EbitenClock;
use crate::gpu_shell::{Renderer, ShellGpu, requested_renderer};
use crate::input::{Bindings, PhysicalInput, PhysicalSnapshot, gamepad_snapshot};
use crate::script::{Script, frame_record};
use crate::video::{LOGICAL_H, LOGICAL_W, Letterbox, centered_game, expected_window, letterbox, opaque_rgba};

/// 截圖前等幾個顯示幀（讓貼圖上傳與管線化繪圖跑完）。
const SHOT_SETTLE_FRAMES: u32 = 3;
/// 腳本開始前等幾個顯示幀（視窗建立、大小穩定）。
const SCRIPT_WARMUP_FRAMES: u32 = 10;

/// Bevy 的 non-send 資源：`Game` 有不是 `Sync` 的 callback（`indexedmap` 的 `FrameInput`），所有系統都在主執行緒存取。
struct Shell {
    pending_taps: PendingTaps,
    runner: PlayerRunner,
    bindings: Bindings,
    clock: EbitenClock,
    started: Instant,
    image: Handle<Image>,
    sprite: Option<Entity>,
    hd_world_image: Handle<Image>,
    hd_world_sprite: Option<Entity>,
    hd_world_source: Option<Arc<Picture>>,
    hd_portrait: Option<WindowOverlaySprite>,
    /// 設施場景、面板與 HD 文字等另外貼的 HD 圖層（`WindowLayer`）用的精靈池。
    layer_sprites: Vec<WindowOverlaySprite>,
    /// 上一幀上傳的原版畫格是否保留透明（HD 世界或下層 HD 圖層要從透明處透出來）。
    // GPU 直接覆寫同一張貼圖時，上一份 CPU 像素已不能用來判定是否可省略上傳。
    cpu_texture_alpha: Option<bool>,
    /// r5i：設定面板疊層的貼圖、精靈與目前上傳的面板狀態。
    panel_image: Handle<Image>,
    panel_sprite: Option<Entity>,
    panel_key: Option<String>,
    poster_sprites: Option<[PosterSprite; 2]>,
    poster_scenery: Handle<Image>,
    poster_scenery_source: Option<Arc<Picture>>,
    script: Option<ScriptRun>,
    /// 上一個顯示幀畫好的 CPU 畫格（截圖核對用）。
    last_frame: Vec<u8>,
    fullscreen: bool,
    /// R5 r5g：要求 GPU 合成時的狀態。
    gpu: Option<ShellGpu>,
    /// 上一個 `drive` 開始的時間（`timing.jsonl` 的幀間隔）。
    last_drive: Option<Instant>,
    /// `FD2_FRAME_TIMING=1` 時的每幀耗時統計（只觀測，不影響繪製）。
    frame_timing: Option<FrameTiming>,
    /// `FD2_PERFORMANCE_REPORT=<路徑>` 時的效能觀測（Go `performanceTrace`，`performance_trace.go`）。
    performance: Option<PerformanceTrace>,
}

struct PosterSprite {
    picture: Handle<Image>,
    front: Entity,
    background: Entity,
    cached: Option<Arc<Picture>>,
}

struct WindowOverlaySprite {
    image: Handle<Image>,
    entity: Entity,
    cached: Option<(Arc<Picture>, f32)>,
}

impl GameAudioHost for Shell {
    fn audio_voices(&mut self) -> Vec<(VoiceSlot, &mut AudioVoice)> {
        self.runner.audio_voices_mut()
    }
}

/// R5 r5g：GPU 模式下還沒讀回的顯示幀（讀回後照順序寫 `frames.jsonl`）。
struct PendingFrame {
    id: u64,
    index: usize,
    updates: u32,
    game_frame: i64,
    progress: (String, String),
    timing: serde_json::Value,
}

struct ScriptRun {
    script: Script,
    out: PathBuf,
    next: usize,
    warmup: u32,
    shot: ShotState,
    injected_keys: BTreeSet<GameKey>,
    injected_touches: BTreeSet<u64>,
    frames: fd2_formats::vfs::File,
    shots: fd2_formats::vfs::File,
    shot_failures: usize,
    /// R5 r5g：每個顯示幀的時間（毫秒）。
    timing: fd2_formats::vfs::File,
    pending: VecDeque<PendingFrame>,
}

enum ShotState {
    Idle,
    Settle { name: String, frames: u32 },
    Pending { name: String, slot: Arc<Mutex<Option<Image>>> },
}

fn now_ns(started: Instant) -> i64 {
    started.elapsed().as_nanos() as i64
}

/// 外殼入口。`applyPackagedPlayerDefaults` 由 `bin/fd2.rs` 先處理。
pub fn run() -> AppExit {
    let env = |key: &str| std::env::var(key).ok().filter(|v| !v.is_empty());
    let script = match (env("FD2_APP_SCRIPT"), env("FD2_APP_OUT")) {
        (Some(path), Some(out)) => {
            let raw = fd2_formats::vfs::read_to_string(&path).unwrap_or_else(|e| panic!("讀腳本 {path}：{e}"));
            let script = crate::script::parse(&raw).unwrap_or_else(|e| panic!("{path}：{e}"));
            let out = PathBuf::from(out);
            fd2_formats::vfs::create_dir_all(out.join("shots")).expect("建立輸出目錄");
            Some((script, out))
        }
        (None, None) => None,
        _ => panic!("FD2_APP_SCRIPT 與 FD2_APP_OUT 要一起設定"),
    };
    let runner = PlayerRunner::load();
    if !runner.load_error().is_empty() {
        report_error(&format!("loadGame：{}", runner.load_error()));
    }
    // Go `main.go:13529`：`loadGame` 與海報、`SetTPS` 之後、開視窗（`RunGame`）之前開 `FD2_PERFORMANCE_REPORT`，
    // 失敗就結束（`log.Fatal`，結束碼 1）。起點時間因此不含載入。CPU 剖析失敗即關閉（`perf-cpu-profile`）。
    let performance = match performance_report_path(&|key| std::env::var(key).ok()) {
        Ok(None) => None,
        Ok(Some(path)) => match PerformanceTrace::open(std::path::Path::new(&path), Instant::now()) {
            Ok(trace) => Some(trace),
            Err(err) => {
                eprintln!("{err}");
                return AppExit::from_code(1);
            }
        },
        Err(err) => {
            eprintln!("{err}");
            return AppExit::from_code(1);
        }
    };
    let (w, h) = script.as_ref().map_or(((runner.layout().0 as u32) * 2, LOGICAL_H * 2), |(s, _)| s.window);
    let started = Instant::now();
    let script = script.map(|(script, out)| ScriptRun {
        frames: fd2_formats::vfs::File::create(out.join("frames.jsonl")).expect("frames.jsonl"),
        shots: fd2_formats::vfs::File::create(out.join("shots.jsonl")).expect("shots.jsonl"),
        timing: fd2_formats::vfs::File::create(out.join("timing.jsonl")).expect("timing.jsonl"),
        script,
        out,
        next: 0,
        warmup: 0,
        shot: ShotState::Idle,
        injected_keys: BTreeSet::new(),
        injected_touches: BTreeSet::new(),
        shot_failures: 0,
        pending: VecDeque::new(),
    });
    let args: Vec<String> = std::env::args().skip(1).collect();
    let renderer =
        requested_renderer(&args, std::env::var("FD2_RENDERER").ok().as_deref()).unwrap_or_else(|e| panic!("{e}"));
    let shell = Shell {
        runner,
        bindings: Bindings::ebiten(),
        clock: EbitenClock::new(now_ns(started)),
        started,
        image: Handle::default(),
        sprite: None,
        hd_world_image: Handle::default(),
        hd_world_sprite: None,
        hd_world_source: None,
        hd_portrait: None,
        layer_sprites: Vec::new(),
        cpu_texture_alpha: None,
        panel_image: Handle::default(),
        panel_sprite: None,
        panel_key: None,
        poster_sprites: None,
        poster_scenery: Handle::default(),
        poster_scenery_source: None,
        script,
        pending_taps: PendingTaps::default(),
        last_frame: Vec::new(),
        fullscreen: false,
        gpu: None,
        last_drive: None,
        frame_timing: std::env::var_os("FD2_FRAME_TIMING").is_some_and(|v| v == "1").then(FrameTiming::default),
        performance,
    };
    // 腳本模式不等垂直同步、視窗沒有焦點也連續更新：顯示幀與牆鐘無關（每幀的 Update 次數由腳本決定），
    // 只影響跑完腳本要多久。一般模式照 Bevy 預設（垂直同步，同 Ebiten 預設）。
    let scripted = shell.script.is_some();
    let present_mode = if scripted { PresentMode::AutoNoVsync } else { PresentMode::default() };
    let winit = if scripted {
        WinitSettings { focused_mode: UpdateMode::Continuous, unfocused_mode: UpdateMode::Continuous }
    } else {
        WinitSettings::default()
    };
    let mut app = App::new();
    // 管線同步編譯：Bevy 預設在全域的 Async Compute 執行緒池非同步編譯渲染管線，那個工作比 App 活得久，`main` 回傳後
    // 還握著 wgpu Instance 的最後參照。Mesa lavapipe 下它與主執行緒的 `exit()` 競爭：LLVM 已解構還在編譯（SIGSEGV）、
    // 在那個執行緒上 `vkDestroyInstance` 與 Mesa 的結束處理互等（卡住）、futex 錯誤（abort）。同步編譯後沒有活過 App
    // 的工作，裝置與 Instance 在 App 解構時於主執行緒釋放。收據：`work/rust-shot-segv-*-20261205`（修正前 153 次中
    // 16 次失敗，修正後 60 次全數正常）。Go／Ebiten 沒有對應的非同步編譯，行為不變。
    app.add_plugins(
        DefaultPlugins
            .set(ImagePlugin::default_nearest())
            .set(bevy::render::RenderPlugin { synchronous_pipeline_compilation: true, ..default() })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    // Go `main.go:13514`：`炎龍騎士團2 重製 (fd2_re <buildVersion>)`；Rust 版另標 `rust`。
                    title: format!("炎龍騎士團2 重製 (fd2_re rust {})", crate::BUILD_VERSION),
                    // Go `main.go:13513`：`SetWindowSize(logicalW*2, height*2)`，可調整大小。
                    resolution: WindowResolution::new(w, h),
                    resizable: true,
                    present_mode,
                    ..platform_window()
                }),
                ..default()
            }),
    )
    .insert_resource(ClearColor(Color::BLACK))
    .insert_resource(winit);
    // R5 r5g：GPU 模式接到渲染世界（不可用時 ShellGpu 記下原因，退回 CPU）。
    let mut shell = shell;
    if renderer == Renderer::Gpu {
        shell.gpu = Some(ShellGpu::install(&mut app));
    }
    app.add_plugins(Fd2AudioPlugin::<Shell>::default())
        .insert_non_send(shell)
        .add_systems(Startup, setup)
        .add_systems(First, inject_script_input)
        .add_systems(Update, (raw_gamepad_axes, drive).chain())
        .add_systems(Last, close_performance_trace)
        .run()
}

/// Go `performanceTrace.Close`（`main.go:13536` 的 `defer`）：正常結束（`ebiten.Termination`、視窗關閉）時補寫最後一段並關檔。
/// 錯誤結束（Go 的 `log.Fatal`）不執行 `defer`，所以只在 `AppExit::Success` 時關閉。
fn close_performance_trace(mut shell: NonSendMut<Shell>, mut exits: MessageReader<AppExit>) {
    if !exits.read().any(|exit| exit.is_success()) {
        return;
    }
    let shell = &mut *shell;
    if let Some(mut trace) = shell.performance.take() {
        let snapshot = || performance_snapshot(&shell.runner, &shell.clock, shell.gpu.as_ref());
        if let Err(err) = trace.close(Instant::now(), snapshot) {
            report_error(&format!("效能觀測結束：{err}"));
        }
    }
}

/// Go `sample` 取的引擎統計與遊戲計數。
fn performance_snapshot(runner: &PlayerRunner, clock: &EbitenClock, gpu: Option<&ShellGpu>) -> PerformanceSnapshot {
    PerformanceSnapshot {
        engine: EngineStats {
            actual_fps: clock.actual_fps(),
            actual_tps: clock.actual_tps(),
            graphics_library: graphics_library(gpu.and_then(|gpu| gpu.adapter.as_deref())),
        },
        probe: runner.performance_probe(),
    }
}

/// Go `ebiten.ReadDebugInfo(...).GraphicsLibrary.String()` 的對應：GPU 模式取轉接器 JSON 的 `backend`
/// （wgpu 的後端名稱，例如 `Vulkan`），其餘寫 `Unknown`（KNOWN_DIFFERENCES `perf-graphics-library`）。
fn graphics_library(adapter: Option<&str>) -> String {
    adapter
        .and_then(|json| serde_json::from_str::<serde_json::Value>(json).ok())
        .and_then(|value| value.get("backend").and_then(|backend| backend.as_str().map(str::to_owned)))
        .unwrap_or_else(|| "Unknown".to_string())
}

/// 視窗的平台預設值。桌面就是 `Window::default()`；網頁版（R7）接到 `index.html` 的畫布，並讓畫布跟著父元素縮放
/// （遊戲以整數倍放大置中，視窗大小改變時重新置中）。
fn platform_window() -> Window {
    #[cfg(target_arch = "wasm32")]
    {
        Window { canvas: Some("#fd2-canvas".into()), fit_canvas_to_parent: true, ..default() }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        default()
    }
}

/// 錯誤訊息：桌面寫 stderr，網頁版寫瀏覽器主控台（wasm32 的 stderr 沒有去處）。
fn report_error(message: &str) {
    fd2_game::run_log_printf(message);
    #[cfg(target_arch = "wasm32")]
    crate::web::error(message);
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{message}");
}

fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut shell: NonSendMut<Shell>,
    adapter: Option<Res<bevy::render::renderer::RenderAdapterInfo>>,
) {
    let shell = &mut *shell;
    if let Some(info) = adapter {
        fd2_game::run_log_printf(&format!("display adapter={}", crate::gpu::adapter_json(&info)));
    }
    commands.spawn(Camera2d);
    let image = Image::new_fill(
        Extent3d { width: LOGICAL_W, height: LOGICAL_H, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    shell.image = images.add(image);
    if let Some(gpu) = &shell.gpu {
        gpu.set_target(shell.image.id());
    }
    shell.sprite = Some(commands.spawn(Sprite::from_image(shell.image.clone())).id());
    let mut world = Image::new_fill(
        Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    world.sampler = ImageSampler::linear();
    {
        let image = images.add(world.clone());
        let entity = commands.spawn((Sprite::from_image(image.clone()), Visibility::Hidden)).id();
        shell.hd_portrait = Some(WindowOverlaySprite { image, entity, cached: None });
    }
    for _ in 0..WINDOW_LAYER_SPRITES {
        let image = images.add(world.clone());
        let entity = commands.spawn((Sprite::from_image(image.clone()), Visibility::Hidden)).id();
        shell.layer_sprites.push(WindowOverlaySprite { image, entity, cached: None });
    }
    shell.hd_world_image = images.add(world);
    shell.hd_world_sprite =
        Some(commands.spawn((Sprite::from_image(shell.hd_world_image.clone()), Visibility::Hidden)).id());
    // r5i：設定面板疊層（Go 以 `ebiten.FilterLinear` 縮 1/3 疊到內容區）。
    let mut panel = Image::new_fill(
        Extent3d { width: 1920, height: 1200, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    panel.sampler = ImageSampler::linear();
    shell.panel_image = images.add(panel);
    shell.panel_sprite = Some(
        commands
            .spawn((
                Sprite::from_image(shell.panel_image.clone()),
                Transform::from_xyz(0.0, 0.0, 1.0),
                Visibility::Hidden,
            ))
            .id(),
    );
    let mut poster_image = Image::new_fill(
        Extent3d { width: 1, height: 1, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    poster_image.sampler = ImageSampler::linear();
    shell.poster_scenery = images.add(poster_image.clone());
    shell.poster_sprites = Some(std::array::from_fn(|_| {
        let picture = images.add(poster_image.clone());
        let front = commands.spawn((Sprite::from_image(picture.clone()), Visibility::Hidden)).id();
        let background =
            commands.spawn((Sprite::from_color(Color::srgb_u8(8, 19, 33), Vec2::ONE), Visibility::Hidden)).id();
        PosterSprite { picture, front, background, cached: None }
    }));
}

/// r5i：手把接上時把 Bevy 的搖桿死區與重新映射關掉（Bevy 預設 ±5% 死區、區間外線性放大），讀到的值與 Ebiten 的
/// `StandardGamepadAxisValue` 一樣是原值；防飄移死區由 `fd2-game` 照 Go 的 `stickDirection` 處理。
fn raw_gamepad_axes(mut pads: Query<&mut GamepadSettings, Added<Gamepad>>) {
    for mut settings in &mut pads {
        if let Ok(raw) = AxisSettings::new(-1.0, 0.0, 0.0, 1.0, 0.0) {
            settings.default_axis_settings = raw;
        }
    }
}

/// 腳本模式：把本顯示幀要按住的鍵與觸控寫成 Bevy 輸入訊息（`PreUpdate` 的輸入系統會讀）。按住的鍵每幀都重送
/// `Pressed`（已按住時不會產生新的「剛按下」），失去焦點清掉按鍵時也能恢復。
fn inject_script_input(
    mut shell: NonSendMut<Shell>,
    windows: Query<Entity, With<PrimaryWindow>>,
    mut keys: MessageWriter<KeyboardInput>,
    mut touches: MessageWriter<TouchInput>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let shell = &mut *shell;
    let Some(run) = shell.script.as_mut() else {
        return;
    };
    if run.warmup < SCRIPT_WARMUP_FRAMES {
        return;
    }
    let Some(frame) = run.script.frames.get(run.next) else {
        return;
    };
    let frame = frame.clone();
    let send = |keys: &mut MessageWriter<KeyboardInput>, key: GameKey, state: ButtonState| {
        let code =
            shell.bindings.keyboard_code_for(key).expect("腳本的鍵都有鍵盤對應（Alt 由 AltLeft／AltRight 組成）");
        keys.write(KeyboardInput {
            key_code: code,
            logical_key: BevyKey::Unidentified(NativeKey::Unidentified),
            state,
            text: None,
            repeat: false,
            window,
        });
    };
    for &key in &frame.keys {
        send(&mut keys, key, ButtonState::Pressed);
    }
    for &key in run.injected_keys.difference(&frame.keys) {
        send(&mut keys, key, ButtonState::Released);
    }
    run.injected_keys = frame.keys.clone();
    let mut active = BTreeSet::new();
    for &(id, x, y) in &frame.touches {
        let phase = if run.injected_touches.contains(&id) { TouchPhase::Moved } else { TouchPhase::Started };
        touches.write(TouchInput { phase, position: Vec2::new(x, y), window, force: None, id });
        active.insert(id);
    }
    for &id in run.injected_touches.difference(&active) {
        touches.write(TouchInput { phase: TouchPhase::Ended, position: Vec2::ZERO, window, force: None, id });
    }
    run.injected_touches = active;
}

// Bevy 系統的參數即依賴注入；拆開只會讓每幀的順序更難讀。
#[allow(clippy::too_many_arguments)]
fn drive(
    mut commands: Commands,
    mut shell: NonSendMut<Shell>,
    mut images: ResMut<Assets<Image>>,
    mut sprites: Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut key_events: MessageReader<KeyboardInput>,
    mut wheel_events: MessageReader<MouseWheel>,
    gamepads: Query<(Entity, &Gamepad, Option<&Name>)>,
    audio_sinks: Query<&AudioSink, With<AudioPlayer<Fd2Sound>>>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let (w, h, sf) = (window.physical_width(), window.physical_height(), window.scale_factor());
    let shell = &mut *shell;
    let side = shell.runner.poster_side_width();
    let lb = centered_game(w, h, side);

    // r5i：滾輪（Ebiten `Wheel()`：一格是 1，上為正）、焦點與手把。Bevy 的像素單位（觸控板）以 100 像素當一格
    // （KNOWN_DIFFERENCES `wheel-pixel-unit`）。腳本模式不讀（見模組文件）。
    let wheel_y: f64 = wheel_events
        .read()
        .map(|e| match e.unit {
            MouseScrollUnit::Line => e.y as f64,
            MouseScrollUnit::Pixel => e.y as f64 / 100.0,
        })
        .sum();
    let devices = if shell.script.is_some() {
        RawDevices::default()
    } else {
        let mut pads: Vec<_> = gamepads
            .iter()
            .map(|(entity, pad, name)| {
                let stick =
                    (pad.get(GamepadAxis::LeftStickX).unwrap_or(0.0), pad.get(GamepadAxis::LeftStickY).unwrap_or(0.0));
                gamepad_snapshot(entity.to_bits(), name.map_or("", |n| n.as_str()), |b| pad.pressed(b), stick)
            })
            .collect();
        pads.sort_by_key(|p| p.id);
        RawDevices { focused: window.focused, mouse_right: mouse.pressed(MouseButton::Right), wheel_y, pads }
    };

    // 實體輸入（座標換成實體像素）。
    let snap = PhysicalSnapshot {
        held: keys.get_pressed().map(|&c| PhysicalInput::Keyboard(c)).collect(),
        mouse_left: mouse.pressed(MouseButton::Left),
        cursor: window.cursor_position().map(|p| (p.x * sf, p.y * sf)),
        touches: touches.iter().map(|t| (t.id(), t.position().x * sf, t.position().y * sf)).collect(),
        chars: key_events
            .read()
            .filter(|e| e.state == ButtonState::Pressed)
            .filter_map(|e| e.text.as_ref())
            .flat_map(|t| t.chars().filter(|c| !c.is_control()).collect::<Vec<_>>())
            .collect(),
        devices,
    };

    // R5 r5g：先收 GPU 讀回的畫格（腳本模式照順序寫紀錄）。
    if let Err(e) = collect_gpu_results(shell) {
        eprintln!("{e}");
        exit.write(AppExit::from_code(4));
        return;
    }

    // 本顯示幀的 Update 次數。
    let use_gpu = shell.gpu.as_mut().is_some_and(ShellGpu::poll_status);
    let updates = match shell.script.as_mut() {
        None => {
            let tps = shell.runner.ticks_per_second();
            shell.clock.update_count(tps, now_ns(shell.started))
        }
        Some(run) => match step_script_state(
            run,
            &mut commands,
            shell.last_frame.as_slice(),
            &mut exit,
            shell.gpu.as_ref().is_none_or(ShellGpu::settled),
            || {
                let renderer =
                    shell.gpu.as_ref().map_or_else(|| json!({"requested": "cpu", "used": "cpu"}), ShellGpu::summary);
                // 測試以實際建立的播放裝置數核對音訊接線。
                (renderer, audio_sinks.iter().count())
            },
        ) {
            Some(updates) => updates,
            None => return,
        },
    };

    let mut raw = shell.bindings.logical_state(&snap, lb);
    if snap.cursor.is_none() {
        raw.cursor = (-1, -1);
    }
    if side != 0 {
        if let Some((x, _)) = snap.cursor {
            raw.cursor.0 = lb.game_x(x, raw.cursor.0);
        }
        for ((_, logical, _), &(_, physical, _)) in raw.touches.iter_mut().zip(&snap.touches) {
            *logical = lb.game_x(physical, *logical);
        }
    }
    // 短按可能在兩次 Update 之間已放開。保留按下當下的邏輯位置，視窗旋轉不重算。
    let held_count = raw.touches.len();
    if shell.script.is_none() && window.focused {
        for touch in touches.iter_just_pressed() {
            let p = touch.position() * sf;
            let (x, y) = lb.to_logical(p.x, p.y);
            shell.pending_taps.0.insert(touch.id(), (if side == 0 { x } else { lb.game_x(p.x, x) }, y));
        }
        for touch in touches.iter_just_canceled() {
            shell.pending_taps.0.remove(&touch.id());
        }
        if updates > 0 {
            shell.pending_taps.append_released(&mut raw.touches);
        }
    } else {
        shell.pending_taps.0.clear();
    }
    let runner = &mut shell.runner;
    let t_frame = Instant::now();
    // 瀏覽器每個顯示幀只處理一組。加速或補跑 Update 時不重複載入。
    #[cfg(target_arch = "wasm32")]
    runner.advance_theme_frame();
    let mouse = (raw.cursor, raw.mouse_left);
    for i in 0..updates {
        // Ebiten `readInputState` 讀完就把滾輪歸零（`internal/ui/input.go`）：同一顯示幀只有第一次 Update 看得到滾輪。
        if i == 1 {
            raw.devices.wheel_y = 0.0;
            raw.touches.truncate(held_count);
        }
        if cfg!(any(target_os = "android", target_os = "ios")) {
            // 原生手機使用現有指標命中與確認路徑，工具列和海報仍收到觸控座標。
            (raw.cursor, raw.mouse_left) = mobile_pointer(mouse, &raw.touches);
        }
        // Go `performanceTrace.Update`：之前的寫入失敗就先回報，不再執行遊戲的 Update。
        if let Some(Err(err)) = shell.performance.as_ref().map(PerformanceTrace::pre_update) {
            report_error(&format!("Update：{err}"));
            exit.write(AppExit::from_code(1));
            return;
        }
        let step = runner.update(&raw);
        // 遊戲 Update 回錯誤或要求結束時，Go 同樣先計數、取樣才回傳。
        if let Some(trace) = shell.performance.as_mut() {
            trace.after_update(Instant::now(), || performance_snapshot(runner, &shell.clock, shell.gpu.as_ref()));
        }
        match step {
            Ok(RunnerStep::Continue) => {}
            Ok(RunnerStep::Terminated) => {
                exit.write(AppExit::Success);
                return;
            }
            Err(err) => {
                report_error(&format!("Update：{err}"));
                exit.write(AppExit::from_code(1));
                return;
            }
        }
    }
    if runner.take_fullscreen_request() {
        shell.fullscreen = !shell.fullscreen;
        window.mode = if shell.fullscreen {
            WindowMode::BorderlessFullscreen(MonitorSelection::Current)
        } else {
            WindowMode::Windowed
        };
    }
    let t_update = Instant::now();
    // Ebiten 每幀清空畫面後呼叫 Draw（`IsScreenClearedEveryFrame` 預設 true）。R5 r5g：GPU 模式錄成顯示清單（畫面目標
    // 同樣從全透明開始），交給渲染世界合成，不上傳 CPU 畫格。
    let use_gpu = use_gpu && (shell.script.is_some() || !runner.has_hd_window_layers());
    let mut hd_world = None;
    let mut layers = Vec::new();
    let (pix, gpu_id) = if use_gpu {
        shell.cpu_texture_alpha = None;
        let list = display_list::record(LOGICAL_W as i64, LOGICAL_H as i64, |screen| runner.draw(screen));
        let id = shell.gpu.as_mut().unwrap().submit(list, shell.script.is_some());
        (None, Some(id))
    } else {
        let mut screen = Picture::new_image(LOGICAL_W as i64, LOGICAL_H as i64);
        if shell.script.is_some() {
            runner.draw(&mut screen);
        } else {
            hd_world = runner.draw_window_layers(&mut screen);
            layers = runner.window_layers();
        }
        // HD 世界與介面是兩張貼圖。世界變動時，同一張介面仍可沿用。
        // 進出 HD 的當幀要重傳，因為兩側的 alpha 處理不同。
        let transparent = hd_world.is_some() || layers.iter().any(|layer| layer.band == WindowLayerBand::BelowGame);
        if !reuse_texture(shell.cpu_texture_alpha, transparent, &shell.last_frame, &screen.pix) {
            // last_frame 仍會更新。貼圖暫時取不到時，下一幀即使像素相同也要重傳。
            shell.cpu_texture_alpha = None;
            if let Some(mut image) = images.get_mut(&shell.image) {
                image.data = Some(if transparent { straight_alpha(&screen.pix) } else { opaque_rgba(&screen.pix) });
                shell.cpu_texture_alpha = Some(transparent);
            }
        }
        (Some(screen.pix), None)
    };
    let t_draw = Instant::now();
    let progress = runner.progress();
    let game_frame = runner.game_frame();
    #[cfg(target_arch = "wasm32")]
    {
        let (battle, cx, cy) = runner.battle_state();
        crate::web::publish_progress(&progress.0, &progress.1, game_frame, battle, (cx, cy));
        crate::web::poll_probe();
    }
    let lb = centered_game(w, h, shell.runner.poster_side_width());
    place_sprite(shell, &mut sprites, lb, w, h, sf);
    place_hd_world(shell, hd_world.as_ref(), &mut images, &mut sprites);
    place_window_overlays(shell, &mut images, &mut sprites);
    place_window_layers(shell, &layers, &mut images, &mut sprites);
    place_controls_panel(shell, &mut images, &mut sprites);
    place_posters(shell, &mut images, &mut sprites);
    let interval = shell.last_drive.map(|t| (t_frame - t).as_secs_f64() * 1e3);
    shell.last_drive = Some(t_frame);
    if let Some(run) = shell.script.as_mut() {
        let index = run.next;
        let timing = json!({
            "frame": index, "updates": updates, "renderer": if use_gpu { "gpu" } else { "cpu" },
            "update_ms": (t_update - t_frame).as_secs_f64() * 1e3,
            "draw_ms": (t_draw - t_update).as_secs_f64() * 1e3, "interval_ms": interval,
        });
        let pending = PendingFrame { id: gpu_id.unwrap_or(u64::MAX), index, updates, game_frame, progress, timing };
        match &pix {
            Some(pix) => write_frame(run, pending, pix, None),
            None => run.pending.push_back(pending),
        }
        if let Some(name) = run.script.frames[index].shot.clone() {
            run.shot = ShotState::Settle { name, frames: SHOT_SETTLE_FRAMES };
        }
        run.next += 1;
    }
    if let Some(timing) = shell.frame_timing.as_mut() {
        timing.record(
            t_frame,
            (t_update - t_frame).as_secs_f64() * 1e3,
            (t_draw - t_update).as_secs_f64() * 1e3,
            t_draw.elapsed().as_secs_f64() * 1e3,
            hd_world.is_some(),
        );
    }
    // Go `performanceTrace.Draw` 與 `DrawFinalScreen`：畫完計一次場景，交出畫面計一次最終繪製。Bevy 沒有
    // `DrawFinalScreen` 的掛鉤，改在這一幀的畫面交給渲染世界之後計數（KNOWN_DIFFERENCES `perf-final-draw`）。
    if let Some(trace) = shell.performance.as_mut() {
        trace.record_draw(shell.runner.performance_scene());
        trace.record_final_screen();
    }
    if let Some(pix) = pix {
        shell.last_frame = pix;
    }
}

/// 每 60 幀輸出一次 update／draw／放置（含貼圖上傳準備）的平均與最大毫秒；單幀合計超過 50 ms 另記一行。
/// `interval` 是相鄰兩次進入本系統的牆鐘間隔，含 Bevy 繪製與呈現；實體輸入每個間隔取樣一次，
/// 按下與放開落在同一間隔內的點擊不會被看到。
#[derive(Default)]
struct FrameTiming {
    frames: u64,
    window: [(f64, f64); 3],
    interval: (f64, f64),
    last_start: Option<Instant>,
    count: u32,
    hd: u32,
}

impl FrameTiming {
    fn record(&mut self, start: Instant, update: f64, draw: f64, place: f64, hd: bool) {
        self.frames += 1;
        let interval = self.last_start.replace(start).map_or(0.0, |last| (start - last).as_secs_f64() * 1e3);
        self.interval.0 += interval;
        self.interval.1 = self.interval.1.max(interval);
        if update + draw + place > 50.0 {
            eprintln!(
                "[frame-timing] slow frame={} update={update:.1} draw={draw:.1} place={place:.1} hd={hd}",
                self.frames
            );
        }
        for (slot, value) in self.window.iter_mut().zip([update, draw, place]) {
            slot.0 += value;
            slot.1 = slot.1.max(value);
        }
        self.count += 1;
        self.hd += u32::from(hd);
        if self.count == 60 {
            let [u, d, p] = self.window.map(|(sum, max)| (sum / 60.0, max));
            let rss = fd2_formats::vfs::read_to_string("/proc/self/status")
                .ok()
                .and_then(|s| {
                    s.lines()
                        .find(|l| l.starts_with("VmRSS:"))
                        .map(|l| l.split_whitespace().nth(1).unwrap_or("0").to_owned())
                })
                .and_then(|kib| kib.parse::<u64>().ok())
                .map_or(0, |kib| kib / 1024);
            let report = format!(
                "[frame-timing] frames={} hd={}/60 interval avg={:.1} max={:.1} update avg={:.1} max={:.1} draw avg={:.1} max={:.1} place avg={:.1} max={:.1} rss={rss}MiB",
                self.frames,
                self.hd,
                self.interval.0 / 60.0,
                self.interval.1,
                u.0,
                u.1,
                d.0,
                d.1,
                p.0,
                p.1
            );
            eprintln!("{report}");
            fd2_game::run_log_printf(&report);
            *self = FrameTiming { frames: self.frames, last_start: self.last_start, ..Default::default() };
        }
    }
}

fn place_posters(
    shell: &mut Shell,
    images: &mut Assets<Image>,
    sprites: &mut Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let game =
        shell.sprite.and_then(|e| sprites.get(e).ok()).and_then(|(s, t, _)| Some((s.custom_size?, t.translation)));
    let side = shell.runner.poster_side_width();
    let scenery = shell.runner.poster_scenery();
    if let Some((source, _)) = &scenery {
        if shell.poster_scenery_source.as_ref().is_none_or(|last| !Arc::ptr_eq(last, source))
            && let Some(mut image) = images.get_mut(&shell.poster_scenery)
        {
            image.texture_descriptor.size =
                Extent3d { width: source.width as u32, height: source.height as u32, depth_or_array_layers: 1 };
            image.data = Some(opaque_rgba(source.read_pixels()));
            shell.poster_scenery_source = Some(source.clone());
        }
    } else {
        shell.poster_scenery_source = None;
    }
    let layers = shell.runner.poster_sides();
    let Some(sides) = &mut shell.poster_sprites else { return };
    for (index, poster) in sides.iter_mut().enumerate() {
        let (Some((layers, opacity)), Some((game_size, center))) = (layers, game) else {
            poster.cached = None;
            for entity in [poster.front, poster.background] {
                if let Ok((_, _, mut visibility)) = sprites.get_mut(entity)
                    && *visibility != Visibility::Hidden
                {
                    *visibility = Visibility::Hidden;
                }
            }
            continue;
        };
        let source = &layers[index];
        if poster.cached.as_ref().is_none_or(|last| !Arc::ptr_eq(last, source))
            && let Some(mut image) = images.get_mut(&poster.picture)
        {
            image.texture_descriptor.size =
                Extent3d { width: source.width as u32, height: source.height as u32, depth_or_array_layers: 1 };
            image.data = Some(straight_alpha(source.read_pixels()));
            poster.cached = Some(source.clone());
        }
        let size = Vec2::new(game_size.x * side as f32 / LOGICAL_W as f32, game_size.y);
        let distance = (game_size.x + size.x) * 0.5;
        let x = center.x + if index == 0 { -distance } else { distance };
        for (entity, depth) in [(poster.front, -2.0), (poster.background, -3.0)] {
            if let Ok((mut sprite, mut transform, mut visibility)) = sprites.get_mut(entity) {
                if sprite.custom_size != Some(size) {
                    sprite.custom_size = Some(size);
                }
                let position = Vec3::new(x, center.y, depth);
                if transform.translation != position {
                    transform.translation = position;
                }
                if entity == poster.front && sprite.color.alpha() != opacity {
                    sprite.color.set_alpha(opacity);
                }
                if entity == poster.background {
                    let (image, color, crop) = if let Some((_, bounds)) = &scenery {
                        let width = (bounds.max.x - bounds.min.x) * i64::from(side) / i64::from(LOGICAL_W);
                        let x = if index == 0 { bounds.min.x } else { bounds.max.x - width };
                        let crop = Rect::new(x as f32, bounds.min.y as f32, (x + width) as f32, bounds.max.y as f32);
                        (shell.poster_scenery.clone(), Color::WHITE, Some(crop))
                    } else {
                        (Handle::default(), Color::srgb_u8(8, 19, 33), None)
                    };
                    if sprite.image != image || sprite.color != color || sprite.rect != crop {
                        sprite.image = image;
                        sprite.color = color;
                        sprite.rect = crop;
                        sprite.flip_x = crop.is_some();
                    }
                }
                if *visibility != Visibility::Visible {
                    *visibility = Visibility::Visible;
                }
            }
        }
    }
}

/// 寫一個顯示幀的 `frames.jsonl` 與 `timing.jsonl`。
fn write_frame(run: &mut ScriptRun, f: PendingFrame, pix: &[u8], gpu_ms: Option<f64>) {
    writeln!(run.frames, "{}", frame_record(f.index, f.updates, pix, f.game_frame, &f.progress)).expect("frames.jsonl");
    let mut timing = f.timing;
    timing["gpu_ms"] = json!(gpu_ms);
    writeln!(run.timing, "{timing}").expect("timing.jsonl");
}

/// R5 r5g：收 GPU 讀回的畫格，照順序寫紀錄。腳本模式下 GPU 合成失敗回錯誤（驗證不退回 CPU）；一般模式失敗時
/// `ShellGpu` 下一幀起改用 CPU。
fn collect_gpu_results(shell: &mut Shell) -> Result<(), String> {
    let Some(gpu) = shell.gpu.as_ref() else {
        return Ok(());
    };
    for result in gpu.take_results() {
        let Some(run) = shell.script.as_mut() else {
            if let Err(e) = result.pix {
                eprintln!("GPU 合成失敗，改用 CPU 合成：{e}");
                fd2_game::run_log_printf(&format!("GPU 合成失敗，改用 CPU 合成：{e}"));
            }
            continue;
        };
        let pix = result.pix.map_err(|e| format!("GPU 合成第 {} 份清單：{e}", result.id))?;
        let pending = run.pending.pop_front().ok_or("GPU 讀回沒有對應的顯示幀")?;
        if pending.id != result.id {
            return Err(format!("GPU 讀回順序不對：預期 {}，收到 {}", pending.id, result.id));
        }
        write_frame(run, pending, &pix, Some(result.gpu_ms));
        shell.last_frame = pix;
    }
    Ok(())
}

/// 腳本模式的每幀狀態：回傳本幀要跑的 `Update` 次數；`None` 表示本幀不前進（暖機、截圖中或已結束）。
fn step_script_state(
    run: &mut ScriptRun,
    commands: &mut Commands,
    last_frame: &[u8],
    exit: &mut MessageWriter<AppExit>,
    gpu_settled: bool,
    diagnostics: impl FnOnce() -> (serde_json::Value, usize),
) -> Option<u32> {
    // R5 r5g：GPU 模式等合成器狀態確定（可用或退回 CPU）才開始腳本。
    if run.warmup < SCRIPT_WARMUP_FRAMES || !gpu_settled {
        run.warmup = run.warmup.saturating_add(1);
        return None;
    }
    match std::mem::replace(&mut run.shot, ShotState::Idle) {
        ShotState::Idle => {}
        ShotState::Settle { name, frames } if frames > 0 => {
            run.shot = ShotState::Settle { name, frames: frames - 1 };
            return None;
        }
        // R5 r5g：GPU 模式等這一幀讀回（`last_frame` 更新）才截圖。
        ShotState::Settle { name, frames } if !run.pending.is_empty() => {
            run.shot = ShotState::Settle { name, frames };
            return None;
        }
        ShotState::Settle { name, .. } => {
            let slot = Arc::new(Mutex::new(None));
            let sink = slot.clone();
            commands
                .spawn(Screenshot::primary_window())
                .observe(save_to_disk(run.out.join("shots").join(format!("{name}.png"))))
                .observe(move |captured: On<ScreenshotCaptured>| {
                    *sink.lock().unwrap() = Some(captured.image.clone());
                });
            run.shot = ShotState::Pending { name, slot };
            return None;
        }
        ShotState::Pending { name, slot } => {
            let captured = slot.lock().unwrap().take();
            match captured {
                None => {
                    run.shot = ShotState::Pending { name, slot };
                    return None;
                }
                Some(image) => record_shot(run, &name, &image, last_frame),
            }
            return None;
        }
    }
    if run.next >= run.script.frames.len() {
        if !run.pending.is_empty() {
            return None;
        }
        let (renderer, audio_sinks) = diagnostics();
        let summary = json!({
            "schema": "fd2-app-run/1", "frames": run.next,
            "shots": run.script.frames.iter().filter(|f| f.shot.is_some()).count(), "shot_failures": run.shot_failures,
            "renderer": renderer,
            "audio_sinks": audio_sinks,
        });
        fd2_formats::vfs::write(run.out.join("summary.json"), serde_json::to_vec_pretty(&summary).unwrap())
            .expect("summary.json");
        exit.write(if run.shot_failures == 0 { AppExit::Success } else { AppExit::from_code(3) });
        return None;
    }
    Some(run.script.frames[run.next].updates)
}

/// 截圖核對：視窗畫面要等於上一張 CPU 畫格的整數倍最近鄰放大（畫格外黑色）。另把 CPU 畫格存成
/// `shots/<名稱>.rgba`（640×400、alpha 255）給外部工具獨立核對。
fn record_shot(run: &mut ScriptRun, name: &str, image: &Image, last_frame: &[u8]) {
    let (w, h) = (image.width(), image.height());
    let format = image.texture_descriptor.format;
    let data = image.data.clone().unwrap_or_default();
    let bgra = matches!(format, TextureFormat::Bgra8UnormSrgb | TextureFormat::Bgra8Unorm);
    let rgba_ok = bgra || matches!(format, TextureFormat::Rgba8UnormSrgb | TextureFormat::Rgba8Unorm);
    let mut shot = data.clone();
    if bgra {
        for px in shot.as_chunks_mut::<4>().0 {
            px.swap(0, 2);
        }
    }
    let frame = opaque_rgba(last_frame);
    fd2_formats::vfs::write(run.out.join("shots").join(format!("{name}.rgba")), &frame).expect("寫 CPU 畫格");
    let expected = expected_window(&frame, w, h);
    let sha = |b: &[u8]| -> String { Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect() };
    let (mut diff, mut first) = (0u64, None);
    if rgba_ok && shot.len() == expected.len() {
        for (i, (a, b)) in shot.as_chunks::<4>().0.iter().zip(expected.as_chunks::<4>().0).enumerate() {
            if a != b {
                diff += 1;
                first.get_or_insert(((i as u32) % w, (i as u32) / w));
            }
        }
    }
    let equal = rgba_ok && shot.len() == expected.len() && diff == 0;
    if !equal {
        run.shot_failures += 1;
    }
    let lb: Letterbox = letterbox(w, h);
    let line = json!({
        "name": name, "frame": run.next - 1, "window": [w, h], "scale": lb.scale, "offset": [lb.ox, lb.oy],
        "format": format!("{format:?}"), "bytes": data.len(), "equal": equal, "diff_pixels": diff, "first_diff": first,
        "cpu_rgba_sha256": sha(last_frame), "expected_sha256": sha(&expected), "shot_rgba_sha256": sha(&shot),
    });
    writeln!(run.shots, "{line}").expect("shots.jsonl");
}

/// r5i：設定面板開著時，把疊層上傳成貼圖（面板狀態變了才重傳；預乘 alpha 換成 Bevy 精靈用的直接 alpha），擺在畫格
/// 同一個位置與大小、畫在畫格上面；面板關著時隱藏。
fn place_hd_world(
    shell: &mut Shell,
    world: Option<&Arc<Picture>>,
    images: &mut Assets<Image>,
    sprites: &mut Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let game = shell.sprite.and_then(|e| sprites.get(e).ok()).map(|(sprite, t, _)| (sprite.custom_size, t.translation));
    let Some((mut sprite, mut transform, mut visibility)) = shell.hd_world_sprite.and_then(|e| sprites.get_mut(e).ok())
    else {
        return;
    };
    let (Some(world), Some((size, translation))) = (world, game) else {
        if *visibility != Visibility::Hidden {
            *visibility = Visibility::Hidden;
        }
        release_hidden_image(&mut shell.hd_world_source, images, &shell.hd_world_image);
        return;
    };
    if shell.hd_world_source.as_ref().is_none_or(|source| !Arc::ptr_eq(source, world))
        && let Some(mut image) = images.get_mut(&shell.hd_world_image)
    {
        image.texture_descriptor.size =
            Extent3d { width: world.width as u32, height: world.height as u32, depth_or_array_layers: 1 };
        image.data = Some(opaque_rgba(world.read_pixels()));
        shell.hd_world_source = Some(world.clone());
    }
    if sprite.custom_size != size {
        sprite.custom_size = size;
    }
    let position = Vec3::new(translation.x, translation.y, -1.0);
    if transform.translation != position {
        transform.translation = position;
    }
    if *visibility != Visibility::Visible {
        *visibility = Visibility::Visible;
    }
}

fn place_window_overlays(
    shell: &mut Shell,
    images: &mut Assets<Image>,
    sprites: &mut Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let game = shell
        .sprite
        .and_then(|e| sprites.get(e).ok())
        .and_then(|(sprite, t, _)| Some((sprite.custom_size?, t.translation)));
    let portrait = shell.script.is_none().then(|| shell.runner.window_portrait()).flatten();
    if let Some(target) = &mut shell.hd_portrait {
        place_window_overlay(target, portrait, WINDOW_PORTRAIT_DEPTH, game, images, sprites);
    }
}

/// 精靈池大小。整備名冊最多 30 位成員各一張 HD 人物，再加設施場景、城鎮游標與成功演出補丁，其餘留給面板與文字。
const WINDOW_LAYER_SPRITES: usize = 48;

/// 依 `WindowLayer` 清單擺放精靈：深度由 `window_layer_depths` 決定（Go `DrawFinalScreen` 的順序）。`BelowGame` 在 HD 世界
/// （z −1）與原版畫格（z 0）之間，`BelowPortrait` 在原版畫格與對話頭像（z 0.5）之間，`AboveGame` 在頭像與設定面板
/// （z 1）之間，同一層依清單順序往上疊。超過精靈池的圖層不畫並印一次訊息，不靜默丟棄。
fn place_window_layers(
    shell: &mut Shell,
    layers: &[WindowLayer],
    images: &mut Assets<Image>,
    sprites: &mut Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let game = shell
        .sprite
        .and_then(|e| sprites.get(e).ok())
        .and_then(|(sprite, t, _)| Some((sprite.custom_size?, t.translation)));
    if layers.len() > shell.layer_sprites.len() {
        // 逐幀都會走到這裡，只印一次。
        static WARNED: std::sync::Once = std::sync::Once::new();
        WARNED.call_once(|| eprintln!("HD 圖層 {} 張，超過精靈池 {} 張", layers.len(), shell.layer_sprites.len()));
    }
    let depths = window_layer_depths(layers);
    for (index, target) in shell.layer_sprites.iter_mut().enumerate() {
        let Ok((mut sprite, mut transform, mut visibility)) = sprites.get_mut(target.entity) else { continue };
        let (Some(layer), Some((size, origin))) = (layers.get(index), game) else {
            if *visibility != Visibility::Hidden {
                *visibility = Visibility::Hidden;
            }
            release_hidden_image(&mut target.cached, images, &target.image);
            continue;
        };
        if target.cached.as_ref().is_none_or(|(source, _)| !Arc::ptr_eq(source, &layer.image))
            && let Some(mut image) = images.get_mut(&target.image)
        {
            image.texture_descriptor.size = Extent3d {
                width: layer.image.width as u32,
                height: layer.image.height as u32,
                depth_or_array_layers: 1,
            };
            image.data = Some(straight_alpha(layer.image.read_pixels()));
            target.cached = Some((layer.image.clone(), 1.0));
        }
        let depth = depths[index];
        let (min, max) = (layer.rect.min, layer.rect.max);
        let scale = size / Vec2::new(LOGICAL_W as f32, LOGICAL_H as f32);
        let dimensions = Vec2::new((max.x - min.x) as f32, (max.y - min.y) as f32);
        let x = (min.x + max.x - LOGICAL_W as i64) as f32 * 0.5;
        let y = (LOGICAL_H as i64 - min.y - max.y) as f32 * 0.5;
        sprite.custom_size = Some(dimensions * scale);
        sprite.rect = layer.source.map(|r| Rect::new(r.min.x as f32, r.min.y as f32, r.max.x as f32, r.max.y as f32));
        let v = layer.brightness.clamp(0.0, 1.0);
        sprite.color = Color::srgb(v, v, v);
        transform.translation = Vec3::new(origin.x + x * scale.x, origin.y + y * scale.y, depth);
        *visibility = Visibility::Visible;
    }
}

/// 只在隱藏時清一次。保留把手與取樣器，重新顯示時由來源圖重建貼圖。
fn release_hidden_image<T>(source: &mut Option<T>, images: &mut Assets<Image>, handle: &Handle<Image>) {
    if source.take().is_some()
        && let Some(mut image) = images.get_mut(handle)
    {
        image.texture_descriptor.size = Extent3d { width: 1, height: 1, depth_or_array_layers: 1 };
        image.data = Some(vec![0; 4]);
    }
}

fn place_window_overlay(
    target: &mut WindowOverlaySprite,
    overlay: Option<WindowPortrait>,
    depth: f32,
    game: Option<(Vec2, Vec3)>,
    images: &mut Assets<Image>,
    sprites: &mut Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let Ok((mut sprite, mut transform, mut visibility)) = sprites.get_mut(target.entity) else { return };
    let (Some(overlay), Some((size, origin))) = (overlay, game) else {
        if *visibility != Visibility::Hidden {
            *visibility = Visibility::Hidden;
        }
        release_hidden_image(&mut target.cached, images, &target.image);
        return;
    };
    if target
        .cached
        .as_ref()
        .is_none_or(|(source, brightness)| !Arc::ptr_eq(source, &overlay.image) || *brightness != overlay.brightness)
        && let Some(mut image) = images.get_mut(&target.image)
    {
        image.texture_descriptor.size = Extent3d {
            width: overlay.image.width as u32,
            height: overlay.image.height as u32,
            depth_or_array_layers: 1,
        };
        image.data = Some(straight_alpha(&overlay.rgba()));
        target.cached = Some((overlay.image.clone(), overlay.brightness));
    }
    let (min, max) = (overlay.rect.min, overlay.rect.max);
    let scale = size / Vec2::new(LOGICAL_W as f32, LOGICAL_H as f32);
    let dimensions = Vec2::new((max.x - min.x) as f32, (max.y - min.y) as f32);
    let x = (min.x + max.x - LOGICAL_W as i64) as f32 * 0.5;
    let y = (LOGICAL_H as i64 - min.y - max.y) as f32 * 0.5;
    sprite.custom_size = Some(dimensions * scale);
    sprite.flip_x = overlay.mirror_x;
    transform.translation = Vec3::new(origin.x + x * scale.x, origin.y + y * scale.y, depth);
    *visibility = Visibility::Visible;
}

fn place_controls_panel(
    shell: &mut Shell,
    images: &mut Assets<Image>,
    sprites: &mut Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let game = shell.sprite.and_then(|e| sprites.get(e).ok()).map(|(s, t, _)| (s.custom_size, t.translation));
    let Some((mut sprite, mut transform, mut visibility)) = shell.panel_sprite.and_then(|e| sprites.get_mut(e).ok())
    else {
        return;
    };
    if shell.runner.video_menu_open() {
        let backend = graphics_library(shell.gpu.as_ref().and_then(|gpu| gpu.adapter.as_deref()));
        shell.runner.set_video_menu_stats(&backend, shell.clock.actual_fps());
    }
    let Some((key, surface)) = shell.runner.controls_panel_surface() else {
        if *visibility != Visibility::Hidden {
            *visibility = Visibility::Hidden;
        }
        shell.panel_key = None;
        return;
    };
    if shell.panel_key.as_deref() != Some(key) {
        if let Some(mut image) = images.get_mut(&shell.panel_image) {
            image.data = Some(straight_alpha(&surface.pix));
        }
        shell.panel_key = Some(key.to_string());
    }
    if let Some((size, translation)) = game {
        if sprite.custom_size != size {
            sprite.custom_size = size;
        }
        let t = Vec3::new(translation.x, translation.y, WINDOW_PANEL_DEPTH);
        if transform.translation != t {
            transform.translation = t;
        }
    }
    if *visibility != Visibility::Visible {
        *visibility = Visibility::Visible;
    }
}

/// 預乘 alpha 的 RGBA → 直接 alpha（Bevy 精靈的混色是 `src*a + dst*(1-a)`）。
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

/// 依視窗實體大小擺放畫格：倍率 `lb.scale`、左上角在 `(ox, oy)`。Bevy 的 2D 座標以視窗中心為原點、y 向上、
/// 單位是邏輯像素，所以先換算成邏輯像素（除以 `sf`）。
fn place_sprite(
    shell: &Shell,
    sprites: &mut Query<(&mut Sprite, &mut Transform, &mut Visibility)>,
    lb: Letterbox,
    w: u32,
    h: u32,
    sf: f32,
) {
    let Some((mut sprite, mut transform, _)) = shell.sprite.and_then(|e| sprites.get_mut(e).ok()) else {
        return;
    };
    let (sw, sh) = ((LOGICAL_W * lb.scale) as f32, (LOGICAL_H * lb.scale) as f32);
    let size = Vec2::new(sw / sf, sh / sf);
    if sprite.custom_size != Some(size) {
        sprite.custom_size = Some(size);
    }
    let cx = lb.ox as f32 + sw / 2.0 - w as f32 / 2.0;
    let cy = lb.oy as f32 + sh / 2.0 - h as f32 / 2.0;
    let t = Vec3::new(cx / sf, -cy / sf, 0.0);
    if transform.translation != t {
        transform.translation = t;
    }
}

fn mobile_pointer(mouse: ((i64, i64), bool), touches: &[(u64, i64, i64)]) -> ((i64, i64), bool) {
    match touches {
        [(_, x, y)] if !mouse.1 => ((*x, *y), true),
        _ => mouse,
    }
}

#[derive(Default)]
struct PendingTaps(std::collections::BTreeMap<u64, (i64, i64)>);

impl PendingTaps {
    fn append_released(&mut self, held: &mut Vec<(u64, i64, i64)>) {
        for &(id, _, _) in held.iter() {
            self.0.remove(&id);
        }
        held.extend(std::mem::take(&mut self.0).into_iter().map(|(id, (x, y))| (id, x, y)));
    }
}

fn reuse_texture(previous_alpha: Option<bool>, alpha: bool, previous: &[u8], next: &[u8]) -> bool {
    previous_alpha == Some(alpha) && previous == next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_single_touch_uses_pointer_until_release() {
        let idle = ((-1, -1), false);
        assert_eq!(mobile_pointer(idle, &[(2, 23, 45)]), ((23, 45), true));
        assert_eq!(mobile_pointer(idle, &[]), idle);
        assert_eq!(mobile_pointer(idle, &[(2, 9, 10), (3, 3, 4)]), idle);
        let mouse = ((20, 30), true);
        assert_eq!(mobile_pointer(mouse, &[(2, 9, 10)]), mouse);
    }

    #[test]
    fn taps_between_updates_are_delivered_once_without_replacing_a_drag() {
        let mut taps = PendingTaps::default();
        taps.0.insert(1, (30, 40));
        taps.0.insert(2, (50, 60));
        let mut held = vec![(1, 90, 100)];
        taps.append_released(&mut held);
        assert_eq!(held, [(1, 90, 100), (2, 50, 60)]);
        held.clear();
        taps.append_released(&mut held);
        assert!(held.is_empty());
    }

    #[test]
    fn hidden_image_drops_source_and_pixels_once() {
        let mut images = Assets::<Image>::default();
        let handle = images.add(Image::new_fill(
            Extent3d { width: 32, height: 16, depth_or_array_layers: 1 },
            TextureDimension::D2,
            &[255; 4],
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        ));
        let mut source = Some(Arc::new(42));
        let weak = Arc::downgrade(source.as_ref().unwrap());
        release_hidden_image(&mut source, &mut images, &handle);
        assert!(weak.upgrade().is_none());
        let image = images.get(&handle).unwrap();
        assert_eq!((image.width(), image.height()), (1, 1));
        assert_eq!(image.data.as_deref(), Some([0; 4].as_slice()));
        images.get_mut(&handle).unwrap().data = Some(vec![255; 4]);
        release_hidden_image(&mut source, &mut images, &handle);
        assert_eq!(images.get(&handle).unwrap().data.as_deref(), Some([255; 4].as_slice()));
    }

    #[test]
    fn cpu_texture_reuse_requires_same_owner_alpha_and_pixels() {
        for alpha in [false, true] {
            assert!(reuse_texture(Some(alpha), alpha, &[1], &[1]));
            assert!(!reuse_texture(None, alpha, &[1], &[1]));
            assert!(!reuse_texture(Some(!alpha), alpha, &[1], &[1]));
            assert!(!reuse_texture(Some(alpha), alpha, &[1], &[2]));
        }
    }

    /// 繪圖庫名稱：GPU 模式取轉接器 JSON 的 `backend`，其餘（CPU 模式、轉接器還沒就緒、格式不符）寫 `Unknown`。
    #[test]
    fn graphics_library_reads_the_wgpu_backend_name() {
        let adapter = r#"{"name":"llvmpipe","backend":"Vulkan","device_type":"Cpu"}"#;
        assert_eq!(graphics_library(Some(adapter)), "Vulkan");
        assert_eq!(graphics_library(None), "Unknown");
        assert_eq!(graphics_library(Some("not json")), "Unknown");
        assert_eq!(graphics_library(Some(r#"{"name":"x"}"#)), "Unknown");
        assert_eq!(graphics_library(Some(r#"{"backend":3}"#)), "Unknown");
    }
}
