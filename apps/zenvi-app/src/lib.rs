use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::sync::OnceLock;
use std::thread;

use eframe::egui;
use zenvi_core::diagnostics::Diagnostics;

use engine::Backend;

/// Offscreen rendering of the app's own screens. Host builds only: the phone
/// draws on a screen, and this exists so a claim about how a screen looks can
/// be checked against a file.
#[cfg(not(target_os = "android"))]
pub mod render;

/// The settings file, kept outside the interface so a different one can use it.
mod settings;
/// Model downloads, also outside the interface.
mod downloads;
/// The engine's life, also outside the interface.
mod engine;
mod fit;
mod keyring;
/// What the assistant is allowed to recall, in one encrypted file.
mod memory;
/// The list of things to do, in another.
mod tasks;
/// The sealed file both of them use.
mod sealed;
/// The Green Ledger's constants, which only a person can supply.
mod constants;
/// Plain JSON of everything stored, written where a person can reach it.
mod export;
use settings::{
    read_engine_setting, read_setting, read_theme_setting, update_setting, write_engine_setting,
    write_theme_setting,
};
use zenvi_core::models::{self, human_bytes};
use zenvi_infer::{Engine, GenerateRequest, LlamaCli};

/// The accents the app offers. Each is one colour on the same near-black
/// surfaces, so a theme changes the feel without changing the layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Theme {
    Amber,
    Jade,
    Iris,
    Rose,
}

impl Theme {
    const ALL: [Theme; 4] = [Theme::Amber, Theme::Jade, Theme::Iris, Theme::Rose];

    fn name(self) -> &'static str {
        match self {
            Theme::Amber => "Amber",
            Theme::Jade => "Jade",
            Theme::Iris => "Iris",
            Theme::Rose => "Rose",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Theme::Amber => "amber",
            Theme::Jade => "jade",
            Theme::Iris => "iris",
            Theme::Rose => "rose",
        }
    }

    fn from_key(key: &str) -> Option<Theme> {
        Theme::ALL.into_iter().find(|t| t.key() == key.trim())
    }

    fn accent(self) -> egui::Color32 {
        match self {
            Theme::Amber => egui::Color32::from_rgb(242, 178, 62),
            Theme::Jade => egui::Color32::from_rgb(74, 222, 128),
            Theme::Iris => egui::Color32::from_rgb(139, 124, 246),
            Theme::Rose => egui::Color32::from_rgb(242, 109, 109),
        }
    }
}

/// Zenvi's own palette: one warm accent on near-black, and greys that stay
/// readable in a dark room.
const ACCENT: egui::Color32 = egui::Color32::from_rgb(242, 178, 62);
const MUTED: egui::Color32 = egui::Color32::from_rgb(152, 160, 172);
const OK_GREEN: egui::Color32 = egui::Color32::from_rgb(74, 222, 128);

/// The startup markers, and what the run before this one left behind.
static MARKS: OnceLock<zenvi_core::startup::Marks> = OnceLock::new();
static PREVIOUS_RUN: OnceLock<Option<zenvi_core::startup::Mark>> = OnceLock::new();

/// Marks a step before taking it, flushed to disk. If the process dies in the
/// step, this line is what a later build reads.
fn mark(step: &str) {
    if let Some(marks) = MARKS.get() {
        marks.mark(env!("CARGO_PKG_VERSION"), step);
    }
}

/// Where the log lives, so a panic can be written down before the process dies.
// The activity's handle, kept so the Keystore can be reached from anywhere.
// Android only: nothing else has a JavaVM to attach to.
#[cfg(target_os = "android")]
static ANDROID_APP: std::sync::OnceLock<winit::platform::android::activity::AndroidApp> =
    std::sync::OnceLock::new();

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();

/// Appends one line to the log without going through the Diagnostics object.
/// Used during startup, when there may not be one yet, and from the panic hook,
/// where nothing may allocate more than it must.
#[cfg(target_os = "android")]
#[link(name = "log")]
extern "C" {
    fn __android_log_write(prio: i32, tag: *const std::ffi::c_char, text: *const std::ffi::c_char) -> i32;
}

/// Puts a line in logcat as well, so a crash can be read with a cable when the
/// screen never gets a chance to show anything.
fn android_log(message: &str) {
    #[cfg(target_os = "android")]
    unsafe {
        let tag = std::ffi::CString::new("zenvi").unwrap_or_default();
        let text = std::ffi::CString::new(message.replace('\0', " ")).unwrap_or_default();
        __android_log_write(4, tag.as_ptr(), text.as_ptr());
    }
    #[cfg(not(target_os = "android"))]
    let _ = message;
}

fn record(message: &str) {
    if let Some(path) = LOG_PATH.get() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            use std::io::Write;
            let _ = f.write_all(format!("{stamp} {message}\n").as_bytes());
        }
    }
    eprintln!("zenvi: {message}");
    android_log(message);
}

/// A panic in a callback would otherwise take the process down with nothing
/// written anywhere. This records it first, then lets the default hook run.
fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let where_ = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_else(|| "unknown place".to_string());
        let what = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "no message".to_string());
        record(&format!("panic at {where_}: {what}"));
        previous(info);
    }));
}

/// Where the log lives on desktop. Android supplies its own directory.
fn default_log_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
    Some(base.join("zenvi"))
}

/// Where models are looked for when ZENVI_MODEL is not set. On Android this is
/// the app's own external files directory, which `adb push` can write to and
/// the app can read without a permission prompt.
fn default_models_dir() -> Option<PathBuf> {
    if cfg!(target_os = "android") {
        // Android does not hand an app its own external directory through an
        // environment variable, and guessing the package name in a path is how
        // this used to be wrong. The activity supplies the real directory, so
        // there is nothing to guess here.
        return None;
    }
    let base = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(base.join("zenvi/models"))
}

/// The largest .gguf in the models directory. Picking the largest is a rough
/// rule: a bigger file is the better model on the same machine.
fn find_model(dir: &PathBuf) -> Option<PathBuf> {
    let mut best: Option<(u64, PathBuf)> = None;
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("gguf") {
            continue;
        }
        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        if best.as_ref().map(|(b, _)| size > *b).unwrap_or(true) {
            best = Some((size, path));
        }
    }
    best.map(|(_, p)| p)
}

/// How large text is drawn. The layout keeps its spacing and the glyphs grow,
/// so a larger size does not push controls off the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TextSize {
    Small,
    Default,
    Large,
    Extra,
}

impl TextSize {
    const ALL: [TextSize; 4] = [TextSize::Small, TextSize::Default, TextSize::Large, TextSize::Extra];

    fn name(self) -> &'static str {
        match self {
            TextSize::Small => "Small",
            TextSize::Default => "Default",
            TextSize::Large => "Large",
            TextSize::Extra => "Extra large",
        }
    }

    fn key(self) -> &'static str {
        match self {
            TextSize::Small => "small",
            TextSize::Default => "default",
            TextSize::Large => "large",
            TextSize::Extra => "extra",
        }
    }

    fn from_key(key: &str) -> Option<TextSize> {
        TextSize::ALL.into_iter().find(|t| t.key() == key.trim())
    }

    /// The factor every text size is multiplied by. 1.0 is egui's own sizes.
    fn scale(self) -> f32 {
        match self {
            TextSize::Small => 0.9,
            TextSize::Default => 1.0,
            TextSize::Large => 1.15,
            TextSize::Extra => 1.3,
        }
    }
}

/// The sizes egui started with, so a change sets absolute sizes instead of
/// multiplying whatever the last change left behind.
fn base_text_sizes(ctx: &egui::Context) -> Vec<(egui::TextStyle, f32)> {
    use std::sync::OnceLock;
    static BASE: OnceLock<Vec<(egui::TextStyle, f32)>> = OnceLock::new();
    BASE.get_or_init(|| {
        ctx.style()
            .text_styles
            .iter()
            .map(|(k, v)| (k.clone(), v.size))
            .collect()
    })
    .clone()
}

/// Applies the chosen size to every named text style.
fn apply_text_size(ctx: &egui::Context, size: TextSize) {
    let scale = size.scale();
    let base = base_text_sizes(ctx);
    ctx.style_mut(|style| {
        for (kind, original) in &base {
            if let Some(font) = style.text_styles.get_mut(kind) {
                font.size = (original * scale).max(8.0);
            }
        }
    });
}

/// The size to draw a label at so it fits `width`, given how wide it measured at
/// the nominal size.
///
/// Measured rather than estimated: Malayalam glyphs are wider than Latin ones,
/// and a character-count estimate said a word fitted when it did not. The floor
/// exists so a label never becomes unreadable; a word that still overflows at
/// the floor is a layout problem to fix, not something to hide by shrinking.
fn fit_text_size(measured_width: f32, width: f32, nominal: f32) -> f32 {
    const FLOOR: f32 = 9.0;
    if measured_width <= width - 4.0 || measured_width <= 0.0 {
        return nominal;
    }
    (nominal * (width - 4.0) / measured_width).max(FLOOR)
}

