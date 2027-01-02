//! Renders the app's own screens to PNG files, offscreen and headless.
//!
//! Why this exists: a test can prove a contrast ratio, but it cannot show
//! whether a screen looks right. The phone screens cannot be photographed from
//! here, so the app draws itself into an image instead.
//!
//! How this stays honest: the harness calls [`crate::App::draw`], which is the
//! single function `eframe::App::update` calls and the only place the widget
//! tree is built. There is no second copy of the interface for rendering, so a
//! screen that looks wrong here is a screen that looks wrong in the app.
//!
//! The rasteriser below is a small software approximation of what the GPU does:
//! triangles, a font atlas, alpha blending. It does not do egui's gamma
//! conversion, so pixel colours can differ slightly from a device. Layout,
//! spacing, wrapping and glyphs do not.

use eframe::egui;
use std::path::Path;

/// One rendered screen: the file name, the pixels, and how many distinct
/// colours it used. A screen with one colour is a screen that did not draw.
pub struct Shot {
    pub name: String,
    pub width: usize,
    pub height: usize,
    pub colours: usize,
}

/// Renders every screen the app has to `out_dir` and returns what it wrote.
pub fn render_all(out_dir: &Path, width: usize, height: usize) -> std::io::Result<Vec<Shot>> {
    std::fs::create_dir_all(out_dir)?;
    let mut shots = Vec::new();
    for (name, tab) in [
        ("home", crate::Tab::Home),
        ("chat", crate::Tab::Chat),
        ("ledger", crate::Tab::Ledger),
        ("memory", crate::Tab::Memory),
        ("tasks", crate::Tab::Tasks),
        ("diagnostics", crate::Tab::Diagnostics),
        ("settings", crate::Tab::Settings),
    ] {
        let image = render_screen(tab, width, height, false, "en");
        let colours = distinct_colours(&image, width, height);
        std::fs::write(out_dir.join(format!("{name}.png")), encode_png(&image, width, height))?;
        shots.push(Shot { name: name.to_string(), width, height, colours });
    }
    // The same screen with the accessibility settings on, so their effect is a
    // file rather than a description.
    let image = render_screen(crate::Tab::Settings, width, height, true, "en");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("settings-high-contrast.png"), encode_png(&image, width, height))?;
    shots.push(Shot {
        name: "settings-high-contrast".to_string(),
        width,
        height,
        colours,
    });
    // The home screen in Malayalam, so the interface in the language he reads is
    // a file rather than a claim.
    let image = render_screen(crate::Tab::Home, width, height, false, "ml");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("home-malayalam.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "home-malayalam".to_string(), width, height, colours });
    // Settings in Malayalam too, because that screen's labels are read by key
    // now and a file is the only way to see whether they arrived.
    let image = render_screen(crate::Tab::Settings, width, height, false, "ml");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("settings-malayalam.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "settings-malayalam".to_string(), width, height, colours });
    // The chat screen in Malayalam, without the startup box, so the picture
    // shows the conversation and the composer rather than a log line that
    // changes every run.
    let image = render_chat_without_startup(width, height, "ml");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("chat-malayalam.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "chat-malayalam".to_string(), width, height, colours });
    // The chat screen while the engine loads. On a phone this is the longest
    // silent part of a question, and the line below the conversation is what
    // makes a stalled screen something he can describe in a sentence.
    let image = render_chat_loading(width, height, "en");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("chat-loading.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "chat-loading".to_string(), width, height, colours });
    // The chat after a load that ran out of memory: the engine's own message
    // turned into a sentence with a next step, in both languages.
    for (name, language) in [
        ("chat-out-of-memory", "en"),
        ("chat-out-of-memory-malayalam", "ml"),
        ("chat-speed", "en"),
        ("chat-speed-malayalam", "ml"),
    ] {
        if name.starts_with("chat-speed") {
            let image = render_chat_with_speed(width, height, language);
            let colours = distinct_colours(&image, width, height);
            std::fs::write(out_dir.join(format!("{name}.png")), encode_png(&image, width, height))?;
            shots.push(Shot { name: name.to_string(), width, height, colours });
            continue;
        }
        let image = render_chat_out_of_memory(width, height, language);
        let colours = distinct_colours(&image, width, height);
        std::fs::write(out_dir.join(format!("{name}.png")), encode_png(&image, width, height))?;
        shots.push(Shot { name: name.to_string(), width, height, colours });
    }
    // The first run, which a fresh install meets before any tab.
    let image = render_first_run(width, height);
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("setup-language.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "setup-language".to_string(), width, height, colours });
    // The next question, which is what a person sees after choosing English.
    let image = render_setup_step(width, height, "en", &[""]);
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("setup-name.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "setup-name".to_string(), width, height, colours });
    // And the country question, which needs a name to get past the second one.
    let image = render_setup_step(width, height, "en", &["Salman", "IN"]);
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("setup-country.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "setup-country".to_string(), width, height, colours });
    // And the currency question, which needs a country before it.
    let image = render_setup_step(width, height, "en", &["Salman", "IN", ""]);
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("setup-currency.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "setup-currency".to_string(), width, height, colours });
    // And the mode question, the last of the four that need only answers.
    let image = render_setup_step(width, height, "en", &["Salman", "IN", "INR", ""]);
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("setup-mode.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "setup-mode".to_string(), width, height, colours });
    // And the model question, which is the last of the five and the only one
    // that shows the model list.
    let image = render_setup_step(width, height, "en", &["Salman", "IN", "INR", "local"]);
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("setup-model.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "setup-model".to_string(), width, height, colours });
    // One of the screens that has no content yet, in Malayalam, because a
    // placeholder is text too and it should be in the language that was chosen.
    let image = render_screen(crate::Tab::Memory, width, height, false, "ml");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("memory-malayalam.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "memory-malayalam".to_string(), width, height, colours });
    // And the same screen with two memories saved, which is the state that
    // matters: a list that can be read, and a delete beside each line.
    let image = render_memory_with_items(width, height, "en");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("memory.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "memory".to_string(), width, height, colours });
    let image = render_tasks_with_items(width, height, "en");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("tasks.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "tasks".to_string(), width, height, colours });
    let image = render_ledger_with_constants(width, height, "en");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("ledger-constants.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "ledger-constants".to_string(), width, height, colours });
    // Settings with data in it, because the "Your data" section is at the
    // bottom and a fresh folder would show three zeroes.
    let image = render_settings_with_data(width, height, "en");
    let colours = distinct_colours(&image, width, height);
    std::fs::write(out_dir.join("settings-data.png"), encode_png(&image, width, height))?;
    shots.push(Shot { name: "settings-data".to_string(), width, height, colours });
    Ok(shots)
}

/// Fills in the first run, so a render of a real screen draws that screen and
/// not the question a fresh install is on. This was wrong for five cycles: the
/// gate landed in 0.9.26 and every screen render after it drew the name
/// question, including the two files named after the chat screen.
fn complete_first_run(app: &mut crate::App) {
    use zenvi_core::onboarding::Mode;
    if app.onboarding.language.is_empty() {
        app.onboarding.language = "en".to_string();
    }
    if app.onboarding.name.is_empty() {
        app.onboarding.name = "Salman".to_string();
    }
    if app.onboarding.country.is_empty() {
        app.onboarding.country = "IN".to_string();
    }
    if app.onboarding.currency.is_empty() {
        app.onboarding.currency = "INR".to_string();
    }
    if app.onboarding.mode.is_none() {
        app.onboarding.mode = Some(Mode::Local);
    }
    if app.onboarding.model.is_none() {
        app.onboarding.model = Some("qwen2.5-1.5b-instruct-q4_k_m".to_string());
    }
}

/// Builds the app exactly as a first run does, points it at a screen, and
/// draws it once into a buffer.
pub fn render_screen(
    tab: crate::Tab,
    width: usize,
    height: usize,
    accessible: bool,
    language: &str,
) -> Vec<u8> {
    render_with(tab, width, height, accessible, language, false, &[], true)
}


/// The memory screen with two items in it. A fresh folder has none, and a
/// picture of an empty list says nothing about the screen.
pub fn render_memory_with_items(width: usize, height: usize, language: &str) -> Vec<u8> {
    let ctx = egui::Context::default();
    let data = std::env::temp_dir().join("zenvi-render-memory");
    let _ = std::fs::remove_dir_all(&data);
    let _ = std::fs::create_dir_all(&data);
    let mut app = crate::App::with_paths(Some(data), None);
    if let Some(memory) = app.memory.as_mut() {
        let _ = memory.add("He reads Malayalam before English.", 1_700_000_000_000);
        let _ = memory.add("The phone is a Pixel, and the model runs on it.", 1_700_000_001_000);
    }
    complete_first_run(&mut app);
    app.tab = crate::Tab::Memory;
    app.onboarding.language = language.to_string();
    crate::install_fonts(&ctx);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width as f32, height as f32),
        )),
        max_texture_side: Some(4096),
        ..Default::default()
    };
    let first = ctx.run(input.clone(), |ctx| app.draw(ctx));
    let output = ctx.run(input, |ctx| app.draw(ctx));
    rasterise(&ctx, &output, &first.textures_delta, width, height, false)
}

/// The tasks screen with three tasks, one of them done, because an empty list
/// says nothing about how a finished task looks.
pub fn render_tasks_with_items(width: usize, height: usize, language: &str) -> Vec<u8> {
    let ctx = egui::Context::default();
    let data = std::env::temp_dir().join("zenvi-render-tasks");
    let _ = std::fs::remove_dir_all(&data);
    let _ = std::fs::create_dir_all(&data);
    let mut app = crate::App::with_paths(Some(data), None);
    if let Some(list) = app.tasks.as_mut() {
        let _ = list.add("Ring the bank about the statement");
        let _ = list.add("Read the letter from the tax office");
        let _ = list.add("Download a model on wifi");
        let _ = list.set_done(3, true);
    }
    complete_first_run(&mut app);
    app.tab = crate::Tab::Tasks;
    app.onboarding.language = language.to_string();
    crate::install_fonts(&ctx);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width as f32, height as f32),
        )),
        max_texture_side: Some(4096),
        ..Default::default()
    };
    let first = ctx.run(input.clone(), |ctx| app.draw(ctx));
    let output = ctx.run(input, |ctx| app.draw(ctx));
    rasterise(&ctx, &output, &first.textures_delta, width, height, false)
}

/// Settings with memories and tasks saved, so the data section shows figures
/// rather than three zeroes.
pub fn render_settings_with_data(width: usize, height: usize, language: &str) -> Vec<u8> {
    let ctx = egui::Context::default();
    let data = std::env::temp_dir().join("zenvi-render-settings-data");
    let _ = std::fs::remove_dir_all(&data);
    let _ = std::fs::create_dir_all(&data);
    let mut app = crate::App::with_paths(Some(data), None);
    if let Some(m) = app.memory.as_mut() {
        let _ = m.add("He reads Malayalam before English.", 1);
        let _ = m.add("The phone is a Pixel.", 2);
    }
    if let Some(t) = app.tasks.as_mut() {
        let _ = t.add("Ring the bank");
    }
    if let Some(c) = app.constants.as_mut() {
        let _ = c.set("tariff", "8");
    }
    complete_first_run(&mut app);
    app.tab = crate::Tab::Settings;
    app.onboarding.language = language.to_string();
    crate::install_fonts(&ctx);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width as f32, height as f32),
        )),
        max_texture_side: Some(4096),
        ..Default::default()
    };
    let first = ctx.run(input.clone(), |ctx| app.draw(ctx));
    let output = ctx.run(input, |ctx| app.draw(ctx));
    rasterise(&ctx, &output, &first.textures_delta, width, height, false)
}

/// The ledger with its constants entered and still no local measurement, which
/// is the state the form is for: the reasons change from "no server speed set"
/// to "no local energy measurement".
pub fn render_ledger_with_constants(width: usize, height: usize, language: &str) -> Vec<u8> {
    let ctx = egui::Context::default();
    let data = std::env::temp_dir().join("zenvi-render-ledger");
    let _ = std::fs::remove_dir_all(&data);
    let _ = std::fs::create_dir_all(&data);
    let mut app = crate::App::with_paths(Some(data), None);
    if let Some(c) = app.constants.as_mut() {
        let _ = c.set("server_tps", "40");
        let _ = c.set("server_w", "400");
        let _ = c.set("pue", "1.2");
        let _ = c.set("dc_l_per_kwh", "1.8");
        let _ = c.set("grid_l_per_kwh", "3.1");
        let _ = c.set("tariff", "8");
        let _ = c.set("api_in", "0.4");
        let _ = c.set("api_out", "1.2");
    }
    app.constants_input = crate::constants::FIELDS
        .iter()
        .map(|(name, _, _)| {
            app.constants
                .as_ref()
                .and_then(|c| c.get(name))
                .map(|v| format!("{v}"))
                .unwrap_or_default()
        })
        .collect();
    complete_first_run(&mut app);
    app.tab = crate::Tab::Ledger;
    app.onboarding.language = language.to_string();
    crate::install_fonts(&ctx);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width as f32, height as f32),
        )),
        max_texture_side: Some(4096),
        ..Default::default()
    };
    let first = ctx.run(input.clone(), |ctx| app.draw(ctx));
    let output = ctx.run(input, |ctx| app.draw(ctx));
    rasterise(&ctx, &output, &first.textures_delta, width, height, false)
}

