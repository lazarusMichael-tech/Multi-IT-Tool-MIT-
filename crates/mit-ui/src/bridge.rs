use js_sys::{Function, Promise, Reflect};
use mit_core::compliance::is_safe_external_https_url;
use mit_core::install_progress::{detect_host_os, HostOSDetectInput};
use mit_core::types::{
    CancelInstallResult, DetectedHostOS, EnvDoctorReport, NativeInstallBatchResult,
    NativeInstallProgressEvent, PlatformOS, SystemCheckPayload, UpdateCheckPayload,
};
use serde::de::DeserializeOwned;
use serde::Serialize;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Blob, BlobPropertyBag, HtmlAnchorElement, HtmlTextAreaElement, MouseEvent, Url};

pub fn win() -> web_sys::Window {
    web_sys::window().expect("window should exist")
}

pub fn doc() -> web_sys::Document {
    win().document().expect("document should exist")
}

pub fn is_tauri_runtime() -> bool {
    let w: JsValue = win().into();
    Reflect::has(&w, &JsValue::from_str("__TAURI_INTERNALS__")).unwrap_or(false)
}

fn tauri_internals() -> Option<JsValue> {
    let w: JsValue = win().into();
    let val = Reflect::get(&w, &JsValue::from_str("__TAURI_INTERNALS__")).ok()?;
    if val.is_undefined() || val.is_null() {
        None
    } else {
        Some(val)
    }
}

pub fn detect_browser_host_os() -> DetectedHostOS {
    let nav = win().navigator();
    let platform = nav.platform().ok();
    let user_agent = nav.user_agent().ok();

    let uad_platform = Reflect::get(&JsValue::from(nav), &JsValue::from_str("userAgentData"))
        .ok()
        .and_then(|v| {
            if v.is_object() {
                Reflect::get(&v, &JsValue::from_str("platform")).ok()
            } else {
                None
            }
        })
        .and_then(|v| v.as_string());

    detect_host_os(&HostOSDetectInput {
        native_platform: if is_tauri_runtime() {
            match platform.as_deref() {
                Some(p) if p.to_ascii_lowercase().contains("mac") => Some(PlatformOS::Macos),
                Some(p) if p.to_ascii_lowercase().contains("linux") => None,
                _ => Some(PlatformOS::Windows),
            }
        } else {
            None
        },
        user_agent_data_platform: uad_platform.as_deref(),
        platform: platform.as_deref(),
        user_agent: user_agent.as_deref(),
    })
}