/// WCAG relative luminance. The contrast setting is checked with arithmetic
/// rather than by eye, so a claim about it can be tested.
fn luminance(c: egui::Color32) -> f32 {
    fn channel(v: u8) -> f32 {
        let s = v as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// The ratio between the lighter and the darker of two colours, 1.0 to 21.0.
fn contrast_ratio(a: egui::Color32, b: egui::Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// The colour text is drawn in when the style has no override of its own.
fn body_text_color(v: &egui::Visuals) -> egui::Color32 {
    v.override_text_color.unwrap_or(v.widgets.noninteractive.fg_stroke.color)
}

/// Raises every surface and text colour to full contrast: pure black behind,
/// pure white in front, thicker outlines, and nothing that relies on a faint
/// grey to say "disabled".
fn high_contrast(mut v: egui::Visuals) -> egui::Visuals {
    v.override_text_color = Some(egui::Color32::WHITE);
    v.panel_fill = egui::Color32::BLACK;
    v.window_fill = egui::Color32::BLACK;
    v.extreme_bg_color = egui::Color32::BLACK;
    v.faint_bg_color = egui::Color32::from_rgb(28, 28, 28);
    v.window_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
    v.selection.bg_fill = egui::Color32::from_rgb(0, 90, 200);
    v.selection.stroke = egui::Stroke::new(1.0, egui::Color32::WHITE);
    v.hyperlink_color = egui::Color32::from_rgb(120, 190, 255);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.bg_stroke = egui::Stroke::new(1.5, egui::Color32::WHITE);
        w.fg_stroke.color = egui::Color32::WHITE;
        w.fg_stroke.width = w.fg_stroke.width.max(1.5);
    }
    v.widgets.inactive.weak_bg_fill = egui::Color32::BLACK;
    v.widgets.inactive.bg_fill = egui::Color32::BLACK;
    v.widgets.hovered.weak_bg_fill = egui::Color32::from_rgb(40, 40, 40);
    v.widgets.hovered.bg_fill = egui::Color32::from_rgb(40, 40, 40);
    v
}

/// The visuals egui started with, held once so turning the setting off puts
/// back exactly what was there before.
fn base_visuals(ctx: &egui::Context) -> egui::Visuals {
    use std::sync::OnceLock;
    static BASE: OnceLock<egui::Visuals> = OnceLock::new();
    BASE.get_or_init(|| ctx.style().visuals.clone()).clone()
}

/// Applies the setting. Off means egui's own visuals, untouched.
fn apply_contrast(ctx: &egui::Context, on: bool) {
    let base = base_visuals(ctx);
    let visuals = if on { high_contrast(base) } else { base };
    ctx.style_mut(|style| style.visuals = visuals);
}

/// Memory the device can give to a model, read from the kernel rather than
/// guessed. On Android this is the phone's real figure; on a desktop it is the
/// machine's. None means the file could not be read, and then nothing claims a
/// model fits or does not.
/// Milliseconds since the epoch, for the one field a memory needs.
fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn spare_memory_mb() -> Option<u32> {
    // An explicit figure wins, which is how the offscreen renders show what a
    // 6 GB phone would show instead of what the machine drawing them has.
    if let Some(mb) = std::env::var("ZENVI_MEMORY_MB").ok().and_then(|v| v.parse::<u32>().ok()) {
        return Some(mb);
    }
    let text = std::fs::read_to_string("/proc/meminfo").ok()?;
    memory_budget_mb(&text)
}

/// The memory a model may use, from the machine's own total.
///
/// This is total memory less a reserve, not the memory free right now: free
/// memory on a phone with a browser open says nothing about whether a model
/// fits, and using it told him a 1.1 GB model would not fit on a 6 GB phone.
/// The reserve is a judgement, so the number it produces is shown in the
/// interface next to the model's need, and the two can be compared.
fn memory_budget_mb(meminfo: &str) -> Option<u32> {
    let total_mb = meminfo.lines().find_map(|line| {
        line.strip_prefix("MemTotal:")
            .and_then(|rest| rest.trim().trim_end_matches("kB").trim().parse::<u64>().ok())
            .map(|kb| kb / 1024)
    })?;
    // The system and the app itself keep this much; below 1 GB the reserve
    // would leave nothing at all, so it is capped.
    let reserve_mb = (total_mb / 5).clamp(512, 2048);
    Some(total_mb.saturating_sub(reserve_mb) as u32)
}



/// Loads the fonts the interface needs. egui ships Latin only, so the scripts
/// the app supports are added here and checked by the script test screen.
#[cfg(feature = "no-bundled-fonts")]
fn install_fonts(_ctx: &egui::Context) {
    // Bisection builds can leave the bundled scripts out. Latin still renders
    // from egui's own fonts, which is enough to prove a window works.
}

#[cfg(not(feature = "no-bundled-fonts"))]
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let extra = [
        ("noto_malayalam", &include_bytes!("../fonts/NotoSansMalayalam.ttf")[..]),
        ("noto_arabic", &include_bytes!("../fonts/NotoSansArabic.ttf")[..]),
        ("noto_hebrew", &include_bytes!("../fonts/NotoSansHebrew.ttf")[..]),
        ("noto_devanagari", &include_bytes!("../fonts/NotoSansDevanagari.ttf")[..]),
    ];
    for (name, bytes) in extra {
        fonts.font_data.insert(name.to_owned(), egui::FontData::from_static(bytes).into());
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            fonts.families.entry(family).or_default().push(name.to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

pub fn run_desktop() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([420.0, 780.0])
            .with_min_inner_size([360.0, 520.0])
            .with_title("Zenvi"),
        ..Default::default()
    };
    eframe::run_native(
        "Zenvi",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            Ok(Box::new(App::new()))
        }),
    )
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Tab {
    Home,
    Chat,
    Memory,
    Tasks,
    Ledger,
    Diagnostics,
    Settings,
}

struct Msg {
    from_user: bool,
    text: String,
}

/// What the download thread reports back to the screen.


struct App {
    tab: Tab,
    messages: Vec<Msg>,
    input: String,
    run: engine::Run,
    busy: bool,
    last_speed: Option<f64>,
    /// How long the first piece of the last answer took, when the engine could
    /// say. None means it could not, and then nothing is shown.
    last_first_ms: Option<u128>,
    engine_stage: Option<engine::Stage>,
    error: Option<String>,
    engine_path: Option<PathBuf>,
    models_dir: Option<PathBuf>,
    downloads: downloads::Downloads,
    /// What the run before this one left on disk, if it did not finish.
    previous_run: Option<zenvi_core::startup::Mark>,
    /// The startup panel stays until it is dismissed, so a build that opens but
    /// misbehaves still tells us what happened on the way in.
    show_startup: bool,
    /// The engine is off until it is switched on. A build that carries
    /// llama.cpp still opens and chats about why it cannot answer, because the
    /// library is only touched on the first question and only when this is on.
    engine_enabled: bool,
    /// Where the saved setting lives, so the switch survives the process.
    settings_path: Option<PathBuf>,
    log_dir: Option<PathBuf>,
    /// The first run's answers, loaded at startup and saved as they are given.
    onboarding: zenvi_core::onboarding::Onboarding,
    theme: Theme,
    text_size: TextSize,
    high_contrast: bool,
    /// What was last applied, so the style is set once per change.
    applied_contrast: bool,
    /// The size already applied to the context, so the styles are set once per
    /// change instead of on every frame.
    applied_text_size: TextSize,
    /// Answers produced on this device since the app started. The home screen
    /// counts these rather than claiming a number it cannot back up.
    local_answers: u32,
    model_path: Option<PathBuf>,
    /// Test hook: a prompt sent on the first frame, so a screenshot can show a
    /// real answer without anyone typing.
    demo_ask: Option<String>,
    /// Test hook: renders sample text in the scripts the interface must support.
    script_test: bool,
    diag: Option<Diagnostics>,
    memory: Option<memory::Memory>,
    memory_error: Option<String>,
    memory_input: String,
    tasks: Option<tasks::Tasks>,
    tasks_error: Option<String>,
    tasks_input: String,
    constants: Option<constants::Constants>,
    constants_input: Vec<String>,
    constants_note: Option<String>,
    delete_armed: bool,
    data_note: Option<String>,
    platform_note: String,
    /// What the last engine probe said, if one was run this session.
    engine_probe: Option<String>,
}

impl App {
    fn new() -> Self {
        Self::with_log_dir(default_log_dir())
    }

    fn with_log_dir(dir: Option<PathBuf>) -> Self {
        Self::with_paths(dir, default_models_dir())
    }

    fn with_paths(log_dir: Option<PathBuf>, models_dir: Option<PathBuf>) -> Self {
        if let Some(dir) = &log_dir {
            let _ = std::fs::create_dir_all(dir);
            let _ = LOG_PATH.set(dir.join("diagnostics.log"));
            zenvi_core::log::set_log_path(dir.join("requests.log"));
            let marks = zenvi_core::startup::Marks::new(dir.join("startup.txt"));
            let _ = PREVIOUS_RUN.set(marks.last());
            let _ = MARKS.set(marks);
        }
        install_panic_hook();
        mark("paths");
        record(&format!(
            "app start: {} {} arch {}",
            env!("CARGO_PKG_NAME"),
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH
        ));
        if let Some(d) = &models_dir {
            record(&format!("models folder: {}", d.display()));
        }
        // Memory lives beside the rest of the app's own files. A file that
        // cannot be opened is reported on the screen rather than replaced.
        let (memory, memory_error) = match log_dir.as_deref().map(memory::Memory::open) {
            None => (None, None),
            Some(Ok(m)) => (Some(m), None),
            Some(Err(e)) => (None, Some(e)),
        };
        let (tasks, tasks_error) = match log_dir.as_deref().map(tasks::Tasks::open) {
            None => (None, None),
            Some(Ok(t)) => (Some(t), None),
            Some(Err(e)) => (None, Some(e)),
        };
        // Which store holds the data key, once, so Diagnostics says it without
        // anyone having to guess: the Keystore, or a file beside the data.
        let provider = sealed::key_provider();
        if !provider.is_empty() {
            record(&format!("data key: {provider}"));
        }
        let constants = log_dir
            .as_deref()
            .and_then(|d| constants::Constants::open(d).ok());
        let constants_input = constants::FIELDS
            .iter()
            .map(|(name, _, _)| {
                constants
                    .as_ref()
                    .and_then(|c| c.get(name))
                    .map(|v| format!("{v}"))
                    .unwrap_or_default()
            })
            .collect();
        let diag = log_dir.as_ref().and_then(|d| Diagnostics::new(d).ok());
        if let Some(d) = &diag {
            d.log("app starting");
        }
        let engine_path = std::env::var_os("ZENVI_ENGINE").map(PathBuf::from);
        // The first run's chosen model wins over a file found by looking, and
        // only counts when the file is actually there.
        let onboarding = log_dir
            .as_ref()
            .map(|d| d.join("settings.txt"))
            .map(|p| settings::load_onboarding(&p))
            .unwrap_or_default();
        let chosen = onboarding
            .model
            .as_ref()
            .and_then(|id| models::CATALOGUE.iter().find(|e| e.id == id))
            .and_then(|entry| models_dir.as_ref().map(|d| d.join(entry.local_name())))
            .filter(|path| path.exists());
        let model_path = std::env::var_os("ZENVI_MODEL")
            .map(PathBuf::from)
            .or(chosen)
            .or_else(|| models_dir.as_ref().and_then(find_model));
        let mut messages = Vec::new();
        messages.push(Msg {
            from_user: false,
            // Empty on purpose: the opening line is drawn from the catalogue at
            // draw time, so it follows a language chosen after the app is built
            // (the renderer does exactly that).
            text: String::new(),
        });
        Self {
            tab: Tab::Home,
            messages,
            input: String::new(),
            run: engine::Run::new(),
            busy: false,
            last_speed: None,
            last_first_ms: None,
            engine_stage: None,
            error: None,
            engine_path,
            models_dir,
            downloads: downloads::Downloads::new(),
            previous_run: PREVIOUS_RUN.get().cloned().flatten(),
            engine_probe: None,
            show_startup: true,
            engine_enabled: {
                let saved = log_dir
                    .as_ref()
                    .map(|d| d.join("settings.txt"))
                    .and_then(|p| read_engine_setting(&p));
                // The environment variable is for a test run on a desktop. The
                // saved setting is what a phone uses, because a phone cannot set
                // environment variables for an app.
                std::env::var_os("ZENVI_ENGINE_ON").is_some() || saved.unwrap_or(false)
            },
            theme: log_dir
                .as_ref()
                .map(|d| d.join("settings.txt"))
                .and_then(|p| read_theme_setting(&p))
                .unwrap_or(Theme::Amber),
            onboarding,
            text_size: log_dir
                .as_ref()
                .map(|d| d.join("settings.txt"))
                .and_then(|p| read_setting(&p, "text"))
                .and_then(|v| TextSize::from_key(&v))
                .unwrap_or(TextSize::Default),
            applied_text_size: TextSize::Default,
            high_contrast: log_dir
                .as_ref()
                .map(|d| d.join("settings.txt"))
                .and_then(|p| read_setting(&p, "contrast"))
                .map(|v| v == "high")
                .unwrap_or(false),
            applied_contrast: false,
            settings_path: log_dir.as_ref().map(|d| d.join("settings.txt")),
            log_dir: log_dir.clone(),
            local_answers: 0,
            model_path,
            demo_ask: std::env::var("ZENVI_DEMO_ASK").ok(),
            script_test: std::env::var("ZENVI_SCRIPT_TEST").is_ok(),
            diag,
            memory,
            memory_error,
            memory_input: String::new(),
            tasks,
            tasks_error,
            tasks_input: String::new(),
            constants,
            constants_input,
            constants_note: None,
            delete_armed: false,
            data_note: None,
            platform_note: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        }
    }

    fn backend(&self) -> Backend {
        if !self.engine_enabled {
            return engine::Backend::Off;
        }
        if cfg!(target_os = "android") && zenvi_infer::LINKED_AVAILABLE {
            return engine::Backend::Linked;
        }
        if let Some(path) = &self.engine_path {
            if path.exists() {
                return engine::Backend::Cli(path.clone());
            }
        }
        if zenvi_infer::LINKED_AVAILABLE {
            return engine::Backend::Linked;
        }
        engine::Backend::Unset
    }

    /// The language the interface speaks, falling back to English while the
    /// first run has not answered yet.
    fn language(&self) -> &str {
        if self.onboarding.language.is_empty() {
            "en"
        } else {
            &self.onboarding.language
        }
    }

    /// True until every first-run question has an answer that can be used.
    /// The model list, drawn once and used by both Settings and the first run,
    /// so the two cannot disagree about what a row offers. `remember` is true
    /// when the first run is asking the question: choosing a model there is the
    /// answer, and it is saved.
    fn draw_model_list(&mut self, ui: &mut egui::Ui, remember: bool) {
        let models_dir = self.models_dir.clone();
        let on_disk = |e: &models::ModelEntry| {
            models_dir
                .as_ref()
                .map(|d| d.join(e.local_name()).exists())
                .unwrap_or(false)
        };
        for entry in models::CATALOGUE {
            // One rule for what a row offers, in the core, so the list
            // and any other interface cannot disagree about a fit.
            let row = zenvi_core::library::row_for(entry, on_disk(entry), spare_memory_mb());
            let name = format!(
                "{} {}B {} - {} - needs {} MB of memory - {}",
                row.family,
                row.params_b,
                row.quant,
                human_bytes(row.bytes),
                row.needed_mb,
                row.licence
            );
            ui.horizontal_top(|ui| {
                // The name wraps inside a column of its own. As one
                // unwrapped label it was cut off mid-word at phone
                // width, which the renders showed and the tests could
                // not.
                let action_width = 170.0;
                let text_width = (ui.available_width() - action_width).max(120.0);
                ui.allocate_ui_with_layout(
                    egui::vec2(text_width, 0.0),
                    egui::Layout::top_down(egui::Align::LEFT),
                    |ui| {
                        ui.add(egui::Label::new(name).wrap());
                    },
                );
                match row.action {
                    zenvi_core::library::Action::Use => {
                        if ui.button("Use").clicked() {
                            self.model_path = self.models_dir.as_ref().map(|d| d.join(entry.local_name()));
                            self.error = None;
                            if remember {
                                // The first run is asking which model
                                // to use, so the answer is the choice,
                                // not only the file this session points
                                // at.
                                self.onboarding.model = Some(entry.id.to_string());
                                self.save_answers();
                            }
                        }
                    }
                    zenvi_core::library::Action::Blocked => {
                        let why = row.blocked_because().unwrap_or_default();
                        ui.add(egui::Label::new(
                            egui::RichText::new(format!("does not fit: {why}")).color(MUTED).size(12.0),
                        ).wrap());
                    }
                    zenvi_core::library::Action::Download => {
                        if self.downloads.running() {
                            if self.downloads.id() == Some(entry.id) {
                                let (done, total) = self.downloads.progress();
                                let frac = if total == 0 { 0.0 } else { done as f32 / total as f32 };
                                ui.add(egui::ProgressBar::new(frac).desired_width(160.0).text(format!(
                                    "{} of {}",
                                    human_bytes(done),
                                    human_bytes(total)
                                )));
                            }
                        } else if ui.button("Download").clicked() {
                            self.start_download(entry);
                        }
                    }
                }
            });
        }
    }

    /// The first run's screen. One question at a time, in the language chosen
    /// so far. Only the language question is built; the others say so rather
    /// than showing a control that does nothing.
    fn draw_first_run(&mut self, ui: &mut egui::Ui) {
        use zenvi_core::strings::Key;
        let lang = self.language().to_string();
        let lang = lang.as_str();
        let step = self.onboarding.step();
        ui.add_space(22.0);
        ui.label(
            egui::RichText::new(zenvi_core::strings::title_for(step).text(lang))
                .size(26.0)
                .strong(),
        );
        ui.add_space(16.0);
        match step {
            zenvi_core::onboarding::Step::Language => {
                // The language's own name first, because that is the word the
                // person is looking for. The English name follows when the two
                // differ, so nobody has to guess.
                for language in zenvi_core::i18n::CATALOGUE {
                    // Only the ones this interface can draw. The render showed
                    // Tamil, Japanese and Chinese as empty boxes and Arabic and
                    // Hebrew reversed, so offering them would promise a screen
                    // that does not exist.
                    if !zenvi_core::i18n::is_drawable(language.code) {
                        continue;
                    }
                    let label = if language.native_name == language.english_name {
                        language.native_name.to_string()
                    } else {
                        format!("{}   {}", language.native_name, language.english_name)
                    };
                    if ui.add(egui::Button::new(egui::RichText::new(label).size(15.0))).clicked() {
                        self.choose_language(language.code);
                    }
                    ui.add_space(4.0);
                }
                ui.add_space(10.0);
                ui.label(
                    egui::RichText::new(Key::SetupOtherLanguages.text(lang))
                        .color(MUTED)
                        .size(12.5),
                );
            }
            zenvi_core::onboarding::Step::Name => {
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.onboarding.name)
                        .hint_text(Key::NameHint.text(lang))
                        .desired_width(280.0),
                );
                let entered =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(10.0);
                let typed = !self.onboarding.name.trim().is_empty();
                if ui
                    .add_enabled(
                        typed,
                        egui::Button::new(egui::RichText::new(Key::SetupContinue.text(lang)).size(15.0)),
                    )
                    .clicked()
                    || (entered && typed)
                {
                    self.onboarding.name = self.onboarding.name.trim().to_string();
                    self.save_answers();
                }
            }
            zenvi_core::onboarding::Step::Country => {
                // Two letters, and the button stays off until it is two
                // letters. A free-text country name would need a list of every
                // country in every language, which is a screen of its own.
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.onboarding.country)
                        .hint_text(Key::CountryHint.text(lang))
                        .desired_width(200.0)
                        .char_limit(2),
                );
                let entered =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(10.0);
                let typed = self.is_country_answer();
                if ui
                    .add_enabled(
                        typed,
                        egui::Button::new(egui::RichText::new(Key::SetupContinue.text(lang)).size(15.0)),
                    )
                    .clicked()
                    || (entered && typed)
                {
                    self.onboarding.country = self.onboarding.country.trim().to_uppercase();
                    self.save_answers();
                }
            }
            zenvi_core::onboarding::Step::Currency => {
                // Three letters, the same shape the core checks. The country
                // above it is already known, so a person who typed IN expects
                // INR to be offered rather than guessed at silently.
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.onboarding.currency)
                        .hint_text(Key::CurrencyHint.text(lang))
                        .desired_width(200.0)
                        .char_limit(3),
                );
                let entered =
                    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(10.0);
                let typed = self.is_currency_answer();
                if ui
                    .add_enabled(
                        typed,
                        egui::Button::new(egui::RichText::new(Key::SetupContinue.text(lang)).size(15.0)),
                    )
                    .clicked()
                    || (entered && typed)
                {
                    self.onboarding.currency = self.onboarding.currency.trim().to_uppercase();
                    self.save_answers();
                }
            }
            zenvi_core::onboarding::Step::Mode => {
                // Local is the only one that works in this build: there is no
                // place to keep a service key yet, so cloud is offered as a
                // disabled row with the reason beside it rather than a button
                // that refuses after it is pressed.
                if ui
                    .add(egui::Button::new(egui::RichText::new(Key::ModeLocal.text(lang)).size(15.0)))
                    .clicked()
                {
                    let _ = self.onboarding.choose_mode(zenvi_core::onboarding::Mode::Local, false);
                    if let Some(d) = &self.diag {
                        d.log("first run: mode set to local");
                    }
                    self.save_answers();
                }
                ui.add_space(8.0);
                ui.add_enabled(
                    false,
                    egui::Button::new(egui::RichText::new(Key::ModeCloud.text(lang)).size(15.0)),
                );
                ui.label(
                    egui::RichText::new(Key::CloudNeedsKey.text(lang))
                        .color(MUTED)
                        .size(12.5),
                );
            }
            zenvi_core::onboarding::Step::Model => {
                // The same list Settings draws, with the same rule about what
                // fits. Choosing a row here is the answer to the question, so
                // it is saved.
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.draw_model_list(ui, true);
                });
            }
            _ => {
                ui.label(
                    egui::RichText::new(Key::SetupNotBuilt.text(lang))
                        .color(MUTED)
                        .size(13.0),
                );
            }
        }
    }

    /// Whether the typed country can be used, asked the same way the core asks
    /// it, so the button and the answer cannot disagree.
    fn is_country_answer(&self) -> bool {
        let c = self.onboarding.country.trim();
        c.len() == 2 && c.chars().all(|ch| ch.is_ascii_alphabetic())
    }

    /// The currency answer, checked the way the core checks it.
    fn is_currency_answer(&self) -> bool {
        let c = self.onboarding.currency.trim();
        c.len() == 3 && c.chars().all(|ch| ch.is_ascii_alphabetic())
    }

    /// Saves the answer as it is given, so a first run survives the app closing.
    fn choose_language(&mut self, code: &str) {
        self.onboarding.language = code.to_string();
        if let Some(d) = &self.diag {
            d.log(&format!("first run: language set to {code}"));
        }
        self.save_answers();
    }

    /// One place that writes the answers, so every question saves the same way
    /// and a failed write says so instead of losing the answer silently.
    fn save_answers(&mut self) {
        let Some(path) = self.settings_path.clone() else {
            if let Some(d) = &self.diag {
                d.log("first run: there is nowhere to save the answer");
            }
            return;
        };
        if let Err(e) = settings::save_onboarding(&path, &self.onboarding) {
            self.error = Some(format!("The answer could not be saved: {e}"));
            if let Some(d) = &self.diag {
                d.log(&format!("first run: answer not saved: {e}"));
            }
        }
    }

    fn first_run(&self) -> bool {
        !self.onboarding.complete()
    }

    /// The question the first run is on, in the person's language, so a screen
    /// asks rather than deciding the order itself.
    fn first_run_title(&self) -> &'static str {
        zenvi_core::strings::title_for(self.onboarding.step()).text(&self.onboarding.language)
    }

    fn ready(&self) -> bool {
        !matches!(self.backend(), engine::Backend::Unset | engine::Backend::Off)
            && self.model_path.as_ref().map(|m| m.exists()).unwrap_or(false)
    }

    /// What to tell the person when the app cannot answer yet.
    fn not_ready_reason(&self) -> String {
        // The first run gates the setup flow, not the engine: with a model
        // already chosen there is nothing to finish before asking a question.
        if self.first_run() && self.model_path.is_none() {
            return format!("Finish setting up: {}", self.first_run_title());
        }
        if let engine::Backend::Off = self.backend() {
            return "The local engine is off. Turn it on in Settings when you want to try it.".to_string();
        }
        if self.backend() == engine::Backend::Unset {
            return "This build has no inference engine in it.".to_string();
        }
        match &self.models_dir {
            Some(dir) => format!(
                "No model found. Put a .gguf file in {} and reopen the app.",
                dir.display()
            ),
            None => "No model found. Set ZENVI_MODEL to a .gguf file.".to_string(),
        }
    }

    /// Asks the downloads module for a model. The interface keeps the folder and
    /// the error message; everything else is in `downloads`.
    fn start_download(&mut self, entry: &'static models::ModelEntry) {
        let Some(dir) = self.models_dir.clone() else {
            self.error = Some("This build has no models folder to download into.".to_string());
            return;
        };
        self.error = None;
        if let Err(e) = self.downloads.start(&dir, entry) {
            self.error = Some(e);
            return;
        }
        // A download killed rather than failed leaves a half-finished file
        // behind. Saying how much was cleared is the difference between disk
        // filling up quietly and the person seeing why.
        let reclaimed = self.downloads.take_reclaimed();
        if reclaimed > 0 {
            if let Some(d) = &self.diag {
                d.log(&format!(
                    "cleared {} of a half-finished download before starting",
                    human_bytes(reclaimed)
                ));
            }
        }
    }

    fn drain(&mut self) {
        for ev in self.downloads.poll() {
            match ev {
                downloads::Event::Progress { .. } => {}
                downloads::Event::Finished(path) => {
                    if let Some(d) = &self.diag {
                        d.log(&format!("model downloaded to {}", path.display()));
                    }
                    self.model_path = Some(path);
                }
                downloads::Event::Failed(message) => {
                    if let Some(d) = &self.diag {
                        d.log(&format!("model download failed: {message}"));
                    }
                    self.error = Some(message);
                }
            }
        }
        let mut finished = false;
        for ev in self.run.poll() {
            match ev {
                engine::Event::Stage(stage) => {
                    self.engine_stage = Some(stage);
                    if let Some(d) = &self.diag {
                        d.log(&format!("engine stage: {}", stage.code()));
                    }
                }
                engine::Event::Chunk(text) => {
                    if let Some(last) = self.messages.last_mut() {
                        last.text.push_str(&text);
                    }
                }
                engine::Event::Done { speed, first_ms } => {
                    if let Some(d) = &self.diag {
                        d.log(&format!("answer finished at {speed:.1} tokens/s"));
                    }
                    self.local_answers += 1;
                    self.engine_stage = None;
                    self.last_speed = Some(speed);
                    self.last_first_ms = first_ms;
                    finished = true;
                }
                engine::Event::Failed(message) => {
                    if let Some(d) = &self.diag {
                        d.log(&format!("engine error: {message}"));
                    }
                    // A load that runs out of memory says so in the library's
                    // words, which name no next step. The original stays in the
                    // log above; the screen gets the sentence.
                    self.error = Some(fit::plain_failure(&message, self.language()).unwrap_or(message));
                    self.engine_stage = None;
                    if let Some(last) = self.messages.last_mut() {
                        last.text.push_str("(the engine stopped before answering)");
                    }
                    finished = true;
                }
            }
        }
        if finished {
            self.busy = false;
        }
    }

    fn send(&mut self, ctx: &egui::Context) {
        let prompt_text = self.input.trim().to_string();
        if prompt_text.is_empty() || self.busy {
            return;
        }
        let model_path = match (&self.model_path, self.ready()) {
            (Some(m), true) => m.clone(),
            _ => {
                self.error = Some(self.not_ready_reason());
                return;
            }
        };
        // A load that cannot fit is refused here, where the sentence can say
        // why, instead of failing inside the library with its own words.
        if let (Some(size), Some(free)) = (std::fs::metadata(&model_path).ok().map(|m| m.len()), fit::available_bytes()) {
            if !fit::fits(size, free) {
                let line = fit::too_big_sentence(size, free, self.language());
                if let Some(d) = &self.diag {
                    d.log(&format!("model does not fit: {size} bytes, {free} bytes available"));
                }
                self.error = Some(line);
                return;
            }
        }
        let backend = self.backend();

        self.messages.push(Msg { from_user: true, text: prompt_text });
        self.messages.push(Msg { from_user: false, text: String::new() });
        self.input.clear();
        self.busy = true;
        self.error = None;

        let mut prompt = String::new();
        for m in &self.messages[..self.messages.len() - 1] {
            let who = if m.from_user { "User" } else { "Assistant" };
            prompt.push_str(who);
            prompt.push_str(": ");
            prompt.push_str(&m.text);
            prompt.push('\n');
        }
        prompt.push_str("Assistant:");

        // The interface decides when to repaint; the worker only reports.
        let _ = ctx;
        if let Err(e) = self.run.start(engine::Request { backend, model: model_path, prompt }, mark) {
            self.busy = false;
            self.error = Some(e);
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.draw(ctx);
    }
}

