//! The llama.cpp engine through the C shim.
//!
//! This is the path that works on Android, where there is no command-line
//! binary to run: the library is linked into the app.

use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::path::Path;
use std::sync::Mutex;

use crate::{Engine, EngineError, EngineInfo, GenerateRequest, Stats};

extern "C" {
    fn zenvi_load(path: *const c_char, n_ctx: u32, n_threads: i32, err: *mut c_char, errlen: c_int) -> *mut c_void;
    fn zenvi_free(handle: *mut c_void);
    fn zenvi_generate(
        handle: *mut c_void,
        prompt: *const c_char,
        max_tokens: i32,
        temperature: f32,
        seed: u32,
        emit: extern "C" fn(*const c_char, c_int, *mut c_void) -> c_int,
        user: *mut c_void,
        err: *mut c_char,
        errlen: c_int,
    ) -> i32;
    fn zenvi_context_size(handle: *mut c_void) -> i32;
    fn zenvi_backend_only(names: *mut c_char, nameslen: c_int) -> i32;
}

/// Starts the engine and registers the backends without loading a model.
/// Returns how many devices answered and their names, or why it could not run.
pub fn backend_only() -> Result<(i32, String), EngineError> {
    let mut buf = [0 as c_char; 512];
    let n = unsafe { zenvi_backend_only(buf.as_mut_ptr(), buf.len() as c_int) };
    let names = unsafe { CStr::from_ptr(buf.as_ptr()) }.to_string_lossy().to_string();
    if n <= 0 {
        return Err(EngineError::StartFailed(
            "the engine started but registered no device".to_string(),
        ));
    }
    Ok((n, names))
}

pub struct LlamaLinked {
    handle: *mut c_void,
    /// Seeds the sampler for each answer. Taken from the clock at load, so two
    /// runs of the app do not produce the same reply to the same question.
    seed: u32,
}

// The handle is used behind a mutex; llama.cpp contexts are not shareable.
unsafe impl Send for LlamaLinked {}

struct EmitCtx<'a> {
    sink: &'a mut dyn FnMut(&str),
    /// When the first piece arrived, so the wait for it can be reported instead
    /// of guessed. None until something has been produced.
    first_piece_ms: Option<u128>,
    started: std::time::Instant,
}

extern "C" fn emit_trampoline(piece: *const c_char, len: c_int, user: *mut c_void) -> c_int {
    unsafe {
        let ctx = &mut *(user as *mut EmitCtx);
        if len > 0 {
            if ctx.first_piece_ms.is_none() {
                ctx.first_piece_ms = Some(ctx.started.elapsed().as_millis());
            }
            let bytes = std::slice::from_raw_parts(piece as *const u8, len as usize);
            if let Ok(text) = std::str::from_utf8(bytes) {
                (ctx.sink)(text);
            }
        }
    }
    0
}

impl LlamaLinked {
    pub fn load(path: &Path, n_ctx: u32, threads: i32) -> Result<Self, EngineError> {
        if !path.exists() {
            return Err(EngineError::ModelMissing(path.to_path_buf()));
        }
        let c_path = CString::new(path.to_string_lossy().as_bytes())
            .map_err(|_| EngineError::StartFailed("model path contains a null byte".into()))?;
        let mut err = [0 as c_char; 256];
        let handle = unsafe { zenvi_load(c_path.as_ptr(), n_ctx, threads, err.as_mut_ptr(), err.len() as c_int) };
        if handle.is_null() {
            let message = unsafe { CStr::from_ptr(err.as_ptr()) }.to_string_lossy().to_string();
            return Err(EngineError::StartFailed(message));
        }
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() ^ d.as_secs() as u32)
            .unwrap_or(1);
        Ok(Self { handle, seed })
    }

    pub fn context_size(&self) -> i32 {
        unsafe { zenvi_context_size(self.handle) }
    }
}

impl Drop for LlamaLinked {
    fn drop(&mut self) {
        if !self.handle.is_null() {
            unsafe { zenvi_free(self.handle) };
            self.handle = std::ptr::null_mut();
        }
    }
}

impl Engine for LlamaLinked {
    fn info(&self) -> EngineInfo {
        EngineInfo {
            name: "llama.cpp (linked)".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            supports_streaming: true,
            supports_tools: false,
            supports_vision: false,
        }
    }

    fn generate(&mut self, request: &GenerateRequest, sink: &mut dyn FnMut(&str)) -> Result<Stats, EngineError> {
        let c_prompt = CString::new(request.prompt.clone())
            .map_err(|_| EngineError::StartFailed("prompt contains a null byte".into()))?;
        let mut err = [0 as c_char; 256];
        let started = std::time::Instant::now();
        let mut ctx = EmitCtx { sink, first_piece_ms: None, started };
        let produced = unsafe {
            zenvi_generate(
                self.handle,
                c_prompt.as_ptr(),
                request.max_tokens as i32,
                request.temperature,
                self.seed,
                emit_trampoline,
                &mut ctx as *mut EmitCtx as *mut c_void,
                err.as_mut_ptr(),
                err.len() as c_int,
            )
        };
        let elapsed = started.elapsed().as_millis();
        if produced < 0 {
            let message = unsafe { CStr::from_ptr(err.as_ptr()) }.to_string_lossy().to_string();
            return Err(EngineError::Exited(-1, message));
        }
        if produced == 0 {
            return Err(EngineError::EmptyOutput);
        }
        Ok(Stats {
            lines: produced as u32,
            first_token_ms: ctx.first_piece_ms.unwrap_or(0),
            total_ms: elapsed,
            engine_reported_tokens_per_second: None,
        })
    }
}

/// Keeps the handle off the UI thread; the app calls this from a worker.
pub type SharedLinked = Mutex<Option<LlamaLinked>>;

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs a real model through the linked engine. Ignored by default because
    /// it needs a model file and the llama.cpp build.
    #[test]
    #[ignore]
    fn generates_text_from_a_real_model() {
        let path = std::env::var("ZENVI_LLAMA_MODEL").expect("set ZENVI_LLAMA_MODEL");
        // Threads come from the environment so the same test can measure one
        // thread and the four a phone would use.
        let threads: i32 = std::env::var("ZENVI_TEST_THREADS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(1);
        let mut engine = LlamaLinked::load(Path::new(&path), 2048, threads).expect("model should load");
        let mut out = String::new();
        let request = GenerateRequest {
            prompt: "Say hello in one short sentence.".to_string(),
            max_tokens: 16,
            temperature: 0.7,
            threads: threads as u16,
        };
        let stats = engine.generate(&request, &mut |piece| out.push_str(piece)).expect("generation");
        println!("generated: {out}");
        println!(
            "threads {threads}: first words in {} ms, {} pieces in {} ms ({:.1} pieces/s)",
            stats.first_token_ms,
            stats.lines,
            stats.total_ms,
            stats.tokens_per_second()
        );
        assert!(stats.lines > 0);
        assert!(!out.trim().is_empty());
    }
}
