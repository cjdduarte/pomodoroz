#[cfg(target_os = "linux")]
use crate::constants::WINDOW_RESTORED_EVENT;
use crate::constants::{MAIN_TRAY_ID, TRAY_MENU_QUIT_ID, TRAY_MENU_RESTORE_ID};
use rodio::{DeviceSinkBuilder, play};
use serde::Serialize;
use std::{fs, io::Cursor, path::Path, sync::Mutex, time::Duration};
use tauri::{
    AppHandle, Emitter, LogicalSize, Manager, Runtime, State, Theme, Window,
    image::Image,
    menu::{MenuBuilder, MenuItemBuilder},
    utils::{config::BundleType, platform::bundle_type},
};
use tauri_plugin_dialog::DialogExt;

const WINDOW_WIDTH: f64 = 340.0;
const WINDOW_FRAME_HEIGHT_WINDOWS: f64 = 470.0;
const WINDOW_FRAME_HEIGHT_NATIVE_TITLEBAR: f64 = 456.0;
const WINDOW_FRAME_HEIGHT_FRAMELESS: f64 = 490.0;
const WINDOW_COMPACT_BASE_HEIGHT: f64 = 100.0;
const WINDOW_COMPACT_TITLEBAR_COMPENSATION: f64 = 40.0;
const WINDOW_COMPACT_GRID_HEIGHT: f64 = 320.0;
const WINDOW_COMPACT_ACTIONS_HEIGHT: f64 = 160.0;
const WINDOW_COMPACT_FOCUS_EXTENSION_HEIGHT: f64 = 76.0;
const MAX_IMPORT_FILE_BYTES: u64 = 5 * 1024 * 1024;
const MAX_NATIVE_BINARY_PAYLOAD_BYTES: usize = 5 * 1024 * 1024;
const MAX_NOTIFICATION_SOUND_DELAY_MS: u64 = 60_000;
const MAX_TRAY_LABEL_BYTES: usize = 512;
const MAX_TRAY_TOOLTIP_BYTES: usize = 512;

const EVENT_FULLSCREEN_BREAK_ENTERED: &str = "FULLSCREEN_BREAK_ENTERED";
const EVENT_FULLSCREEN_BREAK_EXITED: &str = "FULLSCREEN_BREAK_EXITED";
const EVENT_TASKS_EXPORT_RESULT: &str = "TASKS_EXPORT_RESULT";
const EVENT_TASKS_IMPORT_RESULT: &str = "TASKS_IMPORT_RESULT";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TasksExportResult {
    ok: bool,
    canceled: bool,
    file_path: Option<String>,
    error: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TasksImportResult {
    ok: bool,
    canceled: bool,
    file_path: Option<String>,
    content: Option<String>,
    error: Option<String>,
}

#[derive(Clone, Copy)]
pub struct TrayBehaviorSettings {
    pub close_to_tray: bool,
}

pub struct TrayBehaviorState {
    settings: Mutex<TrayBehaviorSettings>,
}

impl Default for TrayBehaviorState {
    fn default() -> Self {
        Self {
            settings: Mutex::new(TrayBehaviorSettings {
                close_to_tray: true,
            }),
        }
    }
}

impl TrayBehaviorState {
    pub fn set(&self, next_settings: TrayBehaviorSettings) -> Result<(), String> {
        let mut settings = self.settings.lock().map_err(map_error)?;
        *settings = next_settings;
        Ok(())
    }

    pub fn close_to_tray(&self) -> bool {
        self.settings
            .lock()
            .map(|settings| settings.close_to_tray)
            .unwrap_or(false)
    }
}

fn map_error(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn validate_json_extension(path: &Path) -> Result<(), String> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_ascii_lowercase());
    if extension.as_deref() != Some("json") {
        return Err("Only .json files are allowed.".to_string());
    }

    Ok(())
}

fn reject_final_symlink_path(path: &Path) -> Result<(), String> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() => {
            Err("Selected path must not be a symlink.".to_string())
        }
        Ok(_) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(map_error(error)),
    }
}

fn validate_json_path(path: &Path) -> Result<(), String> {
    validate_json_extension(path)?;
    reject_final_symlink_path(path)?;

    if let Ok(canonical_path) = path.canonicalize() {
        validate_json_extension(&canonical_path)?;
    }

    Ok(())
}