impl App {
    /// The whole interface, and the only place the widget tree is built.
    /// `eframe::App::update` does nothing but call this, so the offscreen
    /// renderer draws exactly what a window draws.
    pub fn draw(&mut self, ctx: &egui::Context) {
        if self.text_size != self.applied_text_size {
            apply_text_size(ctx, self.text_size);
            self.applied_text_size = self.text_size;
        }
        if self.high_contrast != self.applied_contrast {
            apply_contrast(ctx, self.high_contrast);
            self.applied_contrast = self.high_contrast;
        }
        self.drain();
        if let Some(question) = self.demo_ask.take() {
            self.input = question;
            self.send(ctx);
        }
        if self.busy || self.downloads.running() {
            // A download no longer asks for repaints itself: it does not know an
            // interface exists. Keeping the frame coming is the interface's job.
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("zenvi").size(15.0));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (label, colour) = if self.ready() {
                        (&format!("● {}", zenvi_core::strings::Key::StateLocal.text(self.language())), self.theme.accent())
                    } else {
                        (&format!("● {}", zenvi_core::strings::Key::StateNoModel.text(self.language())), MUTED)
                    };
                    ui.label(egui::RichText::new(label).color(colour).size(12.5));
                });
            });
            ui.add_space(4.0);
        });

        egui::TopBottomPanel::bottom("nav").show(ctx, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                // Five slots plus the gaps between them have to fit the panel.
                // Dividing the width by five and ignoring the gaps pushes the
                // last label off the screen, which is what clipped the Malayalam
                // word for "You".
                let gaps = 4.0 * ui.spacing().item_spacing.x;
                let width = ((ui.available_width() - gaps) / 5.0).max(1.0);
                for (tab, key) in [
                    (Tab::Home, zenvi_core::strings::Key::TabHome),
                    (Tab::Chat, zenvi_core::strings::Key::TabChat),
                    (Tab::Memory, zenvi_core::strings::Key::TabMemory),
                    (Tab::Tasks, zenvi_core::strings::Key::TabTasks),
                    (Tab::Settings, zenvi_core::strings::Key::TabYou),
                ] {
                    let active = self.tab == tab;
                    let label = key.text(self.language());
                    // Malayalam words are wider than the English ones, and five
                    // equal slots clip them. Shrink the label until it fits
                    // rather than cutting a word in half.
                    // The button's own padding comes out of the slot before the
                    // text gets any of it.
                    let nominal = 12.0;
                    let usable = width - 24.0;
                    let measured = ui
                        .fonts(|f| {
                            f.layout_no_wrap(
                                label.to_string(),
                                egui::FontId::proportional(nominal),
                                egui::Color32::WHITE,
                            )
                            .size()
                            .x
                        });
                    let size = fit_text_size(measured, usable, nominal);
                    let text = if active {
                        egui::RichText::new(label).size(size).color(self.theme.accent())
                    } else {
                        egui::RichText::new(label).size(size).color(MUTED)
                    };
                    if ui.add_sized([width, 34.0], egui::Button::new(text).frame(false)).clicked() {
                        self.tab = tab;
                    }
                }
            });
            ui.add_space(8.0);
        });

        if self.tab == Tab::Chat {
            egui::TopBottomPanel::bottom("composer").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let lang = self.language().to_string();
                    let lang = lang.as_str();
                    // The field gets the row's width minus the button. A field
                    // asking for all of it leaves the button no room and pushes
                    // it off the screen, which the 420 point render showed: on a
                    // phone there was no Send to press, only the keyboard's
                    // Enter. The gap is the button's own padding plus the space
                    // between the two.
                    let send = zenvi_core::strings::Key::ChatSend.text(lang);
                    // Measured, not guessed: Malayalam words are wider than the
                    // English ones, and a fixed number that fits "Send" cuts the
                    // Malayalam label. The padding is the button's own.
                    let send_width = ui
                        .fonts(|f| {
                            f.layout_no_wrap(
                                send.to_string(),
                                egui::FontId::proportional(14.0),
                                egui::Color32::WHITE,
                            )
                            .size()
                            .x
                        })
                        + 26.0;
                    let room = (ui.available_width() - send_width).max(80.0);
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.input)
                            .hint_text(zenvi_core::strings::Key::ChatAskHint.text(lang))
                            .desired_width(room),
                    );
                    let entered = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button(send).clicked() || entered {
                        self.send(ctx);
                    }
                });
                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(220, 120, 120), err);
                }
                if let Some(stage) = self.engine_stage {
                    // What it is doing, in words, so a screen that has stopped
                    // moving is still a sentence he can send.
                    let key = match stage {
                        engine::Stage::Loading => zenvi_core::strings::Key::StageLoading,
                        engine::Stage::Asking => zenvi_core::strings::Key::StageAsking,
                    };
                    ui.add_space(6.0);
                    ui.label(egui::RichText::new(key.text(self.language())).color(MUTED).size(13.0));
                }
                // Both lines are built from a number and a catalogue pattern, so
                // a screen in Malayalam has no English left in it. They used to be
                // format strings written here, which is why they stayed English.
                if let Some(first) = self.last_first_ms {
                    let line = zenvi_core::strings::Key::FirstWords
                        .text(self.language())
                        .replace("{}", &first.to_string());
                    ui.label(egui::RichText::new(line).color(MUTED).size(12.0));
                }
                if let Some(speed) = self.last_speed {
                    let line = zenvi_core::strings::Key::SpeedLocal
                        .text(self.language())
                        .replace("{}", &format!("{speed:.1}"));
                    ui.label(egui::RichText::new(line).color(MUTED).size(12.0));
                }
            });
        }

        if self.script_test {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.heading("Script test");
                for (name, sample) in [
                    ("English", "The quick brown fox jumps over the lazy dog."),
                    ("Malayalam", "മലയാളം എഴുത്ത് ഇവിടെ പരിശോധിക്കുന്നു. 1234"),
                    ("Arabic", "الذكاء الاصطناعي على جهازك. ١٢٣٤"),
                    ("Hebrew", "בינה מלאכותית במכשיר שלך. 1234"),
                    ("Devanagari", "हिन्दी लिखावट यहाँ जाँची जा रही है।"),
                    ("Emoji", "Voice on, offline. 🎙️🔒"),
                ] {
                    ui.add_space(8.0);
                    ui.label(name);
                    ui.heading(sample);
                }
                ui.add_space(12.0);
                ui.label("Mixed line: Ask Zenvi / സെൻവി / زنفي / זנוי");
            });
            return;
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            // An unfinished first run shows its own screen, whichever tab was
            // tapped: the questions come before the app.
            if self.first_run() {
                self.draw_first_run(ui);
                return;
            }
            match self.tab {
            Tab::Home => {
                use zenvi_core::strings::Key;
                // Owned, so the borrow of the settings does not outlive the
                // calls that change the app.
                let lang = self.language().to_string();
                let lang = lang.as_str();
                ui.add_space(22.0);
                ui.label(egui::RichText::new(Key::HomeGreeting.text(lang)).size(31.0).strong());
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(Key::HomePromise.text(lang))
                        .color(MUTED)
                        .size(14.5),
                );
                ui.add_space(18.0);
                let response = ui.add(
                    egui::TextEdit::singleline(&mut self.input)
                        .hint_text(Key::HomeAskHint.text(lang))
                        .desired_width(f32::INFINITY)
                        .margin(egui::Margin::symmetric(14, 14)),
                );
                let entered = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if entered {
                    self.send(ctx);
                }
                ui.add_space(18.0);
                // Only what exists is offered. Voice, PDF reading and the Green
                // Ledger are named as absent rather than shown as buttons that
                // do nothing.
                ui.label(
                    egui::RichText::new(Key::HomeNotBuilt.text(lang))
                        .color(MUTED)
                        .size(12.5),
                );
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.add_space(6.0);
                    let line = if self.local_answers == 0 {
                        Key::HomeFooter.text(lang).to_string()
                    } else if self.local_answers == 1 {
                        "No account · no telemetry · 1 answer so far, all of it on this phone".to_string()
                    } else {
                        format!(
                            "No account · no telemetry · {} answers so far, all of them on this phone",
                            self.local_answers
                        )
                    };
                    ui.label(egui::RichText::new(line).color(MUTED).size(12.0));
                });
            }
            Tab::Chat => {
                let lang = self.language().to_string();
                let lang = lang.as_str();
                if self.show_startup {
                    let lang = self.language().to_string();
                    let lang = lang.as_str();
                    let lines = match &self.diag {
                        Some(d) => d.tail(14),
                        None => zenvi_core::strings::Key::ChatNoLog.text(lang).to_string(),
                    };
                    egui::Frame::group(ui.style()).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(zenvi_core::strings::Key::ChatStartup.text(lang));
                            if ui.button(zenvi_core::strings::Key::ChatHide.text(lang)).clicked() {
                                self.show_startup = false;
                            }
                        });
                        ui.add(
                            egui::Label::new(egui::RichText::new(lines).monospace().size(11.0)).wrap(),
                        );
                    });
                    ui.separator();
                }
                egui::ScrollArea::vertical().stick_to_bottom(true).show(ui, |ui| {
                    for m in &self.messages {
                        let (fill, align) = if m.from_user {
                            (egui::Color32::from_rgb(40, 60, 90), egui::Align::RIGHT)
                        } else {
                            (egui::Color32::from_rgb(32, 36, 44), egui::Align::LEFT)
                        };
                        ui.with_layout(egui::Layout::top_down(align), |ui| {
                            egui::Frame::none()
                                .fill(fill)
                                .rounding(10.0)
                                .inner_margin(egui::Margin::same(10))
                                .show(ui, |ui| {
                                    let shown = if m.text.is_empty() && !m.from_user {
                                        zenvi_core::strings::Key::ChatGreeting.text(lang)
                                    } else {
                                        m.text.as_str()
                                    };
                                    ui.label(shown);
                                });
                        });
                        ui.add_space(6.0);
                    }
                });
            }
            Tab::Memory => {
                let lang = self.language().to_string();
                let lang = lang.as_str();
                match &self.memory {
                    None => {
                        ui.label(zenvi_core::strings::Key::MemoryNotBuilt.text(lang));
                        if let Some(e) = &self.memory_error {
                            ui.colored_label(egui::Color32::from_rgb(220, 120, 120), e);
                        }
                    }
                    Some(memory) => {
                        if memory.items().is_empty() {
                            ui.label(
                                egui::RichText::new(zenvi_core::strings::Key::MemoryEmpty.text(lang))
                                    .color(MUTED)
                                    .size(13.0),
                            );
                        }
                        let mut delete: Option<i64> = None;
                        for item in memory.items() {
                            ui.horizontal_top(|ui| {
                                let width = (ui.available_width() - 90.0).max(120.0);
                                ui.allocate_ui_with_layout(
                                    egui::vec2(width, 0.0),
                                    egui::Layout::top_down(egui::Align::LEFT),
                                    |ui| {
                                        ui.add(egui::Label::new(&item.text).wrap());
                                    },
                                );
                                if ui
                                    .button(zenvi_core::strings::Key::MemoryDelete.text(lang))
                                    .clicked()
                                {
                                    delete = Some(item.id);
                                }
                            });
                            ui.separator();
                        }
                        if let Some(id) = delete {
                            if let Some(Ok(memory)) = self.memory.as_mut().map(|m| m.delete(id)) {
                                memory
                            } else {
                                self.error = Some("That memory could not be removed.".to_string());
                            }
                        }
                        ui.add_space(8.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.memory_input)
                                .hint_text(zenvi_core::strings::Key::MemoryHint.text(lang))
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(6.0);
                        let typed = !self.memory_input.trim().is_empty();
                        if ui
                            .add_enabled(
                                typed,
                                egui::Button::new(zenvi_core::strings::Key::MemoryAdd.text(lang)),
                            )
                            .clicked()
                        {
                            let now = now_ms();
                            let text = self.memory_input.clone();
                            match self.memory.as_mut() {
                                Some(m) => match m.add(&text, now) {
                                    Ok(()) => {
                                        self.memory_input.clear();
                                        self.error = None;
                                        if let Some(d) = &self.diag {
                                            d.log("memory: one item added");
                                        }
                                    }
                                    Err(e) => self.error = Some(e),
                                },
                                None => self.error = Some("There is nowhere to save that.".to_string()),
                            }
                        }
                    }
                }
                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(220, 120, 120), err);
                }
            }
            Tab::Tasks => {
                let lang = self.language().to_string();
                let lang = lang.as_str();
                match &self.tasks {
                    None => {
                        ui.label(zenvi_core::strings::Key::TasksNotBuilt.text(lang));
                        if let Some(e) = &self.tasks_error {
                            ui.colored_label(egui::Color32::from_rgb(220, 120, 120), e);
                        }
                    }
                    Some(list) => {
                        if list.items().is_empty() {
                            ui.label(
                                egui::RichText::new(zenvi_core::strings::Key::TasksEmpty.text(lang))
                                    .color(MUTED)
                                    .size(13.0),
                            );
                        }
                        let mut toggle: Option<(i64, bool)> = None;
                        let mut delete: Option<i64> = None;
                        for task in list.items() {
                            let done = task.state == zenvi_core::items::TaskState::Done;
                            ui.horizontal_top(|ui| {
                                let width = (ui.available_width() - 170.0).max(120.0);
                                ui.allocate_ui_with_layout(
                                    egui::vec2(width, 0.0),
                                    egui::Layout::top_down(egui::Align::LEFT),
                                    |ui| {
                                        // A finished task stays on the list and
                                        // is drawn quiet, so putting it back is
                                        // one tap rather than a search.
                                        let text = egui::RichText::new(&task.title);
                                        let text = if done { text.color(MUTED).strikethrough() } else { text };
                                        ui.add(egui::Label::new(text).wrap());
                                    },
                                );
                                let flip = if done {
                                    zenvi_core::strings::Key::TasksReopen.text(lang)
                                } else {
                                    zenvi_core::strings::Key::TasksDone.text(lang)
                                };
                                if ui.button(flip).clicked() {
                                    toggle = Some((task.id, !done));
                                }
                                if ui.button(zenvi_core::strings::Key::TasksDelete.text(lang)).clicked() {
                                    delete = Some(task.id);
                                }
                            });
                            ui.separator();
                        }
                        if let (Some((id, done)), Some(list)) = (toggle, self.tasks.as_mut()) {
                            if let Err(e) = list.set_done(id, done) {
                                self.error = Some(e);
                            }
                        }
                        if let (Some(id), Some(list)) = (delete, self.tasks.as_mut()) {
                            if let Err(e) = list.delete(id) {
                                self.error = Some(e);
                            }
                        }
                        ui.add_space(8.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.tasks_input)
                                .hint_text(zenvi_core::strings::Key::TasksHint.text(lang))
                                .desired_width(f32::INFINITY),
                        );
                        ui.add_space(6.0);
                        let typed = !self.tasks_input.trim().is_empty();
                        if ui
                            .add_enabled(
                                typed,
                                egui::Button::new(zenvi_core::strings::Key::TasksAdd.text(lang)),
                            )
                            .clicked()
                        {
                            let text = self.tasks_input.clone();
                            match self.tasks.as_mut() {
                                Some(list) => match list.add(&text) {
                                    Ok(()) => {
                                        self.tasks_input.clear();
                                        self.error = None;
                                    }
                                    Err(e) => self.error = Some(e),
                                },
                                None => self.error = Some("There is nowhere to save that.".to_string()),
                            }
                        }
                    }
                }
                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(220, 120, 120), err);
                }
            }
            Tab::Ledger => {
                let lang = self.language().to_string();
                let lang = lang.as_str();
                // Every input is unknown until something measures it. The
                // arithmetic is tested in the core; this screen shows the three
                // lines with their reasons rather than a zero that would read
                // as a measurement.
                let currency = if self.onboarding.currency.is_empty() {
                    "INR".to_string()
                } else {
                    self.onboarding.currency.clone()
                };
                let get = |name: &str| self.constants.as_ref().and_then(|c| c.get(name));
                let inputs = zenvi_core::ledger::LedgerInputs {
                    input_tokens: 0,
                    output_tokens: 0,
                    server_tokens_per_second: get("server_tps"),
                    server_power_w: get("server_w"),
                    pue: get("pue"),
                    local_wh: None,
                    local_provenance: zenvi_core::ledger::Provenance::Unknown,
                    datacentre_litres_per_kwh: get("dc_l_per_kwh"),
                    grid_litres_per_kwh: get("grid_l_per_kwh"),
                    rupees_per_kwh: get("tariff"),
                    cloud_price_in_per_mtok: get("api_in"),
                    cloud_price_out_per_mtok: get("api_out"),
                    money: zenvi_core::ledger::MoneyFormat::for_locale(lang, &currency),
                };
                ui.label(
                    egui::RichText::new(zenvi_core::strings::Key::LedgerNeeds.text(lang))
                        .color(MUTED)
                        .size(12.5),
                );
                ui.add_space(10.0);
                for line in zenvi_core::ledger::ledger_lines(&inputs) {
                    ui.horizontal_top(|ui| {
                        let width = (ui.available_width() - 150.0).max(120.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(width, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.add(egui::Label::new(egui::RichText::new(line.label).strong()).wrap());
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(line.formula).color(MUTED).size(11.5),
                                    )
                                    .wrap(),
                                );
                            },
                        );
                        let value = if line.unit == "money" {
                            line.render_money(&inputs.money)
                        } else {
                            line.render()
                        };
                        ui.add(egui::Label::new(value).wrap());
                    });
                    // A figure that could not be computed has no provenance:
                    // saying "estimated from a stated constant" next to
                    // "unknown" would describe a number that is not there.
                    let provenance = match (&line.figure, line.provenance) {
                        (zenvi_core::ledger::Figure::Unknown(_), _) => "unknown",
                        (_, zenvi_core::ledger::Provenance::Measured) => "measured on this device",
                        (_, zenvi_core::ledger::Provenance::Estimated) => {
                            "estimated from a stated constant"
                        }
                        (_, zenvi_core::ledger::Provenance::Unknown) => "unknown",
                    };
                    ui.label(
                        egui::RichText::new(format!(
                            "{} {}",
                            zenvi_core::strings::Key::LedgerProvenance.text(lang),
                            provenance
                        ))
                        .color(MUTED)
                        .size(11.5),
                    );
                    ui.separator();
                }
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("The figures above use these, and nothing else:").size(12.5),
                );
                let mut save = false;
                for (index, (name, label, unit)) in constants::FIELDS.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.add(egui::Label::new(
                            egui::RichText::new(format!("{label} ({unit})")).size(12.5),
                        ));
                        if let Some(field) = self.constants_input.get_mut(index) {
                            let response = ui.add(
                                egui::TextEdit::singleline(field)
                                    .desired_width(90.0)
                                    .hint_text("not set"),
                            );
                            if response.lost_focus() {
                                save = true;
                            }
                        }
                        if self.constants.as_ref().and_then(|c| c.get(name)).is_some() {
                            ui.label(egui::RichText::new("set").color(MUTED).size(11.5));
                        }
                    });
                }
                if save {
                    let mut failure = None;
                    for (index, (name, _, _)) in constants::FIELDS.iter().enumerate() {
                        let text = self.constants_input.get(index).cloned().unwrap_or_default();
                        if let Some(c) = self.constants.as_mut() {
                            if let Err(e) = c.set(name, &text) {
                                failure = Some(e);
                            }
                        }
                    }
                    self.constants_note = Some(match failure {
                        Some(e) => e,
                        None => "Saved.".to_string(),
                    });
                }
                if let Some(note) = &self.constants_note {
                    ui.label(egui::RichText::new(note).color(MUTED).size(11.5));
                }
            }
            Tab::Diagnostics => {
                let model = self
                    .model_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "none".to_string());
                let summary = match &self.diag {
                    Some(d) => {
                        let previous = match &self.previous_run {
                            Some(m) => format!(
                                "previous run ended at: {} (build {}, {} ms since the epoch)\n",
                                m.step, m.build, m.at_ms
                            ),
                            None => "previous run: nothing recorded\n".to_string(),
                        };
                        let head = format!(
                            "Startup\n  build: {} {}\n  platform: {}\n  engine in this build: {}\n  engine probe: {}\n  model: {}\n  models folder: {}\n  log: {}\n\n",
                            env!("CARGO_PKG_NAME"),
                            env!("CARGO_PKG_VERSION"),
                            self.platform_note,
                            if zenvi_infer::DEFERRED {
                                "llama.cpp, loaded on demand"
                            } else if zenvi_infer::LINKED_AVAILABLE {
                                "llama.cpp, linked"
                            } else {
                                "none"
                            },
                            self.engine_probe.clone().unwrap_or_else(|| "not run".to_string()),
                            model,
                            self.models_dir.as_ref().map(|d| d.display().to_string()).unwrap_or_else(|| "none".to_string()),
                            d.path().display()
                        );
                        format!("{previous}{head}{}", d.summary(&self.platform_note, env!("CARGO_PKG_VERSION"), &model))
                    }
                    None => zenvi_core::strings::Key::ChatNoLog.text(self.language()).to_string(),
                };
                let requests = match zenvi_core::log::log_path() {
                    Some(path) => zenvi_core::log::read_from_disk(path),
                    None => Vec::new(),
                };
                let request_text = if requests.is_empty() {
                    "No request has left this device since the log started.".to_string()
                } else {
                    requests.iter().map(|e| e.to_line()).collect::<Vec<_>>().join("\n")
                };
                ui.horizontal(|ui| {
                    ui.label(zenvi_core::strings::Key::DiagTitle.text(self.language()));
                    if ui.button(zenvi_core::strings::Key::DiagCopy.text(self.language())).clicked() {
                        ui.ctx().copy_text(format!("{summary}\n\nRequests\n{request_text}"));
                    }
                    if zenvi_infer::LINKED_AVAILABLE
                        && ui.button(zenvi_core::strings::Key::DiagProbe.text(self.language())).clicked()
                    {
                        // Marked on both sides of the call, so a death inside
                        // the engine leaves "engine probe begin" as the last
                        // thing the next run can read.
                        mark("engine probe begin");
                        let result = zenvi_infer::backend_only();
                        mark("engine probe done");
                        let text = match result {
                            Ok((n, names)) => format!("engine probe: {n} device(s): {names}"),
                            Err(e) => format!("engine probe failed: {e}"),
                        };
                        if let Some(d) = &self.diag {
                            d.log(&text);
                        }
                        record(&text);
                        self.engine_probe = Some(text);
                    }
                });
                ui.separator();
                ui.label(format!(
                    "{} {}",
                    zenvi_core::strings::Key::DiagRequests.text(self.language()),
                    requests.len()
                ));
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(request_text).monospace().size(11.0)).wrap());
                    ui.separator();
                    ui.add(egui::Label::new(egui::RichText::new(summary).monospace().size(11.0)).wrap());
                });
            }
            Tab::Settings => {
                let backend = match self.backend() {
                    engine::Backend::Linked => {
                        if zenvi_infer::DEFERRED {
                            "llama.cpp, loaded when a question is asked".to_string()
                        } else {
                            "llama.cpp, linked into the app".to_string()
                        }
                    }
                    engine::Backend::Cli(p) => format!("llama.cpp binary at {}", p.display()),
                    engine::Backend::Unset => "none in this build".to_string(),
                    engine::Backend::Off => "off".to_string(),
                };
                let mut on = self.engine_enabled;
                if ui.checkbox(&mut on, zenvi_core::strings::Key::SettingsEngineToggle.text(self.language())).changed() {
                    self.engine_enabled = on;
                    match &self.settings_path {
                        Some(path) => match write_engine_setting(path, on) {
                            Ok(()) => {
                                if let Some(d) = &self.diag {
                                    d.log(&format!("engine switched {} and saved", if on { "on" } else { "off" }));
                                }
                            }
                            Err(e) => {
                                self.error = Some(format!(
                                    "The setting could not be saved, so it lasts until the app closes: {e}"
                                ));
                                if let Some(d) = &self.diag {
                                    d.log(&format!("engine setting not saved: {e}"));
                                }
                            }
                        },
                        None => {
                            if let Some(d) = &self.diag {
                                d.log("engine switched for this session; there is nowhere to save it");
                            }
                        }
                    }
                }
                ui.label(format!("Engine: {backend}"));
                ui.label(match &self.model_path {
                    Some(m) => format!("Model: {}", m.display()),
                    None => "Model: none".to_string(),
                });
                if let Some(dir) = &self.models_dir {
                    ui.label(format!("Models folder: {}", dir.display()));
                }
                ui.separator();
                ui.label(zenvi_core::strings::Key::SettingsAppearance.text(self.language()));
                ui.horizontal(|ui| {
                    for theme in Theme::ALL {
                        let selected = self.theme == theme;
                        let label = if selected {
                            egui::RichText::new(theme.name()).color(theme.accent())
                        } else {
                            egui::RichText::new(theme.name())
                        };
                        if ui.selectable_label(selected, label).clicked() && !selected {
                            self.theme = theme;
                            if let Some(path) = &self.settings_path {
                                if let Err(e) = write_theme_setting(path, theme) {
                                    self.error = Some(format!("The theme could not be saved: {e}"));
                                }
                            }
                            if let Some(d) = &self.diag {
                                d.log(&format!("theme set to {}", theme.key()));
                            }
                        }
                    }
                });
                ui.add_space(4.0);
                ui.label(zenvi_core::strings::Key::SettingsTextSize.text(self.language()));
                ui.horizontal(|ui| {
                    for size in TextSize::ALL {
                        let selected = self.text_size == size;
                        if ui.selectable_label(selected, size.name()).clicked() && !selected {
                            self.text_size = size;
                            if let Some(path) = &self.settings_path {
                                if let Err(e) = update_setting(path, "text", size.key()) {
                                    self.error = Some(format!("The text size could not be saved: {e}"));
                                }
                            }
                            if let Some(d) = &self.diag {
                                d.log(&format!("text size set to {}", size.key()));
                            }
                        }
                    }
                });
                let mut contrast = self.high_contrast;
                if ui.checkbox(&mut contrast, zenvi_core::strings::Key::SettingsHighContrast.text(self.language())).changed() {
                    self.high_contrast = contrast;
                    if let Some(path) = &self.settings_path {
                        let value = if contrast { "high" } else { "normal" };
                        if let Err(e) = update_setting(path, "contrast", value) {
                            self.error = Some(format!("The contrast setting could not be saved: {e}"));
                        }
                    }
                    if let Some(d) = &self.diag {
                        d.log(&format!("high contrast {}", if contrast { "on" } else { "off" }));
                    }
                }
                if ui.button(zenvi_core::strings::Key::SettingsDiagnostics.text(self.language())).clicked() {
                    self.tab = Tab::Diagnostics;
                }
                ui.separator();
                ui.label(zenvi_core::strings::Key::SettingsModels.text(self.language()));
                self.draw_model_list(ui, false);
                ui.separator();
                // Your data: what is stored, where, and one way to remove all
                // of it. The second tap is the confirmation, and there is no
                // third state to get lost in.
                ui.label(zenvi_core::strings::Key::DataTitle.text(self.language()));
                let memories = self.memory.as_ref().map(|m| m.items().len()).unwrap_or(0);
                let tasks = self.tasks.as_ref().map(|t| t.items().len()).unwrap_or(0);
                let figures = self
                    .constants
                    .as_ref()
                    .map(|c| constants::FIELDS.iter().filter(|(n, _, _)| c.get(n).is_some()).count())
                    .unwrap_or(0);
                // The pattern comes from the catalogue, so the numbers are
                // filled in rather than the line being rebuilt here.
                let mut counts = zenvi_core::strings::Key::DataCounts
                    .text(self.language())
                    .to_string();
                for number in [memories, tasks, figures] {
                    counts = counts.replacen("{}", &number.to_string(), 1);
                }
                ui.label(egui::RichText::new(counts).size(12.5));
                if let Some(dir) = &self.log_dir {
                    ui.label(
                        egui::RichText::new(dir.display().to_string())
                            .color(MUTED)
                            .size(11.5),
                    );
                }
                if self.delete_armed {
                    ui.label(
                        egui::RichText::new(
                            zenvi_core::strings::Key::DataConfirm.text(self.language()),
                        )
                        .color(egui::Color32::from_rgb(220, 160, 120))
                        .size(12.5),
                    );
                }
                let button = if self.delete_armed {
                    egui::Button::new(
                        egui::RichText::new(zenvi_core::strings::Key::DataDelete.text(self.language()))
                            .color(egui::Color32::from_rgb(230, 120, 120)),
                    )
                } else {
                    egui::Button::new(
                        egui::RichText::new(zenvi_core::strings::Key::DataDelete.text(self.language())),
                    )
                };
                if ui.add(button).clicked() {
                    if !self.delete_armed {
                        self.delete_armed = true;
                    } else {
                        self.delete_armed = false;
                        let mut failure = None;
                        if let Some(m) = self.memory.as_mut() {
                            if let Err(e) = m.clear() {
                                failure = Some(e);
                            }
                        }
                        if let Some(t) = self.tasks.as_mut() {
                            if let Err(e) = t.clear() {
                                failure = Some(e);
                            }
                        }
                        if let Some(c) = self.constants.as_mut() {
                            if let Err(e) = c.clear() {
                                failure = Some(e);
                            }
                        }
                        self.constants_input = vec![String::new(); constants::FIELDS.len()];
                        self.data_note = Some(match failure {
                            Some(e) => e,
                            None => zenvi_core::strings::Key::DataDeleted
                                .text(self.language())
                                .to_string(),
                        });
                        if let Some(d) = &self.diag {
                            d.log("data: memory, tasks and ledger figures deleted by the person");
                        }
                    }
                }
                if ui
                    .button(zenvi_core::strings::Key::DataExport.text(self.language()))
                    .clicked()
                {
                    let memories: Vec<_> = self
                        .memory
                        .as_ref()
                        .map(|m| m.items().to_vec())
                        .unwrap_or_default();
                    let tasks: Vec<_> = self
                        .tasks
                        .as_ref()
                        .map(|t| t.items().to_vec())
                        .unwrap_or_default();
                    let figures: Vec<(&str, Option<f64>)> = constants::FIELDS
                        .iter()
                        .map(|(name, _, _)| {
                            (*name, self.constants.as_ref().and_then(|c| c.get(name)))
                        })
                        .collect();
                    let now = now_ms();
                    let json = export::to_json(&memories, &tasks, &figures, now);
                    match self.log_dir.as_deref() {
                        Some(dir) => match export::write(dir, &json, now) {
                            Ok(path) => {
                                self.data_note = Some(
                                    zenvi_core::strings::Key::DataExported
                                        .text(self.language())
                                        .replace("{}", &path.display().to_string()),
                                );
                                if let Some(d) = &self.diag {
                                    d.log("data: exported to a plain file");
                                }
                            }
                            Err(e) => self.data_note = Some(e),
                        },
                        None => self.data_note = Some("There is no folder to export into.".to_string()),
                    }
                }
                ui.label(
                    egui::RichText::new(
                        zenvi_core::strings::Key::DataExportWarning.text(self.language()),
                    )
                    .color(MUTED)
                    .size(11.5),
                );
                if let Some(note) = &self.data_note {
                    ui.label(egui::RichText::new(note).color(MUTED).size(11.5));
                }
            }
            }
        });
    }
}