pub async fn tauri_invoke<A: Serialize, R: DeserializeOwned>(
    cmd: &str,
    args: &A,
) -> Result<R, String> {
    let internals = tauri_internals().ok_or_else(|| "Tauri runtime not available".to_string())?;
    let invoke_val = Reflect::get(&internals, &JsValue::from_str("invoke"))
        .map_err(|_| "Missing __TAURI_INTERNALS__.invoke".to_string())?;
    let invoke_fn: Function = invoke_val
        .dyn_into()
        .map_err(|_| "__TAURI_INTERNALS__.invoke is not callable".to_string())?;

    let serializer = serde_wasm_bindgen::Serializer::json_compatible();
    let js_args = args
        .serialize(&serializer)
        .map_err(|e| format!("Failed to serialize IPC args: {e}"))?;

    let promise_val = invoke_fn
        .call3(&internals, &JsValue::from_str(cmd), &js_args, &JsValue::UNDEFINED)
        .map_err(|e| format!("IPC invoke failed for {cmd}: {e:?}"))?;
    let promise: Promise = promise_val
        .dyn_into()
        .map_err(|_| format!("IPC invoke for {cmd} did not return a Promise"))?;

    let resolved = JsFuture::from(promise)
        .await
        .map_err(|e| format!("IPC command {cmd} rejected: {e:?}"))?;
    serde_wasm_bindgen::from_value(resolved)
        .map_err(|e| format!("Failed to deserialize IPC response for {cmd}: {e}"))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScanArgs<'a> {
    tool_ids: &'a [String],
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct InstallToolArgs<'a> {
    tool_id: &'a str,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    update: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UninstallToolArgs<'a> {
    tool_id: &'a str,
    deep_clean: bool,
}

#[derive(Serialize)]
struct EmptyArgs {}

#[derive(Serialize)]
struct OpenUrlArgs<'a> {
    url: &'a str,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesktopShortcutStatus {
    pub supported: bool,
    pub exists: bool,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateDesktopShortcutResult {
    pub ok: bool,
    #[allow(dead_code)]
    pub already_existed: bool,
    #[allow(dead_code)]
    pub path: Option<String>,
    pub message: String,
}

pub async fn get_desktop_shortcut_status() -> Result<DesktopShortcutStatus, String> {
    tauri_invoke("mit_get_desktop_shortcut_status", &EmptyArgs {}).await
}

pub async fn create_desktop_shortcut() -> Result<CreateDesktopShortcutResult, String> {
    tauri_invoke("mit_create_desktop_shortcut", &EmptyArgs {}).await
}

pub async fn scan_installed_tools(tool_ids: &[String]) -> Result<SystemCheckPayload, String> {
    tauri_invoke("mit_scan_installed_tools", &ScanArgs { tool_ids }).await
}

pub async fn run_env_doctor() -> Result<EnvDoctorReport, String> {
    tauri_invoke("mit_run_env_doctor", &EmptyArgs {}).await
}

pub async fn check_available_updates(tool_ids: &[String]) -> Result<UpdateCheckPayload, String> {
    tauri_invoke("mit_check_available_updates", &ScanArgs { tool_ids }).await
}

pub async fn install_tool(tool_id: &str, update: bool) -> Result<NativeInstallBatchResult, String> {
    tauri_invoke("mit_install_tool", &InstallToolArgs { tool_id, update }).await
}

pub async fn uninstall_tool(
    tool_id: &str,
    deep_clean: bool,
) -> Result<NativeInstallBatchResult, String> {
    tauri_invoke(
        "mit_uninstall_tool",
        &UninstallToolArgs {
            tool_id,
            deep_clean,
        },
    )
    .await
}

pub async fn cancel_install() -> Result<CancelInstallResult, String> {
    tauri_invoke("mit_cancel_install", &EmptyArgs {}).await
}

pub fn open_external_url(url: &str) {
    let trimmed = url.trim().to_string();
    if !is_safe_external_https_url(&trimmed) {
        return;
    }
    if is_tauri_runtime() {
        spawn_local(async move {
            let _: Result<JsValue, String> =
                tauri_invoke_unit("mit_open_external_url", &OpenUrlArgs { url: &trimmed }).await;
        });
    } else {
        let _ = win().open_with_url_and_target_and_features(
            &trimmed,
            "_blank",
            "noopener,noreferrer",
        );
    }
}

async fn tauri_invoke_unit<A: Serialize>(cmd: &str, args: &A) -> Result<JsValue, String> {
    let internals = tauri_internals().ok_or_else(|| "Tauri runtime not available".to_string())?;
    let invoke_val = Reflect::get(&internals, &JsValue::from_str("invoke"))
        .map_err(|_| "Missing __TAURI_INTERNALS__.invoke".to_string())?;
    let invoke_fn: Function = invoke_val
        .dyn_into()
        .map_err(|_| "__TAURI_INTERNALS__.invoke is not callable".to_string())?;
    let serializer = serde_wasm_bindgen::Serializer::json_compatible();
    let js_args = args
        .serialize(&serializer)
        .map_err(|e| format!("serialize error: {e}"))?;
    let promise_val = invoke_fn
        .call3(&internals, &JsValue::from_str(cmd), &js_args, &JsValue::UNDEFINED)
        .map_err(|e| format!("invoke error: {e:?}"))?;
    let promise: Promise = promise_val
        .dyn_into()
        .map_err(|_| "not a promise".to_string())?;
    JsFuture::from(promise)
        .await
        .map_err(|e| format!("rejected: {e:?}"))
}

pub fn listen_install_progress(on_event: impl Fn(NativeInstallProgressEvent) + 'static) {
    let Some(internals) = tauri_internals() else {
        return;
    };
    let Ok(transform_val) = Reflect::get(&internals, &JsValue::from_str("transformCallback"))
    else {
        return;
    };
    let Ok(transform_fn) = transform_val.dyn_into::<Function>() else {
        return;
    };

    let cb = Closure::<dyn Fn(JsValue)>::new(move |ev: JsValue| {
        if let Ok(payload) = Reflect::get(&ev, &JsValue::from_str("payload")) {
            if let Ok(parsed) = serde_wasm_bindgen::from_value::<NativeInstallProgressEvent>(payload)
            {
                on_event(parsed);
            }
        }
    });

    let handler_id = match transform_fn.call2(
        &internals,
        cb.as_ref().unchecked_ref(),
        &JsValue::from_bool(false),
    ) {
        Ok(id) => id,
        Err(_) => return,
    };

    cb.forget();

    spawn_local(async move {
        let Some(internals) = tauri_internals() else {
            return;
        };
        let Ok(invoke_val) = Reflect::get(&internals, &JsValue::from_str("invoke")) else {
            return;
        };
        let Ok(invoke_fn) = invoke_val.dyn_into::<Function>() else {
            return;
        };
        let obj = js_sys::Object::new();
        let _ = Reflect::set(
            &obj,
            &JsValue::from_str("event"),
            &JsValue::from_str("mit:install-progress"),
        );
        let target = js_sys::Object::new();
        let _ = Reflect::set(&target, &JsValue::from_str("kind"), &JsValue::from_str("Any"));
        let _ = Reflect::set(&obj, &JsValue::from_str("target"), &target);
        let _ = Reflect::set(&obj, &JsValue::from_str("handler"), &handler_id);

        if let Ok(promise_val) = invoke_fn.call3(
            &internals,
            &JsValue::from_str("plugin:event|listen"),
            &obj,
            &JsValue::UNDEFINED,
        ) {
            if let Ok(promise) = promise_val.dyn_into::<Promise>() {
                let _ = JsFuture::from(promise).await;
            }
        }
    });
}

pub fn init_external_link_interceptor() {
    if !is_tauri_runtime() {
        return;
    }
    let document = doc();
    let cb = Closure::<dyn Fn(web_sys::Event)>::new(move |ev: web_sys::Event| {
        if ev.default_prevented() {
            return;
        }
        let Ok(mouse_ev) = ev.dyn_into::<MouseEvent>() else {
            return;
        };
        let Some(target) = mouse_ev.target() else {
            return;
        };
        let Ok(el) = target.dyn_into::<web_sys::Element>() else {
            return;
        };
        let Ok(Some(anchor_el)) = el.closest("a[href]") else {
            return;
        };
        let Ok(anchor) = anchor_el.dyn_into::<HtmlAnchorElement>() else {
            return;
        };
        let href = anchor.href();
        if href.is_empty() {
            return;
        }
        let current_origin = win().location().origin().unwrap_or_default();
        let is_external = anchor.target() == "_blank"
            || (!current_origin.is_empty() && !href.starts_with(&current_origin));
        if is_external {
            mouse_ev.prevent_default();
            if is_safe_external_https_url(&href) {
                open_external_url(&href);
            }
        }
    });
    let _ = document.add_event_listener_with_callback_and_bool(
        "click",
        cb.as_ref().unchecked_ref(),
        true,
    );
    cb.forget();
}

pub fn storage_get(key: &str) -> Option<String> {
    win().local_storage().ok().flatten()?.get_item(key).ok().flatten()
}

pub fn storage_set(key: &str, value: &str) {
    if let Ok(Some(store)) = win().local_storage() {
        let _ = store.set_item(key, value);
    }
}

pub fn storage_remove(key: &str) {
    if let Ok(Some(store)) = win().local_storage() {
        let _ = store.remove_item(key);
    }
}

pub fn load_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    let raw = storage_get(key)?;
    serde_json::from_str(&raw).ok()
}

