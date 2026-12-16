//! The phone's agent door: iOS Shortcuts actions (ios/App/AgentIntents.swift)
//! send a `split_core::Request` as JSON and get JSON back, through the same
//! `TrainingLog::handle` the `split` CLI uses. If the app is open, it reloads
//! the log on its next frame.

use split_core::{HostEvent, Request, store};

/// Run one request against the saved log. Answers `{"ok": …}` or `{"error": code, "message": text}`.
pub fn call(json: &str) -> String {
    let answer = run(json).unwrap_or_else(|(code, message)| serde_json::json!({ "error": code, "message": message }));
    answer.to_string()
}

fn run(json: &str) -> Result<serde_json::Value, (String, String)> {
    let req: Request = serde_json::from_str(json).map_err(|e| ("bad_request".to_string(), e.to_string()))?;
    let api = |e: split_core::ApiError| (serde_json::to_value(e).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default(), e.to_string());
    let mut log = crate::storage::load().unwrap_or_default();
    let writes = req.writes();
    let out = log.handle(req, store::now()).map_err(api)?;
    if writes {
        crate::storage::save(&log);
        crate::host::push(HostEvent::Log { log: Box::new(log) });
    }
    Ok(serde_json::json!({ "ok": out }))
}

#[cfg(target_os = "ios")]
#[allow(unsafe_code)]
mod ffi {
    use std::ffi::{CStr, CString, c_char};

    /// Run one agent request (UTF-8 JSON). Free the result with `gvs_free_string`.
    ///
    /// # Safety
    /// `json` must be a valid NUL-terminated string for the duration of the call.
    #[unsafe(no_mangle)]
    pub unsafe extern "C" fn gvs_agent(json: *const c_char) -> *mut c_char {
        let answer = if json.is_null() {
            super::call("")
        } else {
            // SAFETY: the caller guarantees a valid NUL-terminated string.
            super::call(unsafe { CStr::from_ptr(json) }.to_str().unwrap_or(""))
        };
        CString::new(answer).map_or(std::ptr::null_mut(), CString::into_raw)
    }
}
