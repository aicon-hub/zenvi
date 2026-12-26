use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::thread;

use eframe::egui;
use zenvi_core::diagnostics::Diagnostics;
use zenvi_infer::{Engine, GenerateRequest, LlamaCli};

/// Where the log lives on desktop. Android supplies its own directory.
fn default_log_dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
    Some(base.join("zenvi"))
}

/// Loads the fonts the interface needs. egui ships Latin only, so the scripts
/// the app supports are added here and checked by the script test screen.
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

enum Ev {
    Chunk(String),
    Done(f64),
    Failed(String),
}

struct App {
    tab: Tab,
    messages: Vec<Msg>,
    input: String,
    rx: Option<Receiver<Ev>>,
    busy: bool,
    last_speed: Option<f64>,
    error: Option<String>,
    engine_path: Option<PathBuf>,
    model_path: Option<PathBuf>,
    /// Test hook: a prompt sent on the first frame, so a screenshot can show a
    /// real answer without anyone typing.
    demo_ask: Option<String>,
    /// Test hook: renders sample text in the scripts the interface must support.
    script_test: bool,
    diag: Option<Diagnostics>,
    platform_note: String,
}

impl App {
    fn new() -> Self {
        Self::with_log_dir(default_log_dir())
    }

    fn with_log_dir(dir: Option<PathBuf>) -> Self {
        let diag = dir.and_then(|d| Diagnostics::new(&d).ok());
        if let Some(d) = &diag {
            d.log("app starting");
        }
        let engine_path = std::env::var_os("ZENVI_ENGINE").map(PathBuf::from);
        let model_path = std::env::var_os("ZENVI_MODEL").map(PathBuf::from);
        let mut messages = Vec::new();
        messages.push(Msg {
            from_user: false,
            text: "Zenvi. Everything here runs on this machine.".to_string(),
        });
        Self {
            tab: Tab::Chat,
            messages,
            input: String::new(),
            rx: None,
            busy: false,
            last_speed: None,
            error: None,
            engine_path,
            model_path,
            demo_ask: std::env::var("ZENVI_DEMO_ASK").ok(),
            script_test: std::env::var("ZENVI_SCRIPT_TEST").is_ok(),
            diag,
            platform_note: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
        }
    }

    fn ready(&self) -> bool {
        match (&self.engine_path, &self.model_path) {
            (Some(e), Some(m)) => e.exists() && m.exists(),
            _ => false,
        }
    }

