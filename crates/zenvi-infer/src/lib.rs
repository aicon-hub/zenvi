//! Inference behind one trait, so the engine can be swapped without touching
//! the rest of the app.
//!
//! The first backend runs a llama.cpp binary as a child process. A linked
//! backend can replace it later; nothing outside this crate needs to know.

#[cfg(zenvi_llama)]
pub mod linked;

/// True when this build carries the C++ probe. The build script's cfg applies
/// to this crate only, so the app asks through this constant rather than
/// through a cfg of its own.
pub const PROBE: bool = cfg!(zenvi_probe);

/// The probe that pulls in the C++ runtime and does nothing else.
#[cfg(zenvi_probe)]
pub mod probe {
    use std::ffi::{c_char, CStr};

    extern "C" {
        fn zenvi_probe() -> *const c_char;
    }

    /// Calls into the C++ runtime and returns what it produced. If this returns,
    /// the runtime loaded and ran; if the process dies before it returns, the
    /// fault is here rather than in llama.cpp.
    pub fn run() -> String {
        unsafe { CStr::from_ptr(zenvi_probe()) }.to_string_lossy().to_string()
    }
}

/// The probe when this build has none, so the app can call it unconditionally.
#[cfg(not(zenvi_probe))]
pub mod probe {
    /// Nothing to run: this build carries no probe.
    pub fn run() -> String {
        String::new()
    }
}

/// Whether this build linked llama.cpp in. A build without it still compiles
/// and its command-line backend still works; the app shows the difference.
pub const LINKED_AVAILABLE: bool = cfg!(zenvi_llama);

/// True when the engine is loaded at first use rather than linked into the
/// app. On Android this is how it ships: the app opens whether or not the
/// engine can load, and a failed load is a message rather than a dead app.
pub const DEFERRED: bool = cfg!(zenvi_llama_dlopen);

/// Loads the linked engine. On a build without it this returns the reason
/// instead of panicking, so the app can print it.
#[cfg(zenvi_llama)]
pub fn load_linked(
    path: &Path,
    n_ctx: u32,
    threads: i32,
) -> Result<Box<dyn Engine>, EngineError> {
    Ok(Box::new(linked::LlamaLinked::load(path, n_ctx, threads)?))
}

/// Starts the engine and registers its backends without loading a model. The
/// probe build calls this from Diagnostics so a crash can be placed exactly.
#[cfg(zenvi_llama)]
pub fn backend_only() -> Result<(i32, String), EngineError> {
    linked::backend_only()
}

#[cfg(not(zenvi_llama))]
pub fn backend_only() -> Result<(i32, String), EngineError> {
    Err(EngineError::StartFailed(
        "this build has no linked llama.cpp engine".to_string(),
    ))
}

#[cfg(not(zenvi_llama))]
pub fn load_linked(
    _path: &Path,
    _n_ctx: u32,
    _threads: i32,
) -> Result<Box<dyn Engine>, EngineError> {
    Err(EngineError::StartFailed(
        "this build has no linked llama.cpp engine".to_string(),
    ))
}

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Instant;

/// What a backend can do. Shown in the UI so a model's limits are visible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineInfo {
    pub name: String,
    pub version: String,
    pub supports_streaming: bool,
    pub supports_tools: bool,
    pub supports_vision: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GenerateRequest {
    pub prompt: String,
    pub max_tokens: u32,
    pub temperature: f32,
    pub threads: u16,
}