/// The first-run screen as a fresh install shows it: no language chosen, so the
/// language question is the one on screen.
pub fn render_first_run(width: usize, height: usize) -> Vec<u8> {
    render_with(crate::Tab::Home, width, height, false, "", false, &[], false)
}

/// The first-run screen with the answers so far, so the picture shows the next
/// question rather than the first one.
pub fn render_setup_step(width: usize, height: usize, language: &str, answers: &[&str]) -> Vec<u8> {
    render_with(crate::Tab::Home, width, height, false, language, false, answers, false)
}

/// The same, with the chat screen's startup box left out. The box draws a live
/// log line with a timestamp, so a picture with it in changes on every run and
/// cannot be compared with another one.
pub fn render_chat_without_startup(width: usize, height: usize, language: &str) -> Vec<u8> {
    render_with(crate::Tab::Chat, width, height, false, language, true, &[], true)
}

fn render_with(
    tab: crate::Tab,
    width: usize,
    height: usize,
    accessible: bool,
    language: &str,
    hide_startup: bool,
    answers: &[&str],
    answered: bool,
) -> Vec<u8> {
    render_with_stage(tab, width, height, accessible, language, hide_startup, answers, answered, None, None, None)
}

/// The chat after an answer, with the two lines built from numbers: how long the
/// first words took and how fast the answer came. Both come from the catalogue,
/// so a screen in Malayalam has no English left in them.
pub fn render_chat_with_speed(width: usize, height: usize, language: &str) -> Vec<u8> {
    render_with_stage(
        crate::Tab::Chat,
        width,
        height,
        false,
        language,
        true,
        &[],
        true,
        None,
        None,
        Some((12.3, 240)),
    )
}