/// Android entry point. The activity calls this; there is no main() on Android.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    // The log goes where a person can reach it without a cable. The external
    // files directory is that place on Android; the internal one is the
    // fallback when the external storage is not mounted.
    let data_dir = app
        .external_data_path()
        .or_else(|| app.internal_data_path());
    if let Some(dir) = &data_dir {
        let _ = std::fs::create_dir_all(dir);
        let _ = LOG_PATH.set(dir.join("diagnostics.log"));
        zenvi_core::log::set_log_path(dir.join("requests.log"));
        let marks = zenvi_core::startup::Marks::new(dir.join("startup.txt"));
        // Read what the last run left behind before writing anything new.
        let _ = PREVIOUS_RUN.set(marks.last());
        let _ = MARKS.set(marks);
    }
    // Kept before anything is built: the data key is wrapped by a key the
    // Keystore holds, and that needs this handle.
    let _ = ANDROID_APP.set(app.clone());
    install_panic_hook();
    mark("process start");
    if zenvi_infer::PROBE {
        // The probe build: prove the C++ runtime loads before anything else runs.
        mark("cxx probe begin");
        let seen = zenvi_infer::probe::run();
        mark("cxx probe done");
        record(&format!("cxx probe returned: {seen}"));
    }
    record("android_main entered");
    let models_dir = app
        .external_data_path()
        .or_else(|| app.internal_data_path())
        .map(|d| d.join("models"));
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let log_dir = data_dir.clone();
    let models = models_dir.clone();
    mark("window");
    record("asking for a window with the default settings");
    let result = eframe::run_native(
        "Zenvi",
        options,
        Box::new(move |cc| {
            mark("fonts");
            record("window created, installing fonts");
            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                install_fonts(&cc.egui_ctx);
                App::with_paths(log_dir, models)
            })) {
                Ok(app) => Ok(Box::new(app) as Box<dyn eframe::App>),
                Err(_) => {
                    record("the first screen could not be built; falling back to plain fonts");
                    Ok(Box::new(App::with_paths(None, None)) as Box<dyn eframe::App>)
                }
            }
        }),
    );
    match result {
        Ok(()) => record("the app closed normally"),
        Err(e) => {
            // A device whose graphics driver refuses the default setup is worth
            // one more attempt with hardware acceleration off, which is slower
            // but far more forgiving.
            record(&format!("the window could not be created: {e}"));
            record("trying again with hardware acceleration off");
            let fallback = eframe::NativeOptions {
                hardware_acceleration: eframe::HardwareAcceleration::Off,
                ..Default::default()
            };
            let log_dir = data_dir.clone();
            let models = models_dir.clone();
            let second = eframe::run_native(
                "Zenvi",
                fallback,
                Box::new(move |cc| {
                    record("window created without hardware acceleration");
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        install_fonts(&cc.egui_ctx);
                        App::with_paths(log_dir, models)
                    })) {
                        Ok(app) => Ok(Box::new(app) as Box<dyn eframe::App>),
                        Err(_) => {
                            record("the first screen could not be built after the fallback either");
                            Ok(Box::new(App::with_paths(None, None)) as Box<dyn eframe::App>)
                        }
                    }
                }),
            );
            match second {
                Ok(()) => record("the app closed normally after the fallback"),
                Err(e) => record(&format!("the fallback failed too: {e}")),
            }
        }
    }
}