impl Default for GenerateRequest {
    fn default() -> Self {
        Self { prompt: String::new(), max_tokens: 256, temperature: 0.7, threads: 0 }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stats {
    /// Non-empty lines the engine streamed. A line is not a token, so this is a
    /// coarse count; the engine's own figure is in
    /// `engine_reported_tokens_per_second` when it prints one.
    pub lines: u32,
    pub first_token_ms: u128,
    pub total_ms: u128,
    pub engine_reported_tokens_per_second: Option<f64>,
}

impl Stats {
    /// Tokens per second over the whole generation. Zero when nothing was
    /// generated, so a caller cannot divide by a duration that never ran.
    pub fn tokens_per_second(&self) -> f64 {
        if let Some(reported) = self.engine_reported_tokens_per_second {
            return reported;
        }
        if self.lines == 0 || self.total_ms == 0 {
            return 0.0;
        }
        self.lines as f64 / (self.total_ms as f64 / 1000.0)
    }
}

#[derive(Debug)]
pub enum EngineError {
    BinaryMissing(PathBuf),
    ModelMissing(PathBuf),
    StartFailed(String),
    Exited(i32, String),
    EmptyOutput,
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineError::BinaryMissing(p) => write!(f, "engine binary not found at {}", p.display()),
            EngineError::ModelMissing(p) => write!(f, "model file not found at {}", p.display()),
            EngineError::StartFailed(e) => write!(f, "engine did not start: {e}"),
            EngineError::Exited(code, tail) => write!(f, "engine exited with {code}: {tail}"),
            EngineError::EmptyOutput => write!(f, "engine produced no output"),
        }
    }
}

impl std::error::Error for EngineError {}

pub trait Engine {
    fn info(&self) -> EngineInfo;
    /// Streams text through `sink` as it arrives and returns the run's stats.
    fn generate(
        &mut self,
        request: &GenerateRequest,
        sink: &mut dyn FnMut(&str),
    ) -> Result<Stats, EngineError>;
}

/// A llama.cpp command-line binary as the engine.
pub struct LlamaCli {
    binary: PathBuf,
    model: PathBuf,
    context: u32,
}

impl LlamaCli {
    pub fn new(binary: impl Into<PathBuf>, model: impl Into<PathBuf>) -> Self {
        Self { binary: binary.into(), model: model.into(), context: 4096 }
    }

    pub fn with_context(mut self, context: u32) -> Self {
        self.context = context;
        self
    }

    fn check_paths(&self) -> Result<(), EngineError> {
        if !self.binary.exists() {
            return Err(EngineError::BinaryMissing(self.binary.clone()));
        }
        if !self.model.exists() {
            return Err(EngineError::ModelMissing(self.model.clone()));
        }
        Ok(())
    }
}

impl Engine for LlamaCli {
    fn info(&self) -> EngineInfo {
        EngineInfo {
            name: "llama.cpp (command line)".to_string(),
            version: "unreported".to_string(),
            supports_streaming: true,
            supports_tools: false,
            supports_vision: false,
        }
    }

    fn generate(
        &mut self,
        request: &GenerateRequest,
        sink: &mut dyn FnMut(&str),
    ) -> Result<Stats, EngineError> {
        self.check_paths()?;

        let mut cmd = Command::new(&self.binary);
        cmd.arg("-m").arg(&self.model)
            .arg("-p").arg(&request.prompt)
            .arg("-n").arg(request.max_tokens.to_string())
            .arg("--temp").arg(format!("{:.2}", request.temperature))
            .arg("-c").arg(self.context.to_string())
            .arg("--no-display-prompt")
            .arg("-st")
            .arg("-co").arg("off")
            .arg("--log-disable")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        if request.threads > 0 {
            cmd.arg("-t").arg(request.threads.to_string());
        }

        let started = Instant::now();
        let mut child = cmd.spawn().map_err(|e| EngineError::StartFailed(e.to_string()))?;
        let stdout = child.stdout.take().ok_or(EngineError::EmptyOutput)?;
        let reader = BufReader::new(stdout);

        let mut stats = Stats::default();
        // The command-line tool prints a banner, a help block and then the
        // prompt echo before the answer. The answer starts after the echo, so
        // nothing before that line is shown to the user.
        let mut answering = false;
        // The echo repeats the prompt, which can run over several lines, so the
        // lines after the "> " marker are skipped too.
        let mut echo_lines_left = request.prompt.lines().count().saturating_sub(1);
        for line in reader.lines() {
            let line = line.map_err(|e| EngineError::StartFailed(e.to_string()))?;
            if !answering {
                if line.starts_with("> ") || line == ">" {
                    answering = true;
                }
                continue;
            }
            if echo_lines_left > 0 {
                echo_lines_left -= 1;
                continue;
            }
            if line.is_empty() || line == "Exiting..." {
                continue;
            }
            // The command-line tool prints its own timing summary; take the
            // number from it rather than counting lines as tokens.
            if let Some(tps) = parse_generation_speed(&line) {
                stats.engine_reported_tokens_per_second = Some(tps);
                continue;
            }
            if stats.lines == 0 {
                stats.first_token_ms = started.elapsed().as_millis();
            }
            stats.lines += 1;
            sink(&line);
            sink("\n");
        }

        let output = child.wait_with_output().map_err(|e| EngineError::StartFailed(e.to_string()))?;
        stats.total_ms = started.elapsed().as_millis();

        if !output.status.success() {
            let tail = String::from_utf8_lossy(&output.stderr).lines().last().unwrap_or("").to_string();
            return Err(EngineError::Exited(output.status.code().unwrap_or(-1), tail));
        }
        if stats.lines == 0 {
            return Err(EngineError::EmptyOutput);
        }
        Ok(stats)
    }
}

