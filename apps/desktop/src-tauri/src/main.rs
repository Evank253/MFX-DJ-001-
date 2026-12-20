#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod file_access;

use file_access::{FileAuthorizationBroker, FileGrantDescriptor};
use libloading::Library;
use serde::Serialize;
use std::{
    ffi::CString,
    os::raw::{c_char, c_void},
    path::{Path, PathBuf},
    ptr::NonNull,
    sync::Mutex,
};
use tauri::{Manager, State};
use tauri_plugin_dialog::DialogExt;

const ABI_VERSION: u32 = 1;
const ERROR_BUFFER_SIZE: usize = 512;
const DEVICE_NAME_BUFFER_SIZE: usize = 256;

type AbiVersionFn = unsafe extern "C" fn() -> u32;
type CreateFn = unsafe extern "C" fn() -> *mut c_void;
type DestroyFn = unsafe extern "C" fn(*mut c_void);
type InitialiseFn = unsafe extern "C" fn(*mut c_void, *mut c_char, u32) -> i32;
type DeckFn = unsafe extern "C" fn(*mut c_void, u32) -> i32;
type LoadFn =
    unsafe extern "C" fn(*mut c_void, u32, *const c_char, *mut c_char, u32) -> i32;
type SeekFn = unsafe extern "C" fn(*mut c_void, u32, f64) -> i32;
type GainFn = unsafe extern "C" fn(*mut c_void, u32, f32) -> i32;
type SetFloatFn = unsafe extern "C" fn(*mut c_void, f32) -> i32;
type StatusFn = unsafe extern "C" fn(*mut c_void, *mut NativeStatus) -> i32;
type DeviceNameFn = unsafe extern "C" fn(*mut c_void, *mut c_char, u32) -> i32;

#[repr(C)]
#[derive(Default)]
struct NativeStatus {
    struct_size: u32,
    abi_version: u32,
    device_ready: u8,
    loaded_a: u8,
    loaded_b: u8,
    playing_a: u8,
    playing_b: u8,
    duration_a_seconds: f64,
    duration_b_seconds: f64,
    position_a_seconds: f64,
    position_b_seconds: f64,
}

#[derive(Serialize)]
struct DeckStatus {
    loaded: bool,
    playing: bool,
    duration: f64,
    position: f64,
}

#[derive(Serialize)]
struct EngineStatus {
    connected: bool,
    device_ready: bool,
    deck_a: DeckStatus,
    deck_b: DeckStatus,
    output_device: String,
}

struct NativeEngine {
    // The engine is only accessed while EngineStateInner's mutex is held.
    // This serializes every C ABI call and keeps Library alive until after
    // mfx_dj_engine_destroy has run.
    library: Library,
    handle: NonNull<c_void>,
}

// SAFETY: NativeEngine is never exposed outside EngineStateInner's Mutex.
// All calls into the native engine, including status and destruction, are
// serialized by that mutex. The native audio callback is owned by JUCE.
unsafe impl Send for NativeEngine {}

impl NativeEngine {
    fn library_candidates(app: &tauri::AppHandle) -> Vec<PathBuf> {
        let mut candidates = Vec::new();

        if let Ok(resource_dir) = app.path().resource_dir() {
            candidates.push(resource_dir.join("mfx_dj_audio_engine.dll"));
        }

        if let Ok(executable) = std::env::current_exe() {
            if let Some(parent) = executable.parent() {
                candidates.push(parent.join("mfx_dj_audio_engine.dll"));
            }
        }

        if cfg!(debug_assertions) {
            if let Ok(manifest_dir) = std::env::var("CARGO_MANIFEST_DIR") {
                candidates.push(
                    PathBuf::from(manifest_dir)
                        .join("../../../audio-engine/build/mfx_dj_audio_engine.dll"),
                );
            }
        }

        candidates
    }

