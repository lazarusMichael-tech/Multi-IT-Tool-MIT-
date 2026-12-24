pub mod doctor;
pub mod installer;
pub mod scanner;
pub mod security;
pub mod shortcut;
pub mod uninstaller;

use std::collections::HashSet;

use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};

use crate::doctor::{run_env_doctor, EnvDoctorReport};

use crate::installer::{
    check_available_updates, install_tools_batch_with_updates, CancelInstallResult, InstallerState,
    NativeInstallBatchResult, UpdateCheckPayload,
};
use crate::scanner::{scan_installed_tools, SystemCheckPayload};
use crate::security::{
    is_allowed_external_url, is_trusted_webview_url, validate_install_tool_ids,
};
use crate::shortcut::{
    create_desktop_shortcut, get_desktop_shortcut_status, CreateDesktopShortcutResult,
    DesktopShortcutStatus,
};
use crate::uninstaller::uninstall_single_tool;

const INSTALL_PROGRESS_EVENT: &str = "mit:install-progress";

#[tauri::command]
async fn mit_scan_installed_tools(tool_ids: Option<Vec<String>>) -> SystemCheckPayload {
    let safe_ids = tool_ids.map(|ids| validate_install_tool_ids(&ids, 128));
    scan_installed_tools(safe_ids).await
}

#[tauri::command]
async fn mit_run_env_doctor() -> EnvDoctorReport {
    run_env_doctor().await
}

#[tauri::command]
async fn mit_check_available_updates(
    state: State<'_, InstallerState>,
    tool_ids: Option<Vec<String>>,
) -> Result<UpdateCheckPayload, String> {
    let safe_ids = tool_ids.map(|ids| validate_install_tool_ids(&ids, 128));
    Ok(check_available_updates(&state, safe_ids).await)
}

#[tauri::command]
async fn mit_install_tool(
    app: AppHandle,
    state: State<'_, InstallerState>,
    tool_id: String,
    update: Option<bool>,
) -> Result<NativeInstallBatchResult, String> {
    let safe_ids = validate_install_tool_ids(&[tool_id], 1);
    if safe_ids.is_empty() {
        return Ok(NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: Vec::new(),
            error: Some("รหัสโปรแกรมไม่ถูกต้อง".to_string()),
        });
    }

    let mut update_ids = HashSet::new();
    if update.unwrap_or(false) {
        update_ids.insert(safe_ids[0].clone());
    }

    let result = install_tools_batch_with_updates(&state, safe_ids, &update_ids, |event| {
        let _ = app.emit(INSTALL_PROGRESS_EVENT, event);
    })
    .await;

    Ok(result)
}

#[tauri::command]
async fn mit_install_batch(
    app: AppHandle,
    state: State<'_, InstallerState>,
    tool_ids: Vec<String>,
    update_tool_ids: Option<Vec<String>>,
) -> Result<NativeInstallBatchResult, String> {
    let safe_ids = validate_install_tool_ids(&tool_ids, 128);
    if safe_ids.is_empty() {
        return Ok(NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: Vec::new(),
            error: Some("ไม่พบรายการโปรแกรมที่ถูกต้องสำหรับติดตั้ง".to_string()),
        });
    }

    let update_ids: HashSet<String> = update_tool_ids
        .map(|ids| validate_install_tool_ids(&ids, 128).into_iter().collect())
        .unwrap_or_default();

    let result = install_tools_batch_with_updates(&state, safe_ids, &update_ids, |event| {
        let _ = app.emit(INSTALL_PROGRESS_EVENT, event);
    })
    .await;

    Ok(result)
}

#[tauri::command]
async fn mit_uninstall_tool(
    app: AppHandle,
    state: State<'_, InstallerState>,
    tool_id: String,
    deep_clean: Option<bool>,
) -> Result<NativeInstallBatchResult, String> {
    let safe_ids = validate_install_tool_ids(&[tool_id], 1);
    if safe_ids.is_empty() {
        return Ok(NativeInstallBatchResult {
            ok: false,
            cancelled: false,
            installed: Vec::new(),
            failed: Vec::new(),
            error: Some("รหัสโปรแกรมไม่ถูกต้อง".to_string()),
        });
    }

    let result = uninstall_single_tool(
        &state,
        safe_ids[0].clone(),
        deep_clean.unwrap_or(true),
        |event| {
            let _ = app.emit(INSTALL_PROGRESS_EVENT, event);
        },
    )
    .await;

    Ok(result)
}

#[tauri::command]
fn mit_cancel_install(state: State<'_, InstallerState>) -> CancelInstallResult {
    state.cancel()
}

#[tauri::command]
fn mit_get_desktop_shortcut_status() -> DesktopShortcutStatus {
    get_desktop_shortcut_status()
}

#[tauri::command]
fn mit_create_desktop_shortcut() -> CreateDesktopShortcutResult {
    create_desktop_shortcut()
}

#[tauri::command]
fn mit_open_external_url(url: String) -> Result<(), String> {
    if !is_allowed_external_url(&url) {
        return Err("อนุญาตให้เปิดเฉพาะลิงก์ภายนอกแบบ HTTPS ที่ปลอดภัยเท่านั้น".to_string());
    }
    open::that_detached(url.trim()).map_err(|err| format!("ไม่สามารถเปิดเบราว์เซอร์ได้ ({err})"))
}

fn security_navigation_plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("mit-security-guard")
        .on_navigation(|_webview, url| {
            if is_trusted_webview_url(url) {
                return true;
            }
            if is_allowed_external_url(url.as_str()) {
                let _ = open::that_detached(url.as_str());
            }
            false
        })
        .build()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(InstallerState::new())
        .plugin(security_navigation_plugin())
        .invoke_handler(tauri::generate_handler![
            mit_scan_installed_tools,
            mit_run_env_doctor,
            mit_check_available_updates,
            mit_install_tool,
            mit_install_batch,
            mit_uninstall_tool,
            mit_cancel_install,
            mit_get_desktop_shortcut_status,
            mit_create_desktop_shortcut,
            mit_open_external_url
        ])
        .on_window_event(|window, event| {
            if matches!(event, WindowEvent::Destroyed) {
                window.state::<InstallerState>().cancel();
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Multi IT Tool Tauri application");
}
