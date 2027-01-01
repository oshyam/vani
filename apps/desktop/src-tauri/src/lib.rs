use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder,
};
use tauri_plugin_autostart::MacosLauncher;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};
use vani_core::{default_paths, AppCore, CoreError, CoreEvent};
use vani_storage::Settings;

struct AppState {
    core: Arc<AppCore>,
    busy: AtomicBool,
}

fn emit_core(app: &AppHandle, event: CoreEvent) {
    let _ = app.emit("core-event", event);
}

#[tauri::command]
fn open_main(app: AppHandle) -> Result<(), String> {
    let main = app
        .get_webview_window("main")
        .ok_or("Main window unavailable")?;
    main.show()
        .and_then(|_| main.unminimize())
        .and_then(|_| main.set_focus())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn resize_notch(app: AppHandle, expanded: bool) -> Result<(), String> {
    let settings = app
        .state::<AppState>()
        .core
        .settings()
        .map_err(|e| e.to_string())?;
    position_notch(&app, &settings, expanded)
}

fn position_notch(app: &AppHandle, settings: &Settings, expanded: bool) -> Result<(), String> {
    let window = app.get_webview_window("notch").ok_or("Notch unavailable")?;
    let monitor = app
        .cursor_position()
        .ok()
        .and_then(|p| app.monitor_from_point(p.x, p.y).ok().flatten())
        .or_else(|| window.current_monitor().ok().flatten())
        .ok_or("No display available")?;
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let width = match settings.notch.size {
        vani_storage::NotchSize::Compact => 260.0,
        vani_storage::NotchSize::Normal => 340.0,
        vani_storage::NotchSize::Expanded => 420.0,
    };
    let size = tauri::LogicalSize::new(
        if expanded { 440.0 } else { width },
        if expanded { 132.0 } else { 60.0 },
    )
    .to_physical::<u32>(scale);
    let room = area.size.width.saturating_sub(size.width) as i32;
    let inset = (12.0 * scale).round() as i32;
    let x = area.position.x
        + match settings.notch.position {
            vani_storage::NotchPosition::TopLeft => inset,
            vani_storage::NotchPosition::TopRight => room - inset,
            vani_storage::NotchPosition::TopCenter => room / 2,
        };
    let pos = tauri::PhysicalPosition::new(x, area.position.y + inset);
    window
        .set_size(size)
        .and_then(|_| window.set_position(pos))
        .and_then(|_| window.set_visible_on_all_workspaces(true))
        .and_then(|_| window.set_always_on_top(settings.notch.always_on_top))
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "macos")]
    if let Ok(ns_window) = window.ns_window() {
        // Safety: Tauri guarantees the NSWindow pointer is valid for this window.
        unsafe {
            vani_platform::configure_overlay_window(ns_window, settings.notch.always_on_top);
        }
    }
    Ok(())
}

fn show_notch(app: &AppHandle, settings: &Settings) {
    if !settings.notch.enabled {
        return;
    }
    if let Err(err) = position_notch(app, settings, false) {
        eprintln!("Could not position notch: {err}");
    }
    if let Some(window) = app.get_webview_window("notch") {
        #[cfg(target_os = "macos")]
        if let Ok(ns_window) = window.ns_window() {
            // Safety: Tauri guarantees the NSWindow pointer is valid for this window.
            unsafe {
                vani_platform::show_overlay_window(ns_window);
            }
            return;
        }
        if let Err(err) = window.show() {
            eprintln!("Could not show notch: {err}");
        }
    }
}

fn register_shortcut(app: &AppHandle, shortcut: &str) -> Result<(), String> {
    let parsed: Shortcut = shortcut
        .parse()
        .map_err(|e| format!("invalid shortcut: {e}"))?;
    if app.global_shortcut().is_registered(parsed) {
        return Ok(());
    }
    app.global_shortcut()
        .register(parsed)
        .map_err(|e| format!("could not register shortcut: {e}"))
}

fn start_session(app: AppHandle) {
    let state = app.state::<AppState>();
    // Keep the session exclusive until final recognition and insertion finish.
    if state.busy.swap(true, Ordering::SeqCst) {
        return;
    }
    vani_platform::remember_frontmost();
    let settings = match state
        .core
        .settings()
        .and_then(|s| state.core.start_recording_flag().map(|_| s))
    {
        Ok(settings) => settings,
        Err(err) => {
            state.busy.store(false, Ordering::SeqCst);
            emit_core(
                &app,
                CoreEvent::EngineError {
                    message: err.to_string(),
                },
            );
            return;
        }
    };
    emit_core(
        &app,
        CoreEvent::SessionStarting {
            notch: settings.notch.clone(),
        },
    );
    show_notch(&app, &settings);
    let core = state.core.clone();
    std::thread::spawn(move || {
        let result = core.run_dictation(|event| emit_core(&app, event));
        core.stop_dictation();
        match result {
            Ok(done) => {
                let _ = app.emit("dictation-finished", done);
            }
            Err(CoreError::Cancelled) => emit_core(&app, CoreEvent::DictationCancelled),
            Err(err) => {
                emit_core(
                    &app,
                    CoreEvent::EngineError {
                        message: err.to_string(),
                    },
                );
            }
        }
        app.state::<AppState>().busy.store(false, Ordering::SeqCst);
    });
}

