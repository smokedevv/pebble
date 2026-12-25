//! Keep-Awake (Caffeine / Movie & Presentation Mode) backed by `systemd-inhibit`.

use crate::sys::command_exists;
use crate::{PebbleError, Result};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

static INHIBIT_CHILD: Mutex<Option<Child>> = Mutex::new(None);

/// Check whether Keep-Awake mode is currently active in this Pebble session.
pub fn is_active() -> bool {
    let mut guard = INHIBIT_CHILD.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(child) = guard.as_mut() {
        if let Ok(Some(_)) = child.try_wait() {
            *guard = None;
            return false;
        }
        return true;
    }
    false
}

/// Toggle Keep-Awake mode (`systemd-inhibit --what=idle:sleep sleep infinity`).
pub fn set_active(enable: bool) -> Result<bool> {
    let mut guard = INHIBIT_CHILD.lock().unwrap_or_else(|e| e.into_inner());

    if !enable {
        if let Some(mut child) = guard.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        return Ok(false);
    }

    if guard.is_some() {
        return Ok(true);
    }

    if !command_exists("systemd-inhibit") {
        return Err(PebbleError::CommandFailed(
            "У системі не знайдено systemd-inhibit для блокування сну".into(),
        ));
    }

    let child = Command::new("systemd-inhibit")
        .args([
            "--what=idle:sleep",
            "--who=Pebble",
            "--why=Режим презентації або фільму",
            "sleep",
            "infinity",
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    *guard = Some(child);
    Ok(true)
}