    fn load(app: &tauri::AppHandle) -> Result<Self, String> {
        let path = Self::library_candidates(app)
            .into_iter()
            .find(|candidate| candidate.is_file())
            .ok_or_else(|| {
                "Native audio engine DLL was not found in the application resources or executable directory."
                    .to_string()
            })?;

        let path = std::fs::canonicalize(&path)
            .map_err(|error| format!("Could not resolve native audio DLL path: {error}"))?;

        // SAFETY: The DLL is loaded from an explicit, canonical path. All
        // symbols are checked before use, and the Library is retained for the
        // entire lifetime of the native engine handle.
        unsafe {
            let library = Library::new(&path)
                .map_err(|error| format!("Could not load {}: {error}", path.display()))?;

            let abi_fn: libloading::Symbol<AbiVersionFn> = library
                .get(b"mfx_dj_audio_abi_version\0")
                .map_err(|_| "Native audio ABI version entry point is missing.".to_string())?;

            let actual_abi = abi_fn();
            if actual_abi != ABI_VERSION {
                return Err(format!(
                    "Unsupported native audio ABI {actual_abi}; this application requires ABI {ABI_VERSION}."
                ));
            }

            let create_fn: libloading::Symbol<CreateFn> = library
                .get(b"mfx_dj_engine_create\0")
                .map_err(|_| "Native engine creation entry point is missing.".to_string())?;

            let handle = NonNull::new(create_fn())
                .ok_or_else(|| "Native engine allocation failed.".to_string())?;

            let engine = Self { library, handle };

            let initialise_fn: libloading::Symbol<InitialiseFn> = engine
                .library
                .get(b"mfx_dj_engine_initialise\0")
                .map_err(|_| "Native engine initialization entry point is missing.".to_string())?;

            let mut error = [0 as c_char; ERROR_BUFFER_SIZE];
            let result = initialise_fn(
                engine.handle.as_ptr(),
                error.as_mut_ptr(),
                error.len() as u32,
            );

            if result != 0 {
                let message = bounded_c_buffer(&error);
                return Err(if message.is_empty() {
                    format!("Audio device initialization failed (native result {result}).")
                } else {
                    message
                });
            }

            Ok(engine)
        }
    }

    fn load_authorized(&self, deck: u32, path: &Path) -> Result<(), String> {
        if deck > 1 {
            return Err("Invalid deck identifier.".into());
        }

        let path_text = path
            .to_str()
            .ok_or_else(|| "Authorized import path is not valid UTF-8.".to_string())?;
        let path_c = CString::new(path_text)
            .map_err(|_| "Authorized import path contains an invalid NUL byte.".to_string())?;

        // SAFETY: The path CString and error buffer remain alive for the call;
        // the engine handle and DLL are protected by EngineStateInner's mutex.
        unsafe {
            let load_fn: libloading::Symbol<LoadFn> = self
                .library
                .get(b"mfx_dj_engine_load_file\0")
                .map_err(|_| "Native audio load entry point is missing.".to_string())?;

            let mut error = [0 as c_char; ERROR_BUFFER_SIZE];
            let result = load_fn(
                self.handle.as_ptr(),
                deck,
                path_c.as_ptr(),
                error.as_mut_ptr(),
                error.len() as u32,
            );

            if result == 0 {
                Ok(())
            } else {
                let message = bounded_c_buffer(&error);
                Err(if message.is_empty() {
                    format!("Native track load failed (result {result}).")
                } else {
                    message
                })
            }
        }
    }

    fn deck_call(&self, symbol: &[u8], deck: u32) -> Result<(), String> {
        if deck > 1 {
            return Err("Invalid deck identifier.".into());
        }

        // SAFETY: Symbol signatures match AudioEngineC.h ABI v1. Access to
        // this engine is serialized by EngineStateInner's mutex.
        unsafe {
            let function: libloading::Symbol<DeckFn> = self
                .library
                .get(symbol)
                .map_err(|_| "Requested native transport operation is unavailable.".to_string())?;

            let result = function(self.handle.as_ptr(), deck);
            native_result(result, "Native transport operation")
        }
    }

    fn seek(&self, deck: u32, seconds: f64) -> Result<(), String> {
        if deck > 1 || !seconds.is_finite() || seconds < 0.0 {
            return Err("Deck and seek position must be valid non-negative values.".into());
        }

        // SAFETY: ABI v1 signature; engine access is mutex-serialized.
        unsafe {
            let function: libloading::Symbol<SeekFn> = self
                .library
                .get(b"mfx_dj_engine_seek\0")
                .map_err(|_| "Native seek operation is unavailable.".to_string())?;
            native_result(function(self.handle.as_ptr(), deck, seconds), "Seek")
        }
    }