pub fn save_json<T: Serialize>(key: &str, value: &T) {
    if let Ok(raw) = serde_json::to_string(value) {
        storage_set(key, &raw);
    }
}

pub fn sync_html_dark_class(is_dark: bool) {
    if let Some(root) = doc().document_element() {
        let list = root.class_list();
        if is_dark {
            let _ = list.add_1("dark");
        } else {
            let _ = list.remove_1("dark");
        }
    }
}

pub fn now_iso_string() -> String {
    js_sys::Date::new_0()
        .to_iso_string()
        .as_string()
        .unwrap_or_else(|| "2026-01-01T00:00:00.000Z".to_string())
}

pub fn now_ms() -> f64 {
    js_sys::Date::now()
}

/// Returns the host local timezone offset in minutes east of UTC (e.g. `+420` for UTC+7 ICT)
/// evaluated at the given ISO-8601 timestamp (falling back to current time if unparseable).
pub fn local_tz_offset_minutes_for_iso(iso: &str) -> i32 {
    let date = js_sys::Date::new(&JsValue::from_str(iso));
    let offset_west = if date.get_time().is_nan() {
        js_sys::Date::new_0().get_timezone_offset()
    } else {
        date.get_timezone_offset()
    };
    -(offset_west as i32)
}

pub struct TimeoutHandle {
    id: i32,
    _cb: Closure<dyn FnMut()>,
}

