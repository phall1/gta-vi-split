//! The native host link: two queues and a doorbell, nothing else.
//!
//! Rust → Swift: effects the core asked for (`RequestHealthAccess`,
//! `ReadHealth`, `SaveWorkout`, `OpenSettings`) are queued as JSON and the
//! host's callback is rung. Swift → Rust: the host posts `HostEvent` JSON,
//! which `AppState::poll` drains on Rune's next frame (the host wakes Rune
//! with `rune_ios_view_wake`).
//!
//! The ABI is four functions; their contract is in `ios/Bridge.h`.

use std::sync::Mutex;

use split_core::{Effect, HostEvent};

static OUTBOX: Mutex<Vec<String>> = Mutex::new(Vec::new());
static INBOX: Mutex<Vec<HostEvent>> = Mutex::new(Vec::new());
static DOORBELL: Mutex<Option<extern "C" fn()>> = Mutex::new(None);

/// Queue an effect for the host and ring it.
pub fn emit(effect: Effect) {
    let Ok(json) = serde_json::to_string(&effect) else { return };
    OUTBOX.lock().unwrap_or_else(|e| e.into_inner()).push(json);
    let bell = *DOORBELL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(ring) = bell {
        ring();
    }
}

/// Everything the host has posted since the last frame.
pub fn drain() -> Vec<HostEvent> {
    std::mem::take(&mut *INBOX.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Queue a host event from Rust (the agent door), for the next frame.
pub fn push(event: HostEvent) {
    INBOX.lock().unwrap_or_else(|e| e.into_inner()).push(event);
}

/// Accept one host event as JSON. Malformed input is dropped, never a panic across FFI.
pub fn post(json: &str) -> bool {
    match serde_json::from_str::<HostEvent>(json) {
        Ok(event) => {
            INBOX.lock().unwrap_or_else(|e| e.into_inner()).push(event);
            true
        }
        Err(_) => false,
    }
}

/// All queued effects as one JSON array, emptying the queue.
pub fn take_effects_json() -> String {
    let items = std::mem::take(&mut *OUTBOX.lock().unwrap_or_else(|e| e.into_inner()));
    format!("[{}]", items.join(","))
}

#[cfg(target_os = "ios")]
#[allow(unsafe_code)]
mod ffi {
    use std::ffi::{CStr, CString, c_char};

    /// Register the function Rust calls (on the main thread) when effects are queued.
    #[unsafe(no_mangle)]
    pub extern "C" fn gvs_set_doorbell(ring: Option<extern "C" fn()>) {
        *super::DOORBELL.lock().unwrap_or_else(|e| e.into_inner()) = ring;
    }

    /// Take queued effects as a JSON array. Free the result with `gvs_free_string`.
    #[unsafe(no_mangle)]
    pub extern "C" fn gvs_take_effects() -> *mut c_char {
        CString::new(super::take_effects_json()).map_or(std::ptr::null_mut(), CString::into_raw)
    }

    /// Post one `HostEvent` as UTF-8 JSON. Returns false if it did not parse.
    ///
    /// # Safety
    /// `json` must be a valid NUL-terminated string for the duration of the call.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn gvs_post_event(json: *const c_char) -> bool {
        if json.is_null() {
            return false;
        }
        // SAFETY: the caller guarantees a valid NUL-terminated string.
        let text = unsafe { CStr::from_ptr(json) };
        text.to_str().is_ok_and(super::post)
    }

    /// Free a string returned by `gvs_take_effects`.
    ///
    /// # Safety
    /// `s` must come from `gvs_take_effects` and not be freed twice.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn gvs_free_string(s: *mut c_char) {
        if !s.is_null() {
            // SAFETY: `s` was produced by `CString::into_raw` in `gvs_take_effects`.
            drop(unsafe { CString::from_raw(s) });
        }
    }
}
