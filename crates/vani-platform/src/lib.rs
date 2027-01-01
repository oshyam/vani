//! Platform operations: app directories, clipboard paste, and permission hints.

use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum PlatformError {
    #[error("could not resolve the application data directory")]
    DataDir,
    #[error("clipboard error: {0}")]
    Clipboard(String),
    #[error("text insertion failed: {0}")]
    Insert(String),
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InsertResult {
    pub inserted: bool,
    pub copied: bool,
    pub clipboard_restored: bool,
    pub message: Option<String>,
}

pub fn app_data_dir() -> Result<PathBuf, PlatformError> {
    let base = dirs_fallback()?;
    Ok(base.join("vani"))
}

fn dirs_fallback() -> Result<PathBuf, PlatformError> {
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var_os("HOME").ok_or(PlatformError::DataDir)?;
        Ok(PathBuf::from(home).join("Library/Application Support"))
    }
    #[cfg(target_os = "windows")]
    {
        let appdata = std::env::var_os("APPDATA").ok_or(PlatformError::DataDir)?;
        Ok(PathBuf::from(appdata))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            return Ok(PathBuf::from(xdg));
        }
        let home = std::env::var_os("HOME").ok_or(PlatformError::DataDir)?;
        Ok(PathBuf::from(home).join(".local/share"))
    }
}

pub fn models_dir() -> Result<PathBuf, PlatformError> {
    Ok(app_data_dir()?.join("models"))
}

pub fn db_path() -> Result<PathBuf, PlatformError> {
    Ok(app_data_dir()?.join("vani.sqlite"))
}

pub fn insert_text(text: &str, paste: bool, restore_clipboard: bool) -> InsertResult {
    if text.is_empty() {
        return InsertResult {
            inserted: false,
            copied: false,
            clipboard_restored: true,
            message: Some("The transcript was empty.".into()),
        };
    }

    let mut clipboard = match arboard::Clipboard::new() {
        Ok(c) => c,
        Err(err) => {
            return InsertResult {
                inserted: false,
                copied: false,
                clipboard_restored: false,
                message: Some(format!("Clipboard is unavailable: {err}")),
            };
        }
    };

    let previous = clipboard.get_text().ok();
    if let Err(err) = clipboard.set_text(text.to_string()) {
        return InsertResult {
            inserted: false,
            copied: false,
            clipboard_restored: false,
            message: Some(format!("Could not copy the transcript: {err}")),
        };
    }

    if !paste {
        return InsertResult {
            inserted: false,
            copied: true,
            clipboard_restored: false,
            message: Some("Transcript copied to the clipboard.".into()),
        };
    }
    thread::sleep(Duration::from_millis(40));
    let pasted = paste_shortcut().is_ok();
    thread::sleep(Duration::from_millis(80));

    let mut restored = false;
    if pasted && restore_clipboard {
        if let Some(prev) = previous {
            restored = clipboard.set_text(prev).is_ok();
        }
    }

    InsertResult {
        inserted: pasted,
        copied: true,
        clipboard_restored: restored,
        message: if pasted {
            if !restore_clipboard || restored {
                None
            } else {
                Some("The transcript was inserted, but the previous clipboard could not be restored.".into())
            }
        } else {
            Some("Automatic insertion is unavailable. The transcript is on the clipboard.".into())
        },
    }
}

#[cfg(target_os = "macos")]
fn macos_paste_key() -> Result<enigo::Key, PlatformError> {
    // macOS requires keyboard layout queries on the main thread, before pressing Command.
    let code = dispatch2::run_on_main(|_| u16::try_from(enigo::Key::Unicode('v')));
    match code {
        // Enigo returns zero for an unmapped character; sending it could trigger Cmd+A.
        Ok(0) | Err(_) => Err(PlatformError::Insert("No paste key for this layout".into())),
        Ok(key) => Ok(enigo::Key::Other(key.into())),
    }
}

fn paste_shortcut() -> Result<(), PlatformError> {
    use enigo::{Direction, Enigo, Key, Keyboard, Settings};
    let mut enigo =
        Enigo::new(&Settings::default()).map_err(|e| PlatformError::Insert(e.to_string()))?;
    #[cfg(target_os = "macos")]
    let (modifier, key) = (Key::Meta, macos_paste_key()?);
    #[cfg(not(target_os = "macos"))]
    let (modifier, key) = (Key::Control, Key::Unicode('v'));
    enigo
        .key(modifier, Direction::Press)
        .map_err(|e| PlatformError::Insert(e.to_string()))?;
    let click = enigo.key(key, Direction::Click);
    let release = enigo.key(modifier, Direction::Release);
    click
        .and(release)
        .map_err(|e| PlatformError::Insert(e.to_string()))
}

pub fn accessibility_hint() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "macOS needs Accessibility permission for vani to paste into other apps. If insertion fails, enable vani in System Settings → Privacy & Security → Accessibility."
    }
    #[cfg(target_os = "windows")]
    {
        "If insertion fails, paste with Ctrl+V. Some elevated windows block simulated input."
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "If insertion fails, paste with Ctrl+V. Wayland compositors may block simulated input."
    }
}

pub fn microphone_hint() -> &'static str {
    #[cfg(target_os = "macos")]
    {
        "Allow microphone access in System Settings → Privacy & Security → Microphone."
    }
    #[cfg(target_os = "windows")]
    {
        "Allow microphone access in Settings → Privacy & security → Microphone."
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        "Allow microphone access in your desktop environment's privacy settings."
    }
}