fn validate_existing_json_file(path: &Path) -> Result<fs::Metadata, String> {
    validate_json_path(path)?;

    let metadata = fs::metadata(path).map_err(map_error)?;
    if !metadata.is_file() {
        return Err("Selected path is not a file.".to_string());
    }

    Ok(metadata)
}

fn validate_writable_json_file(path: &Path) -> Result<(), String> {
    validate_json_path(path)?;

    if let Ok(metadata) = fs::metadata(path)
        && !metadata.is_file()
    {
        return Err("Selected path is not a file.".to_string());
    }

    Ok(())
}

fn task_export_file_name(suggested_file_name: &str) -> String {
    Path::new(suggested_file_name)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .filter(|name| validate_json_extension(Path::new(name)).is_ok())
        .unwrap_or("pomodoroz-tasks-export.json")
        .to_string()
}

fn read_task_import_file(path: &Path) -> Result<String, String> {
    let metadata = validate_existing_json_file(path)?;
    if metadata.len() > MAX_IMPORT_FILE_BYTES {
        return Err("Selected file is too large.".to_string());
    }

    fs::read_to_string(path).map_err(map_error)
}

fn write_task_export_file(path: &Path, content: &str) -> Result<(), String> {
    validate_writable_json_file(path)?;
    if content.len() as u64 > MAX_IMPORT_FILE_BYTES {
        return Err("Provided content is too large.".to_string());
    }

    fs::write(path, content).map_err(map_error)
}

fn emit_tasks_export_result<R: Runtime>(app: &AppHandle<R>, result: TasksExportResult) {
    if let Err(error) = app.emit(EVENT_TASKS_EXPORT_RESULT, result) {
        log::warn!("[TAURI Task Transfer] Falha ao emitir resultado de exportacao: {error}");
    }
}

fn emit_tasks_import_result<R: Runtime>(app: &AppHandle<R>, result: TasksImportResult) {
    if let Err(error) = app.emit(EVENT_TASKS_IMPORT_RESULT, result) {
        log::warn!("[TAURI Task Transfer] Falha ao emitir resultado de importacao: {error}");
    }
}

fn validate_binary_payload_len(len: usize, field_name: &str) -> Result<(), String> {
    if len > MAX_NATIVE_BINARY_PAYLOAD_BYTES {
        return Err(format!("{field_name} payload is too large."));
    }

    Ok(())
}

fn validate_text_payload_len(value: &str, max_len: usize, field_name: &str) -> Result<(), String> {
    if value.len() > max_len {
        return Err(format!("{field_name} is too long."));
    }

    Ok(())
}

fn is_native_titlebar(window: &Window) -> Result<bool, String> {
    window.is_decorated().map_err(map_error)
}

fn get_frame_height(window: &Window) -> Result<f64, String> {
    if cfg!(target_os = "windows") {
        return Ok(WINDOW_FRAME_HEIGHT_WINDOWS);
    }

    if is_native_titlebar(window)? {
        Ok(WINDOW_FRAME_HEIGHT_NATIVE_TITLEBAR)
    } else {
        Ok(WINDOW_FRAME_HEIGHT_FRAMELESS)
    }
}

fn get_compact_height(window: &Window) -> Result<f64, String> {
    if is_native_titlebar(window)? {
        Ok(WINDOW_COMPACT_BASE_HEIGHT)
    } else {
        Ok(WINDOW_COMPACT_BASE_HEIGHT + WINDOW_COMPACT_TITLEBAR_COMPENSATION)
    }
}

fn set_window_min_size(window: &Window, compact_mode: bool) -> Result<(), String> {
    let height = if compact_mode {
        get_compact_height(window)?
    } else {
        get_frame_height(window)?
    };

    window
        .set_min_size(Some(LogicalSize::new(WINDOW_WIDTH, height)))
        .map_err(map_error)
}

fn has_tray(window: &Window) -> bool {
    window.app_handle().tray_by_id(MAIN_TRAY_ID).is_some()
}

#[cfg(target_os = "linux")]
fn prepare_window_for_focus_restore(window: &Window) {
    let is_visible = window.is_visible().unwrap_or(false);
    let is_focused = window.is_focused().unwrap_or(false);

    if is_visible && !is_focused {
        let _ = window.hide();
    }
}

#[cfg(not(target_os = "linux"))]
fn prepare_window_for_focus_restore(_window: &Window) {}

