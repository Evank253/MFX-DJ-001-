#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use libloading::Library;
use serde::Serialize;
use std::{ffi::{CStr, CString}, path::{Path, PathBuf}, ptr::NonNull, sync::Mutex};
use tauri::{Manager, State};

type AbiVersion = unsafe extern "C" fn() -> u32;
type Create = unsafe extern "C" fn() -> *mut std::ffi::c_void;
type Destroy = unsafe extern "C" fn(*mut std::ffi::c_void);
type Initialise = unsafe extern "C" fn(*mut std::ffi::c_void, *mut i8, u32) -> i32;
type DeckCall = unsafe extern "C" fn(*mut std::ffi::c_void, u32) -> i32;
type Load = unsafe extern "C" fn(*mut std::ffi::c_void, u32, *const i8, *mut i8, u32) -> i32;
type Seek = unsafe extern "C" fn(*mut std::ffi::c_void, u32, f64) -> i32;
type Gain = unsafe extern "C" fn(*mut std::ffi::c_void, u32, f32) -> i32;
type SetFloat = unsafe extern "C" fn(*mut std::ffi::c_void, f32) -> i32;

#[repr(C)]
#[derive(Default)]
struct NativeStatus {
    struct_size: u32, abi_version: u32, device_ready: u8,
    loaded_a: u8, loaded_b: u8, playing_a: u8, playing_b: u8,
    duration_a_seconds: f64, duration_b_seconds: f64,
    position_a_seconds: f64, position_b_seconds: f64,
}

#[derive(Serialize)]
struct DeckStatus { loaded: bool, playing: bool, duration: f64, position: f64 }
#[derive(Serialize)]
struct EngineStatus { connected: bool, device_ready: bool, deck_a: DeckStatus, deck_b: DeckStatus, output_device: String }

struct NativeEngine { _library: Library, handle: NonNull<std::ffi::c_void> }
unsafe impl Send for NativeEngine {}

impl NativeEngine {
    fn library_candidates(app: &tauri::AppHandle) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        if let Ok(resource) = app.path().resource_dir() { paths.push(resource.join("mfx_dj_audio_engine.dll")); }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(parent) = exe.parent() { paths.push(parent.join("mfx_dj_audio_engine.dll")); }
        }
        paths.push(Path::new("..").join("..").join("audio-engine").join("build").join("mfx_dj_audio_engine.dll"));
        paths
    }

    fn load(app: &tauri::AppHandle) -> Result<Self, String> {
        let path = Self::library_candidates(app).into_iter().find(|p| p.exists())
            .ok_or_else(|| "Native audio DLL not found. Build audio-engine and place mfx_dj_audio_engine.dll beside the app executable or in its resources.".to_string())?;
        unsafe {
            let library = Library::new(&path).map_err(|e| format!("Could not load {}: {e}", path.display()))?;
            let create: libloading::Symbol<Create> = library.get(b"mfx_dj_engine_create\0").map_err(|e| e.to_string())?;
            let handle = NonNull::new(create()).ok_or("Native engine allocation failed")?;
            let engine = Self { _library: library, handle };
            let initialise: libloading::Symbol<Initialise> = engine._library.get(b"mfx_dj_engine_initialise\0").map_err(|e| e.to_string())?;
            let mut error = [0i8; 512];
            let result = initialise(engine.handle.as_ptr(), error.as_mut_ptr(), error.len() as u32);
            if result != 0 {
                let message = CStr::from_ptr(error.as_ptr()).to_string_lossy().into_owned();
                return Err(if message.is_empty() { format!("Audio device initialisation failed ({result})") } else { message });
            }
            Ok(engine)
        }
    }

    fn call_deck(&self, symbol: &[u8], deck: u32) -> Result<(), String> {
        unsafe {
            let f: libloading::Symbol<DeckCall> = self._library.get(symbol).map_err(|e| e.to_string())?;
            let code = f(self.handle.as_ptr(), deck);
            if code == 0 { Ok(()) } else { Err(format!("Native audio operation failed ({code})")) }
        }
    }
    fn status(&self) -> Result<EngineStatus, String> {
        unsafe {
            let f: libloading::Symbol<unsafe extern "C" fn(*mut std::ffi::c_void, *mut NativeStatus) -> i32> =
                self._library.get(b"mfx_dj_engine_get_status\0").map_err(|e| e.to_string())?;
            let mut s = NativeStatus { struct_size: std::mem::size_of::<NativeStatus>() as u32, ..Default::default() };
            let code = f(self.handle.as_ptr(), &mut s);
            if code != 0 { return Err(format!("Status query failed ({code})")); }
            let mut name = [0i8; 256];
            let name_fn: libloading::Symbol<unsafe extern "C" fn(*mut std::ffi::c_void, *mut i8, u32) -> i32> =
                self._library.get(b"mfx_dj_engine_get_output_device_name\0").map_err(|e| e.to_string())?;
            name_fn(self.handle.as_ptr(), name.as_mut_ptr(), name.len() as u32);
            Ok(EngineStatus {
                connected: true, device_ready: s.device_ready != 0,
                deck_a: DeckStatus { loaded: s.loaded_a != 0, playing: s.playing_a != 0, duration: s.duration_a_seconds, position: s.position_a_seconds },
                deck_b: DeckStatus { loaded: s.loaded_b != 0, playing: s.playing_b != 0, duration: s.duration_b_seconds, position: s.position_b_seconds },
                output_device: CStr::from_ptr(name.as_ptr()).to_string_lossy().into_owned(),
            })
        }
    }
}
impl Drop for NativeEngine {
    fn drop(&mut self) {
        unsafe {
            if let Ok(f) = self._library.get::<Destroy>(b"mfx_dj_engine_destroy\0") { f(self.handle.as_ptr()); }
        }
    }
}