/// Reads the "Generation: 58.0 t/s" figure out of a llama.cpp summary line.
fn parse_generation_speed(line: &str) -> Option<f64> {
    let marker = "Generation:";
    let at = line.find(marker)?;
    let rest = &line[at + marker.len()..];
    let number: String = rest
        .trim_start()
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    number.parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("zenvi-infer-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn fake_engine(dir: &Path, body: &str) -> PathBuf {
        let path = dir.join("fake-llama");
        let mut f = std::fs::File::create(&path).unwrap();
        f.write_all(body.as_bytes()).unwrap();
        drop(f);
        let mut perms = std::fs::metadata(&path).unwrap().permissions();
        use std::os::unix::fs::PermissionsExt;
        perms.set_mode(0o755);
        std::fs::set_permissions(&path, perms).unwrap();
        path
    }

    #[test]
    fn streams_each_line_to_the_sink() {
        let dir = temp_dir("stream");
        let bin = fake_engine(&dir, "#!/bin/sh\nprintf '> prompt echo\\none\\ntwo\\nthree\\n'\n");
        let model = dir.join("model.gguf");
        std::fs::write(&model, b"stub").unwrap();

        let mut engine = LlamaCli::new(&bin, &model);
        let mut out = String::new();
        let stats = engine
            .generate(&GenerateRequest::default(), &mut |s| out.push_str(s))
            .unwrap();

        assert_eq!(out, "one\ntwo\nthree\n");
        assert_eq!(stats.lines, 3);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_missing_binary_is_reported_before_anything_runs() {
        let dir = temp_dir("nobin");
        let model = dir.join("model.gguf");
        std::fs::write(&model, b"stub").unwrap();
        let mut engine = LlamaCli::new(dir.join("nope"), &model);
        match engine.generate(&GenerateRequest::default(), &mut |_| {}) {
            Err(EngineError::BinaryMissing(_)) => {}
            other => panic!("expected BinaryMissing, got {other:?}"),
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_missing_model_is_reported() {
        let dir = temp_dir("nomodel");
        let bin = fake_engine(&dir, "#!/bin/sh\nprintf 'x\\n'\n");
        let mut engine = LlamaCli::new(&bin, dir.join("absent.gguf"));
        match engine.generate(&GenerateRequest::default(), &mut |_| {}) {
            Err(EngineError::ModelMissing(_)) => {}
            other => panic!("expected ModelMissing, got {other:?}"),
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_failing_engine_surfaces_its_exit_code() {
        let dir = temp_dir("fail");
        let bin = fake_engine(&dir, "#!/bin/sh\necho 'out of memory' >&2\nexit 3\n");
        let model = dir.join("model.gguf");
        std::fs::write(&model, b"stub").unwrap();
        let mut engine = LlamaCli::new(&bin, &model);
        match engine.generate(&GenerateRequest::default(), &mut |_| {}) {
            Err(EngineError::Exited(code, tail)) => {
                assert_eq!(code, 3);
                assert!(tail.contains("out of memory"), "tail was {tail}");
            }
            other => panic!("expected Exited, got {other:?}"),
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn silence_from_the_engine_is_an_error_not_an_empty_answer() {
        let dir = temp_dir("silent");
        let bin = fake_engine(&dir, "#!/bin/sh\nexit 0\n");
        let model = dir.join("model.gguf");
        std::fs::write(&model, b"stub").unwrap();
        let mut engine = LlamaCli::new(&bin, &model);
        match engine.generate(&GenerateRequest::default(), &mut |_| {}) {
            Err(EngineError::EmptyOutput) => {}
            other => panic!("expected EmptyOutput, got {other:?}"),
        }
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn tokens_per_second_is_zero_when_nothing_ran() {
        let stats = Stats::default();
        assert_eq!(stats.tokens_per_second(), 0.0);
    }

    #[test]
    fn the_engine_reported_speed_is_preferred_over_a_line_estimate() {
        let stats = Stats { lines: 50, first_token_ms: 100, total_ms: 2000, engine_reported_tokens_per_second: Some(58.0) };
        assert_eq!(stats.tokens_per_second(), 58.0);
    }

    #[test]
    fn without_a_reported_speed_the_line_estimate_is_used() {
        let stats = Stats { lines: 50, first_token_ms: 100, total_ms: 2000, engine_reported_tokens_per_second: None };
        assert!((stats.tokens_per_second() - 25.0).abs() < 1e-9);
    }

    #[test]
    fn the_summary_line_is_not_streamed_as_text() {
        let dir = temp_dir("summary");
        let bin = fake_engine(&dir, "#!/bin/sh\nprintf '> prompt echo\nanswer line\n[ Prompt: 150.0 t/s | Generation: 58.0 t/s ]\nExiting...\n'\n");
        let model = dir.join("model.gguf");
        std::fs::write(&model, b"stub").unwrap();
        let mut engine = LlamaCli::new(&bin, &model);
        let mut out = String::new();
        let stats = engine.generate(&GenerateRequest::default(), &mut |s| out.push_str(s)).unwrap();
        assert_eq!(out, "answer line\n");
        assert_eq!(stats.engine_reported_tokens_per_second, Some(58.0));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_banner_before_the_prompt_echo_is_not_shown() {
        let dir = temp_dir("banner");
        let bin = fake_engine(&dir, "#!/bin/sh\nprintf 'Loading model...\nbuild : b1\navailable commands:\n  /exit\n\n> my question\nthe answer\n'\n");
        let model = dir.join("model.gguf");
        std::fs::write(&model, b"stub").unwrap();
        let mut engine = LlamaCli::new(&bin, &model);
        let mut out = String::new();
        engine.generate(&GenerateRequest::default(), &mut |s| out.push_str(s)).unwrap();
        assert_eq!(out, "the answer\n");
        assert!(!out.contains("Loading model"));
        assert!(!out.contains("my question"));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_multi_line_prompt_echo_is_skipped_whole() {
        let dir = temp_dir("echo");
        let bin = fake_engine(&dir, "#!/bin/sh\nprintf '> User: first line\nAssistant: second line\nthe answer\n'\n");
        let model = dir.join("model.gguf");
        std::fs::write(&model, b"stub").unwrap();
        let mut engine = LlamaCli::new(&bin, &model);
        let mut out = String::new();
        let request = GenerateRequest { prompt: "User: first line\nAssistant: second line".to_string(), ..Default::default() };
        engine.generate(&request, &mut |s| out.push_str(s)).unwrap();
        assert_eq!(out, "the answer\n");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn the_speed_parser_reads_the_generation_figure() {
        assert_eq!(parse_generation_speed("[ Prompt: 154.6 t/s | Generation: 54.2 t/s ]"), Some(54.2));
        assert_eq!(parse_generation_speed("no numbers here"), None);
    }
}