/// The chat after a load ran out of memory, drawn from the engine's own message
/// so the picture shows the sentence the app builds from it rather than one
/// typed into the harness.
pub fn render_chat_out_of_memory(width: usize, height: usize, language: &str) -> Vec<u8> {
    let engine_message = "llama_model_load: error loading model: failed to allocate buffer";
    render_with_stage(
        crate::Tab::Chat,
        width,
        height,
        false,
        language,
        true,
        &[],
        true,
        None,
        crate::fit::plain_failure(engine_message, language),
        None,
    )
}

/// The chat screen while the engine is loading. The load is the long, silent
/// part on a phone, so the picture has to show the line that names it.
pub fn render_chat_loading(width: usize, height: usize, language: &str) -> Vec<u8> {
    render_with_stage(
        crate::Tab::Chat,
        width,
        height,
        false,
        language,
        true,
        &[],
        true,
        Some(crate::engine::Stage::Loading),
        None,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_with_stage(
    tab: crate::Tab,
    width: usize,
    height: usize,
    accessible: bool,
    language: &str,
    hide_startup: bool,
    answers: &[&str],
    answered: bool,
    stage: Option<crate::engine::Stage>,
    error: Option<String>,
    speed: Option<(f64, u128)>,
) -> Vec<u8> {
    let ctx = egui::Context::default();
    // A real folder, so the screens that show files (Diagnostics) show the
    // layout a phone shows rather than "no log file could be opened".
    let data = std::env::temp_dir().join("zenvi-render-data");
    // A fresh folder each run, so a log from the last render does not appear
    // eight times in the picture.
    let _ = std::fs::remove_dir_all(&data);
    let _ = std::fs::create_dir_all(&data);
    let mut app = crate::App::with_paths(Some(data.clone()), None);
    app.tab = tab;
    if hide_startup {
        app.show_startup = false;
    }
    if !language.is_empty() {
        app.onboarding.language = language.to_string();
    }
    // The answers so far, in the order the first run asks them: language comes
    // from `language`, then name, country and currency.
    if let Some(name) = answers.first() {
        app.onboarding.name = name.to_string();
    }
    if let Some(country) = answers.get(1) {
        app.onboarding.country = country.to_string();
    }
    if let Some(currency) = answers.get(2) {
        app.onboarding.currency = currency.to_string();
    }
    if answers.get(3) == Some(&"local") {
        app.onboarding.mode = Some(zenvi_core::onboarding::Mode::Local);
    }
    if answered {
        complete_first_run(&mut app);
    }
    if accessible {
        app.text_size = crate::TextSize::Extra;
        app.high_contrast = true;
    }
    app.engine_stage = stage;
    if let Some((per_second, first_ms)) = speed {
        app.last_speed = Some(per_second);
        app.last_first_ms = Some(first_ms);
    }
    let has_error = error.is_some();
    app.error = error;
    if stage.is_some() || has_error {
        // A device that is loading a model, or that has just failed to, has the
        // file and the engine, and the header chip says so. The harness has
        // neither, so both are stood up here: a picture that says "No model"
        // while it says it is loading the model is a contradiction someone
        // would have to explain away.
        let models = data.join("models");
        let _ = std::fs::create_dir_all(&models);
        let placeholder = models.join("qwen2.5-1.5b-instruct-q4_k_m.gguf");
        let _ = std::fs::write(&placeholder, b"render placeholder, never loaded");
        app.engine_enabled = true;
        app.model_path = Some(placeholder.clone());
        app.engine_path = Some(placeholder);
    }
    // The same pass the app runs before drawing, so the settings take effect
    // here through the code that applies them rather than by hand.
    crate::install_fonts(&ctx);

    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width as f32, height as f32),
        )),
        max_texture_side: Some(4096),
        ..Default::default()
    };
    // Two passes: the first lays out and allocates sizes, the second draws with
    // them settled, which is what a window shows after its first frame.
    let first = ctx.run(input.clone(), |ctx| app.draw(ctx));
    let output = ctx.run(input, |ctx| app.draw(ctx));
    rasterise(&ctx, &output, &first.textures_delta, width, height, accessible)
}