#[tauri::command]
fn get_settings(state: tauri::State<AppState>) -> Result<Settings, String> {
    state.core.settings().map_err(|e| e.to_string())
}

#[tauri::command]
fn update_settings(
    app: AppHandle,
    state: tauri::State<AppState>,
    settings: Settings,
) -> Result<Settings, String> {
    if settings.shortcut.trim().is_empty() {
        return Err("shortcut cannot be empty".into());
    }
    if settings.language.trim().is_empty() {
        return Err("language cannot be empty".into());
    }
    if !(0.5..=1.0).contains(&settings.notch.opacity)
        || settings.notch.corner_radius > 30
        || settings.notch.auto_hide_ms > 30000
    {
        return Err("Invalid notch appearance or delay".into());
    }
    let old = state.core.settings().map_err(|e| e.to_string())?;
    register_shortcut(&app, &settings.shortcut)?;
    let changed = old.shortcut.parse::<Shortcut>().ok() != settings.shortcut.parse().ok();
    let saved = state.core.save_settings(settings.clone()).map_err(|err| {
        if changed {
            let _ = app.global_shortcut().unregister(settings.shortcut.as_str());
        }
        err.to_string()
    })?;
    if changed && app.global_shortcut().is_registered(old.shortcut.as_str()) {
        app.global_shortcut()
            .unregister(old.shortcut.as_str())
            .map_err(|e| e.to_string())?;
    }
    if !saved.notch.enabled {
        if let Some(window) = app.get_webview_window("notch") {
            window.hide().map_err(|e| e.to_string())?;
        }
    }
    if saved.launch_at_login {
        let _ = app.autolaunch().enable();
    } else {
        let _ = app.autolaunch().disable();
    }
    Ok(saved)
}

#[tauri::command]
fn get_engine_status(state: tauri::State<AppState>) -> Result<vani_core::EngineStatus, String> {
    state.core.engine_status().map_err(|e| e.to_string())
}