#[cfg(target_os = "android")]
fn android_logger_init() {}

#[cfg(test)]
mod settings_tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-settings-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir.join("settings.txt")
    }

    #[test]
    fn a_saved_theme_reads_back_and_keeps_the_engine_line() {
        let path = temp("theme");
        write_engine_setting(&path, true).unwrap();
        write_theme_setting(&path, Theme::Iris).unwrap();
        assert_eq!(read_theme_setting(&path), Some(Theme::Iris));
        assert_eq!(read_engine_setting(&path), Some(true));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("engine_enabled=1"));
        assert!(text.contains("theme=iris"));
    }

    #[test]
    fn an_unknown_theme_name_falls_back_to_the_default() {
        let path = temp("unknown-theme");
        std::fs::write(&path, "theme=chartreuse\n").unwrap();
        assert_eq!(read_theme_setting(&path), None);
    }

    #[test]
    fn every_theme_has_a_name_and_a_key() {
        for t in Theme::ALL {
            assert!(!t.name().is_empty());
            assert_eq!(Theme::from_key(t.key()), Some(t));
        }
    }

    #[test]
    fn a_missing_file_means_the_default() {
        let path = std::env::temp_dir().join("zenvi-settings-missing/settings.txt");
        assert_eq!(read_engine_setting(&path), None);
    }

    #[test]
    fn a_larger_size_grows_the_text_and_going_back_restores_it() {
        // The real path, on a real egui context: sizes are set absolutely from
        // the originals, so choosing Large and then Default must return to the
        // starting size rather than to something smaller.
        let ctx = egui::Context::default();
        let before = ctx.style().text_styles.get(&egui::TextStyle::Body).unwrap().size;
        apply_text_size(&ctx, TextSize::Extra);
        let bigger = ctx.style().text_styles.get(&egui::TextStyle::Body).unwrap().size;
        assert!(bigger > before, "extra large must be larger than the default");
        apply_text_size(&ctx, TextSize::Large);
        let large = ctx.style().text_styles.get(&egui::TextStyle::Body).unwrap().size;
        assert!(large < bigger && large > before);
        apply_text_size(&ctx, TextSize::Default);
        let back = ctx.style().text_styles.get(&egui::TextStyle::Body).unwrap().size;
        assert!((back - before).abs() < 0.01, "returning to Default restores the size");
    }

    #[test]
    fn high_contrast_raises_the_ratio_between_text_and_background() {
        let base = egui::Visuals::dark();
        let before = contrast_ratio(body_text_color(&base), base.panel_fill);
        let raised = high_contrast(base);
        let after = contrast_ratio(body_text_color(&raised), raised.panel_fill);
        assert!(after > before, "high contrast must beat the default: {after} vs {before}");
        assert!(after >= 7.0, "text on a panel should reach AAA for body text, got {after}");
        assert!(raised.widgets.inactive.bg_stroke.width > egui::Visuals::dark().widgets.inactive.bg_stroke.width);
    }

    #[test]
    fn the_contrast_setting_round_trips() {
        let path = temp("contrast");
        update_setting(&path, "contrast", "high").unwrap();
        assert_eq!(read_setting(&path, "contrast").as_deref(), Some("high"));
        update_setting(&path, "contrast", "normal").unwrap();
        assert_eq!(read_setting(&path, "contrast").as_deref(), Some("normal"));
        // and it does not disturb the other settings
        write_theme_setting(&path, Theme::Iris).unwrap();
        update_setting(&path, "contrast", "high").unwrap();
        assert_eq!(read_theme_setting(&path), Some(Theme::Iris));
    }

    #[test]
    fn the_memory_budget_comes_from_total_memory_less_a_reserve() {
        // A 6 GB phone. The 1.1 GB model needs 2100 MB and must fit; the 4.7 GB
        // model needs 6500 MB and must not. The old code took a flat 60 percent
        // of total memory and never said what figure it had used, so a 3.4 GB
        // machine drew a picture telling him a 2100 MB model did not fit.
        let phone = "MemTotal:        6000000 kB\nMemAvailable:     900000 kB\n";
        let budget = memory_budget_mb(phone).unwrap();
        assert!(budget > 2100, "a 6 GB phone must allow a 2100 MB model, got {budget}");
        assert!(budget < 6500, "a 6 GB phone must not allow a 6500 MB model, got {budget}");
        // Free memory is ignored: the same total gives the same budget
        // whatever is available right now.
        let busy = "MemTotal:        6000000 kB\nMemAvailable:     100000 kB\n";
        assert_eq!(memory_budget_mb(busy), Some(budget));
        // A small machine keeps a floor rather than a proportional reserve.
        let small = "MemTotal:         900000 kB\n";
        assert!(memory_budget_mb(small).unwrap() >= 300);
        assert_eq!(memory_budget_mb("nothing here"), None);
    }

    #[test]
    fn the_ledger_asks_for_the_next_missing_figure() {
        // With the constants entered, the reason changes from "no server speed
        // set" to "no local energy measurement". That is the whole point of the
        // form: the screen says what to do next rather than only that it cannot
        // answer.
        let inputs = zenvi_core::ledger::LedgerInputs {
            input_tokens: 100,
            output_tokens: 200,
            server_tokens_per_second: Some(40.0),
            server_power_w: Some(400.0),
            pue: Some(1.2),
            local_wh: None,
            local_provenance: zenvi_core::ledger::Provenance::Unknown,
            datacentre_litres_per_kwh: Some(1.8),
            grid_litres_per_kwh: Some(3.1),
            rupees_per_kwh: Some(8.0),
            cloud_price_in_per_mtok: Some(0.4),
            cloud_price_out_per_mtok: Some(1.2),
            money: zenvi_core::ledger::MoneyFormat::for_locale("en", "INR"),
        };
        let lines = zenvi_core::ledger::ledger_lines(&inputs);
        for line in &lines {
            match &line.figure {
                zenvi_core::ledger::Figure::Unknown(reason) => {
                    assert_eq!(*reason, "no local energy measurement", "{}", line.label)
                }
                zenvi_core::ledger::Figure::Known(_) => {
                    panic!("{} was known without a local measurement", line.label)
                }
            }
        }
    }

    #[test]
    fn the_ledger_says_unknown_rather_than_zero() {
        // A zero would read as a measurement. With nothing set, every line must
        // be unknown and carry its reason.
        let inputs = zenvi_core::ledger::LedgerInputs {
            input_tokens: 0,
            output_tokens: 0,
            server_tokens_per_second: None,
            server_power_w: None,
            pue: None,
            local_wh: None,
            local_provenance: zenvi_core::ledger::Provenance::Unknown,
            datacentre_litres_per_kwh: None,
            grid_litres_per_kwh: None,
            rupees_per_kwh: None,
            cloud_price_in_per_mtok: None,
            cloud_price_out_per_mtok: None,
            money: zenvi_core::ledger::MoneyFormat::for_locale("en", "INR"),
        };
        let lines = zenvi_core::ledger::ledger_lines(&inputs);
        assert_eq!(lines.len(), 3);
        for line in &lines {
            assert!(
                matches!(line.figure, zenvi_core::ledger::Figure::Unknown(_)),
                "{} was not unknown with no inputs",
                line.label
            );
            assert!(line.render().starts_with("unknown"));
        }
    }

    #[test]
    fn choosing_a_model_finishes_the_first_run() {
        // The model question is the last one, so the answer to it is what turns
        // the gate off. This checks it through the settings file, the same way
        // the app reads it at startup.
        let dir = std::env::temp_dir().join("zenvi-first-run-model");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = App::with_paths(Some(dir.clone()), None);
        app.onboarding.language = "en".to_string();
        app.onboarding.name = "Salman".to_string();
        app.onboarding.country = "IN".to_string();
        app.onboarding.currency = "INR".to_string();
        app.onboarding.mode = Some(zenvi_core::onboarding::Mode::Local);
        app.onboarding.model = Some("qwen2.5-1.5b-instruct-q4_k_m".to_string());
        app.save_answers();
        let back = settings::load_onboarding(&dir.join("settings.txt"));
        assert_eq!(back.model.as_deref(), Some("qwen2.5-1.5b-instruct-q4_k_m"));
        assert!(back.complete(), "the first run should be finished after the model question");
    }

    #[test]
    fn a_country_answer_must_be_two_letters() {
        // The button and the saved answer ask the same question, so a value the
        // button accepts is a value the core accepts.
        let dir = std::env::temp_dir().join("zenvi-country-answer");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = App::with_paths(Some(dir), None);
        for (typed, accepted) in [("", false), ("i", false), ("in", true), ("IND", false), ("12", false)] {
            app.onboarding.country = typed.to_string();
            assert_eq!(app.is_country_answer(), accepted, "country {typed:?}");
        }
    }

    #[test]
    fn a_currency_answer_must_be_three_letters() {
        let dir = std::env::temp_dir().join("zenvi-currency-answer");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = App::with_paths(Some(dir), None);
        for (typed, accepted) in [("", false), ("in", false), ("inr", true), ("INRX", false), ("12r", false)] {
            app.onboarding.currency = typed.to_string();
            assert_eq!(app.is_currency_answer(), accepted, "currency {typed:?}");
        }
    }

    #[test]
    fn an_answer_is_saved_as_it_is_given() {
        // The screen calls this after every question, so a half-finished first
        // run survives the app closing. It reads back through the same file the
        // app loads at startup, not through the struct it just wrote.
        let dir = std::env::temp_dir().join("zenvi-first-run-save");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = App::with_paths(Some(dir.clone()), None);
        app.onboarding.language = "ml".to_string();
        app.onboarding.name = "Salman".to_string();
        app.save_answers();
        let back = settings::load_onboarding(&dir.join("settings.txt"));
        assert_eq!(back.language, "ml");
        assert_eq!(back.name, "Salman");
        assert_eq!(back.step(), zenvi_core::onboarding::Step::Country);
    }

    #[test]
    fn a_first_run_is_unfinished_until_every_question_is_answered() {
        use zenvi_core::onboarding::{Mode, Onboarding, Step};
        let path = temp("firstrun-title");
        let fresh = zenvi_core::onboarding::Onboarding::default();
        assert!(!fresh.complete());
        assert_eq!(zenvi_core::strings::title_for(fresh.step()).text("en"), "Choose your language");
        let mut done = Onboarding {
            language: "ml".to_string(),
            name: "Salman".to_string(),
            country: "IN".to_string(),
            currency: "INR".to_string(),
            mode: Some(Mode::Local),
            model: Some("qwen05".to_string()),
        };
        assert_eq!(done.step(), Step::Done);
        assert!(done.complete());
        settings::save_onboarding(&path, &done).unwrap();
        assert!(settings::load_onboarding(&path).complete(), "a finished first run stays finished");
        // And the title of a step comes back in the chosen language.
        done.language = "ml".to_string();
        assert_eq!(zenvi_core::strings::title_for(Step::Name).text(&done.language), "സെൻവി നിങ്ങളെ എന്ത് വിളിക്കണം?");
    }

    #[test]
    fn a_long_label_is_shrunk_rather_than_clipped() {
        // Five equal slots on a 420 wide screen are 84 points each.
        assert_eq!(fit_text_size(30.0, 84.0, 13.0), 13.0, "a label that fits keeps its size");
        let shrunk = fit_text_size(100.0, 84.0, 13.0);
        assert!(shrunk < 13.0, "a label that does not fit is shrunk");
        assert!((shrunk - 10.4).abs() < 0.2, "shrunk in proportion, got {shrunk}");
        // Wide enough to need less than the floor: the floor wins.
        assert_eq!(fit_text_size(200.0, 84.0, 13.0), 9.0);
        assert_eq!(fit_text_size(1000.0, 84.0, 13.0), 9.0, "and never below the floor");
        assert_eq!(fit_text_size(0.0, 84.0, 13.0), 13.0, "an unmeasured label keeps its size");
    }

    #[test]
    fn every_text_size_round_trips() {
        for size in TextSize::ALL {
            assert_eq!(TextSize::from_key(size.key()), Some(size));
        }
        assert_eq!(TextSize::from_key("enormous"), None);
        assert!(TextSize::Small.scale() < TextSize::Default.scale());
        assert!(TextSize::Default.scale() < TextSize::Large.scale());
        assert!(TextSize::Large.scale() < TextSize::Extra.scale());
    }
}
