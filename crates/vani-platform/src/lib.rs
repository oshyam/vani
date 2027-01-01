//! Platform operations: app directories, clipboard paste, and permission hints.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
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

    // Stopping from vani's own window must not yank the user back to another app.
    if !paste || KEEP_CURRENT_FOCUS.load(Ordering::SeqCst) {
        return InsertResult {
            inserted: false,
            copied: true,
            clipboard_restored: false,
            message: Some("Transcript copied to the clipboard.".into()),
        };
    }
    restore_frontmost();
    thread::sleep(Duration::from_millis(80));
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
    let mut enigo = Enigo::new(&Settings {
        // Paste must not reopen the Accessibility prompt on every insertion.
        open_prompt_to_get_permissions: false,
        ..Settings::default()
    })
    .map_err(|e| PlatformError::Insert(e.to_string()))?;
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

static KEEP_CURRENT_FOCUS: AtomicBool = AtomicBool::new(false);

pub fn remember_frontmost() {
    KEEP_CURRENT_FOCUS.store(false, Ordering::SeqCst);
    #[cfg(target_os = "macos")]
    macos::remember_frontmost();
}

pub fn keep_current_focus(keep: bool) {
    KEEP_CURRENT_FOCUS.store(keep, Ordering::SeqCst);
}

fn should_restore_frontmost(keep_current: bool, remembered: Option<i32>, self_pid: i32) -> bool {
    !keep_current && matches!(remembered, Some(pid) if pid != self_pid)
}

pub fn restore_frontmost() {
    #[cfg(target_os = "macos")]
    macos::restore_frontmost();
}

pub fn accessibility_trusted() -> bool {
    #[cfg(target_os = "macos")]
    {
        macos::accessibility_trusted()
    }
    #[cfg(not(target_os = "macos"))]
    {
        true
    }
}

pub fn prompt_accessibility() {
    #[cfg(target_os = "macos")]
    macos::prompt_accessibility();
}

/// Configure a floating overlay window so it stays visible above other apps
/// (including macOS fullscreen Spaces) without hiding on deactivate.
///
/// # Safety
/// On macOS, `ns_window` must be a valid `NSWindow` pointer owned by the caller.
pub unsafe fn configure_overlay_window(ns_window: *mut std::ffi::c_void, always_on_top: bool) {
    #[cfg(target_os = "macos")]
    macos::configure_overlay_window(ns_window, always_on_top);
    #[cfg(not(target_os = "macos"))]
    let _ = (ns_window, always_on_top);
}

/// Show a floating overlay window above the active app without stealing focus.
///
/// # Safety
/// On macOS, `ns_window` must be a valid `NSWindow` pointer owned by the caller.
pub unsafe fn show_overlay_window(ns_window: *mut std::ffi::c_void) {
    #[cfg(target_os = "macos")]
    macos::show_overlay_window(ns_window);
    #[cfg(not(target_os = "macos"))]
    let _ = ns_window;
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

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::c_void;
    use std::sync::Mutex;

    use core_foundation::base::TCFType;
    use objc2_app_kit::{
        NSApplicationActivationOptions, NSRunningApplication, NSStatusWindowLevel, NSWindow,
        NSWindowCollectionBehavior, NSWorkspace,
    };

    static FRONT_PID: Mutex<Option<i32>> = Mutex::new(None);

    pub fn remember_frontmost() {
        let pid = frontmost_pid();
        // Clear a stale target when dictation starts inside vani itself.
        *FRONT_PID.lock().unwrap() = pid.filter(|pid| *pid != std::process::id() as i32);
    }

    pub fn restore_frontmost() {
        let remembered = *FRONT_PID.lock().unwrap();
        if !super::should_restore_frontmost(
            super::KEEP_CURRENT_FOCUS.load(std::sync::atomic::Ordering::SeqCst),
            remembered,
            std::process::id() as i32,
        ) {
            return;
        }
        let Some(pid) = remembered else {
            return;
        };
        dispatch2::run_on_main(move |_| {
            if frontmost_pid() == Some(pid) {
                return;
            }
            if let Some(app) = NSRunningApplication::runningApplicationWithProcessIdentifier(pid) {
                #[allow(deprecated)]
                app.activateWithOptions(NSApplicationActivationOptions::ActivateIgnoringOtherApps);
            }
        });
    }

    pub unsafe fn configure_overlay_window(ns_window: *mut c_void, always_on_top: bool) {
        if ns_window.is_null() {
            return;
        }
        let addr = ns_window as usize;
        dispatch2::run_on_main(move |_| {
            let window = &*(addr as *const NSWindow);
            let behavior = window.collectionBehavior()
                | NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle;
            window.setCollectionBehavior(behavior);
            window.setHidesOnDeactivate(false);
            window.setLevel(if always_on_top {
                NSStatusWindowLevel
            } else {
                0
            });
        });
    }

    pub unsafe fn show_overlay_window(ns_window: *mut c_void) {
        if ns_window.is_null() {
            return;
        }
        let addr = ns_window as usize;
        dispatch2::run_on_main(move |_| {
            let window = &*(addr as *const NSWindow);
            // Order front without making key so Chrome keeps keyboard focus.
            window.orderFrontRegardless();
        });
    }

    pub fn accessibility_trusted() -> bool {
        unsafe { AXIsProcessTrusted() != 0 }
    }

    pub fn prompt_accessibility() {
        if accessibility_trusted() {
            return;
        }
        let key = unsafe {
            core_foundation::string::CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt)
        };
        let options = core_foundation::dictionary::CFDictionary::from_CFType_pairs(&[(
            key,
            core_foundation::boolean::CFBoolean::true_value(),
        )]);
        unsafe {
            AXIsProcessTrustedWithOptions(options.as_concrete_TypeRef());
        }
    }

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> u8;
        fn AXIsProcessTrustedWithOptions(
            options: core_foundation::dictionary::CFDictionaryRef,
        ) -> u8;
        static kAXTrustedCheckOptionPrompt: core_foundation::string::CFStringRef;
    }

    fn frontmost_pid() -> Option<i32> {
        let workspace = NSWorkspace::sharedWorkspace();
        workspace
            .frontmostApplication()
            .map(|app| app.processIdentifier())
    }
}

#[cfg(test)]
mod tests {
    use super::should_restore_frontmost;

    #[test]
    fn stop_from_vani_does_not_switch_apps() {
        assert!(!should_restore_frontmost(true, Some(42), 7));
        assert!(!should_restore_frontmost(false, Some(7), 7));
        assert!(!should_restore_frontmost(false, None, 7));
        assert!(should_restore_frontmost(false, Some(42), 7));
    }
}