/// Draws a piece of text on its own, through the same rasteriser the screens
/// use. This is how a test can ask whether the renderer can tell one glyph from
/// another at the size the app draws at.
#[cfg(test)]
fn render_text(text: &str, width: usize, height: usize) -> Vec<u8> {
    let ctx = egui::Context::default();
    crate::install_fonts(&ctx);
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(width as f32, height as f32),
        )),
        max_texture_side: Some(4096),
        ..Default::default()
    };
    let mut draw = |ctx: &egui::Context| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.label(text);
        });
    };
    let first = ctx.run(input.clone(), &mut draw);
    let output = ctx.run(input, &mut draw);
    rasterise(&ctx, &output, &first.textures_delta, width, height, false)
}

/// Turns egui's shapes into pixels. Shared by the screens and the text test, so
/// there is one rasteriser and a test of it tests what the images are made of.
fn rasterise(
    ctx: &egui::Context,
    output: &egui::FullOutput,
    first_set: &egui::TexturesDelta,
    width: usize,
    height: usize,
    accessible: bool,
) -> Vec<u8> {

    // The font atlas arrives as the first managed texture. In this version of
    // egui it is a colour image whose alpha channel is the glyph coverage.
    // Later passes can send a patch of the atlas rather than the whole thing,
    // so the full image is taken from whichever delta carries one; a patch
    // would leave most glyphs sampling nothing.
    let mut atlas: Option<egui::ColorImage> = None;
    for pass in [first_set, &output.textures_delta] {
        for (id, delta) in &pass.set {
            if *id == egui::TextureId::Managed(0) && delta.pos.is_none() {
                if let egui::ImageData::Color(image) = &delta.image {
                    atlas = Some(image.as_ref().clone());
                }
            }
        }
    }
    let primitives = ctx.tessellate(output.shapes.clone(), 1.0);
    // Drawn at twice the size and averaged down. At one pixel per point a thin
    // stroke such as the tail of a Q falls between samples and disappears,
    // which is how "Qwen" came out as "Owen" in the first images.
    const SS: usize = 2;
    let mut canvas = vec![0u8; width * SS * height * SS * 4];
    // egui's default background, so the image matches a window rather than a
    // transparent hole.
    let fill = if accessible { [0, 0, 0, 255] } else { [27, 27, 27, 255] };
    for px in canvas.chunks_exact_mut(4) {
        px.copy_from_slice(&fill);
    }
    for clipped in &primitives {
        let clip = clipped.clip_rect;
        if let egui::epaint::Primitive::Mesh(mesh) = &clipped.primitive {
            draw_mesh(&mut canvas, width * SS, height * SS, mesh, atlas.as_ref(), clip, SS);
        }
    }
    downsample(&canvas, width * SS, height * SS, SS)
}

