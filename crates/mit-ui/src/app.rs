use std::collections::{HashMap, HashSet, VecDeque};

use leptos::prelude::*;
use mit_core::catalog_data::{find_tool, CATEGORIES, IT_TOOLS, STARTER_PACKS};
use mit_core::install_progress::{
    build_history_entry_for_tool, get_os_display_name, is_os_mismatched,
};
use mit_core::install_queue::{
    append_tasks_to_install_job, cancel_all_pending_in_job, cancel_queued_tool_in_job,
    create_queued_install_job, filter_enqueueable_tool_ids, finalize_install_job_session,
    get_waiting_queue_count, is_tool_active_or_queued_in_job, mark_tool_outcome_in_job,
    mark_tool_starting_in_job,
};
use mit_core::system_check::{
    create_idle_install_job, reduce_install_progress_event, sanitize_version_string,
    should_trigger_focus_rescan, AUTO_RESCAN_COOLDOWN_MS,
};
use mit_core::toolkit_logic::{
    can_auto_install_tool_on_os, filter_tools_extended, get_category_counts, merge_queue_ids,
    toggle_id_in_list, CatalogFilterOptions,
};
use mit_core::types::{
    DetectedHostOS, DownloadHistoryEntry, EnvDoctorReport, HistoryMethod, HistoryStatus, ITTool,
    InstallAction, InstallComplexity, InstallPhase, InstallStatus, InstallStatusFilter,
    PlatformOS, QueuedInstallTask, ToolCategoryId, ToolUpdateInfo,
};
use mit_core::uninstall_policy::get_tool_uninstall_policy;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::bridge::{
    cancel_install, check_available_updates, create_desktop_shortcut, detect_browser_host_os,
    get_desktop_shortcut_status, install_tool,
    is_tauri_runtime, listen_install_progress, load_json, now_iso_string, now_ms,
    open_external_url, run_env_doctor, save_json, scan_installed_tools, schedule_timeout,
    scroll_to_top, sleep_ms, storage_get, storage_remove, storage_set, sync_html_dark_class,
    trigger_text_download, uninstall_tool, win, TimeoutHandle,
};
use crate::components::catalog_view::CatalogView;
use crate::components::compliance_modal::ComplianceModal;
use crate::components::desktop_shortcut_prompt_modal::DesktopShortcutPromptModal;
use crate::components::downloads_view::DownloadsView;
use crate::components::install_consent_modal::InstallConsentModal;
use crate::components::os_mismatch_modal::{
    OSMismatchConfirmModal, OsMismatchAction, OsMismatchRequest,
};
use crate::components::script_builder_modal::{ScriptBuilderModal, ScriptDownloadRequest};
use crate::components::sidebar::{ActiveView, Sidebar};
use crate::components::system_check_modal::{
    ApplyScanPayload, SysCheckDownloadRequest, SystemCheckModal,
};
use crate::components::tool_detail_view::ToolDetailView;
use crate::components::uninstall_confirm_modal::UninstallConfirmModal;
use crate::icons::UiIcon;