impl Drop for TimeoutHandle {
    fn drop(&mut self) {
        win().clear_timeout_with_handle(self.id);
    }
}

pub fn schedule_timeout(ms: i32, mut callback: impl FnMut() + 'static) -> Option<TimeoutHandle> {
    let cb = Closure::<dyn FnMut()>::new(move || {
        callback();
    });
    let id = win()
        .set_timeout_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), ms)
        .ok()?;
    Some(TimeoutHandle { id, _cb: cb })
}

pub struct IntervalHandle {
    id: i32,
    _cb: Closure<dyn FnMut()>,
}

impl Drop for IntervalHandle {
    fn drop(&mut self) {
        win().clear_interval_with_handle(self.id);
    }
}

pub fn schedule_interval(ms: i32, mut callback: impl FnMut() + 'static) -> Option<IntervalHandle> {
    let cb = Closure::<dyn FnMut()>::new(move || {
        callback();
    });
    let id = win()
        .set_interval_with_callback_and_timeout_and_arguments_0(cb.as_ref().unchecked_ref(), ms)
        .ok()?;
    Some(IntervalHandle { id, _cb: cb })
}

pub async fn sleep_ms(ms: i32) {
    let promise = Promise::new(&mut |resolve, _reject| {
        let _ = win().set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms);
    });
    let _ = JsFuture::from(promise).await;
}

pub fn scroll_to_top() {
    win().scroll_to_with_x_and_y(0.0, 0.0);
}

pub fn copy_to_clipboard(text: &str) {
    let content = text.to_string();
    spawn_local(async move {
        let clipboard = win().navigator().clipboard();
        let promise = clipboard.write_text(&content);
        if JsFuture::from(promise).await.is_err() {
            fallback_copy_exec(&content);
        }
    });
}

fn fallback_copy_exec(text: &str) {
    let document = doc();
    let Some(body) = document.body() else {
        return;
    };
    let Ok(el) = document.create_element("textarea") else {
        return;
    };
    let Ok(textarea) = el.dyn_into::<HtmlTextAreaElement>() else {
        return;
    };
    textarea.set_value(text);
    let _ = textarea.set_attribute("style", "position:fixed;opacity:0;");
    let _ = body.append_child(&textarea);
    textarea.select();
    let html_doc: JsValue = document.into();
    if let Ok(exec_val) = Reflect::get(&html_doc, &JsValue::from_str("execCommand")) {
        if let Ok(exec_fn) = exec_val.dyn_into::<Function>() {
            let _ = exec_fn.call1(&html_doc, &JsValue::from_str("copy"));
        }
    }
    let _ = body.remove_child(&textarea);
}

pub fn trigger_text_download(filename: &str, content: &str) {
    let document = doc();
    let Some(body) = document.body() else {
        return;
    };
    let arr = js_sys::Array::new();
    arr.push(&JsValue::from_str(content));
    let bag = BlobPropertyBag::new();
    bag.set_type("text/plain;charset=utf-8");
    let Ok(blob) = Blob::new_with_str_sequence_and_options(&arr, &bag) else {
        return;
    };
    let Ok(url) = Url::create_object_url_with_blob(&blob) else {
        return;
    };
    if let Ok(el) = document.create_element("a") {
        if let Ok(anchor) = el.dyn_into::<HtmlAnchorElement>() {
            anchor.set_href(&url);
            anchor.set_download(filename);
            let _ = body.append_child(&anchor);
            anchor.click();
            let _ = body.remove_child(&anchor);
        }
    }
    let _ = Url::revoke_object_url(&url);
}