/// Draws one triangle mesh: barycentric fill, interpolated colour, sampled
/// font coverage, alpha over what is already there.
fn draw_mesh(
    canvas: &mut [u8],
    width: usize,
    height: usize,
    mesh: &egui::epaint::Mesh,
    atlas: Option<&egui::ColorImage>,
    clip: egui::Rect,
    scale: usize,
) {
    let s = scale as f32;
    let x0 = (clip.min.x * s).floor().max(0.0) as usize;
    let y0 = (clip.min.y * s).floor().max(0.0) as usize;
    let x1 = ((clip.max.x * s).ceil() as usize).min(width);
    let y1 = ((clip.max.y * s).ceil() as usize).min(height);

    for tri in mesh.indices.chunks_exact(3) {
        let (a, b, c) = (
            mesh.vertices[tri[0] as usize],
            mesh.vertices[tri[1] as usize],
            mesh.vertices[tri[2] as usize],
        );
        let area = (b.pos.x - a.pos.x) * (c.pos.y - a.pos.y) - (c.pos.x - a.pos.x) * (b.pos.y - a.pos.y);
        if area.abs() < 1e-6 {
            continue;
        }
        let minx = (a.pos.x.min(b.pos.x).min(c.pos.x) * s).floor().max(0.0) as usize;
        let maxx = ((a.pos.x.max(b.pos.x).max(c.pos.x) * s).ceil() as usize).min(width);
        let miny = (a.pos.y.min(b.pos.y).min(c.pos.y) * s).floor().max(0.0) as usize;
        let maxy = ((a.pos.y.max(b.pos.y).max(c.pos.y) * s).ceil() as usize).min(height);
        for y in miny.max(y0)..maxy.min(y1) {
            for x in minx.max(x0)..maxx.min(x1) {
                let px = (x as f32 + 0.5) / s;
                let py = (y as f32 + 0.5) / s;
                let w0 = ((b.pos.x - px) * (c.pos.y - py) - (c.pos.x - px) * (b.pos.y - py)) / area;
                let w1 = ((c.pos.x - px) * (a.pos.y - py) - (a.pos.x - px) * (c.pos.y - py)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < 0.0 || w1 < 0.0 || w2 < 0.0 {
                    continue;
                }
                let mut rgba = [0f32; 4];
                for (i, out) in rgba.iter_mut().enumerate() {
                    let ca = a.color.to_array()[i] as f32;
                    let cb = b.color.to_array()[i] as f32;
                    let cc = c.color.to_array()[i] as f32;
                    *out = ca * w0 + cb * w1 + cc * w2;
                }
                let mut coverage = 1.0;
                if let Some(font) = atlas {
                    let u = a.uv.x * w0 + b.uv.x * w1 + c.uv.x * w2;
                    let v = a.uv.y * w0 + b.uv.y * w1 + c.uv.y * w2;
                    let (aw, ah) = (font.size[0], font.size[1]);
                    // Bilinear, because nearest sampling makes text look like
                    // blocks and the point of these files is legibility.
                    let fx = (u * aw as f32 - 0.5).clamp(0.0, aw as f32 - 1.001);
                    let fy = (v * ah as f32 - 0.5).clamp(0.0, ah as f32 - 1.001);
                    let (x0, y0) = (fx.floor() as usize, fy.floor() as usize);
                    let (x1, y1) = ((x0 + 1).min(aw - 1), (y0 + 1).min(ah - 1));
                    let (dx, dy) = (fx - x0 as f32, fy - y0 as f32);
                    let at = |x: usize, y: usize| font.pixels[y * aw + x].a() as f32 / 255.0;
                    coverage = at(x0, y0) * (1.0 - dx) * (1.0 - dy)
                        + at(x1, y0) * dx * (1.0 - dy)
                        + at(x0, y1) * (1.0 - dx) * dy
                        + at(x1, y1) * dx * dy;
                }
                // egui's colours are premultiplied sRGB with coverage folded in
                // by the shader, so multiply rather than blend twice.
                let src_a = (rgba[3] / 255.0) * coverage;
                if src_a <= 0.0 {
                    continue;
                }
                let idx = (y * width + x) * 4;
                for ch in 0..3 {
                    let src = rgba[ch] * coverage;
                    let dst = canvas[idx + ch] as f32;
                    canvas[idx + ch] = (src + dst * (1.0 - src_a)).round().clamp(0.0, 255.0) as u8;
                }
                let dst_a = canvas[idx + 3] as f32;
                canvas[idx + 3] = (src_a * 255.0 + dst_a * (1.0 - src_a)).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
}

/// Averages each block of `scale` by `scale` pixels into one.
fn downsample(image: &[u8], width: usize, height: usize, scale: usize) -> Vec<u8> {
    let (w, h) = (width / scale, height / scale);
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u32; 4];
            for dy in 0..scale {
                for dx in 0..scale {
                    let i = ((y * scale + dy) * width + (x * scale + dx)) * 4;
                    for c in 0..4 {
                        sum[c] += image[i + c] as u32;
                    }
                }
            }
            let n = (scale * scale) as u32;
            let o = (y * w + x) * 4;
            for c in 0..4 {
                out[o + c] = (sum[c] / n) as u8;
            }
        }
    }
    out
}

/// How many different colours the image uses. One means nothing was drawn.
pub fn distinct_colours(image: &[u8], width: usize, height: usize) -> usize {
    let mut seen = std::collections::HashSet::new();
    for y in 0..height {
        for x in 0..width {
            let i = (y * width + x) * 4;
            seen.insert([image[i], image[i + 1], image[i + 2]]);
            if seen.len() > 64 {
                return seen.len();
            }
        }
    }
    seen.len()
}

/// Writes the buffer as a PNG. The `png` crate is already in the dependency
/// tree through eframe, so this costs nothing new to build and turns a 1.3 MB
/// file per screen into tens of kilobytes.
pub fn encode_png(image: &[u8], width: usize, height: usize) -> Vec<u8> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width as u32, height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().expect("a png header");
        writer.write_image_data(image).expect("the image data");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-renders-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn the_harness_answers_the_first_run() {
        // Every screen render but the setup ones goes through this. When the
        // first-run gate landed in 0.9.26 and this was not here, all of them
        // drew the name question instead of the screen their name says.
        let dir = std::env::temp_dir().join("zenvi-harness-first-run");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = crate::App::with_paths(Some(dir), None);
        assert!(app.first_run(), "a fresh app should be on its first run");
        complete_first_run(&mut app);
        assert!(
            !app.first_run(),
            "the harness has to answer the first run, or every screen render draws the question"
        );
    }

    #[test]
    fn every_screen_draws_something() {
        // A screen that produced one colour is a screen that failed to draw,
        // and that is exactly the failure a renderer can hide.
        let dir = out("all");
        let shots = render_all(&dir, 420, 780).unwrap();
        assert_eq!(shots.len(), 27);
        for shot in &shots {
            let bytes = std::fs::read(dir.join(format!("{}.png", shot.name))).unwrap();
            assert!(bytes.starts_with(&[0x89, b'P', b'N', b'G']), "{} is not a png", shot.name);
            assert!(bytes.len() > 1000, "{} is suspiciously small", shot.name);
            assert!(shot.colours > 2, "{} used only {} colours", shot.name, shot.colours);
        }
    }

    #[test]
    fn the_accessible_render_differs_from_the_plain_one() {
        let plain = render_screen(crate::Tab::Settings, 420, 780, false, "en");
        let accessible = render_screen(crate::Tab::Settings, 420, 780, true, "en");
        assert_eq!(plain.len(), accessible.len());
        let differing = plain.iter().zip(&accessible).filter(|(a, b)| a != b).count();
        assert!(differing > plain.len() / 20, "the accessibility settings barely changed the image");
    }

    #[test]
    fn the_settings_screen_follows_the_language() {
        // The catalogue having Malayalam proves nothing about the screen. This
        // compares the two images: if Settings still drew its English literals,
        // the labels would be identical and only the navigation would differ,
        // which is too few bytes to pass.
        let english = render_screen(crate::Tab::Settings, 420, 780, false, "en");
        let malayalam = render_screen(crate::Tab::Settings, 420, 780, false, "ml");
        assert_eq!(english.len(), malayalam.len());
        let differing = english.iter().zip(&malayalam).filter(|(a, b)| a != b).count();
        assert!(
            differing > english.len() / 200,
            "only {differing} of {} bytes differ, so the settings labels are still English",
            english.len()
        );
    }

    #[test]
    fn the_chat_screen_follows_the_language() {
        // The startup box is left out of both pictures: it draws a live log
        // line with a timestamp, so it would differ between the two renders
        // whether or not the labels followed the language.
        let english = render_chat_without_startup(420, 780, "en");
        let malayalam = render_chat_without_startup(420, 780, "ml");
        assert_eq!(english.len(), malayalam.len());
        let differing = english.iter().zip(&malayalam).filter(|(a, b)| a != b).count();
        assert!(
            differing > english.len() / 200,
            "only {differing} of {} bytes differ, so the chat labels are still English",
            english.len()
        );
    }

    #[test]
    fn the_first_run_screen_is_not_the_home_screen() {
        // The gate is what makes the first run exist at all: if the app drew
        // Home for a fresh install, these two images would be the same.
        let first_run = render_first_run(420, 780);
        let home = render_screen(crate::Tab::Home, 420, 780, false, "en");
        assert_eq!(first_run.len(), home.len());
        let differing = first_run.iter().zip(&home).filter(|(a, b)| a != b).count();
        // A fiftieth, not a twentieth: most of both images is the shared
        // navigation bar and the background, and the question and the three
        // buttons are 3.7 percent of the bytes. The floor is low enough to pass
        // on that and high enough that an identical pair fails.
        assert!(
            differing > home.len() / 50,
            "only {differing} of {} bytes differ, so a fresh install draws Home",
            home.len()
        );
    }

    #[test]
    fn the_renderer_can_tell_a_q_from_an_o_at_body_size() {
        // The first images drew "Qwen2.5" as "Owen2.5" because a thin stroke
        // fell between samples. If that comes back, these two images become
        // identical and this test fails, which is better than a reviewer
        // spotting it in a picture.
        let q = render_text("Qwen2.5 7B", 120, 24);
        let o = render_text("Owen2.5 7B", 120, 24);
        assert_ne!(q, o, "the renderer drew Q and O the same, so a stroke is being lost");
        let differing = q.iter().zip(&o).filter(|(a, b)| a != b).count();
        assert!(differing > 4, "only {differing} bytes differ between Q and O");
    }

    #[test]
    fn a_png_round_trips_through_the_encoder() {
        // The encoder writes stored deflate blocks, so the test can check the
        // structure without a decoder: signature, IHDR size, and IEND present.
        let image = vec![10u8; 8 * 8 * 4];
        let png = encode_png(&image, 8, 8);
        assert_eq!(&png[..8], &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
        assert_eq!(&png[12..16], b"IHDR");
        assert_eq!(u32::from_be_bytes([png[16], png[17], png[18], png[19]]), 8);
        assert_eq!(u32::from_be_bytes([png[20], png[21], png[22], png[23]]), 8);
        assert!(png.windows(4).any(|w| w == b"IEND"));
    }
}
