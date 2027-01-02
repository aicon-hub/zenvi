//! The engine's life: which backend runs, loading it, the first token, the
//! answer, and the ways it can fail.
//!
//! This is the third piece of the app kept out of the interface, after settings
//! and downloads. Nothing here draws. A worker thread runs the engine and
//! reports events; the interface polls them and decides what to show.
//!
//! The startup markers are passed in as a function rather than reached through a
//! global, so this module has no opinion about where they are written.

use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};
use std::thread;

use zenvi_infer::{Engine, GenerateRequest, LlamaCli};

/// The steps before the first word, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Opening the engine and reading the model file into memory.
    Loading,
    /// The model is loaded and the question has been handed to it.
    Asking,
}

impl Stage {
    pub fn code(self) -> &'static str {
        match self {
            Stage::Loading => "engine.stage.loading",
            Stage::Asking => "engine.stage.asking",
        }
    }
}

/// Which inference path a build uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Backend {
    /// llama.cpp loaded at first use. The only option on Android.
    Linked,
    /// A llama.cpp binary run as a child process, used on desktop for tests.
    Cli(PathBuf),
    /// Neither is available, so the app says so instead of failing silently.
    Unset,
    /// The person has not switched the engine on.
    Off,
}

/// What the worker reports back.
#[derive(Debug)]
pub enum Event {
    /// What the engine is doing before it produces anything. Loading a model on
    /// a phone takes long enough that a silent screen looks broken, and a
    /// failure he can describe needs a step to point at.
    Stage(Stage),
    /// A piece of the answer, as it is produced.
    Chunk(String),
    /// The answer finished: speed in tokens per second, and how long the first
    /// piece took when the engine could say.
    Done { speed: f64, first_ms: Option<u128> },
    /// It stopped, and this is the reason to show.
    Failed(String),
}

/// One question, and everything the worker needs to answer it.
pub struct Request {
    pub backend: Backend,
    pub model: PathBuf,
    pub prompt: String,
}

/// The run in flight, if any.
#[derive(Default)]
pub struct Run {
    rx: Option<Receiver<Event>>,
}

impl Run {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn running(&self) -> bool {
        self.rx.is_some()
    }

    /// Starts the engine on a worker thread. `mark` records a startup step
    /// before it happens, which is the only diagnosis path on a phone.
    pub fn start(&mut self, request: Request, mark: fn(&str)) -> Result<(), String> {
        if self.running() {
            return Err("the engine is already answering".to_string());
        }
        let (tx, rx) = channel();
        self.rx = Some(rx);
        thread::spawn(move || {
            let threads = thread::available_parallelism().map(|n| n.get()).unwrap_or(1).min(4) as u16;
            let _ = tx.send(Event::Stage(Stage::Loading));
            let mut engine: Box<dyn Engine> = match request.backend {
                Backend::Cli(path) => Box::new(LlamaCli::new(path, request.model)),
                Backend::Linked => {
                    mark("engine library load begin");
                    match zenvi_infer::load_linked(&request.model, 4096, threads as i32) {
                        Ok(e) => {
                            mark("engine library load done");
                            e
                        }
                        Err(e) => {
                            mark("engine library load failed");
                            let _ = tx.send(Event::Failed(e.to_string()));
                            return;
                        }
                    }
                }
                other => {
                    let _ = tx.send(Event::Failed(explain(&other)));
                    return;
                }
            };
            let _ = tx.send(Event::Stage(Stage::Asking));
            let generate = GenerateRequest { prompt: request.prompt, max_tokens: 256, temperature: 0.7, threads };
            let mut first = true;
            let result = engine.generate(&generate, &mut |chunk| {
                if first {
                    first = false;
                    mark("first token");
                }
                let _ = tx.send(Event::Chunk(chunk.to_string()));
            });
            match result {
                Ok(stats) => {
                    let first_ms = if stats.first_token_ms > 0 { Some(stats.first_token_ms) } else { None };
                    let _ = tx.send(Event::Done { speed: stats.tokens_per_second(), first_ms });
                }
                Err(e) => {
                    let _ = tx.send(Event::Failed(e.to_string()));
                }
            }
        });
        Ok(())
    }

    /// Takes everything the worker has said since the last call, without
    /// blocking.
    pub fn poll(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        let mut finished = false;
        if let Some(rx) = &self.rx {
            while let Ok(ev) = rx.try_recv() {
                if matches!(ev, Event::Done { .. } | Event::Failed(_)) {
                    finished = true;
                }
                out.push(ev);
            }
        }
        if finished {
            self.rx = None;
        }
        out
    }
}

/// Why the app cannot answer, in the words the chat shows.
pub fn explain(backend: &Backend) -> String {
    match backend {
        Backend::Off => "The local engine is off. Turn it on in Settings when you want to try it.".to_string(),
        Backend::Unset => "This build has no inference engine in it.".to_string(),
        _ => "The engine could not be started.".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_finished_answer_stops_running_and_reports_once() {
        let (tx, rx) = channel();
        let mut run = Run { rx: Some(rx) };
        assert!(run.running());
        tx.send(Event::Chunk("hello".into())).unwrap();
        let events = run.poll();
        assert_eq!(events.len(), 1);
        assert!(run.running(), "a chunk does not end the run");
        tx.send(Event::Done { speed: 12.0, first_ms: Some(90) }).unwrap();
        assert_eq!(run.poll().len(), 1);
        assert!(!run.running(), "a finished answer ends the run");
        assert!(run.poll().is_empty(), "nothing is reported twice");
    }

    #[test]
    fn a_failure_ends_the_run_and_keeps_its_reason() {
        let (tx, rx) = channel();
        let mut run = Run { rx: Some(rx) };
        tx.send(Event::Failed("no model".into())).unwrap();
        let events = run.poll();
        assert_eq!(events.len(), 1);
        match &events[0] {
            Event::Failed(why) => assert_eq!(why, "no model"),
            _ => panic!("expected a failure"),
        }
        assert!(!run.running());
    }

    #[test]
    fn a_run_says_it_is_loading_before_it_can_fail() {
        // On a phone the load is the long, silent part, so the first thing the
        // worker reports is which step it is on. Whatever happens after, the
        // screen has a step to name.
        let mut run = Run::new();
        let request = Request { backend: Backend::Linked, model: std::path::PathBuf::from("/nonexistent/model.gguf"), prompt: "hi".into() };
        run.start(request, |_| {}).unwrap();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let mut seen = Vec::new();
        while run.running() && std::time::Instant::now() < deadline {
            seen.extend(run.poll());
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        seen.extend(run.poll());
        assert!(!seen.is_empty(), "the worker reported nothing");
        assert!(
            matches!(seen[0], Event::Stage(Stage::Loading)),
            "the first event names the load: {seen:?}"
        );
        assert!(
            matches!(seen.last(), Some(Event::Failed(_)) | Some(Event::Done { .. })),
            "the run ends with a result: {seen:?}"
        );
    }

    #[test]
    fn a_stage_carries_a_log_code() {
        assert_eq!(Stage::Loading.code(), "engine.stage.loading");
        assert_eq!(Stage::Asking.code(), "engine.stage.asking");
    }

    #[test]
    fn an_engine_that_is_off_or_missing_says_so_in_words() {
        assert!(explain(&Backend::Off).contains("off"));
        assert!(explain(&Backend::Unset).contains("no inference engine"));
    }
}