#[cfg(target_os = "linux")]
fn refresh_linux_window_surface(window: &Window) {
    let was_resizable = window.is_resizable().unwrap_or(true);
    let _ = window.set_resizable(!was_resizable);
    let _ = window.set_resizable(was_resizable);
    let _ = window.set_focus();
    let _ = window.emit(WINDOW_RESTORED_EVENT, ());
}

#[cfg(not(target_os = "linux"))]
fn refresh_linux_window_surface(_window: &Window) {}

fn restore_window_to_foreground(window: &Window) -> Result<(), String> {
    prepare_window_for_focus_restore(window);
    window.unminimize().map_err(map_error)?;
    window.show().map_err(map_error)?;
    window.set_focus().map_err(map_error)?;

    // Workaround Linux/webkit2gtk:
    // restaurar de minimizado/oculto pode deixar a superficie sem foco real.
    // O mesmo refresh usado no tray força renegociação antes do fullscreen.
    refresh_linux_window_surface(window);

    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_always_on_top(window: Window, always_on_top: bool) -> Result<(), String> {
    window.set_always_on_top(always_on_top).map_err(map_error)
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_fullscreen_break(
    window: Window,
    should_fullscreen: bool,
    always_on_top: bool,
) -> Result<(), String> {
    let effective_always_on_top = should_fullscreen || always_on_top;
    window
        .set_always_on_top(effective_always_on_top)
        .map_err(map_error)?;

    if should_fullscreen {
        restore_window_to_foreground(&window)?;
    }

    window
        .set_fullscreen(should_fullscreen)
        .map_err(map_error)?;

    if should_fullscreen {
        let _ = window.set_focus();
    }

    window
        .emit(
            if should_fullscreen {
                EVENT_FULLSCREEN_BREAK_ENTERED
            } else {
                EVENT_FULLSCREEN_BREAK_EXITED
            },
            (),
        )
        .map_err(map_error)
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_compact_mode(window: Window, compact_mode: bool) -> Result<(), String> {
    let height = if compact_mode {
        get_compact_height(&window)?
    } else {
        get_frame_height(&window)?
    };

    set_window_min_size(&window, compact_mode)?;

    window
        .set_size(LogicalSize::new(WINDOW_WIDTH, height))
        .map_err(map_error)
}

#[tauri::command]
pub fn compact_expand(window: Window) -> Result<(), String> {
    let compact_height = get_compact_height(&window)?;
    window
        .set_size(LogicalSize::new(
            WINDOW_WIDTH,
            compact_height + WINDOW_COMPACT_GRID_HEIGHT,
        ))
        .map_err(map_error)
}

#[tauri::command(rename_all = "camelCase")]
pub fn compact_expand_to_height(window: Window, height: f64) -> Result<(), String> {
    let compact_height = get_compact_height(&window)?;
    let min_height = compact_height + WINDOW_COMPACT_GRID_HEIGHT;
    let height = if height.is_finite() {
        height.max(min_height)
    } else {
        min_height
    };

    window
        .set_size(LogicalSize::new(WINDOW_WIDTH, height))
        .map_err(map_error)
}

#[tauri::command]
pub fn compact_expand_actions(window: Window) -> Result<(), String> {
    let compact_height = get_compact_height(&window)?;
    window
        .set_size(LogicalSize::new(
            WINDOW_WIDTH,
            compact_height + WINDOW_COMPACT_ACTIONS_HEIGHT,
        ))
        .map_err(map_error)
}

#[tauri::command]
pub fn compact_expand_focus_extension(window: Window) -> Result<(), String> {
    let compact_height = get_compact_height(&window)?;
    window
        .set_size(LogicalSize::new(
            WINDOW_WIDTH,
            compact_height + WINDOW_COMPACT_FOCUS_EXTENSION_HEIGHT,
        ))
        .map_err(map_error)
}

#[tauri::command]
pub fn compact_collapse(window: Window) -> Result<(), String> {
    let compact_height = get_compact_height(&window)?;
    window
        .set_size(LogicalSize::new(WINDOW_WIDTH, compact_height))
        .map_err(map_error)
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_ui_theme(window: Window, is_dark_mode: bool) -> Result<(), String> {
    let theme = if is_dark_mode {
        Some(Theme::Dark)
    } else {
        Some(Theme::Light)
    };

    window.set_theme(theme).map_err(map_error)
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_native_titlebar(
    window: Window,
    use_native_titlebar: bool,
    compact_mode: bool,
) -> Result<(), String> {
    window
        .set_decorations(use_native_titlebar)
        .map_err(map_error)?;

    // Workaround Linux/webkit2gtk:
    // alternar `set_decorations` pode deixar a superfície sem input grab
    // em alguns ciclos on/off/on do título nativo. O toggle de resizable
    // força renegociação da superfície e recupera clique nos controles.
    #[cfg(target_os = "linux")]
    {
        let was_resizable = window.is_resizable().map_err(map_error)?;
        window.set_resizable(!was_resizable).map_err(map_error)?;
        window.set_resizable(was_resizable).map_err(map_error)?;
        window.set_focus().map_err(map_error)?;
    }

    set_window_min_size(&window, compact_mode)?;

    Ok(())
}

#[tauri::command]
pub fn show_window(window: Window) -> Result<(), String> {
    restore_window_to_foreground(&window)
}

#[tauri::command]
pub fn start_window_drag(window: Window) -> Result<(), String> {
    window.start_dragging().map_err(map_error)
}

#[tauri::command(rename_all = "camelCase")]
pub fn minimize_window(window: Window, minimize_to_tray: bool) -> Result<(), String> {
    if minimize_to_tray && has_tray(&window) {
        window.hide().map_err(map_error)
    } else {
        window.minimize().map_err(map_error)
    }
}

#[tauri::command]
pub fn close_window(window: Window) -> Result<(), String> {
    // Sempre delega para o fluxo nativo de close. O handler
    // `on_window_event` (lib.rs) intercepta `CloseRequested` e decide
    // entre `hide()` (bandeja) ou fechamento real com base no
    // `TrayBehaviorState`.
    // Um único caminho evita corridas de double-hide e reduz bugs de
    // input grab do webkit2gtk no Linux após restore.
    window.close().map_err(map_error)
}

#[tauri::command]
pub fn restart_app<R: Runtime>(app: AppHandle<R>) {
    app.restart();
}

fn is_published_updater_bundle(bundle: Option<BundleType>) -> bool {
    matches!(bundle, Some(BundleType::AppImage | BundleType::Nsis))
}

#[tauri::command]
pub fn is_updater_channel_supported() -> bool {
    is_published_updater_bundle(bundle_type())
}

#[tauri::command(rename_all = "camelCase")]
pub fn export_tasks_json(
    window: Window,
    content: String,
    suggested_file_name: String,
) -> Result<(), String> {
    let app = window.app_handle().clone();
    if content.len() as u64 > MAX_IMPORT_FILE_BYTES {
        emit_tasks_export_result(
            &app,
            TasksExportResult {
                ok: false,
                canceled: false,
                file_path: None,
                error: Some("Provided content is too large.".to_string()),
            },
        );
        return Ok(());
    }

    let file_name = task_export_file_name(&suggested_file_name);
    app.dialog()
        .file()
        .set_parent(&window)
        .add_filter("JSON", &["json"])
        .set_file_name(file_name)
        .save_file(move |selected_file| {
            let result = match selected_file {
                None => TasksExportResult {
                    ok: false,
                    canceled: true,
                    file_path: None,
                    error: None,
                },
                Some(file_path) => match file_path.into_path().map_err(map_error) {
                    Err(error) => TasksExportResult {
                        ok: false,
                        canceled: false,
                        file_path: None,
                        error: Some(error),
                    },
                    Ok(path) => match write_task_export_file(&path, &content) {
                        Ok(()) => TasksExportResult {
                            ok: true,
                            canceled: false,
                            file_path: Some(path.to_string_lossy().into_owned()),
                            error: None,
                        },
                        Err(error) => TasksExportResult {
                            ok: false,
                            canceled: false,
                            file_path: None,
                            error: Some(error),
                        },
                    },
                },
            };

            emit_tasks_export_result(&app, result);
        });

    Ok(())
}

#[tauri::command]
pub fn import_tasks_json(window: Window) -> Result<(), String> {
    let app = window.app_handle().clone();
    app.dialog()
        .file()
        .set_parent(&window)
        .add_filter("JSON", &["json"])
        .pick_file(move |selected_file| {
            let result = match selected_file {
                None => TasksImportResult {
                    ok: false,
                    canceled: true,
                    file_path: None,
                    content: None,
                    error: None,
                },
                Some(file_path) => match file_path.into_path().map_err(map_error) {
                    Err(error) => TasksImportResult {
                        ok: false,
                        canceled: false,
                        file_path: None,
                        content: None,
                        error: Some(error),
                    },
                    Ok(path) => match read_task_import_file(&path) {
                        Ok(content) => TasksImportResult {
                            ok: true,
                            canceled: false,
                            file_path: Some(path.to_string_lossy().into_owned()),
                            content: Some(content),
                            error: None,
                        },
                        Err(error) => TasksImportResult {
                            ok: false,
                            canceled: false,
                            file_path: None,
                            content: None,
                            error: Some(error),
                        },
                    },
                },
            };

            emit_tasks_import_result(&app, result);
        });

    Ok(())
}

#[tauri::command]
pub fn show_desktop_notification<R: Runtime>(
    app: AppHandle<R>,
    title: String,
    body: Option<String>,
    icon: Option<String>,
) -> Result<(), String> {
    // No Linux o plugin nao define appname e o servidor mostra o nome do executavel.
    #[cfg(target_os = "linux")]
    {
        let app_name = app.package_info().name.clone();
        std::thread::spawn(move || {
            let mut notification = notify_rust::Notification::new();
            notification.appname(&app_name).summary(&title);
            if let Some(body) = body {
                notification.body(&body);
            }
            match icon {
                Some(icon) => notification.icon(&icon),
                None => notification.auto_icon(),
            };
            if let Err(error) = notification.show() {
                log::warn!("[TAURI Notification] Falha ao enviar notificacao: {error}");
            }
        });
        Ok(())
    }

    #[cfg(not(target_os = "linux"))]
    {
        use tauri_plugin_notification::NotificationExt;

        let mut builder = app.notification().builder().title(title);
        if let Some(body) = body {
            builder = builder.body(body);
        }
        if let Some(icon) = icon {
            builder = builder.icon(icon);
        }
        builder.show().map_err(map_error)
    }
}

#[tauri::command(rename_all = "camelCase")]
pub fn play_notification_sound(wav_bytes: Vec<u8>, delay_ms: Option<u64>) -> Result<(), String> {
    if wav_bytes.is_empty() {
        return Err("Notification sound payload is empty.".to_string());
    }
    validate_binary_payload_len(wav_bytes.len(), "Notification sound")?;
    if delay_ms.unwrap_or(0) > MAX_NOTIFICATION_SOUND_DELAY_MS {
        return Err("Notification sound delay is too long.".to_string());
    }

    std::thread::spawn(move || {
        let playback_result = (|| -> Result<(), String> {
            if let Some(delay_ms) = delay_ms.filter(|delay| *delay > 0) {
                std::thread::sleep(Duration::from_millis(delay_ms));
            }

            let mut sink = DeviceSinkBuilder::open_default_sink().map_err(map_error)?;
            sink.log_on_drop(false);

            let player = play(sink.mixer(), Cursor::new(wav_bytes)).map_err(map_error)?;
            player.sleep_until_end();
            Ok(())
        })();

        if let Err(error) = playback_result {
            log::warn!("[TAURI Audio] Falha ao reproduzir som: {error}");
        }
    });

    Ok(())
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_tray_icon(window: Window, png_bytes: Vec<u8>) -> Result<(), String> {
    validate_binary_payload_len(png_bytes.len(), "Tray icon")?;

    let tray = window
        .app_handle()
        .tray_by_id(MAIN_TRAY_ID)
        .ok_or_else(|| "Tray icon is not available.".to_string())?;
    let tray_icon = Image::from_bytes(&png_bytes).map_err(map_error)?;

    tray.set_icon(Some(tray_icon)).map_err(map_error)
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_tray_behavior(
    state: State<'_, TrayBehaviorState>,
    // Mantido por compatibilidade com o payload compartilhado entre
    // runtimes; no Tauri o `minimizeToTray` continua decisão por chamada
    // em `minimize_window`.
    _minimize_to_tray: bool,
    close_to_tray: bool,
) -> Result<(), String> {
    state.set(TrayBehaviorSettings { close_to_tray })
}

#[tauri::command(rename_all = "camelCase")]
pub fn set_tray_copy(
    window: Window,
    restore_label: String,
    quit_label: String,
    tooltip: String,
) -> Result<(), String> {
    validate_text_payload_len(&restore_label, MAX_TRAY_LABEL_BYTES, "Tray restore label")?;
    validate_text_payload_len(&quit_label, MAX_TRAY_LABEL_BYTES, "Tray quit label")?;
    validate_text_payload_len(&tooltip, MAX_TRAY_TOOLTIP_BYTES, "Tray tooltip")?;

    let app_handle = window.app_handle();
    let tray = app_handle
        .tray_by_id(MAIN_TRAY_ID)
        .ok_or_else(|| "Tray icon is not available.".to_string())?;

    let restore_item = MenuItemBuilder::with_id(TRAY_MENU_RESTORE_ID, restore_label)
        .build(app_handle)
        .map_err(map_error)?;
    let quit_item = MenuItemBuilder::with_id(TRAY_MENU_QUIT_ID, quit_label)
        .build(app_handle)
        .map_err(map_error)?;
    let tray_menu = MenuBuilder::new(app_handle)
        .items(&[&restore_item, &quit_item])
        .build()
        .map_err(map_error)?;

    tray.set_menu(Some(tray_menu)).map_err(map_error)?;
    tray.set_tooltip(Some(tooltip)).map_err(map_error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn unique_test_path(name: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system time should be after unix epoch")
            .as_nanos();

        std::env::temp_dir().join(format!(
            "pomodoroz-window-bridge-{name}-{}-{timestamp}",
            std::process::id()
        ))
    }

    // A transferencia de tarefas so aceita arquivos .json selecionados pelo
    // dialogo nativo. Estes testes travam os guardrails do caminho final.
    #[test]
    fn validate_json_extension_accepts_json() {
        assert!(validate_json_extension(Path::new("backup.json")).is_ok());
    }

    #[test]
    fn validate_json_extension_is_case_insensitive() {
        assert!(validate_json_extension(Path::new("BACKUP.JSON")).is_ok());
        assert!(validate_json_extension(Path::new("backup.Json")).is_ok());
    }

    #[test]
    fn validate_json_extension_rejects_other_extensions() {
        assert!(validate_json_extension(Path::new("backup.txt")).is_err());
        assert!(validate_json_extension(Path::new("backup.json.exe")).is_err());
        assert!(validate_json_extension(Path::new("backup")).is_err());
        assert!(validate_json_extension(Path::new(".json")).is_err());
    }

    #[test]
    fn writable_json_file_accepts_new_json_path() {
        let path = unique_test_path("new-json").join("backup.json");
        fs::create_dir_all(path.parent().expect("test path should have parent"))
            .expect("test directory should be created");

        assert!(validate_writable_json_file(&path).is_ok());

        fs::remove_dir_all(path.parent().expect("test path should have parent"))
            .expect("test directory should be removed");
    }

    #[test]
    fn task_export_file_name_removes_path_components_and_invalid_extensions() {
        assert_eq!(task_export_file_name("../backup.json"), "backup.json");
        assert_eq!(
            task_export_file_name("../backup.txt"),
            "pomodoroz-tasks-export.json"
        );
    }

    #[test]
    fn task_transfer_helpers_only_read_and_write_valid_json_paths() {
        let dir = unique_test_path("task-transfer");
        fs::create_dir_all(&dir).expect("test directory should be created");
        let path = dir.join("backup.json");

        write_task_export_file(&path, "{\"version\":1}")
            .expect("valid JSON export should be written");
        assert_eq!(
            read_task_import_file(&path).expect("valid JSON export should be read"),
            "{\"version\":1}"
        );
        assert!(write_task_export_file(&dir.join("backup.txt"), "{}").is_err());

        fs::remove_dir_all(&dir).expect("test directory should be removed");
    }

    #[test]
    fn task_export_rejects_oversized_content_before_writing() {
        let dir = unique_test_path("oversized-export");
        fs::create_dir_all(&dir).expect("test directory should be created");
        let path = dir.join("backup.json");
        let content = "a".repeat(MAX_IMPORT_FILE_BYTES as usize + 1);

        assert!(write_task_export_file(&path, &content).is_err());
        assert!(!path.exists());

        fs::remove_dir_all(&dir).expect("test directory should be removed");
    }

    #[test]
    fn existing_json_file_rejects_directories() {
        let path = unique_test_path("directory-json").join("backup.json");
        fs::create_dir_all(&path).expect("test directory should be created");

        assert!(validate_existing_json_file(&path).is_err());

        fs::remove_dir_all(path.parent().expect("test path should have parent"))
            .expect("test directory should be removed");
    }

    #[cfg(unix)]
    #[test]
    fn json_file_validation_rejects_symlink_path() {
        use std::os::unix::fs::symlink;

        let dir = unique_test_path("symlink");
        fs::create_dir_all(&dir).expect("test directory should be created");
        let target = dir.join("target.txt");
        let link = dir.join("backup.json");
        fs::write(&target, "{}").expect("test target should be written");
        symlink(&target, &link).expect("test symlink should be created");

        assert!(validate_existing_json_file(&link).is_err());

        fs::remove_dir_all(&dir).expect("test directory should be removed");
    }

    #[cfg(unix)]
    #[test]
    fn writable_json_file_accepts_symlinked_parent_directory() {
        use std::os::unix::fs::symlink;

        let dir = unique_test_path("symlink-parent");
        let real_parent = dir.join("real-parent");
        let parent_link = dir.join("parent-link");
        fs::create_dir_all(&real_parent).expect("test directory should be created");
        symlink(&real_parent, &parent_link).expect("test parent symlink should be created");

        let path = parent_link.join("backup.json");

        assert!(validate_writable_json_file(&path).is_ok());

        fs::remove_dir_all(&dir).expect("test directory should be removed");
    }

    #[test]
    fn native_binary_payload_limit_rejects_oversized_payloads() {
        assert!(validate_binary_payload_len(MAX_NATIVE_BINARY_PAYLOAD_BYTES, "test").is_ok());
        assert!(validate_binary_payload_len(MAX_NATIVE_BINARY_PAYLOAD_BYTES + 1, "test").is_err());
    }

    #[test]
    fn native_text_payload_limit_rejects_oversized_payloads() {
        assert!(validate_text_payload_len("a", 1, "test").is_ok());
        assert!(validate_text_payload_len("aa", 1, "test").is_err());
    }

    // Limite de tamanho de import: mantem o guard explicito em 5 MiB.
    // Se alguem mexer na constante sem querer, este teste acende.
    #[test]
    fn import_size_limit_is_5_mib() {
        assert_eq!(MAX_IMPORT_FILE_BYTES, 5 * 1024 * 1024);
    }

    #[test]
    fn published_updater_bundle_policy_matches_release_channels() {
        assert!(is_published_updater_bundle(Some(BundleType::AppImage)));
        assert!(is_published_updater_bundle(Some(BundleType::Nsis)));

        for bundle in [
            Some(BundleType::Deb),
            Some(BundleType::Rpm),
            Some(BundleType::Msi),
            Some(BundleType::App),
            None,
        ] {
            assert!(!is_published_updater_bundle(bundle));
        }
    }

    // Modo compacto: sem titlebar nativo a altura-base soma a compensacao.
    // A logica vive em get_compact_height (que exige Window), entao
    // validamos a relacao numerica que ela usa. Os valores entram via array
    // (avaliados em runtime) para nao virar uma asbercao sobre constante.
    #[test]
    fn compact_height_compensates_without_native_titlebar() {
        let [base, compensation] = [
            WINDOW_COMPACT_BASE_HEIGHT,
            WINDOW_COMPACT_TITLEBAR_COMPENSATION,
        ];
        assert!(compensation > 0.0, "compensation must be positive");
        assert_eq!(base + compensation, 140.0);
    }

    #[test]
    fn window_dimension_constants_are_positive() {
        // Passar pelo array forca avaliacao em runtime; sem isso o clippy
        // trata cada assert como asbercao sobre constante (-D warnings).
        let dimensions = [
            WINDOW_WIDTH,
            WINDOW_FRAME_HEIGHT_WINDOWS,
            WINDOW_FRAME_HEIGHT_NATIVE_TITLEBAR,
            WINDOW_FRAME_HEIGHT_FRAMELESS,
            WINDOW_COMPACT_BASE_HEIGHT,
            WINDOW_COMPACT_GRID_HEIGHT,
            WINDOW_COMPACT_ACTIONS_HEIGHT,
            WINDOW_COMPACT_FOCUS_EXTENSION_HEIGHT,
        ];
        for value in dimensions {
            assert!(value > 0.0, "window dimension constant must be positive");
        }
    }
}