struct EngineState(Mutex<Option<NativeEngine>>);

#[tauri::command]
fn audio_initialise(app: tauri::AppHandle, state: State<'_, EngineState>) -> Result<EngineStatus, String> {
    let engine = NativeEngine::load(&app)?;
    let status = engine.status()?;
    *state.0.lock().map_err(|_| "Audio state lock poisoned")? = Some(engine);
    Ok(status)
}
#[tauri::command]
fn audio_status(state: State<'_, EngineState>) -> Result<EngineStatus, String> {
    let guard = state.0.lock().map_err(|_| "Audio state lock poisoned")?;
    guard.as_ref().ok_or("Audio engine is not initialised")?.status()
}
#[tauri::command]
fn audio_load_file(deck: u32, path: String, state: State<'_, EngineState>) -> Result<(), String> {
    if deck > 1 { return Err("Deck must be 0 (A) or 1 (B)".into()); }
    let path = CString::new(path).map_err(|_| "File path contains a NUL byte")?;
    let guard = state.0.lock().map_err(|_| "Audio state lock poisoned")?;
    let engine = guard.as_ref().ok_or("Audio engine is not initialised")?;
    unsafe {
        let f: libloading::Symbol<Load> = engine._library.get(b"mfx_dj_engine_load_file\0").map_err(|e| e.to_string())?;
        let mut error = [0i8; 512];
        let code = f(engine.handle.as_ptr(), deck, path.as_ptr(), error.as_mut_ptr(), error.len() as u32);
        if code == 0 { Ok(()) } else {
            let message = CStr::from_ptr(error.as_ptr()).to_string_lossy().into_owned();
            Err(if message.is_empty() { format!("Track load failed ({code})") } else { message })
        }
    }
}
#[tauri::command]
fn audio_transport(action: String, deck: u32, state: State<'_, EngineState>) -> Result<(), String> {
    if deck > 1 { return Err("Deck must be 0 (A) or 1 (B)".into()); }
    let symbol: &[u8] = match action.as_str() {
        "play" => b"mfx_dj_engine_play\0", "pause" => b"mfx_dj_engine_pause\0",
        "stop" => b"mfx_dj_engine_stop\0", "unload" => b"mfx_dj_engine_unload\0",
        _ => return Err("Unsupported transport action".into())
    };
    let guard = state.0.lock().map_err(|_| "Audio state lock poisoned")?;
    guard.as_ref().ok_or("Audio engine is not initialised")?.call_deck(symbol, deck)
}
#[tauri::command]
fn audio_seek(deck: u32, seconds: f64, state: State<'_, EngineState>) -> Result<(), String> {
    if deck > 1 || !seconds.is_finite() { return Err("Invalid deck or seek position".into()); }
    let guard = state.0.lock().map_err(|_| "Audio state lock poisoned")?;
    let engine = guard.as_ref().ok_or("Audio engine is not initialised")?;
    unsafe {
        let f: libloading::Symbol<Seek> = engine._library.get(b"mfx_dj_engine_seek\0").map_err(|e| e.to_string())?;
        let code = f(engine.handle.as_ptr(), deck, seconds);
        if code == 0 { Ok(()) } else { Err(format!("Seek failed ({code})")) }
    }
}
#[tauri::command]
fn audio_set_deck_gain(deck: u32, gain: f32, state: State<'_, EngineState>) -> Result<(), String> {
    if deck > 1 || !gain.is_finite() { return Err("Invalid deck or gain".into()); }
    let guard = state.0.lock().map_err(|_| "Audio state lock poisoned")?;
    let engine = guard.as_ref().ok_or("Audio engine is not initialised")?;
    unsafe {
        let f: libloading::Symbol<Gain> = engine._library.get(b"mfx_dj_engine_set_deck_gain\0").map_err(|e| e.to_string())?;
        let code = f(engine.handle.as_ptr(), deck, gain);
        if code == 0 { Ok(()) } else { Err(format!("Deck gain failed ({code})")) }
    }
}
#[tauri::command]
fn audio_set_crossfader(value: f32, state: State<'_, EngineState>) -> Result<(), String> {
    set_single_float(b"mfx_dj_engine_set_crossfader\0", value, &state)
}
#[tauri::command]
fn audio_set_master_gain(value: f32, state: State<'_, EngineState>) -> Result<(), String> {
    set_single_float(b"mfx_dj_engine_set_master_gain\0", value, &state)
}
fn set_single_float(symbol: &[u8], value: f32, state: &State<'_, EngineState>) -> Result<(), String> {
    if !value.is_finite() { return Err("Gain must be finite".into()); }
    let guard = state.0.lock().map_err(|_| "Audio state lock poisoned")?;
    let engine = guard.as_ref().ok_or("Audio engine is not initialised")?;
    unsafe {
        let f: libloading::Symbol<SetFloat> = engine._library.get(symbol).map_err(|e| e.to_string())?;
        let code = f(engine.handle.as_ptr(), value);
        if code == 0 { Ok(()) } else { Err(format!("Mixer control failed ({code})")) }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(EngineState(Mutex::new(None)))
        .invoke_handler(tauri::generate_handler![
            audio_initialise, audio_status, audio_load_file, audio_transport,
            audio_seek, audio_set_deck_gain, audio_set_crossfader, audio_set_master_gain
        ])
        .run(tauri::generate_context!())
        .expect("error while running MFX-DJ");
}