    fn set_deck_gain(&self, deck: u32, gain: f32) -> Result<(), String> {
        if deck > 1 || !gain.is_finite() {
            return Err("Deck and gain must be valid finite values.".into());
        }

        // SAFETY: ABI v1 signature; engine access is mutex-serialized.
        unsafe {
            let function: libloading::Symbol<GainFn> = self
                .library
                .get(b"mfx_dj_engine_set_deck_gain\0")
                .map_err(|_| "Native deck gain operation is unavailable.".to_string())?;
            native_result(
                function(self.handle.as_ptr(), deck, gain.clamp(0.0, 1.0)),
                "Deck gain update",
            )
        }
    }

    fn set_float(&self, symbol: &[u8], value: f32, operation: &str) -> Result<(), String> {
        if !value.is_finite() {
            return Err("Mixer value must be finite.".into());
        }

        // SAFETY: ABI v1 signature; engine access is mutex-serialized.
        unsafe {
            let function: libloading::Symbol<SetFloatFn> = self
                .library
                .get(symbol)
                .map_err(|_| format!("{operation} operation is unavailable."))?;
            native_result(
                function(self.handle.as_ptr(), value.clamp(0.0, 1.0)),
                operation,
            )
        }
    }

    fn status(&self) -> Result<EngineStatus, String> {
        // SAFETY: NativeStatus exactly mirrors mfx_dj_engine_status in
        // AudioEngineC.h. Its struct_size is initialized before the call.
        unsafe {
            let status_fn: libloading::Symbol<StatusFn> = self
                .library
                .get(b"mfx_dj_engine_get_status\0")
                .map_err(|_| "Native status operation is unavailable.".to_string())?;

            let mut native = NativeStatus {
                struct_size: std::mem::size_of::<NativeStatus>() as u32,
                ..NativeStatus::default()
            };

            let result = status_fn(self.handle.as_ptr(), &mut native);
            native_result(result, "Native status query")?;

            if native.abi_version != ABI_VERSION {
                return Err(format!(
                    "Native status ABI mismatch: received {}, expected {}.",
                    native.abi_version, ABI_VERSION
                ));
            }

            if [native.device_ready, native.loaded_a, native.loaded_b, native.playing_a, native.playing_b]
                .iter()
                .any(|flag| *flag > 1)
            {
                return Err("Native engine returned an invalid status flag.".into());
            }

            let numeric_values = [
                native.duration_a_seconds,
                native.duration_b_seconds,
                native.position_a_seconds,
                native.position_b_seconds,
            ];
            if numeric_values
                .iter()
                .any(|value| !value.is_finite() || *value < 0.0)
            {
                return Err("Native engine returned invalid playback timing values.".into());
            }

            let mut name = [0 as c_char; DEVICE_NAME_BUFFER_SIZE];
            let name_fn: libloading::Symbol<DeviceNameFn> = self
                .library
                .get(b"mfx_dj_engine_get_output_device_name\0")
                .map_err(|_| "Native output-device query is unavailable.".to_string())?;

            let name_result = name_fn(
                self.handle.as_ptr(),
                name.as_mut_ptr(),
                name.len() as u32,
            );
            native_result(name_result, "Output-device query")?;

            Ok(EngineStatus {
                connected: true,
                device_ready: native.device_ready != 0,
                deck_a: DeckStatus {
                    loaded: native.loaded_a != 0,
                    playing: native.playing_a != 0,
                    duration: native.duration_a_seconds,
                    position: native.position_a_seconds,
                },
                deck_b: DeckStatus {
                    loaded: native.loaded_b != 0,
                    playing: native.playing_b != 0,
                    duration: native.duration_b_seconds,
                    position: native.position_b_seconds,
                },
                output_device: bounded_c_buffer(&name),
            })
        }
    }
}