    fn drain(&mut self) {
        let mut finished = false;
        if let Some(rx) = &self.rx {
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    Ev::Chunk(text) => {
                        if let Some(last) = self.messages.last_mut() {
                            last.text.push_str(&text);
                        }
                    }
                    Ev::Done(speed) => {
                        if let Some(d) = &self.diag {
                            d.log(&format!("answer finished at {speed:.1} tokens/s"));
                        }
                        self.last_speed = Some(speed);
                        finished = true;
                    }
                    Ev::Failed(message) => {
                        if let Some(d) = &self.diag {
                            d.log(&format!("engine error: {message}"));
                        }
                        self.error = Some(message);
                        if let Some(last) = self.messages.last_mut() {
                            last.text.push_str("(the engine stopped before answering)");
                        }
                        finished = true;
                    }
                }
            }
        }
        if finished {
            self.rx = None;
            self.busy = false;
        }
    }

    fn send(&mut self, ctx: &egui::Context) {
        let prompt_text = self.input.trim().to_string();
        if prompt_text.is_empty() || self.busy {
            return;
        }
        let (engine_path, model_path) = match (&self.engine_path, &self.model_path) {
            (Some(e), Some(m)) => (e.clone(), m.clone()),
            _ => {
                self.error = Some("No local model set. Set ZENVI_ENGINE and ZENVI_MODEL.".to_string());
                return;
            }
        };

        self.messages.push(Msg { from_user: true, text: prompt_text.clone() });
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

        let (tx, rx) = channel();
        self.rx = Some(rx);
        let ctx = ctx.clone();
        thread::spawn(move || {
            let mut engine = LlamaCli::new(engine_path, model_path);
            let request = GenerateRequest { prompt, max_tokens: 256, temperature: 0.7, threads: 0 };
            let result = engine.generate(&request, &mut |chunk| {
                let _ = tx.send(Ev::Chunk(chunk.to_string()));
                ctx.request_repaint();
            });
            match result {
                Ok(stats) => {
                    let _ = tx.send(Ev::Done(stats.tokens_per_second()));
                }
                Err(e) => {
                    let _ = tx.send(Ev::Failed(e.to_string()));
                }
            }
            ctx.request_repaint();
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain();
        if let Some(question) = self.demo_ask.take() {
            self.input = question;
            self.send(ctx);
        }
        if self.busy {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }

        egui::TopBottomPanel::top("header").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("Zenvi");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let label = if self.ready() { "Local" } else { "No model" };
                    ui.label(label);
                });
            });
        });

        egui::TopBottomPanel::bottom("nav").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (tab, label) in [
                    (Tab::Chat, "Chat"),
                    (Tab::Memory, "Memory"),
                    (Tab::Tasks, "Tasks"),
                    (Tab::Ledger, "Ledger"),
                    (Tab::Diagnostics, "Diagnostics"),
                    (Tab::Settings, "Settings"),
                ] {
                    if ui.selectable_label(self.tab == tab, label).clicked() {
                        self.tab = tab;
                    }
                }
            });
        });

        if self.tab == Tab::Chat {
            egui::TopBottomPanel::bottom("composer").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.input)
                            .hint_text("Ask Zenvi")
                            .desired_width(f32::INFINITY),
                    );
                    let entered = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if ui.button("Send").clicked() || entered {
                        self.send(ctx);
                    }
                });
                if let Some(err) = &self.error {
                    ui.colored_label(egui::Color32::from_rgb(220, 120, 120), err);
                }
                if let Some(speed) = self.last_speed {
                    ui.small(format!("{speed:.1} tokens/s, local"));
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

        egui::CentralPanel::default().show(ctx, |ui| match self.tab {
            Tab::Chat => {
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
                                    ui.label(&m.text);
                                });
                        });
                        ui.add_space(6.0);
                    }
                });
            }
            Tab::Memory => {
                ui.label("Memory: not built yet");
            }
            Tab::Tasks => {
                ui.label("Tasks: not built yet");
            }
            Tab::Ledger => {
                ui.label("Green Ledger: arithmetic is tested, screen is not built yet");
            }
            Tab::Diagnostics => {
                let model = self
                    .model_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| "none".to_string());
                let summary = match &self.diag {
                    Some(d) => d.summary(&self.platform_note, env!("CARGO_PKG_VERSION"), &model),
                    None => "no log file could be opened".to_string(),
                };
                ui.horizontal(|ui| {
                    ui.label("Diagnostics");
                    if ui.button("Copy").clicked() {
                        ui.ctx().copy_text(summary.clone());
                    }
                });
                ui.separator();
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add(egui::Label::new(egui::RichText::new(summary).monospace()).wrap());
                });
            }
            Tab::Settings => {
                ui.label(format!("Engine: {:?}", self.engine_path));
                ui.label(format!("Model: {:?}", self.model_path));
                ui.label("Set ZENVI_ENGINE and ZENVI_MODEL to point at a llama.cpp binary and a GGUF file.");
            }
        });
    }
}

/// Android entry point. The activity calls this; there is no main() on Android.
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    let data_dir = app.internal_data_path();
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Zenvi",
        options,
        Box::new(|cc| {
            install_fonts(&cc.egui_ctx);
            Ok(Box::new(App::with_log_dir(data_dir)))
        }),
    );
}



#[cfg(target_os = "android")]
fn android_logger_init() {}