const KEY_OS: &str = "mit_platform_os";
const KEY_THEME: &str = "mit_theme";
const KEY_FAVORITES: &str = "mit_favorites";
const KEY_INSTALLED: &str = "mit_installed";
const KEY_INSTALLED_VERSIONS: &str = "mit_installed_versions";
const KEY_LAST_SCAN_AT: &str = "mit_last_scan_at";
const KEY_QUEUE: &str = "mit_install_queue";
const KEY_HISTORY: &str = "mit_download_history";
const KEY_HIDE_UNSUPPORTED_OS: &str = "mit_hide_unsupported_os";
const KEY_DESKTOP_SHORTCUT_DISMISSED: &str = "mit_desktop_shortcut_prompt_dismissed";
const MAX_HISTORY_ENTRIES: usize = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ToastKind {
    Info,
    Success,
    Warn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ToastNotice {
    kind: ToastKind,
    text: String,
}

#[derive(Default)]
struct WorkerState {
    pending_queue: VecDeque<QueuedInstallTask>,
    is_worker_running: bool,
    active_tool_id: Option<String>,
    cancel_all_requested: bool,
    last_auto_scan_ms: Option<f64>,
    is_scanning: bool,
    is_checking_updates: bool,
    is_running_doctor: bool,
    has_saved_os_pref: bool,
    pending_open_downloads: bool,
}

fn load_initial_os(host: DetectedHostOS) -> PlatformOS {
    match storage_get(KEY_OS).as_deref() {
        Some("windows") => PlatformOS::Windows,
        Some("macos") => PlatformOS::Macos,
        _ => host.to_platform_os().unwrap_or(PlatformOS::Windows),
    }
}

fn load_initial_is_dark() -> bool {
    match storage_get(KEY_THEME).as_deref() {
        Some("light") => false,
        Some("dark") => true,
        _ => true,
    }
}

fn has_saved_os() -> bool {
    matches!(storage_get(KEY_OS).as_deref(), Some("windows" | "macos"))
}

#[component]
pub fn App() -> impl IntoView {
    let initial_host = detect_browser_host_os();
    let is_native = is_tauri_runtime();
    let all_tool_ids: Vec<String> = IT_TOOLS.iter().map(|t| t.id.to_string()).collect();

    let host_os = RwSignal::new(initial_host);
    let selected_os = RwSignal::new(load_initial_os(initial_host));
    let is_dark = RwSignal::new(load_initial_is_dark());
    let active_view = RwSignal::new(ActiveView::Catalog);
    let active_category = RwSignal::new(ToolCategoryId::All);
    let complexity_filter = RwSignal::new(Option::<InstallComplexity>::None);
    let status_filter = RwSignal::new(InstallStatusFilter::All);
    let hide_unsupported_os = RwSignal::new(storage_get(KEY_HIDE_UNSUPPORTED_OS).as_deref() == Some("true"));
    let selected_tool_id = RwSignal::new(Option::<String>::None);
    let search_query = RwSignal::new(String::new());
    let favorites = RwSignal::new(
        load_json::<Vec<String>>(KEY_FAVORITES)
            .unwrap_or_else(|| vec!["vscode".to_string(), "git".to_string()]),
    );
    let installed_ids = RwSignal::new(load_json::<Vec<String>>(KEY_INSTALLED).unwrap_or_default());
    let installed_versions = RwSignal::new(
        load_json::<HashMap<String, String>>(KEY_INSTALLED_VERSIONS)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|(k, v)| sanitize_version_string(&v).map(|sv| (k, sv)))
            .collect::<HashMap<String, String>>(),
    );
    let last_scanned_at = RwSignal::new(storage_get(KEY_LAST_SCAN_AT).filter(|s| !s.trim().is_empty()));
    let queue_ids = RwSignal::new(
        load_json::<Vec<String>>(KEY_QUEUE)
            .unwrap_or_else(|| vec!["vscode".to_string(), "git".to_string(), "nodejs".to_string()]),
    );
    let download_history = RwSignal::new(
        load_json::<Vec<DownloadHistoryEntry>>(KEY_HISTORY)
            .map(|mut v| {
                v.truncate(MAX_HISTORY_ENTRIES);
                v
            })
            .unwrap_or_default(),
    );

    let is_mobile_sidebar_open = RwSignal::new(false);
    let is_script_modal_open = RwSignal::new(false);
    let is_system_check_open = RwSignal::new(false);
    let is_compliance_modal_open = RwSignal::new(false);
    let pending_install_ids = RwSignal::new(Option::<Vec<String>>::None);
    let pending_uninstall_id = RwSignal::new(Option::<String>::None);
    let os_mismatch_req = RwSignal::new(Option::<OsMismatchRequest>::None);

    let is_auto_scanning = RwSignal::new(false);
    let available_updates = RwSignal::new(HashMap::<String, ToolUpdateInfo>::new());
    let is_checking_updates = RwSignal::new(false);
    let has_checked_updates = RwSignal::new(false);
    let update_check_error = RwSignal::new(Option::<String>::None);
    let doctor_report = RwSignal::new(Option::<EnvDoctorReport>::None);
    let is_running_doctor = RwSignal::new(false);
    let desktop_shortcut_supported = RwSignal::new(false);
    let desktop_shortcut_exists = RwSignal::new(false);
    let is_shortcut_prompt_open = RwSignal::new(false);
    let toast_notice = RwSignal::new(Option::<ToastNotice>::None);
    let toast_timer: StoredValue<Option<TimeoutHandle>, LocalStorage> = StoredValue::new_local(None);
    let install_job = RwSignal::new(create_idle_install_job());

    let show_toast = Callback::new(move |(kind, text): (ToastKind, String)| {
        toast_notice.set(Some(ToastNotice { kind, text }));
        let handle = schedule_timeout(3800, move || {
            let _ = toast_notice.try_set(None);
        });
        let _ = toast_timer.try_update_value(|slot| *slot = handle);
    });

    let search_input_ref = NodeRef::<leptos::html::Input>::new();
    let worker: StoredValue<WorkerState, LocalStorage> = StoredValue::new_local(WorkerState {
        has_saved_os_pref: has_saved_os(),
        ..Default::default()
    });

    // Persist state to localStorage + sync html.dark class
    Effect::new(move |_| {
        let dark = is_dark.get();
        sync_html_dark_class(dark);
        storage_set(KEY_THEME, if dark { "dark" } else { "light" });
    });
    Effect::new(move |_| {
        storage_set(KEY_OS, selected_os.get().as_str());
    });
    Effect::new(move |_| {
        save_json(KEY_FAVORITES, &favorites.get());
    });
    Effect::new(move |_| {
        save_json(KEY_INSTALLED, &installed_ids.get());
    });
    Effect::new(move |_| {
        save_json(KEY_INSTALLED_VERSIONS, &installed_versions.get());
    });
    Effect::new(move |_| match last_scanned_at.get() {
        Some(v) => storage_set(KEY_LAST_SCAN_AT, &v),
        None => storage_remove(KEY_LAST_SCAN_AT),
    });
    Effect::new(move |_| {
        save_json(KEY_QUEUE, &queue_ids.get());
    });
    Effect::new(move |_| {
        save_json(KEY_HISTORY, &download_history.get());
    });
    Effect::new(move |_| {
        storage_set(
            KEY_HIDE_UNSUPPORTED_OS,
            if hide_unsupported_os.get() { "true" } else { "false" },
        );
    });

    let append_history = move |entries: Vec<DownloadHistoryEntry>| {
        if entries.is_empty() {
            return;
        }
        download_history.update(|list| {
            let mut next = entries;
            next.append(list);
            next.truncate(MAX_HISTORY_ENTRIES);
            *list = next;
        });
    };

    // Native progress listener (no-op in regular browsers)
    listen_install_progress(move |ev| {
        install_job.update(|prev| {
            *prev = reduce_install_progress_event(prev, &ev, &now_iso_string());
        });
    });

    let trigger_native_scan: Callback<()> = {
        let all_ids = all_tool_ids.clone();
        Callback::new(move |_: ()| {
            if !is_native {
                return;
            }
            let already_scanning = worker.with_value(|ws| ws.is_scanning);
            if already_scanning {
                return;
            }
            worker.update_value(|ws| ws.is_scanning = true);
            is_auto_scanning.set(true);
            let all_ids = all_ids.clone();
            spawn_local(async move {
                if let Ok(payload) = scan_installed_tools(&all_ids).await {
                    let valid_set: HashSet<&str> = IT_TOOLS.iter().map(|t| t.id).collect();
                    let next_installed: Vec<String> = payload
                        .installed
                        .into_iter()
                        .filter(|id| valid_set.contains(id.as_str()))
                        .collect();
                    let next_versions: HashMap<String, String> = payload
                        .versions
                        .into_iter()
                        .filter_map(|(k, v)| {
                            if !valid_set.contains(k.as_str()) {
                                return None;
                            }
                            sanitize_version_string(&v).map(|sv| (k, sv))
                        })
                        .collect();
                    installed_ids.set(next_installed);
                    installed_versions.set(next_versions);
                    last_scanned_at.set(Some(
                        payload.scanned_at.unwrap_or_else(now_iso_string),
                    ));
                    let has_pref = worker.try_update_value(|ws| {
                        ws.last_auto_scan_ms = Some(now_ms());
                        ws.has_saved_os_pref
                    }).unwrap_or(false);
                    if let Some(det) = payload.os {
                        let host_det = match det {
                            PlatformOS::Windows => DetectedHostOS::Windows,
                            PlatformOS::Macos => DetectedHostOS::Macos,
                        };
                        host_os.set(host_det);
                        if !has_pref {
                            selected_os.set(det);
                        }
                    }
                }
                worker.try_update_value(|ws| ws.is_scanning = false);
                is_auto_scanning.set(false);
            });
        })
    };

    let trigger_update_check: Callback<()> = {
        let all_ids = all_tool_ids.clone();
        Callback::new(move |_: ()| {
            if !is_native {
                return;
            }
            let skip = worker.with_value(|ws| ws.is_checking_updates || ws.is_worker_running);
            if skip {
                return;
            }
            worker.update_value(|ws| ws.is_checking_updates = true);
            is_checking_updates.set(true);
            let all_ids = all_ids.clone();
            spawn_local(async move {
                match check_available_updates(&all_ids).await {
                    Ok(payload) if payload.ok => {
                        let valid_set: HashSet<&str> = IT_TOOLS.iter().map(|t| t.id).collect();
                        let clean: HashMap<String, ToolUpdateInfo> = payload
                            .updates
                            .into_iter()
                            .filter(|(id, info)| {
                                valid_set.contains(id.as_str())
                                    && !info.available_version.trim().is_empty()
                            })
                            .collect();
                        available_updates.set(clean);
                        has_checked_updates.set(true);
                        update_check_error.set(None);
                    }
                    Ok(payload) => {
                        update_check_error.set(payload.error.or_else(|| {
                            Some("ไม่สามารถตรวจสอบอัปเดตได้ในขณะนี้ กรุณาลองใหม่อีกครั้ง".to_string())
                        }));
                    }
                    Err(_) => {
                        update_check_error.set(Some(
                            "ไม่สามารถเชื่อมต่อบริการตรวจสอบอัปเดตได้ กรุณาลองใหม่อีกครั้ง".to_string(),
                        ));
                    }
                }
                worker.try_update_value(|ws| ws.is_checking_updates = false);
                is_checking_updates.set(false);
            });
        })
    };

    let trigger_env_doctor: Callback<()> = Callback::new(move |_: ()| {
        if !is_native {
            return;
        }
        let already = worker.with_value(|ws| ws.is_running_doctor);
        if already {
            return;
        }
        worker.update_value(|ws| ws.is_running_doctor = true);
        is_running_doctor.set(true);
        spawn_local(async move {
            match run_env_doctor().await {
                Ok(report) => {
                    doctor_report.set(Some(report));
                }
                Err(_) => {
                    show_toast.run((
                        ToastKind::Warn,
                        "ไม่สามารถตรวจสุขภาพเครื่องได้ในขณะนี้".to_string(),
                    ));
                }
            }
            worker.try_update_value(|ws| ws.is_running_doctor = false);
            is_running_doctor.set(false);
        });
    });

    let handle_create_desktop_shortcut = Callback::new(move |_: ()| {
        if !is_native {
            return;
        }
        spawn_local(async move {
            match create_desktop_shortcut().await {
                Ok(res) => {
                    if res.ok {
                        desktop_shortcut_exists.set(true);
                        show_toast.run((ToastKind::Success, res.message));
                    } else {
                        show_toast.run((ToastKind::Warn, res.message));
                    }
                }
                Err(_) => {
                    show_toast.run((
                        ToastKind::Warn,
                        "ไม่สามารถสร้างทางลัดบนหน้า Desktop ได้".to_string(),
                    ));
                }
            }
        });
    });

    let handle_dismiss_shortcut_prompt = Callback::new(move |_: ()| {
        is_shortcut_prompt_open.set(false);
        save_json(KEY_DESKTOP_SHORTCUT_DISMISSED, &true);
    });

    let handle_confirm_shortcut_prompt = Callback::new(move |_: ()| {
        is_shortcut_prompt_open.set(false);
        save_json(KEY_DESKTOP_SHORTCUT_DISMISSED, &true);
        handle_create_desktop_shortcut.run(());
    });

    // Launch & focus auto-scan (120s cooldown)
    if is_native {
        spawn_local(async move {
            if let Ok(status) = get_desktop_shortcut_status().await {
                desktop_shortcut_supported.set(status.supported);
                desktop_shortcut_exists.set(status.exists);
                let dismissed = load_json::<bool>(KEY_DESKTOP_SHORTCUT_DISMISSED).unwrap_or(false);
                if status.supported && !status.exists && !dismissed {
                    is_shortcut_prompt_open.set(true);
                }
            }
        });
        trigger_native_scan.run(());
        trigger_update_check.run(());

        let on_focus = Closure::<dyn Fn(web_sys::Event)>::new(move |_| {
            let should_scan = worker
                .try_with_value(|ws| {
                    !ws.is_worker_running
                        && should_trigger_focus_rescan(
                            ws.last_auto_scan_ms,
                            now_ms(),
                            AUTO_RESCAN_COOLDOWN_MS,
                        )
                })
                .unwrap_or(false);
            if should_scan {
                trigger_native_scan.run(());
                trigger_update_check.run(());
            }
        });
        let _ = win().add_event_listener_with_callback("focus", on_focus.as_ref().unchecked_ref());
        on_focus.forget();
    }

    // Sequential FIFO install/update/uninstall queue worker
    let drain_queue: Callback<()> = Callback::new(move |_: ()| {
        let already_running = worker.with_value(|ws| ws.is_worker_running);
        if already_running {
            return;
        }
        worker.update_value(|ws| {
            ws.is_worker_running = true;
            ws.cancel_all_requested = false;
        });

        spawn_local(async move {
            loop {
                let next_task = worker
                    .try_update_value(|ws| {
                        if ws.cancel_all_requested {
                            None
                        } else {
                            let t = ws.pending_queue.pop_front();
                            ws.active_tool_id = t.as_ref().map(|x| x.tool_id.clone());
                            t
                        }
                    })
                    .flatten();
                let Some(task) = next_task else { break };

                let target_os = host_os
                    .get_untracked()
                    .to_platform_os()
                    .unwrap_or_else(|| selected_os.get_untracked());
                let action_verb = match task.action {
                    InstallAction::Uninstall => "ถอนการติดตั้ง",
                    InstallAction::Update => "อัปเดต",
                    InstallAction::Install => "ติดตั้ง",
                };
                let started_iso = now_iso_string();
                install_job.update(|prev| {
                    *prev = mark_tool_starting_in_job(prev, &task, &started_iso);
                });

                // Execute single OS process via Tauri backend
                let ipc_result = match task.action {
                    InstallAction::Uninstall => {
                        uninstall_tool(&task.tool_id, task.deep_clean).await
                    }
                    InstallAction::Update => install_tool(&task.tool_id, true).await,
                    InstallAction::Install => install_tool(&task.tool_id, false).await,
                };

                let finished_iso = now_iso_string();
                let mut was_cancelled_item = false;

                match ipc_result {
                    Ok(result) => {
                        let succeeded = result.installed.iter().any(|id| id == &task.tool_id)
                            || (result.ok && !result.cancelled);
                        let failure_err = result
                            .failed
                            .iter()
                            .find(|f| f.tool_id == task.tool_id)
                            .map(|f| f.error.clone());
                        was_cancelled_item = result.cancelled;

                        let (status, msg, err) = if succeeded {
                            let existing_msg = install_job
                                .get_untracked()
                                .items_by_tool_id
                                .get(&task.tool_id)
                                .and_then(|i| i.message.clone());
                            (InstallStatus::Success, existing_msg, None)
                        } else if was_cancelled_item {
                            (
                                InstallStatus::Cancelled,
                                Some(format!("ยกเลิกการ{action_verb}แล้ว")),
                                None,
                            )
                        } else {
                            let e = failure_err
                                .or(result.error)
                                .unwrap_or_else(|| format!("{action_verb}ไม่สำเร็จ"));
                            (InstallStatus::Error, Some(e.clone()), Some(e))
                        };

                        install_job.update(|prev| {
                            *prev = mark_tool_outcome_in_job(
                                prev,
                                &task.tool_id,
                                status,
                                msg,
                                err,
                                &finished_iso,
                            );
                        });
                        let snapshot = install_job.get_untracked();
                        if let Some(entry) = build_history_entry_for_tool(
                            &snapshot,
                            &task.tool_id,
                            target_os,
                            &finished_iso,
                        ) {
                            append_history(vec![entry]);
                        }

                        if succeeded {
                            if task.action == InstallAction::Uninstall {
                                installed_ids.update(|list| list.retain(|id| id != &task.tool_id));
                                installed_versions.update(|m| { m.remove(&task.tool_id); });
                                available_updates.update(|m| { m.remove(&task.tool_id); });
                            } else {
                                installed_ids.update(|list| {
                                    if !list.iter().any(|id| id == &task.tool_id) {
                                        list.push(task.tool_id.clone());
                                    }
                                });
                                if task.action == InstallAction::Update {
                                    available_updates.update(|m| { m.remove(&task.tool_id); });
                                }
                            }
                        }
                    }
                    Err(_) => {
                        install_job.update(|prev| {
                            *prev = mark_tool_outcome_in_job(
                                prev,
                                &task.tool_id,
                                InstallStatus::Error,
                                None,
                                Some(format!("เกิดข้อผิดพลาดระหว่างสั่ง{action_verb}ผ่าน Desktop Bridge")),
                                &finished_iso,
                            );
                        });
                        let snapshot = install_job.get_untracked();
                        if let Some(entry) = build_history_entry_for_tool(
                            &snapshot,
                            &task.tool_id,
                            target_os,
                            &finished_iso,
                        ) {
                            append_history(vec![entry]);
                        }
                    }
                }

                let should_wait = worker
                    .try_update_value(|ws| {
                        ws.active_tool_id = None;
                        was_cancelled_item && !ws.cancel_all_requested && !ws.pending_queue.is_empty()
                    })
                    .unwrap_or(false);
                if should_wait {
                    sleep_ms(350).await;
                }
            }

            let cancelled_all = worker.try_with_value(|ws| ws.cancel_all_requested).unwrap_or(false);
            let final_iso = now_iso_string();
            let mut toast_summary: Option<(ToastKind, String)> = None;
            install_job.update(|prev| {
                *prev = finalize_install_job_session(prev, &final_iso, cancelled_all);
                if let Some(ref msg) = prev.status_message {
                    let kind = if prev.failed.is_empty() && !prev.cancelled {
                        ToastKind::Success
                    } else {
                        ToastKind::Warn
                    };
                    toast_summary = Some((kind, msg.clone()));
                }
            });
            if let Some(t) = toast_summary {
                show_toast.run(t);
            }
            worker.try_update_value(|ws| {
                ws.active_tool_id = None;
                ws.is_worker_running = false;
                ws.cancel_all_requested = false;
            });
            trigger_native_scan.run(());
            trigger_update_check.run(());
        });
    });

    let enqueue_tasks = Callback::new(move |(tasks, open_downloads): (Vec<QueuedInstallTask>, bool)| {
        if !is_native || tasks.is_empty() {
            return;
        }
        let running = worker.with_value(|ws| ws.is_worker_running);
        let len = tasks.len();
        if running {
            let mut added_out = Vec::new();
            install_job.update(|prev| {
                let (next, added) = append_tasks_to_install_job(prev, &tasks);
                *prev = next;
                added_out = added;
            });
            if added_out.is_empty() {
                return;
            }
            worker.update_value(|ws| ws.pending_queue.extend(added_out));
        } else {
            let started_iso = now_iso_string();
            let jid = format!("job-{}", now_ms() as u64);
            let init_job = create_queued_install_job(&tasks, &started_iso, &jid);
            worker.update_value(|ws| ws.pending_queue = tasks.into_iter().collect());
            install_job.set(init_job);
            drain_queue.run(());
        }

        if open_downloads || len > 1 {
            is_script_modal_open.set(false);
            selected_tool_id.set(None);
            active_view.set(ActiveView::Downloads);
        }
    });

    let enqueue_install_ids = Callback::new(move |(ids, open_downloads): (Vec<String>, bool)| {
        if ids.is_empty() {
            return;
        }
        let inst = installed_ids.get_untracked();
        let inst_set: HashSet<&str> = inst.iter().map(|s| s.as_str()).collect();
        let mut seen = HashSet::new();
        let mut tasks = Vec::new();
        for id in ids {
            if seen.insert(id.clone()) {
                let action = if inst_set.contains(id.as_str()) {
                    InstallAction::Update
                } else {
                    InstallAction::Install
                };
                tasks.push(QueuedInstallTask {
                    tool_id: id,
                    action,
                    deep_clean: true,
                });
            }
        }
        enqueue_tasks.run((tasks, open_downloads));
    });

    // Global "/" shortcut to focus search and Escape to close topmost modal / mobile drawer
    {
        let on_keydown = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(move |ev: web_sys::KeyboardEvent| {
            if ev.default_prevented() {
                return;
            }
            let key = ev.key();
            if key == "/" && !ev.ctrl_key() && !ev.meta_key() && !ev.alt_key() {
                let skip_target = web_sys::window()
                    .and_then(|w| w.document())
                    .and_then(|d| d.active_element())
                    .map(|el| {
                        let tag = el.tag_name();
                        matches!(tag.as_str(), "INPUT" | "TEXTAREA" | "SELECT")
                            || el
                                .dyn_ref::<web_sys::HtmlElement>()
                                .map(|he| he.is_content_editable())
                                .unwrap_or(false)
                    })
                    .unwrap_or(false);
                let any_modal_open = os_mismatch_req.get_untracked().is_some()
                    || is_shortcut_prompt_open.get_untracked()
                    || is_compliance_modal_open.get_untracked()
                    || pending_uninstall_id.get_untracked().is_some()
                    || pending_install_ids.get_untracked().is_some()
                    || is_script_modal_open.get_untracked()
                    || is_system_check_open.get_untracked();
                if !skip_target && !any_modal_open {
                    ev.prevent_default();
                    if let Some(el) = search_input_ref.get() {
                        let _ = el.focus();
                    }
                }
            } else if key == "Escape" {
                if os_mismatch_req.get_untracked().is_some() {
                    os_mismatch_req.set(None);
                } else if is_shortcut_prompt_open.get_untracked() {
                    is_shortcut_prompt_open.set(false);
                    save_json(KEY_DESKTOP_SHORTCUT_DISMISSED, &true);
                } else if is_compliance_modal_open.get_untracked() {
                    is_compliance_modal_open.set(false);
                } else if pending_uninstall_id.get_untracked().is_some() {
                    pending_uninstall_id.set(None);
                } else if pending_install_ids.get_untracked().is_some() {
                    worker.try_update_value(|ws| ws.pending_open_downloads = false);
                    pending_install_ids.set(None);
                } else if is_script_modal_open.get_untracked() {
                    is_script_modal_open.set(false);
                } else if is_system_check_open.get_untracked() {
                    is_system_check_open.set(false);
                } else if is_mobile_sidebar_open.get_untracked() {
                    is_mobile_sidebar_open.set(false);
                }
            }
        });
        let _ = win().add_event_listener_with_callback("keydown", on_keydown.as_ref().unchecked_ref());
        on_keydown.forget();
    }

    // Derived state memos
    let category_counts = Memo::new(move |_| get_category_counts(IT_TOOLS, &favorites.get()));
    let filtered_tools = Memo::new(move |_| {
        let inst = installed_ids.get();
        let upds: Vec<String> = available_updates.with(|m| m.keys().cloned().collect());
        filter_tools_extended(
            IT_TOOLS,
            &CatalogFilterOptions {
                category: active_category.get(),
                query: &search_query.get(),
                favorites: &favorites.get(),
                complexity: complexity_filter.get(),
                status_filter: status_filter.get(),
                installed_ids: &inst,
                updatable_ids: &upds,
                hide_unsupported_os: hide_unsupported_os.get(),
                selected_os: selected_os.get(),
            },
        )
    });
    let available_update_ids_opt = Signal::derive(move || {
        if !has_checked_updates.get() {
            return None;
        }
        let inst = installed_ids.get();
        let upds = available_updates.get();
        Some(upds.keys().filter(|id| inst.contains(*id)).cloned().collect::<Vec<_>>())
    });
    let available_updates_count = Signal::derive(move || {
        let inst = installed_ids.get();
        let upds = available_updates.get();
        upds.keys().filter(|id| inst.contains(*id)).count()
    });
    let installed_count = Signal::derive(move || installed_ids.get().len());
    let queue_count = Signal::derive(move || queue_ids.get().len());
    let history_count = Signal::derive(move || download_history.get().len());
    let is_job_running_sig = Signal::derive(move || install_job.get().is_running);
    let current_category_label = Signal::derive(move || {
        let cat = active_category.get();
        CATEGORIES
            .iter()
            .find(|c| c.id == cat)
            .map(|c| c.label)
            .unwrap_or("โปรแกรมทั้งหมด")
    });

    // Callbacks
    let handle_switch_to_host = Callback::new(move |_: ()| {
        if let Some(hp) = host_os.get_untracked().to_platform_os() {
            worker.update_value(|ws| ws.has_saved_os_pref = true);
            selected_os.set(hp);
        }
    });

    let handle_request_select_os = Callback::new(move |next_os: PlatformOS| {
        if next_os == selected_os.get_untracked() {
            return;
        }
        if is_os_mismatched(next_os, host_os.get_untracked()) {
            os_mismatch_req.set(Some(OsMismatchRequest {
                target_os: next_os,
                action: OsMismatchAction::SwitchOS { target_os: next_os },
            }));
            return;
        }
        worker.update_value(|ws| ws.has_saved_os_pref = true);
        selected_os.set(next_os);
    });

    let perform_tool_download = move |tool_id: &str, os: PlatformOS| {
        let Some(tool) = find_tool(tool_id) else { return };
        open_external_url(tool.downloads.get(os).url);
        append_history(vec![DownloadHistoryEntry {
            id: format!("dl-{}-{}", tool.id, now_ms() as u64),
            tool_id: tool.id.to_string(),
            action: None,
            title: None,
            subtitle: None,
            os,
            method: HistoryMethod::ManualDownload,
            status: HistoryStatus::Opened,
            progress: 100,
            phase: InstallPhase::Completed,
            message: "เปิดลิงก์ดาวน์โหลดทางการแล้ว".to_string(),
            transferred_text: None,
            timestamp: now_iso_string(),
            logs: None,
        }]);
    };

    let perform_script_download = move |req: ScriptDownloadRequest| {
        trigger_text_download(&req.filename, &req.content);
        append_history(vec![DownloadHistoryEntry {
            id: format!("script-{}-{}", req.os.as_str(), now_ms() as u64),
            tool_id: "mit-batch-script".to_string(),
            action: None,
            title: Some(format!("สคริปต์ติดตั้ง {}", req.filename)),
            subtitle: Some(format!("{} โปรแกรม · {}", req.tool_count, req.shell_label)),
            os: req.os,
            method: HistoryMethod::ScriptDownload,
            status: HistoryStatus::Opened,
            progress: 100,
            phase: InstallPhase::Completed,
            message: format!("ดาวน์โหลดไฟล์ {} แล้ว", req.filename),
            transferred_text: None,
            timestamp: now_iso_string(),
            logs: None,
        }]);
    };

    let handle_request_tool_download = Callback::new(move |(tool, os): (&'static ITTool, PlatformOS)| {
        if is_os_mismatched(os, host_os.get_untracked()) {
            os_mismatch_req.set(Some(OsMismatchRequest {
                target_os: os,
                action: OsMismatchAction::ToolDownload {
                    tool_id: tool.id.to_string(),
                    os,
                    label: format!("ดาวน์โหลดตัวติดตั้ง {}", tool.name),
                },
            }));
            return;
        }
        perform_tool_download(tool.id, os);
    });

    let handle_request_script_download = Callback::new(move |req: ScriptDownloadRequest| {
        if is_os_mismatched(req.os, host_os.get_untracked()) {
            os_mismatch_req.set(Some(OsMismatchRequest {
                target_os: req.os,
                action: OsMismatchAction::ScriptDownload {
                    filename: req.filename,
                    shell_label: req.shell_label,
                    content: req.content,
                    os: req.os,
                    tool_count: req.tool_count,
                },
            }));
            return;
        }
        perform_script_download(req);
    });

    let handle_request_syscheck_download = Callback::new(move |req: SysCheckDownloadRequest| {
        if is_os_mismatched(req.os, host_os.get_untracked()) {
            os_mismatch_req.set(Some(OsMismatchRequest {
                target_os: req.os,
                action: OsMismatchAction::SystemCheckScriptDownload {
                    filename: req.filename,
                    shell_label: req.shell_label,
                    content: req.content,
                    os: req.os,
                },
            }));
            return;
        }
        trigger_text_download(&req.filename, &req.content);
    });

    let handle_request_native_install = Callback::new(move |(tool_ids, open_downloads): (Vec<String>, bool)| {
        if !is_native || tool_ids.is_empty() {
            return;
        }
        let valid_only: Vec<String> = tool_ids
            .into_iter()
            .filter(|id| find_tool(id).is_some())
            .collect();
        let filtered = filter_enqueueable_tool_ids(&valid_only, &install_job.get_untracked());
        if filtered.is_empty() {
            return;
        }
        let sel = selected_os.get_untracked();
        if is_os_mismatched(sel, host_os.get_untracked()) {
            os_mismatch_req.set(Some(OsMismatchRequest {
                target_os: sel,
                action: OsMismatchAction::NativeInstall {
                    tool_ids: filtered,
                    open_downloads,
                },
            }));
            return;
        }
        worker.update_value(|ws| ws.pending_open_downloads = open_downloads);
        pending_install_ids.set(Some(filtered));
    });

    let handle_request_native_uninstall = Callback::new(move |tool_id: String| {
        if !is_native {
            return;
        }
        if is_tool_active_or_queued_in_job(&install_job.get_untracked(), &tool_id) {
            return;
        }
        let Some(tool) = find_tool(&tool_id) else { return };
        let sel = selected_os.get_untracked();
        if is_os_mismatched(sel, host_os.get_untracked()) {
            os_mismatch_req.set(Some(OsMismatchRequest {
                target_os: sel,
                action: OsMismatchAction::NativeUninstall { tool_id },
            }));
            return;
        }
        if !get_tool_uninstall_policy(tool, sel).can_auto_uninstall {
            return;
        }
        is_system_check_open.set(false);
        pending_uninstall_id.set(Some(tool_id));
    });

    let handle_confirm_native_install = Callback::new(move |confirmed_ids: Vec<String>| {
        let open_dl = worker
            .try_update_value(|ws| {
                let prev = ws.pending_open_downloads;
                ws.pending_open_downloads = false;
                prev
            })
            .unwrap_or(false)
            || confirmed_ids.len() > 1;
        pending_install_ids.set(None);
        enqueue_install_ids.run((confirmed_ids, open_dl));
    });

    let handle_confirm_native_uninstall = Callback::new(move |(tool_id, deep_clean): (String, bool)| {
        pending_uninstall_id.set(None);
        enqueue_tasks.run((
            vec![QueuedInstallTask {
                tool_id,
                action: InstallAction::Uninstall,
                deep_clean,
            }],
            true,
        ));
    });

    let handle_cancel_all = Callback::new(move |_: ()| {
        let (has_active, removed_count) = worker
            .try_update_value(|ws| {
                ws.cancel_all_requested = true;
                let count = ws.pending_queue.len();
                ws.pending_queue.clear();
                (ws.active_tool_id.is_some(), count)
            })
            .unwrap_or((false, 0));
        let now_iso = now_iso_string();
        let mut cancelled_ids = Vec::new();
        install_job.update(|prev| {
            let (next, c_ids) = cancel_all_pending_in_job(prev, &now_iso);
            *prev = next;
            cancelled_ids = c_ids;
        });
        if !cancelled_ids.is_empty() || removed_count > 0 {
            let target_os = host_os
                .get_untracked()
                .to_platform_os()
                .unwrap_or_else(|| selected_os.get_untracked());
            let snapshot = install_job.get_untracked();
            let entries: Vec<DownloadHistoryEntry> = cancelled_ids
                .iter()
                .filter_map(|id| build_history_entry_for_tool(&snapshot, id, target_os, &now_iso))
                .collect();
            append_history(entries);
        }
        if has_active {
            spawn_local(async move {
                let _ = cancel_install().await;
            });
        }
    });

    let handle_cancel_tool = Callback::new(move |tool_id: String| {
        let is_active = worker.with_value(|ws| ws.active_tool_id.as_deref() == Some(tool_id.as_str()));
        if is_active {
            spawn_local(async move {
                let _ = cancel_install().await;
            });
            return;
        }
        worker.update_value(|ws| ws.pending_queue.retain(|t| t.tool_id != tool_id));
        let now_iso = now_iso_string();
        let mut removed = false;
        install_job.update(|prev| {
            let (next, r) = cancel_queued_tool_in_job(prev, &tool_id, &now_iso);
            *prev = next;
            removed = r;
        });
        if removed {
            let target_os = host_os
                .get_untracked()
                .to_platform_os()
                .unwrap_or_else(|| selected_os.get_untracked());
            let snapshot = install_job.get_untracked();
            if let Some(entry) =
                build_history_entry_for_tool(&snapshot, &tool_id, target_os, &now_iso)
            {
                append_history(vec![entry]);
            }
        }
    });

    let handle_mismatch_proceed = Callback::new(move |req: OsMismatchRequest| match req.action {
        OsMismatchAction::SwitchOS { target_os } => {
            worker.update_value(|ws| ws.has_saved_os_pref = true);
            selected_os.set(target_os);
        }
        OsMismatchAction::ToolDownload { tool_id, os, .. } => {
            perform_tool_download(&tool_id, os);
        }
        OsMismatchAction::ScriptDownload {
            filename,
            shell_label,
            content,
            os,
            tool_count,
        } => {
            perform_script_download(ScriptDownloadRequest {
                filename,
                shell_label,
                content,
                os,
                tool_count,
            });
        }
        OsMismatchAction::SystemCheckScriptDownload {
            filename, content, ..
        } => {
            trigger_text_download(&filename, &content);
        }
        _ => {}
    });

    let handle_mismatch_switch_host = Callback::new(move |req: OsMismatchRequest| {
        let Some(hp) = host_os.get_untracked().to_platform_os() else {
            return;
        };
        worker.update_value(|ws| ws.has_saved_os_pref = true);
        selected_os.set(hp);
        match req.action {
            OsMismatchAction::NativeInstall {
                tool_ids,
                open_downloads,
            } => {
                let compat: Vec<String> = tool_ids
                    .into_iter()
                    .filter(|id| {
                        find_tool(id)
                            .map(|t| can_auto_install_tool_on_os(t, hp))
                            .unwrap_or(false)
                    })
                    .collect();
                let enq = filter_enqueueable_tool_ids(&compat, &install_job.get_untracked());
                if !enq.is_empty() {
                    worker.update_value(|ws| ws.pending_open_downloads = open_downloads);
                    pending_install_ids.set(Some(enq));
                }
            }
            OsMismatchAction::NativeUninstall { tool_id } => {
                if let Some(tool) = find_tool(&tool_id) {
                    if get_tool_uninstall_policy(tool, hp).can_auto_uninstall {
                        pending_uninstall_id.set(Some(tool_id));
                    }
                }
            }
            _ => {}
        }
    });

    let handle_apply_scan = Callback::new(move |payload: ApplyScanPayload| {
        installed_ids.set(payload.installed_ids);
        installed_versions.set(payload.versions);
        last_scanned_at.set(Some(payload.scanned_at));
        if let Some(det) = payload.detected_os {
            host_os.set(match det {
                PlatformOS::Windows => DetectedHostOS::Windows,
                PlatformOS::Macos => DetectedHostOS::Macos,
            });
            if !worker.with_value(|ws| ws.has_saved_os_pref) {
                selected_os.set(det);
            }
        }
    });

    let handle_open_system_check = Callback::new(move |_: ()| {
        if pending_uninstall_id.get_untracked().is_some()
            || pending_install_ids.get_untracked().is_some()
            || os_mismatch_req.get_untracked().is_some()
        {
            return;
        }
        is_script_modal_open.set(false);
        is_system_check_open.set(true);
    });

    let handle_open_script_builder = Callback::new(move |_: ()| {
        if pending_uninstall_id.get_untracked().is_some()
            || pending_install_ids.get_untracked().is_some()
            || os_mismatch_req.get_untracked().is_some()
        {
            return;
        }
        is_system_check_open.set(false);
        is_script_modal_open.set(true);
    });

    let handle_run_native_scan = Callback::new(move |_: ()| {
        if is_native {
            trigger_native_scan.run(());
            trigger_update_check.run(());
        } else {
            handle_open_system_check.run(());
        }
    });

    let handle_reset_home = Callback::new(move |_: ()| {
        active_view.set(ActiveView::Catalog);
        active_category.set(ToolCategoryId::All);
        complexity_filter.set(None);
        status_filter.set(InstallStatusFilter::All);
        selected_tool_id.set(None);
        search_query.set(String::new());
    });

    let handle_select_category = Callback::new(move |cat: ToolCategoryId| {
        active_view.set(ActiveView::Catalog);
        active_category.set(cat);
        selected_tool_id.set(None);
    });

    let handle_open_downloads = Callback::new(move |_: ()| {
        active_view.set(ActiveView::Downloads);
        selected_tool_id.set(None);
        scroll_to_top();
    });

    let handle_select_tool = Callback::new(move |tid: String| {
        selected_tool_id.set(Some(tid));
        scroll_to_top();
    });

    let handle_toggle_favorite = Callback::new(move |tid: String| {
        favorites.update(|list| *list = toggle_id_in_list(list, &tid));
    });

    let handle_toggle_installed = Callback::new(move |tid: String| {
        installed_ids.update(|list| *list = toggle_id_in_list(list, &tid));
    });

    let handle_toggle_queue = Callback::new(move |tid: String| {
        let was_in = queue_ids.with_untracked(|list| list.iter().any(|x| x == &tid));
        queue_ids.update(|list| *list = toggle_id_in_list(list, &tid));
        if let Some(tool) = find_tool(&tid) {
            let msg = if was_in {
                format!("นำ {} ออกจากคิวสคริปต์แล้ว", tool.name)
            } else {
                format!("เพิ่ม {} เข้าคิวสคริปต์แล้ว", tool.name)
            };
            show_toast.run((ToastKind::Info, msg));
        }
    });

    let handle_remove_from_queue = Callback::new(move |tid: String| {
        queue_ids.update(|list| list.retain(|item| item != &tid));
    });

    let handle_apply_starter_pack_open = Callback::new(move |pack_id: &'static str| {
        if let Some(pack) = STARTER_PACKS.iter().find(|p| p.id == pack_id) {
            queue_ids.set(pack.tool_ids.iter().map(|s| s.to_string()).collect());
            show_toast.run((
                ToastKind::Success,
                format!("โหลดชุด \"{}\" ({} โปรแกรม) เข้าคิวแล้ว", pack.name, pack.tool_ids.len()),
            ));
            handle_open_script_builder.run(());
        }
    });

    let handle_apply_starter_pack_only = Callback::new(move |(pack_id, append): (&'static str, bool)| {
        if let Some(pack) = STARTER_PACKS.iter().find(|p| p.id == pack_id) {
            let incoming: Vec<String> = pack.tool_ids.iter().map(|s| s.to_string()).collect();
            if append {
                queue_ids.update(|q| *q = merge_queue_ids(q, &incoming));
            } else {
                queue_ids.set(incoming);
            }
            show_toast.run((
                ToastKind::Success,
                format!(
                    "{} \"{}\" แล้ว",
                    if append { "เพิ่มชุด" } else { "โหลดชุด" },
                    pack.name
                ),
            ));
        }
    });

    let handle_import_custom_pack = Callback::new(move |(ids, append, name): (Vec<String>, bool, Option<String>)| {
        let count = ids.len();
        if append {
            queue_ids.update(|q| *q = merge_queue_ids(q, &ids));
        } else {
            queue_ids.set(ids);
        }
        let label = name.unwrap_or_else(|| "Custom Pack".to_string());
        show_toast.run((
            ToastKind::Success,
            format!("นำเข้าโปรไฟล์ \"{label}\" ({count} โปรแกรม) เรียบร้อยแล้ว"),
        ));
    });

    view! {
        <div class="min-h-screen flex bg-[#F7F8FA] text-[#0F172A] dark:bg-[#0B0F17] dark:text-[#F8FAFC]">
            <Sidebar
                active_category=active_category.into()
                active_view=active_view.into()
                category_counts=category_counts
                selected_os=selected_os.into()
                host_os=host_os.into()
                installed_count=installed_count
                total_tools_count=IT_TOOLS.len()
                queue_count=queue_count
                install_job=install_job.into()
                download_history_count=history_count
                available_updates_count=available_updates_count
                is_checking_updates=is_checking_updates.into()
                is_auto_scanning=is_auto_scanning.into()
                is_open_mobile=is_mobile_sidebar_open.into()
                desktop_shortcut_supported=desktop_shortcut_supported.into()
                desktop_shortcut_exists=desktop_shortcut_exists.into()
                on_create_desktop_shortcut=handle_create_desktop_shortcut
                on_select_category=handle_select_category
                on_select_os=handle_request_select_os
                on_switch_to_host=handle_switch_to_host
                on_open_downloads=handle_open_downloads
                on_open_script_builder=handle_open_script_builder
                on_open_system_check=handle_open_system_check
                on_open_compliance=Callback::new(move |_| is_compliance_modal_open.set(true))
                on_close_mobile=Callback::new(move |_| is_mobile_sidebar_open.set(false))
                on_reset_home=handle_reset_home
            />

            <div class="flex-1 min-w-0 flex flex-col">
                <header class="h-14 sticky top-0 z-30 bg-white/95 dark:bg-[#111827]/95 backdrop-blur-xs border-b border-slate-200 dark:border-slate-800 px-4 sm:px-6 flex items-center justify-between gap-4">
                    <div class="flex items-center gap-2.5 min-w-0">
                        <button
                            type="button"
                            on:click=move |_| is_mobile_sidebar_open.set(true)
                            aria-label="เปิดเมนูหมวดหมู่"
                            class="lg:hidden p-2 -ml-2 text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-white rounded-lg cursor-pointer"
                        >
                            <UiIcon name="menu" class="w-5 h-5" />
                        </button>

                        <nav aria-label="ตำแหน่งหน้าปัจจุบัน" class="flex items-center gap-1 text-sm min-w-0">
                            <button
                                type="button"
                                on:click=move |_| handle_reset_home.run(())
                                class="px-2 py-1.5 -ml-2 rounded-lg font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 hover:bg-slate-100 dark:hover:bg-slate-800/70 transition-colors whitespace-nowrap shrink-0 cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600"
                            >
                                "MIT"
                            </button>
                            {move || {
                                let sel_tool = selected_tool_id.get().and_then(|id| find_tool(&id));
                                let view_kind = active_view.get();
                                if let Some(tool) = sel_tool {
                                    view! {
                                        <>
                                            <UiIcon name="chevron-right" class="w-4 h-4 text-slate-400 shrink-0" />
                                            <button
                                                type="button"
                                                on:click=move |_| selected_tool_id.set(None)
                                                class="hidden sm:inline px-1.5 py-1.5 rounded-lg text-slate-500 dark:text-slate-400 hover:text-slate-900 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800/70 transition-colors whitespace-nowrap shrink-0 cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600"
                                            >
                                                {if view_kind == ActiveView::Downloads { "การดาวน์โหลดและการติดตั้ง" } else { tool.category_label }}
                                            </button>
                                            <UiIcon name="chevron-right" class="hidden sm:inline w-4 h-4 text-slate-400 shrink-0" />
                                            <span class="font-medium text-slate-900 dark:text-white truncate">{tool.name}</span>
                                        </>
                                    }.into_any()
                                } else if view_kind == ActiveView::Downloads {
                                    view! {
                                        <>
                                            <UiIcon name="chevron-right" class="hidden sm:inline w-4 h-4 text-slate-400 shrink-0" />
                                            <span class="hidden sm:inline text-slate-600 dark:text-slate-300 truncate">"การดาวน์โหลดและการติดตั้ง"</span>
                                        </>
                                    }.into_any()
                                } else {
                                    view! {
                                        <>
                                            <UiIcon name="chevron-right" class="hidden sm:inline w-4 h-4 text-slate-400 shrink-0" />
                                            <span class="hidden sm:inline text-slate-600 dark:text-slate-300 truncate">{current_category_label.get()}</span>
                                        </>
                                    }.into_any()
                                }
                            }}
                        </nav>
                    </div>

                    <div class="flex items-center gap-2 sm:gap-2.5 flex-1 sm:flex-initial justify-end min-w-0">
                        {move || {
                            let job = install_job.get();
                            if !job.is_running {
                                return view! { <span /> }.into_any();
                            }
                            let active_name = job
                                .current_tool_id
                                .as_deref()
                                .and_then(|id| find_tool(id).map(|t| t.name).or(Some(id)))
                                .unwrap_or("กำลังติดตั้ง");
                            let wait = get_waiting_queue_count(&job);
                            view! {
                                <button
                                    type="button"
                                    data-testid="header-install-progress-pill"
                                    on:click=move |_| handle_open_downloads.run(())
                                    class="hidden md:inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-semibold rounded-lg bg-blue-50 text-blue-700 border border-blue-200 dark:bg-blue-950/60 dark:text-blue-300 dark:border-blue-800 hover:bg-blue-100 dark:hover:bg-blue-900/50 transition-colors whitespace-nowrap shrink-0 cursor-pointer"
                                >
                                    <UiIcon name="loader" class="w-3.5 h-3.5 animate-spin shrink-0" />
                                    <span class="max-w-[160px] truncate">
                                        {if wait > 0 { format!("{active_name} (+{wait} คิว)") } else { active_name.to_string() }}
                                    </span>
                                    <span class="font-mono tabular-nums">{format!("· {}%", job.overall_progress)}</span>
                                </button>
                            }.into_any()
                        }}

                        {move || {
                            let sel = selected_os.get();
                            let host = host_os.get();
                            if !is_os_mismatched(sel, host) || host.to_platform_os().is_none() {
                                return view! { <span /> }.into_any();
                            }
                            let host_label = get_os_display_name(host);
                            let sel_label = get_os_display_name(match sel { PlatformOS::Windows => DetectedHostOS::Windows, PlatformOS::Macos => DetectedHostOS::Macos });
                            view! {
                                <button
                                    type="button"
                                    data-testid="header-os-mismatch-pill"
                                    on:click=move |_| handle_switch_to_host.run(())
                                    title=format!("คลิกเพื่อสลับกลับเป็นโหมด {host_label}")
                                    class="hidden xl:inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-semibold rounded-lg bg-amber-50 text-amber-900 border border-amber-200 dark:bg-amber-950/45 dark:text-amber-200 dark:border-amber-900/70 hover:bg-amber-100 dark:hover:bg-amber-900/50 transition-colors whitespace-nowrap shrink-0 cursor-pointer"
                                >
                                    <UiIcon name="alert-triangle" class="w-3.5 h-3.5 text-amber-600 dark:text-amber-400 shrink-0" />
                                    <span>{format!("โหมด {sel_label} ≠ เครื่อง {host_label}")}</span>
                                </button>
                            }.into_any()
                        }}

                        <div class="relative flex-1 max-w-[215px] sm:flex-initial sm:w-56 md:w-64">
                            <UiIcon name="search" class="w-4 h-4 text-slate-400 absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none" />
                            <label for="global-tool-search" class="sr-only">"ค้นหาโปรแกรมหรือคำสั่ง"</label>
                            <input
                                node_ref=search_input_ref
                                id="global-tool-search"
                                type="search"
                                prop:value=move || search_query.get()
                                on:input=move |ev| {
                                    let val = event_target_value(&ev);
                                    let has_text = !val.trim().is_empty();
                                    search_query.set(val);
                                    if has_text {
                                        active_view.set(ActiveView::Catalog);
                                        if selected_tool_id.get_untracked().is_some() {
                                            selected_tool_id.set(None);
                                        }
                                    }
                                }
                                placeholder="ค้นหาโปรแกรม หรือคำสั่ง... (/)"
                                class="w-full pl-9 pr-3 py-1.5 text-sm rounded-lg bg-slate-100/90 dark:bg-slate-800/90 border border-transparent focus:border-blue-500 focus:bg-white dark:focus:bg-slate-900 text-slate-900 dark:text-white placeholder:text-slate-400 focus:outline-none transition-colors"
                            />
                        </div>

                        <button
                            type="button"
                            data-testid="theme-toggle-btn"
                            on:click=move |_| is_dark.update(|v| *v = !*v)
                            aria-label=move || if is_dark.get() { "เปลี่ยนเป็นโหมดสว่าง" } else { "เปลี่ยนเป็นโหมดมืด" }
                            title=move || if is_dark.get() { "สลับเป็นโหมดสว่าง (Light Mode)" } else { "สลับเป็นโหมดมืด (Dark Mode)" }
                            class=move || format!(
                                "inline-flex items-center justify-center p-2 rounded-lg border transition-colors cursor-pointer shrink-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600 {}",
                                if is_dark.get() {
                                    "bg-slate-800/95 border-slate-600 text-slate-100 hover:bg-slate-700 hover:border-amber-400/70"
                                } else {
                                    "bg-white border-slate-300 text-slate-800 hover:bg-slate-100 hover:border-slate-400"
                                }
                            )
                        >
                            {move || if is_dark.get() {
                                view! { <UiIcon name="sun" class="w-4 h-4 text-amber-400 shrink-0" /> }.into_any()
                            } else {
                                view! { <UiIcon name="moon" class="w-4 h-4 text-slate-700 shrink-0" /> }.into_any()
                            }}
                        </button>

                        <button
                            type="button"
                            on:click=move |_| handle_open_script_builder.run(())
                            class="hidden sm:inline-flex items-center gap-1.5 px-3.5 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors whitespace-nowrap shrink-0 cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                        >
                            <UiIcon name="terminal-square" class="w-3.5 h-3.5" />
                            <span>"สคริปต์ติดตั้ง"</span>
                            <span class="font-mono tabular-nums text-blue-100">{move || format!("({})", queue_ids.get().len())}</span>
                        </button>
                    </div>
                </header>

                <main class="flex-1">
                    {move || {
                        if let Some(tool) = selected_tool_id.get().and_then(|id| find_tool(&id)) {
                            view! {
                                <ToolDetailView
                                    tool=tool
                                    selected_os=selected_os.into()
                                    favorites=favorites.into()
                                    installed_ids=installed_ids.into()
                                    installed_versions=installed_versions.into()
                                    available_updates=available_updates.into()
                                    is_checking_updates=is_checking_updates.into()
                                    queue_ids=queue_ids.into()
                                    can_native_install=is_native
                                    install_job=install_job.into()
                                    on_back=Callback::new(move |_| selected_tool_id.set(None))
                                    on_select_os=handle_request_select_os
                                    on_toggle_favorite=handle_toggle_favorite
                                    on_toggle_installed=handle_toggle_installed
                                    on_toggle_queue=handle_toggle_queue
                                    on_native_install_tool=Callback::new(move |id: String| {
                                        handle_request_native_install.run((vec![id], false));
                                    })
                                    on_request_uninstall_tool=handle_request_native_uninstall
                                    on_cancel_tool=handle_cancel_tool
                                    on_open_compliance=Callback::new(move |_| is_compliance_modal_open.set(true))
                                    on_request_download_link=handle_request_tool_download
                                    on_open_downloads=handle_open_downloads
                                />
                            }.into_any()
                        } else if active_view.get() == ActiveView::Downloads {
                            view! {
                                <DownloadsView
                                    selected_os=selected_os.into()
                                    host_os=host_os.into()
                                    can_native_install=is_native
                                    is_auto_scanning=is_auto_scanning.into()
                                    installed_ids=installed_ids.into()
                                    installed_versions=installed_versions.into()
                                    available_updates=available_updates.into()
                                    is_checking_updates=is_checking_updates.into()
                                    has_checked_updates=has_checked_updates.into()
                                    update_check_error=update_check_error.into()
                                    queue_ids=queue_ids.into()
                                    install_job=install_job.into()
                                    history=download_history.into()
                                    on_run_scan=handle_run_native_scan
                                    on_dismiss_update_error=Callback::new(move |_| update_check_error.set(None))
                                    on_open_tool=handle_select_tool
                                    on_native_install_tools=Callback::new(move |ids: Vec<String>| {
                                        handle_request_native_install.run((ids, true));
                                    })
                                    on_request_uninstall_tool=handle_request_native_uninstall
                                    on_request_manual_download=handle_request_tool_download
                                    on_cancel_install=handle_cancel_all
                                    on_cancel_tool=handle_cancel_tool
                                    on_remove_from_queue=handle_remove_from_queue
                                    on_clear_queue=Callback::new(move |_| queue_ids.set(Vec::new()))
                                    on_open_script_builder=handle_open_script_builder
                                    on_remove_history_entry=Callback::new(move |eid: String| {
                                        download_history.update(|list| list.retain(|e| e.id != eid));
                                    })
                                    on_clear_history=Callback::new(move |_| download_history.set(Vec::new()))
                                    on_switch_to_host=handle_switch_to_host
                                    on_browse_catalog=handle_reset_home
                                />
                            }.into_any()
                        } else {
                            view! {
                                <CatalogView
                                    active_category=active_category.into()
                                    category_label=current_category_label
                                    tools=filtered_tools
                                    selected_os=selected_os.into()
                                    search_query=search_query.into()
                                    complexity_filter=complexity_filter.into()
                                    status_filter=status_filter.into()
                                    hide_unsupported_os=hide_unsupported_os.into()
                                    favorites=favorites.into()
                                    installed_ids=installed_ids.into()
                                    installed_versions=installed_versions.into()
                                    available_updates=available_updates.into()
                                    queue_ids=queue_ids.into()
                                    on_select_tool=handle_select_tool
                                    on_select_complexity=Callback::new(move |v| complexity_filter.set(v))
                                    on_select_status=Callback::new(move |v| status_filter.set(v))
                                    on_toggle_hide_unsupported_os=Callback::new(move |_| hide_unsupported_os.update(|v| *v = !*v))
                                    on_search_all_categories=Callback::new(move |_| active_category.set(ToolCategoryId::All))
                                    on_toggle_favorite=handle_toggle_favorite
                                    on_toggle_queue=handle_toggle_queue
                                    on_apply_starter_pack=handle_apply_starter_pack_open
                                    on_open_script_builder=handle_open_script_builder
                                    on_clear_search=handle_reset_home
                                />
                            }.into_any()
                        }
                    }}
                </main>
            </div>

            <ScriptBuilderModal
                is_open=is_script_modal_open.into()
                selected_os=selected_os.into()
                host_os=host_os.into()
                queue_ids=queue_ids.into()
                installed_ids=installed_ids.into()
                available_update_ids=available_update_ids_opt
                can_native_install=is_native
                install_job=install_job.into()
                on_close=Callback::new(move |_| is_script_modal_open.set(false))
                on_select_os=handle_request_select_os
                on_switch_to_host=handle_switch_to_host
                on_remove_from_queue=handle_remove_from_queue
                on_clear_queue=Callback::new(move |_| queue_ids.set(Vec::new()))
                on_apply_starter_pack=handle_apply_starter_pack_only
                on_import_pack=handle_import_custom_pack
                on_export_pack_notice=Callback::new(move |count: usize| {
                    show_toast.run((
                        ToastKind::Success,
                        format!("ส่งออกโปรไฟล์ mit-lab-pack.mitpack.json ({count} โปรแกรม) แล้ว"),
                    ));
                })
                on_native_install_batch=Callback::new(move |ids: Vec<String>| {
                    let open_dl = ids.len() > 1;
                    handle_request_native_install.run((ids, open_dl));
                })
                on_request_script_download=handle_request_script_download
                on_open_downloads=handle_open_downloads
                on_cancel_install=handle_cancel_all
            />

            <SystemCheckModal
                is_open=is_system_check_open.into()
                selected_os=selected_os.into()
                host_os=host_os.into()
                installed_ids=installed_ids.into()
                installed_versions=installed_versions.into()
                last_scanned_at=last_scanned_at.into()
                is_auto_scanning=is_auto_scanning.into()
                is_native_bridge=is_native
                doctor_report=doctor_report.into()
                is_running_doctor=is_running_doctor.into()
                on_run_doctor=trigger_env_doctor
                on_close=Callback::new(move |_| is_system_check_open.set(false))
                on_select_os=handle_request_select_os
                on_switch_to_host=handle_switch_to_host
                on_request_script_download=handle_request_syscheck_download
                on_run_native_scan=handle_run_native_scan
                on_apply_scan_result=handle_apply_scan
                on_toggle_installed=handle_toggle_installed
                on_clear_installed=Callback::new(move |_| {
                    installed_ids.set(Vec::new());
                    installed_versions.set(HashMap::new());
                    last_scanned_at.set(None);
                })
                on_add_missing_to_queue=Callback::new(move |missing_ids: Vec<String>| {
                    queue_ids.update(|q| {
                        for id in missing_ids {
                            if !q.iter().any(|x| x == &id) {
                                q.push(id);
                            }
                        }
                    });
                    is_script_modal_open.set(true);
                })
                on_open_tool=handle_select_tool
            />

            <DesktopShortcutPromptModal
                is_open=is_shortcut_prompt_open.into()
                on_confirm=handle_confirm_shortcut_prompt
                on_dismiss=handle_dismiss_shortcut_prompt
            />

            <InstallConsentModal
                pending_tool_ids=pending_install_ids.into()
                installed_ids=installed_ids.into()
                selected_os=selected_os.into()
                host_os=host_os.into()
                is_appending_to_queue=is_job_running_sig
                on_cancel=Callback::new(move |_| {
                    worker.update_value(|ws| ws.pending_open_downloads = false);
                    pending_install_ids.set(None);
                })
                on_confirm=handle_confirm_native_install
                on_open_compliance=Callback::new(move |_| is_compliance_modal_open.set(true))
            />

            <UninstallConfirmModal
                pending_tool_id=pending_uninstall_id.into()
                installed_versions=installed_versions.into()
                selected_os=selected_os.into()
                host_os=host_os.into()
                is_appending_to_queue=is_job_running_sig
                on_cancel=Callback::new(move |_| pending_uninstall_id.set(None))
                on_confirm=handle_confirm_native_uninstall
            />

            <OSMismatchConfirmModal
                request=os_mismatch_req.into()
                host_os=host_os.into()
                on_close=Callback::new(move |_| os_mismatch_req.set(None))
                on_confirm_proceed=handle_mismatch_proceed
                on_switch_to_host=handle_mismatch_switch_host
            />

            <ComplianceModal
                is_open=is_compliance_modal_open.into()
                on_close=Callback::new(move |_| is_compliance_modal_open.set(false))
            />

            {move || toast_notice.get().map(|notice| {
                let (cls, icon) = match notice.kind {
                    ToastKind::Success => (
                        "bg-emerald-950/95 text-emerald-100 border-emerald-700/80",
                        "check-circle",
                    ),
                    ToastKind::Warn => (
                        "bg-amber-950/95 text-amber-100 border-amber-700/80",
                        "alert-triangle",
                    ),
                    ToastKind::Info => (
                        "bg-slate-900/95 text-slate-100 border-slate-700/80",
                        "info",
                    ),
                };
                view! {
                    <div
                        role="status"
                        aria-live="polite"
                        data-testid="app-toast-notice"
                        class=format!("fixed bottom-5 right-5 z-[80] max-w-sm px-4 py-3 rounded-xl border shadow-xl backdrop-blur-xs flex items-center gap-2.5 text-xs font-medium {cls}")
                    >
                        <UiIcon name=icon class="w-4 h-4 shrink-0" />
                        <span class="leading-snug">{notice.text}</span>
                        <button
                            type="button"
                            on:click=move |_| toast_notice.set(None)
                            aria-label="ปิดการแจ้งเตือน"
                            class="p-1 -mr-1 rounded opacity-75 hover:opacity-100 cursor-pointer shrink-0"
                        >
                            <UiIcon name="x" class="w-3.5 h-3.5" />
                        </button>
                    </div>
                }
            })}
        </div>
    }
}