#[tauri::command]
fn list_input_devices() -> Result<Vec<vani_audio::InputDevice>, String> {
    vani_audio::list_input_devices().map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_models(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<vani_asr_model::CatalogItem>, String> {
    let catalog = state.core.catalog().await.map_err(|e| e.to_string())?;
    Ok(catalog
        .into_iter()
        .map(|m| vani_asr_model::CatalogItem {
            code: m.code,
            file_name: m.file_name,
            version: m.version,
        })
        .collect())
}

mod vani_asr_model {
    use serde::Serialize;
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    pub struct CatalogItem {
        pub code: String,
        pub file_name: String,
        pub version: u32,
    }
}

#[tauri::command]
fn list_installed_models(state: tauri::State<AppState>) -> Result<Vec<String>, String> {
    state.core.installed_models().map_err(|e| e.to_string())
}

#[tauri::command]
async fn download_model(
    app: AppHandle,
    state: tauri::State<'_, AppState>,
    language: String,
) -> Result<(), String> {
    if language.trim().is_empty() || language.len() > 32 {
        return Err("invalid language".into());
    }
    let core = state.core.clone();
    core.download_language(&language.trim().to_lowercase(), |event| {
        emit_core(&app, event)
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn activate_model(state: tauri::State<AppState>, language: String) -> Result<(), String> {
    if language.trim().is_empty() {
        return Err("invalid language".into());
    }
    state
        .core
        .activate_language(&language)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_model(state: tauri::State<AppState>, file_name: String) -> Result<(), String> {
    state
        .core
        .remove_model(&file_name)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn start_dictation(app: AppHandle) -> Result<(), String> {
    start_session(app);
    Ok(())
}

#[tauri::command]
fn stop_dictation(app: AppHandle, state: tauri::State<AppState>) -> Result<(), String> {
    let keep = app
        .get_webview_window("main")
        .and_then(|window| window.is_focused().ok())
        .unwrap_or(false);
    vani_platform::keep_current_focus(keep);
    state.core.stop_dictation();
    Ok(())
}

#[tauri::command]
fn cancel_dictation(state: tauri::State<AppState>) -> Result<(), String> {
    state.core.cancel_dictation();
    Ok(())
}

#[tauri::command]
fn get_transcript_history(
    state: tauri::State<AppState>,
    query: Option<String>,
) -> Result<Vec<vani_storage::Transcript>, String> {
    state
        .core
        .history(query.as_deref())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_transcript(state: tauri::State<AppState>, id: i64, text: String) -> Result<(), String> {
    state
        .core
        .update_transcript(id, &text)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_transcript(state: tauri::State<AppState>, id: i64) -> Result<(), String> {
    state.core.delete_transcript(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_all_transcripts(state: tauri::State<AppState>) -> Result<(), String> {
    state
        .core
        .delete_all_transcripts()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn copy_text(text: String) -> Result<(), String> {
    let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    clipboard.set_text(text).map_err(|e| e.to_string())
}

#[tauri::command]
fn request_microphone() -> Result<(), String> {
    // Opening the input stream is what makes macOS show the microphone prompt.
    vani_audio::Capture::start(None)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn request_accessibility() -> bool {
    if vani_platform::accessibility_trusted() {
        return true;
    }
    vani_platform::prompt_accessibility();
    vani_platform::accessibility_trusted()
}

#[tauri::command]
fn permission_hints() -> serde_json::Value {
    serde_json::json!({
        "microphone": vani_platform::microphone_hint(),
        "accessibility": vani_platform::accessibility_hint(),
    })
}

use tauri_plugin_autostart::ManagerExt;

pub fn run() {
    let (db, models) = default_paths().expect("app data directory");
    let core = Arc::new(AppCore::open(db, models).expect("open vani core"));

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    let state = app.state::<AppState>();
                    let mode = state
                        .core
                        .settings()
                        .map(|s| s.activation_mode)
                        .unwrap_or(vani_storage::ActivationMode::Toggle);
                    match (mode, event.state()) {
                        (
                            vani_storage::ActivationMode::Toggle
                            | vani_storage::ActivationMode::Auto,
                            ShortcutState::Pressed,
                        ) => {
                            if state.core.is_recording() {
                                state.core.stop_dictation();
                            } else {
                                start_session(app.clone());
                            }
                        }
                        (vani_storage::ActivationMode::PushToTalk, ShortcutState::Pressed) => {
                            if !state.core.is_recording() {
                                start_session(app.clone());
                            }
                        }
                        (vani_storage::ActivationMode::PushToTalk, ShortcutState::Released) => {
                            state.core.stop_dictation();
                        }
                        _ => {}
                    }
                })
                .build(),
        )
        .manage(AppState {
            core: core.clone(),
            busy: AtomicBool::new(false),
        })
        .on_window_event(|window, event| {
            if window.label() == "main" {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    if window.hide().is_ok() {
                        api.prevent_close();
                    }
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            open_main,
            resize_notch,
            get_settings,
            update_settings,
            get_engine_status,
            list_input_devices,
            list_models,
            list_installed_models,
            download_model,
            activate_model,
            remove_model,
            start_dictation,
            stop_dictation,
            cancel_dictation,
            get_transcript_history,
            update_transcript,
            delete_transcript,
            delete_all_transcripts,
            copy_text,
            request_microphone,
            request_accessibility,
            permission_hints
        ])
        .setup(move |app| {
            let settings = core.settings().unwrap_or_default();
            if let Err(err) = register_shortcut(app.handle(), &settings.shortcut) {
                eprintln!("Could not register shortcut: {err}");
            }

            let notch =
                WebviewWindowBuilder::new(app, "notch", WebviewUrl::App("notch.html".into()))
                    .title("vani notch")
                    .decorations(false)
                    .transparent(true)
                    .shadow(false)
                    .focusable(false)
                    .accept_first_mouse(true)
                    .always_on_top(true)
                    .visible_on_all_workspaces(true)
                    .skip_taskbar(true)
                    .resizable(false)
                    .visible(false)
                    .focused(false)
                    .inner_size(340.0, 60.0)
                    .build()?;
            let _ = notch.set_ignore_cursor_events(false);
            #[cfg(target_os = "macos")]
            if let Ok(ns_window) = notch.ns_window() {
                // Safety: Tauri guarantees the NSWindow pointer is valid for this window.
                unsafe {
                    vani_platform::configure_overlay_window(
                        ns_window,
                        settings.notch.always_on_top,
                    );
                }
            }

            let show = MenuItem::with_id(app, "show", "Open vani", true, None::<&str>)?;
            let dictate = MenuItem::with_id(app, "dictate", "Start dictation", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &dictate, &quit])?;
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => {
                        if let Err(err) = open_main(app.clone()) {
                            eprintln!("{err}");
                        }
                    }
                    "dictate" => start_session(app.clone()),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;

            if settings.model_ready_or_false(&core) {
                let _ = core.activate_language(&settings.language);
            }
            if !vani_platform::accessibility_trusted() && should_prompt_accessibility_once() {
                vani_platform::prompt_accessibility();
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running vani");
}

fn should_prompt_accessibility_once() -> bool {
    let Ok(dir) = vani_platform::app_data_dir() else {
        return false;
    };
    should_prompt_with_marker(&dir.join(".accessibility_prompted"))
}

fn should_prompt_with_marker(marker: &std::path::Path) -> bool {
    if marker.exists() {
        return false;
    }
    if let Some(parent) = marker.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    std::fs::write(marker, b"1").is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accessibility_prompt_runs_only_once_per_marker() {
        let dir = std::env::temp_dir().join(format!("vani-ax-marker-{}", std::process::id()));
        let marker = dir.join(".accessibility_prompted");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(should_prompt_with_marker(&marker));
        assert!(!should_prompt_with_marker(&marker));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

trait ModelReady {
    fn model_ready_or_false(&self, core: &AppCore) -> bool;
}

impl ModelReady for Settings {
    fn model_ready_or_false(&self, core: &AppCore) -> bool {
        core.engine_status().map(|s| s.model_ready).unwrap_or(false)
    }
}
