pub mod code_guard;
pub mod config;
pub mod telex;
pub mod unicode;

use std::ffi::{c_char, CStr};
use std::fs;
use std::time::SystemTime;

use config::EngineConfig;
use telex::{KeyAction, TypingEngine};

#[repr(C)]
pub enum VietRsAction {
    PassThrough = 0,
    UpdatePreedit = 1,
    Commit = 2,
}

pub struct VietRsEngine {
    engine: TypingEngine,
    last_config_mtime: Option<SystemTime>,
}

impl VietRsEngine {
    fn new() -> Self {
        let mtime = config_mtime();
        let cfg = EngineConfig::load();
        Self {
            engine: TypingEngine::new(cfg),
            last_config_mtime: mtime,
        }
    }

    fn reload_if_changed(&mut self) {
        let current = config_mtime();
        if current != self.last_config_mtime {
            self.last_config_mtime = current;
            self.engine.set_config(EngineConfig::load());
        }
    }
}

fn config_mtime() -> Option<SystemTime> {
    let path = EngineConfig::config_path()?;
    fs::metadata(path).ok()?.modified().ok()
}

unsafe fn write_cstr(text: &str, out_buf: *mut c_char, out_cap: usize) -> usize {
    if out_buf.is_null() || out_cap == 0 {
        return 0;
    }
    let bytes = text.as_bytes();
    let max_copy = out_cap.saturating_sub(1);
    let len = bytes.len().min(max_copy);
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_buf.cast::<u8>(), len);
    *out_buf.add(len) = 0;
    len
}

#[no_mangle]
pub extern "C" fn viet_rs_engine_new() -> *mut VietRsEngine {
    Box::into_raw(Box::new(VietRsEngine::new()))
}

#[no_mangle]
pub unsafe extern "C" fn viet_rs_engine_free(ptr: *mut VietRsEngine) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr));
    }
}

#[no_mangle]
pub unsafe extern "C" fn viet_rs_engine_reload_config(ptr: *mut VietRsEngine) {
    if let Some(state) = ptr.as_mut() {
        state.last_config_mtime = config_mtime();
        state.engine.set_config(EngineConfig::load());
    }
}

#[no_mangle]
pub unsafe extern "C" fn viet_rs_engine_is_auto_english_app(
    ptr: *mut VietRsEngine,
    program: *const c_char,
) -> bool {
    let Some(state) = ptr.as_mut() else {
        return false;
    };
    state.reload_if_changed();
    if program.is_null() {
        return false;
    }
    let Ok(name) = CStr::from_ptr(program).to_str() else {
        return false;
    };
    state.engine.config().is_auto_english_app(name)
}

#[no_mangle]
pub unsafe extern "C" fn viet_rs_engine_preedit_underline(ptr: *mut VietRsEngine) -> bool {
    let Some(state) = ptr.as_mut() else {
        return false;
    };
    state.reload_if_changed();
    state.engine.config().preedit_underline
}

#[no_mangle]
pub unsafe extern "C" fn viet_rs_engine_process_char(
    ptr: *mut VietRsEngine,
    unicode_char: u32,
    out_buf: *mut c_char,
    out_cap: usize,
) -> VietRsAction {
    let Some(state) = ptr.as_mut() else {
        return VietRsAction::PassThrough;
    };
    state.reload_if_changed();
    let Some(ch) = char::from_u32(unicode_char) else {
        return VietRsAction::PassThrough;
    };

    match state.engine.process_char(ch) {
        KeyAction::PassThrough => VietRsAction::PassThrough,
        KeyAction::UpdatePreedit(preedit) => {
            write_cstr(&preedit, out_buf, out_cap);
            VietRsAction::UpdatePreedit
        }
        KeyAction::Commit(committed) => {
            write_cstr(&committed, out_buf, out_cap);
            VietRsAction::Commit
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn viet_rs_engine_backspace(
    ptr: *mut VietRsEngine,
    out_buf: *mut c_char,
    out_cap: usize,
) -> bool {
    let Some(state) = ptr.as_mut() else {
        return false;
    };
    match state.engine.backspace() {
        Some(preedit) => {
            write_cstr(&preedit, out_buf, out_cap);
            true
        }
        None => false,
    }
}

#[no_mangle]
pub unsafe extern "C" fn viet_rs_engine_flush(
    ptr: *mut VietRsEngine,
    out_buf: *mut c_char,
    out_cap: usize,
) -> usize {
    let Some(state) = ptr.as_mut() else {
        return 0;
    };
    let text = state.engine.flush();
    write_cstr(&text, out_buf, out_cap)
}

#[no_mangle]
pub unsafe extern "C" fn viet_rs_engine_reset(ptr: *mut VietRsEngine) {
    if let Some(state) = ptr.as_mut() {
        state.engine.reset();
    }
}

#[no_mangle]
pub unsafe extern "C" fn viet_rs_engine_is_empty(ptr: *const VietRsEngine) -> bool {
    let Some(state) = ptr.as_ref() else {
        return true;
    };
    state.engine.is_empty()
}