impl Drop for NativeEngine {
    fn drop(&mut self) {
        // SAFETY: The handle was created by this same loaded DLL and is
        // destroyed before the Library field is dropped.
        unsafe {
            if let Ok(destroy) = self.library.get::<DestroyFn>(b"mfx_dj_engine_destroy\0") {
                destroy(self.handle.as_ptr());
            }
        }
    }
}

fn bounded_c_buffer(buffer: &[c_char]) -> String {
    let bytes: Vec<u8> = buffer.iter().map(|byte| *byte as u8).collect();
    let end = bytes.iter().position(|byte| *byte == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

fn native_result(result: i32, operation: &str) -> Result<(), String> {
    if result == 0 {
        Ok(())
    } else {
        Err(format!("{operation} failed (native result {result})."))
    }
}

struct PendingImportGuard { path: PathBuf, retain: bool }
impl Drop for PendingImportGuard {
    fn drop(&mut self) {
        if !self.retain {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

struct EngineStateInner {
    engine: Option<NativeEngine>,
    staged_imports: [Option<PathBuf>; 2],
}

impl EngineStateInner {
    fn new() -> Self {
        Self {
            engine: None,
            staged_imports: [None, None],
        }
    }
}

impl Drop for EngineStateInner {
    fn drop(&mut self) {
        // Destroy JUCE readers/engine before deleting their staged media files.
        self.engine.take();
        for path in self.staged_imports.iter_mut().filter_map(Option::take) {
            let _ = std::fs::remove_file(path);
        }
    }
}

struct EngineState(Mutex<EngineStateInner>);

#[tauri::command]
fn audio_initialise(
    app: tauri::AppHandle,
    state: State<'_, EngineState>,
) -> Result<EngineStatus, String> {
    let mut guard = state
        .0
        .lock()
        .map_err(|_| "Audio engine state lock is unavailable.".to_string())?;

    if let Some(engine) = guard.engine.as_ref() {
        return engine.status();
    }

    let engine = NativeEngine::load(&app)?;
    let status = engine.status()?;
    guard.engine = Some(engine);
    Ok(status)
}

#[tauri::command]
fn audio_status(state: State<'_, EngineState>) -> Result<EngineStatus, String> {
    let guard = state
        .0
        .lock()
        .map_err(|_| "Audio engine state lock is unavailable.".to_string())?;

    guard
        .engine
        .as_ref()
        .ok_or_else(|| "Audio engine is not initialized.".to_string())?
        .status()
}

#[tauri::command]
async fn audio_pick_file(
    app: tauri::AppHandle,
    deck: u32,
    broker: State<'_, FileAuthorizationBroker>,
) -> Result<Option<FileGrantDescriptor>, String> {
    if deck > 1 {
        return Err("Invalid deck identifier.".into());
    }

    // Tauri's blocking picker is retained here for API compatibility. It is
    // invoked only by this explicit user action, never by the audio callback.
    let picked = app
        .dialog()
        .file()
        .add_filter("Audio", &["wav", "aiff", "aif", "flac", "mp3", "ogg"])
        .blocking_pick_file();

    let Some(picked) = picked else {
        return Ok(None);
    };

    let path = picked
        .into_path()
        .map_err(|_| "Selected file path is unavailable.".to_string())?;

    broker.issue(&path, deck).map(Some)
}

#[tauri::command]
fn audio_load_grant(
    deck: u32,
    grant_id: String,
    broker: State<'_, FileAuthorizationBroker>,
    state: State<'_, EngineState>,
) -> Result<(), String> {
    if deck > 1 {
        return Err("Invalid deck identifier.".into());
    }

    let staged_path = broker.consume(&grant_id, deck)?;
    let mut import_guard = PendingImportGuard { path: staged_path.clone(), retain: false };
    let mut guard = state
        .0
        .lock()
        .map_err(|_| "Audio engine state lock is unavailable.".to_string())?;

    let engine = guard
        .engine
        .as_ref()
        .ok_or_else(|| "Audio engine is not initialized.".to_string())?;

    engine.load_authorized(deck, &staged_path)?;

    // The native reader now owns an open reader for this staged copy. Retain
    // the file until that deck is unloaded, replaced, or the engine shuts down.
    let old_path = guard.staged_imports[deck as usize].replace(staged_path);
    import_guard.retain = true;
    if let Some(old_path) = old_path {
        let _ = std::fs::remove_file(old_path);
    }

    Ok(())
}

#[tauri::command]
fn audio_revoke_grant(
    grant_id: String,
    broker: State<'_, FileAuthorizationBroker>,
) -> Result<(), String> {
    broker.revoke(&grant_id)
}

#[tauri::command]
fn audio_transport(
    action: String,
    deck: u32,
    state: State<'_, EngineState>,
) -> Result<(), String> {
    if deck > 1 {
        return Err("Invalid deck identifier.".into());
    }

    let symbol: &[u8] = match action.as_str() {
        "play" => b"mfx_dj_engine_play\0",
        "pause" => b"mfx_dj_engine_pause\0",
        "stop" => b"mfx_dj_engine_stop\0",
        "unload" => b"mfx_dj_engine_unload\0",
        _ => return Err("Unsupported transport action.".into()),
    };

    let mut guard = state
        .0
        .lock()
        .map_err(|_| "Audio engine state lock is unavailable.".to_string())?;

    let engine = guard
        .engine
        .as_ref()
        .ok_or_else(|| "Audio engine is not initialized.".to_string())?;

    engine.deck_call(symbol, deck)?;

    if action == "unload" {
        if let Some(path) = guard.staged_imports[deck as usize].take() {
            let _ = std::fs::remove_file(path);
        }
    }

    Ok(())
}

#[tauri::command]
fn audio_seek(
    deck: u32,
    seconds: f64,
    state: State<'_, EngineState>,
) -> Result<(), String> {
    let guard = state
        .0
        .lock()
        .map_err(|_| "Audio engine state lock is unavailable.".to_string())?;

    guard
        .engine
        .as_ref()
        .ok_or_else(|| "Audio engine is not initialized.".to_string())?
        .seek(deck, seconds)
}

#[tauri::command]
fn audio_set_deck_gain(
    deck: u32,
    gain: f32,
    state: State<'_, EngineState>,
) -> Result<(), String> {
    let guard = state
        .0
        .lock()
        .map_err(|_| "Audio engine state lock is unavailable.".to_string())?;

    guard
        .engine
        .as_ref()
        .ok_or_else(|| "Audio engine is not initialized.".to_string())?
        .set_deck_gain(deck, gain)
}

#[tauri::command]
fn audio_set_crossfader(
    value: f32,
    state: State<'_, EngineState>,
) -> Result<(), String> {
    set_mixer_value(
        b"mfx_dj_engine_set_crossfader\0",
        value,
        "Crossfader",
        &state,
    )
}

#[tauri::command]
fn audio_set_master_gain(
    value: f32,
    state: State<'_, EngineState>,
) -> Result<(), String> {
    set_mixer_value(
        b"mfx_dj_engine_set_master_gain\0",
        value,
        "Master gain",
        &state,
    )
}

fn set_mixer_value(
    symbol: &[u8],
    value: f32,
    operation: &str,
    state: &State<'_, EngineState>,
) -> Result<(), String> {
    let guard = state
        .0
        .lock()
        .map_err(|_| "Audio engine state lock is unavailable.".to_string())?;

    guard
        .engine
        .as_ref()
        .ok_or_else(|| "Audio engine is not initialized.".to_string())?
        .set_float(symbol, value, operation)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(EngineState(Mutex::new(EngineStateInner::new())))
        .setup(|app| {
            let cache_dir = app
                .path()
                .app_cache_dir()
                .map_err(|error| std::io::Error::other(format!("App cache unavailable: {error}")))?
                .join("authorized-imports");

            let broker = FileAuthorizationBroker::new(cache_dir).map_err(|error| {
                std::io::Error::other(format!("File broker initialization failed: {error}"))
            })?;

            app.manage(broker);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            audio_initialise,
            audio_status,
            audio_pick_file,
            audio_load_grant,
            audio_revoke_grant,
            audio_transport,
            audio_seek,
            audio_set_deck_gain,
            audio_set_crossfader,
            audio_set_master_gain
        ])
        .run(tauri::generate_context!())
        .expect("error while running MFX-DJ");
}
