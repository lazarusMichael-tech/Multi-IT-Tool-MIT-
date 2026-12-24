use std::collections::{HashMap, HashSet};
use leptos::prelude::*;
use mit_core::catalog_data::{find_tool, IT_TOOLS};
use mit_core::install_progress::{
    format_relative_time_thai_with_offset, get_install_phase_label, get_os_display_name,
    get_platform_display_name, is_os_mismatched,
};
use mit_core::install_queue::{
    get_waiting_queue_count, get_waiting_queue_position, is_tool_active_or_queued_in_job,
};
use mit_core::toolkit_logic::can_auto_install_tool_on_os;
use mit_core::types::{
    DetectedHostOS, DownloadHistoryEntry, HistoryMethod, HistoryStatus, ITTool, InstallAction,
    InstallJobState, InstallPhase, InstallStatus, PlatformOS, ToolInstallProgress, ToolUpdateInfo,
};
use mit_core::uninstall_policy::get_tool_uninstall_policy;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use crate::bridge::{
    copy_to_clipboard, doc, local_tz_offset_minutes_for_iso, now_ms, schedule_interval,
    schedule_timeout, IntervalHandle, TimeoutHandle,
};
use crate::icons::{EmblemSize, PlatformIcon, ToolEmblem, UiIcon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistoryFilter {
    All,
    Completed,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct OverallJobSnap {
    is_running: bool,
    overall_progress: u8,
    waiting_count: usize,
    completed_count: usize,
    total_count: usize,
    has_failures: bool,
    status_message: String,
}

#[component]
pub fn DownloadsView(
    selected_os: Signal<PlatformOS>,
    host_os: Signal<DetectedHostOS>,
    can_native_install: bool,
    is_auto_scanning: Signal<bool>,
    installed_ids: Signal<Vec<String>>,
    installed_versions: Signal<HashMap<String, String>>,
    available_updates: Signal<HashMap<String, ToolUpdateInfo>>,
    is_checking_updates: Signal<bool>,
    has_checked_updates: Signal<bool>,
    update_check_error: Signal<Option<String>>,
    queue_ids: Signal<Vec<String>>,
    install_job: Signal<InstallJobState>,
    history: Signal<Vec<DownloadHistoryEntry>>,
    on_run_scan: Callback<()>,
    on_dismiss_update_error: Callback<()>,
    on_open_tool: Callback<String>,
    on_native_install_tools: Callback<Vec<String>>,
    on_request_uninstall_tool: Callback<String>,
    on_request_manual_download: Callback<(&'static ITTool, PlatformOS)>,
    on_cancel_install: Callback<()>,
    on_cancel_tool: Callback<String>,
    on_remove_from_queue: Callback<String>,
    on_clear_queue: Callback<()>,
    on_open_script_builder: Callback<()>,
    on_remove_history_entry: Callback<String>,
    on_clear_history: Callback<()>,
    on_switch_to_host: Callback<()>,
    on_browse_catalog: Callback<()>,
) -> impl IntoView {
    let history_filter = RwSignal::new(HistoryFilter::All);
    let open_menu_key = RwSignal::new(Option::<String>::None);
    let expanded_logs = RwSignal::new(HashSet::<String>::new());
    let is_installed_expanded = RwSignal::new(true);
    let copied_id = RwSignal::new(Option::<String>::None);
    let copy_timer: StoredValue<Option<TimeoutHandle>, LocalStorage> = StoredValue::new_local(None);
    let now_tick = RwSignal::new(now_ms() as i64);
    let rel_timer: StoredValue<Option<IntervalHandle>, LocalStorage> = StoredValue::new_local(
        schedule_interval(30_000, move || {
            let _ = now_tick.try_set(now_ms() as i64);
        }),
    );

    // Close open overflow menus on Escape (and clean up timers/listeners on unmount).
    {
        type KeydownCb = Closure<dyn Fn(web_sys::KeyboardEvent)>;
        let key_cb: StoredValue<Option<KeydownCb>, LocalStorage> =
            StoredValue::new_local(None);

        let remove_key_listener = move || {
            let _ = key_cb.try_update_value(|slot| {
                if let Some(cb) = slot.take() {
                    let _ = doc().remove_event_listener_with_callback(
                        "keydown",
                        cb.as_ref().unchecked_ref(),
                    );
                }
            });
        };

        Effect::new(move |_| {
            if open_menu_key.with(|k| k.is_some()) {
                let already = key_cb.try_with_value(|s| s.is_some()).unwrap_or(false);
                if !already {
                    let cb = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(
                        move |ev: web_sys::KeyboardEvent| {
                            if ev.key() == "Escape"
                                && open_menu_key
                                    .try_get_untracked()
                                    .flatten()
                                    .is_some()
                            {
                                ev.prevent_default();
                                let _ = open_menu_key.try_set(None);
                            }
                        },
                    );
                    let _ = doc()
                        .add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
                    let _ = key_cb.try_update_value(|s| *s = Some(cb));
                }
            } else {
                remove_key_listener();
            }
        });

        on_cleanup(move || {
            remove_key_listener();
            let _ = copy_timer.try_update_value(|slot| *slot = None);
            let _ = rel_timer.try_update_value(|slot| *slot = None);
        });
    }

    let copy_cli = move |tool: &'static ITTool, os: PlatformOS| {
        copy_to_clipboard(tool.downloads.get(os).cli_command);
        let id = tool.id.to_string();
        copied_id.set(Some(id.clone()));
        open_menu_key.set(None);
        let handle = schedule_timeout(1800, move || {
            if copied_id.try_get_untracked().flatten().as_deref() == Some(id.as_str()) {
                let _ = copied_id.try_set(None);
            }
        });
        let _ = copy_timer.try_update_value(|slot| *slot = handle);
    };

    let toggle_log = move |key: String| {
        expanded_logs.update(|set| {
            if !set.remove(&key) {
                set.insert(key);
            }
        });
        open_menu_key.set(None);
    };

    // Fine-grained memos: non-active sections NEVER re-render on progress percentage ticks.
    let is_job_running = Memo::new(move |_| install_job.with(|j| j.is_running));

    let active_target_ids = Memo::new(move |_| {
        install_job.with(|job| {
            if !job.target_tool_ids.is_empty() && (job.is_running || job.finished) {
                job.target_tool_ids
                    .iter()
                    .filter(|id| find_tool(id).is_some())
                    .cloned()
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        })
    });

    let in_flight_map = Memo::new(move |_| {
        install_job.with(|job| {
            let mut map = HashMap::<String, (InstallStatus, Option<usize>)>::new();
            if job.is_running {
                for id in &job.target_tool_ids {
                    if is_tool_active_or_queued_in_job(job, id) {
                        if let Some(item) = job.items_by_tool_id.get(id) {
                            let pos = get_waiting_queue_position(job, id);
                            map.insert(id.clone(), (item.status, pos));
                        }
                    }
                }
            }
            map
        })
    });

    let overall_snap = Memo::new(move |_| {
        install_job.with(|job| OverallJobSnap {
            is_running: job.is_running,
            overall_progress: job.overall_progress,
            waiting_count: get_waiting_queue_count(job),
            completed_count: job.completed_ids.len(),
            total_count: job.target_tool_ids.len(),
            has_failures: !job.failed.is_empty() || job.cancelled,
            status_message: job.status_message.clone().unwrap_or_else(|| {
                if job.is_running {
                    "กำลังติดตั้งโปรแกรม...".to_string()
                } else {
                    "ดำเนินการเสร็จสิ้น".to_string()
                }
            }),
        })
    });

    let pending_queue_tools = Memo::new(move |_| {
        let in_fl = in_flight_map.get();
        queue_ids.with(|q| {
            q.iter()
                .filter(|id| !in_fl.contains_key(*id))
                .filter_map(|id| find_tool(id))
                .collect::<Vec<&'static ITTool>>()
        })
    });

    let installed_tools_sorted = Memo::new(move |_| {
        let updates = available_updates.get();
        let mut list: Vec<&'static ITTool> = installed_ids.with(|inst| {
            inst.iter().filter_map(|id| find_tool(id)).collect()
        });
        list.sort_by_key(|t| usize::from(!updates.contains_key(t.id)));
        list
    });

    let updatable_tools = Memo::new(move |_| {
        let os = selected_os.get();
        let updates = available_updates.get();
        installed_tools_sorted.with(|list| {
            list.iter()
                .copied()
                .filter(|t| can_auto_install_tool_on_os(t, os) && updates.contains_key(t.id))
                .collect::<Vec<&'static ITTool>>()
        })
    });

    let remaining_installed_tools = Memo::new(move |_| {
        if !can_native_install {
            return installed_tools_sorted.get();
        }
        let upd_set: HashSet<&str> = updatable_tools.with(|u| u.iter().map(|t| t.id).collect());
        installed_tools_sorted.with(|list| {
            list.iter()
                .copied()
                .filter(|t| !upd_set.contains(t.id))
                .collect::<Vec<&'static ITTool>>()
        })
    });

    let filtered_history = Memo::new(move |_| {
        let hf = history_filter.get();
        history.with(|hist| {
            hist.iter()
                .filter(|item| match hf {
                    HistoryFilter::All => true,
                    HistoryFilter::Completed => {
                        matches!(item.status, HistoryStatus::Completed | HistoryStatus::Opened)
                    }
                    HistoryFilter::Failed => {
                        matches!(item.status, HistoryStatus::Failed | HistoryStatus::Cancelled)
                    }
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });

    view! {
        <div
            data-testid="downloads-view"
            class="max-w-6xl mx-auto px-5 sm:px-8 py-7 space-y-8"
            on:click=move |_| open_menu_key.set(None)
        >
            <div class="space-y-4">
                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                    <div class="space-y-1">
                        <h1 class="text-2xl sm:text-[28px] font-bold tracking-tight text-slate-900 dark:text-white">
                            "การดาวน์โหลดและการติดตั้ง"
                        </h1>
                        <p class="text-sm text-slate-600 dark:text-slate-400">
                            <span>
                                {move || {
                                    let snap = overall_snap.get();
                                    if snap.is_running {
                                        if snap.waiting_count > 0 {
                                            format!("กำลังดำเนินการ 1 รายการ · รอคิวทำต่อ {} รายการ ({}%)", snap.waiting_count, snap.overall_progress)
                                        } else {
                                            format!("กำลังดำเนินการ 1 รายการ ({}%)", snap.overall_progress)
                                        }
                                    } else {
                                        "ไม่มีรายการกำลังดาวน์โหลด".to_string()
                                    }
                                }}
                            </span>
                            <span class="mx-1.5" aria-hidden="true">"·"</span>
                            "รอคิว "
                            <span class="font-mono tabular-nums">{move || pending_queue_tools.with(|v| v.len())}</span>
                            " รายการ"
                            <span class="mx-1.5" aria-hidden="true">"·"</span>
                            "ติดตั้งแล้ว "
                            <span class="font-mono tabular-nums">{move || format!("{}/{}", installed_ids.with(|v| v.len()), IT_TOOLS.len())}</span>
                            " โปรแกรม"
                            {move || {
                                let checking = is_checking_updates.get();
                                let upd_count = updatable_tools.with(|v| v.len());
                                let checked = has_checked_updates.get();
                                let has_inst = installed_ids.with(|v| !v.is_empty());
                                if checking {
                                    view! {
                                        <>
                                            <span class="mx-1.5" aria-hidden="true">"·"</span>
                                            <span class="text-blue-600 dark:text-blue-400 font-medium">"กำลังตรวจสอบอัปเดต..."</span>
                                        </>
                                    }.into_any()
                                } else if upd_count > 0 {
                                    view! {
                                        <>
                                            <span class="mx-1.5" aria-hidden="true">"·"</span>
                                            <span class="text-blue-600 dark:text-blue-400 font-semibold">
                                                "มีอัปเดต "
                                                <span class="font-mono tabular-nums">{upd_count}</span>
                                                " โปรแกรม"
                                            </span>
                                        </>
                                    }.into_any()
                                } else if checked && has_inst {
                                    view! {
                                        <>
                                            <span class="mx-1.5" aria-hidden="true">"·"</span>
                                            <span class="text-emerald-700 dark:text-emerald-400 font-medium">"ทุกโปรแกรมเป็นเวอร์ชันล่าสุดแล้ว"</span>
                                        </>
                                    }.into_any()
                                } else {
                                    view! { <span /> }.into_any()
                                }
                            }}
                        </p>
                    </div>

                    <div class="flex flex-wrap items-center gap-2 shrink-0">
                        <button
                            type="button"
                            data-testid="downloads-scan-btn"
                            on:click=move |_| on_run_scan.run(())
                            disabled=move || is_auto_scanning.get() || is_checking_updates.get()
                            class="inline-flex items-center justify-center gap-2 px-4 py-2 text-xs sm:text-sm font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-60 transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                        >
                            {move || {
                                let busy = is_auto_scanning.get() || is_checking_updates.get();
                                view! {
                                    <UiIcon name="refresh" class=if busy { "w-4 h-4 shrink-0 animate-spin" } else { "w-4 h-4 shrink-0" } />
                                }
                            }}
                            <span>{move || if is_auto_scanning.get() || is_checking_updates.get() { "กำลังตรวจสอบ..." } else { "ตรวจสอบโปรแกรมในเครื่อง" }}</span>
                        </button>
                    </div>
                </div>

                <Show when=move || update_check_error.with(|e| e.is_some())>
                    {move || update_check_error.get().map(|err_msg| view! {
                        <div data-testid="downloads-update-error-banner" role="alert" class="px-4 py-3 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                            <div class="flex items-start sm:items-center gap-2.5 text-xs sm:text-sm text-amber-950 dark:text-amber-200">
                                <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
                                <span>{err_msg}</span>
                            </div>
                            <div class="flex items-center gap-2 shrink-0">
                                <button
                                    type="button"
                                    on:click=move |_| on_run_scan.run(())
                                    disabled=move || is_auto_scanning.get() || is_checking_updates.get()
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-white dark:bg-slate-900 border border-amber-300 dark:border-amber-800 text-amber-900 dark:text-amber-200 hover:bg-amber-100/70 dark:hover:bg-amber-900/40 disabled:opacity-50 whitespace-nowrap cursor-pointer"
                                >
                                    <UiIcon name="refresh" class="w-3.5 h-3.5" />
                                    <span>"ลองเช็กอีกครั้ง"</span>
                                </button>
                                <button
                                    type="button"
                                    on:click=move |_| on_dismiss_update_error.run(())
                                    aria-label="ปิดข้อความแจ้งเตือนอัปเดต"
                                    class="p-1.5 rounded-lg text-amber-800 dark:text-amber-300 hover:bg-amber-100 dark:hover:bg-amber-900/40 cursor-pointer"
                                >
                                    <UiIcon name="x" class="w-3.5 h-3.5" />
                                </button>
                            </div>
                        </div>
                    })}
                </Show>

                <Show when=move || is_os_mismatched(selected_os.get(), host_os.get())>
                    {move || {
                        let os = selected_os.get();
                        let host = host_os.get();
                        let host_label = get_os_display_name(host);
                        let selected_label = get_platform_display_name(os);
                        let can_switch_host = host.to_platform_os().is_some();
                        view! {
                            <div data-testid="downloads-os-mismatch-banner" class="px-4 py-3 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <div class="flex items-start sm:items-center gap-2.5 text-xs sm:text-sm text-amber-950 dark:text-amber-200">
                                    <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
                                    <span>
                                        "โหมดที่เลือกอยู่คือ "
                                        <strong>{selected_label}</strong>
                                        " ซึ่งไม่ตรงกับระบบของเครื่องนี้ ("
                                        <strong>{host_label}</strong>
                                        ")"
                                    </span>
                                </div>
                                {can_switch_host.then(|| view! {
                                    <button
                                        type="button"
                                        on:click=move |_| on_switch_to_host.run(())
                                        class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-white dark:bg-slate-900 border border-amber-300 dark:border-amber-800 text-amber-900 dark:text-amber-200 hover:bg-amber-100/70 dark:hover:bg-amber-900/40 whitespace-nowrap shrink-0 cursor-pointer"
                                    >
                                        {host.to_platform_os().map(|hp| view! { <PlatformIcon os=hp class="w-3.5 h-3.5" /> })}
                                        <span>{format!("สลับเป็นโหมด {host_label}")}</span>
                                    </button>
                                })}
                            </div>
                        }
                    }}
                </Show>
            </div>

            <Show when=move || !active_target_ids.with(|v| v.is_empty())>
                <section aria-labelledby="active-downloads-heading" class="space-y-3">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div class="flex flex-wrap items-baseline gap-x-2.5 gap-y-0.5">
                            <h2 id="active-downloads-heading" class="text-base font-semibold text-slate-900 dark:text-white">"กำลังดำเนินการ"</h2>
                            <Show when=move || overall_snap.with(|s| s.is_running && s.waiting_count > 0)>
                                <span class="text-xs text-slate-500 dark:text-slate-400">"ทำทีละโปรแกรมตามลำดับคิวเพื่อป้องกันไฟล์ขัดกัน"</span>
                            </Show>
                        </div>
                        <Show when=move || is_job_running.get()>
                            <button
                                type="button"
                                on:click=move |_| on_cancel_install.run(())
                                class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg border border-rose-200 dark:border-rose-900/80 text-rose-700 dark:text-rose-300 bg-rose-50/70 dark:bg-rose-950/35 hover:bg-rose-100 dark:hover:bg-rose-900/50 transition-colors cursor-pointer whitespace-nowrap"
                            >
                                <UiIcon name="square" class="w-3 h-3" />
                                <span>"ยกเลิกทั้งหมด"</span>
                            </button>
                        </Show>
                    </div>

                    <div class="p-4 sm:p-5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-3">
                        {move || {
                            let snap = overall_snap.get();
                            view! {
                                <>
                                    <div class="flex flex-wrap items-center justify-between gap-3">
                                        <div class="flex items-center gap-2.5 min-w-0 text-sm">
                                            {if snap.is_running {
                                                view! { <UiIcon name="refresh" class="w-4 h-4 text-blue-600 dark:text-blue-400 animate-spin shrink-0" /> }.into_any()
                                            } else if snap.has_failures {
                                                view! { <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-600 dark:text-amber-400 shrink-0" /> }.into_any()
                                            } else {
                                                view! { <UiIcon name="check-circle" class="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0" /> }.into_any()
                                            }}
                                            <span class="font-medium text-slate-900 dark:text-white truncate">{snap.status_message}</span>
                                        </div>
                                        <div class="flex items-center gap-3 shrink-0">
                                            <span class="text-xs text-slate-500 dark:text-slate-400 font-mono tabular-nums">
                                                {format!("{}/{} สำเร็จ", snap.completed_count, snap.total_count)}
                                            </span>
                                            <span data-testid="downloads-overall-percent" class="text-base font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                                                {format!("{}%", snap.overall_progress)}
                                            </span>
                                        </div>
                                    </div>
                                    <div class="w-full h-2.5 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
                                        <div
                                            class=format!(
                                                "h-full rounded-full transition-all duration-300 ease-out {}",
                                                if !snap.is_running && !snap.has_failures {
                                                    "bg-emerald-600 dark:bg-emerald-500"
                                                } else if !snap.is_running && snap.has_failures {
                                                    "bg-amber-500"
                                                } else {
                                                    "bg-blue-600 dark:bg-blue-500"
                                                }
                                            )
                                            style=format!("width: {}%", snap.overall_progress.min(100))
                                        />
                                    </div>
                                </>
                            }
                        }}
                    </div>

                    <div class="space-y-2.5">
                        <For
                            each=move || active_target_ids.get()
                            key=|tid| tid.clone()
                            children=move |tid: String| {
                                let Some(tool) = find_tool(&tid) else {
                                    return view! { <span /> }.into_any();
                                };
                                let tid_memo = tid.clone();
                                let row_snap = Memo::new(move |_| {
                                    install_job.with(|job| {
                                        let item = job.items_by_tool_id.get(&tid_memo).cloned().unwrap_or_else(|| ToolInstallProgress {
                                            tool_id: tid_memo.clone(),
                                            action: None,
                                            status: if job.completed_ids.contains(&tid_memo) { InstallStatus::Success } else if job.failed.iter().any(|f| f.tool_id == tid_memo) { InstallStatus::Error } else { InstallStatus::Queued },
                                            phase: if job.completed_ids.contains(&tid_memo) { InstallPhase::Completed } else if job.failed.iter().any(|f| f.tool_id == tid_memo) { InstallPhase::Failed } else { InstallPhase::Queued },
                                            progress: if job.completed_ids.contains(&tid_memo) { 100 } else { 0 },
                                            transferred_text: None,
                                            message: None,
                                            error: None,
                                            started_at: None,
                                            finished_at: None,
                                            logs: Vec::new(),
                                        });
                                        let is_row_queued = job.is_running && item.status == InstallStatus::Queued;
                                        let q_pos = if is_row_queued { get_waiting_queue_position(job, &tid_memo) } else { None };
                                        (job.is_running, item, q_pos)
                                    })
                                });

                                let menu_key = format!("active-{tid}");
                                let log_key = menu_key.clone();
                                let tid_open = tid.clone();
                                let tid_open2 = tid.clone();
                                let tid_open3 = tid.clone();
                                let tid_cancel = tid.clone();
                                let tid_retry = tid.clone();
                                let tid_rm = tid.clone();
                                let mk_btn = menu_key.clone();
                                let mk_exp = menu_key.clone();
                                let mk_chk = menu_key.clone();
                                let lk_btn = log_key.clone();
                                let lk_chk = log_key.clone();
                                let lk_panel = log_key.clone();
                                let tool_id_str = tool.id;

                                view! {
                                    <div data-testid=format!("download-active-row-{tid}") class="rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 overflow-visible">
                                        <div class="px-4 sm:px-5 py-3.5 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                                            <div class="flex items-center gap-3.5 min-w-0">
                                                <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                                <div class="min-w-0">
                                                    <button type="button" on:click=move |_| on_open_tool.run(tid_open.clone()) class="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer">{tool.name}</button>
                                                    <p class="text-xs text-slate-500 dark:text-slate-400 truncate">{tool.developer}</p>
                                                </div>
                                            </div>

                                            <div>
                                                {move || {
                                                    let (job_running, item, q_pos) = row_snap.get();
                                                    let is_row_running = job_running && matches!(item.status, InstallStatus::Starting | InstallStatus::Running);
                                                    let is_done = item.status == InstallStatus::Success || item.phase == InstallPhase::Completed;
                                                    let is_failed = item.status == InstallStatus::Error || item.phase == InstallPhase::Failed;
                                                    let is_cancelled = item.status == InstallStatus::Cancelled || item.phase == InstallPhase::Cancelled;
                                                    view! {
                                                        <span class=format!(
                                                            "inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-[11px] font-semibold whitespace-nowrap {}",
                                                            if is_done { "bg-emerald-50 text-emerald-700 dark:bg-emerald-950/50 dark:text-emerald-300" }
                                                            else if is_failed { "bg-rose-50 text-rose-700 dark:bg-rose-950/50 dark:text-rose-300" }
                                                            else if is_cancelled { "bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-300" }
                                                            else if is_row_running { "bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300" }
                                                            else { "bg-slate-100 text-slate-600 dark:bg-slate-800 dark:text-slate-400" }
                                                        )>
                                                            <UiIcon
                                                                name=if is_done { "check-circle" } else if is_failed { "x-circle" } else if is_row_running { "refresh" } else { "clock" }
                                                                class=if is_row_running { "w-3 h-3 shrink-0 animate-spin" } else { "w-3 h-3 shrink-0" }
                                                            />
                                                            <span>
                                                                {format!(
                                                                    "{}{}",
                                                                    get_install_phase_label(item.phase, item.action.unwrap_or(InstallAction::Install)),
                                                                    q_pos.map(|p| format!(" (#{p})")).unwrap_or_default()
                                                                )}
                                                            </span>
                                                        </span>
                                                    }
                                                }}
                                            </div>

                                            <div class="space-y-1.5 min-w-0">
                                                {move || {
                                                    let (_, item, _) = row_snap.get();
                                                    let is_done = item.status == InstallStatus::Success || item.phase == InstallPhase::Completed;
                                                    let is_failed = item.status == InstallStatus::Error || item.phase == InstallPhase::Failed;
                                                    let is_cancelled = item.status == InstallStatus::Cancelled || item.phase == InstallPhase::Cancelled;
                                                    view! {
                                                        <>
                                                            <div class="flex items-center gap-2.5">
                                                                <div class="flex-1 h-2 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
                                                                    <div
                                                                        class=format!(
                                                                            "h-full rounded-full transition-all duration-300 ease-out {}",
                                                                            if is_done { "bg-emerald-600 dark:bg-emerald-500" }
                                                                            else if is_failed { "bg-rose-500" }
                                                                            else if is_cancelled { "bg-slate-400" }
                                                                            else { "bg-blue-600 dark:bg-blue-500" }
                                                                        )
                                                                        style=format!("width: {}%", item.progress.min(100))
                                                                    />
                                                                </div>
                                                                <span class="text-xs font-bold font-mono tabular-nums text-slate-900 dark:text-white w-10 text-right shrink-0">{format!("{}%", item.progress)}</span>
                                                            </div>
                                                            <p class="text-[11px] text-slate-500 dark:text-slate-400 truncate">
                                                                {item.transferred_text.or(item.error).or(item.message).unwrap_or_else(|| get_install_phase_label(item.phase, item.action.unwrap_or(InstallAction::Install)).to_string())}
                                                            </p>
                                                        </>
                                                    }
                                                }}
                                            </div>

                                            <div class="flex items-center justify-end gap-1.5 relative">
                                                {move || {
                                                    let (job_running, item, _) = row_snap.get();
                                                    let is_row_running = job_running && matches!(item.status, InstallStatus::Starting | InstallStatus::Running);
                                                    let is_row_queued = job_running && item.status == InstallStatus::Queued;
                                                    let is_failed = item.status == InstallStatus::Error || item.phase == InstallPhase::Failed;
                                                    let is_cancelled = item.status == InstallStatus::Cancelled || item.phase == InstallPhase::Cancelled;
                                                    let tid_c = tid_cancel.clone();
                                                    let tid_r = tid_retry.clone();
                                                    let tid_o = tid_open2.clone();
                                                    if is_row_running {
                                                        view! {
                                                            <button type="button" on:click=move |_| on_cancel_tool.run(tid_c.clone()) class="min-w-[84px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"ยกเลิก"</button>
                                                        }.into_any()
                                                    } else if is_row_queued {
                                                        view! {
                                                            <button type="button" data-testid=format!("download-remove-queued-{tool_id_str}") on:click=move |_| on_cancel_tool.run(tid_c.clone()) class="min-w-[96px] px-3 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-rose-50 hover:text-rose-700 hover:border-rose-200 dark:hover:bg-rose-950/40 dark:hover:text-rose-300 dark:hover:border-rose-900/70 transition-colors cursor-pointer whitespace-nowrap">"นำออกจากคิว"</button>
                                                        }.into_any()
                                                    } else if is_failed || is_cancelled {
                                                        let is_uninstall_retry = item.action == Some(InstallAction::Uninstall);
                                                        view! {
                                                            <button
                                                                type="button"
                                                                on:click=move |_| {
                                                                    if can_native_install {
                                                                        if is_uninstall_retry {
                                                                            on_request_uninstall_tool.run(tid_r.clone());
                                                                        } else {
                                                                            on_native_install_tools.run(vec![tid_r.clone()]);
                                                                        }
                                                                    } else {
                                                                        on_request_manual_download.run((tool, selected_os.get_untracked()));
                                                                    }
                                                                }
                                                                class="min-w-[84px] inline-flex items-center justify-center gap-1 px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap"
                                                            >
                                                                <UiIcon name="rotate-ccw" class="w-3 h-3" />
                                                                <span>{if is_uninstall_retry { "ลองถอนใหม่" } else if job_running { "ต่อคิวใหม่" } else { "ลองใหม่" }}</span>
                                                            </button>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <button type="button" on:click=move |_| on_open_tool.run(tid_o.clone()) class="min-w-[84px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดดูคู่มือ"</button>
                                                        }.into_any()
                                                    }
                                                }}
                                                <button
                                                    type="button"
                                                    aria-haspopup="menu"
                                                    aria-expanded=move || (open_menu_key.get().as_deref() == Some(mk_exp.as_str())).to_string()
                                                    on:click=move |ev| {
                                                        ev.stop_propagation();
                                                        open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) });
                                                    }
                                                    aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {}", tool.name)
                                                    class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                                >
                                                    <UiIcon name="more-horizontal" class="w-4 h-4" />
                                                </button>

                                                <Show when=move || open_menu_key.get().as_deref() == Some(mk_chk.as_str())>
                                                    {
                                                        let lk_b = lk_btn.clone();
                                                        let lk_c = lk_chk.clone();
                                                        let tid_o3 = tid_open3.clone();
                                                        let tid_u = tid_rm.clone();
                                                        move || {
                                                            let os = selected_os.get();
                                                            let has_logs = row_snap.with(|(_, item, _)| !item.logs.is_empty());
                                                            let is_inst = installed_ids.with(|i| i.iter().any(|x| x == tool_id_str));
                                                            let in_fl = in_flight_map.with(|m| m.contains_key(tool_id_str));
                                                            let policy = get_tool_uninstall_policy(tool, os);
                                                            let lk_b2 = lk_b.clone();
                                                            let lk_c2 = lk_c.clone();
                                                            let tid_o4 = tid_o3.clone();
                                                            let tid_u2 = tid_u.clone();
                                                            view! {
                                                                <div role="menu" aria-label=format!("เมนูตัวเลือก {}", tool.name) on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-48 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                                    <button type="button" role="menuitem" disabled=!has_logs on:click=move |_| toggle_log(lk_b2.clone()) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                        <UiIcon name="terminal" class="w-3.5 h-3.5" />
                                                                        <span>{move || if expanded_logs.with(|s| s.contains(&lk_c2)) { "ซ่อนบันทึก Log" } else { "ดูบันทึก Log" }}</span>
                                                                    </button>
                                                                    <button type="button" role="menuitem" on:click=move |_| copy_cli(tool, os) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                        <UiIcon name="copy" class="w-3.5 h-3.5" />
                                                                        <span>{move || if copied_id.get().as_deref() == Some(tool_id_str) { "คัดลอกแล้ว" } else { "คัดลอกคำสั่ง CLI" }}</span>
                                                                    </button>
                                                                    <button type="button" role="menuitem" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(tid_o4.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                        <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                        <span>"เปิดหน้ารายละเอียด"</span>
                                                                    </button>
                                                                    {(can_native_install && is_inst).then(|| view! {
                                                                        <>
                                                                            <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                                            {if policy.can_auto_uninstall {
                                                                                view! {
                                                                                    <button type="button" role="menuitem" disabled=in_fl on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(tid_u2.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                                        <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                                        <span>"ถอนการติดตั้ง"</span>
                                                                                    </button>
                                                                                }.into_any()
                                                                            } else {
                                                                                view! {
                                                                                    <div role="menuitem" aria-disabled="true" title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                                        <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                                        <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                                    </div>
                                                                                }.into_any()
                                                                            }}
                                                                        </>
                                                                    })}
                                                                </div>
                                                            }
                                                        }
                                                    }
                                                </Show>
                                            </div>
                                        </div>

                                        <Show when=move || expanded_logs.with(|s| s.contains(&lk_panel)) && row_snap.with(|(_, item, _)| !item.logs.is_empty())>
                                            <div class="px-4 sm:px-5 pb-4">
                                                <pre class="p-3.5 rounded-xl bg-slate-950 text-slate-200 border border-slate-800 font-mono text-[11px] leading-relaxed max-h-44 overflow-auto whitespace-pre-wrap">
                                                    {move || row_snap.with(|(_, item, _)| item.logs.join("\n"))}
                                                </pre>
                                            </div>
                                        </Show>
                                    </div>
                                }.into_any()
                            }
                        />
                    </div>
                </section>
            </Show>

            <Show when=move || !pending_queue_tools.with(|v| v.is_empty())>
                <section aria-labelledby="pending-queue-heading" class="space-y-3">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <h2 id="pending-queue-heading" class="text-base font-semibold text-slate-900 dark:text-white">
                            {move || format!("คิวรอติดตั้ง ({})", pending_queue_tools.with(|v| v.len()))}
                        </h2>
                        <div class="flex flex-wrap items-center gap-2">
                            <button type="button" on:click=move |_| on_open_script_builder.run(()) class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">
                                <UiIcon name="terminal-square" class="w-3.5 h-3.5" />
                                <span>"สร้างสคริปต์ติดตั้ง"</span>
                            </button>
                            {move || {
                                if !can_native_install {
                                    return view! { <span /> }.into_any();
                                }
                                let os = selected_os.get();
                                let inst = installed_ids.get();
                                let inst_set: HashSet<&str> = inst.iter().map(|s| s.as_str()).collect();
                                let updates = available_updates.get();
                                let actionable: Vec<&'static ITTool> = pending_queue_tools.with(|list| {
                                    list.iter()
                                        .copied()
                                        .filter(|t| can_auto_install_tool_on_os(t, os))
                                        .filter(|t| !inst_set.contains(t.id) || updates.contains_key(t.id))
                                        .collect()
                                });
                                let action_count = actionable.len();
                                if action_count == 0 {
                                    return view! { <span /> }.into_any();
                                }
                                let action_ids: Vec<String> = actionable.iter().map(|t| t.id.to_string()).collect();
                                let installed_auto_q = actionable.iter().filter(|t| inst_set.contains(t.id)).count();
                                let all_upd = installed_auto_q == action_count;
                                let running = is_job_running.get();
                                let batch_btn_label = if running {
                                    if all_upd { format!("เพิ่มเข้าคิวอัปเดต ({action_count})") }
                                    else if installed_auto_q > 0 { format!("เพิ่มเข้าคิวทั้งหมด ({action_count})") }
                                    else { format!("เพิ่มเข้าคิวติดตั้ง ({action_count})") }
                                } else if all_upd { format!("อัปเดตทั้งหมด ({action_count})") }
                                else if installed_auto_q > 0 { format!("ติดตั้ง / อัปเดตทั้งหมด ({action_count})") }
                                else { format!("ติดตั้งทั้งหมด ({action_count})") };

                                view! {
                                    <button type="button" on:click=move |_| on_native_install_tools.run(action_ids.clone()) class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors cursor-pointer whitespace-nowrap">
                                        <UiIcon name=if all_upd { "refresh" } else { "zap" } class="w-3.5 h-3.5" />
                                        <span>{batch_btn_label}</span>
                                    </button>
                                }.into_any()
                            }}
                            <button type="button" on:click=move |_| on_clear_queue.run(()) class="px-2.5 py-1.5 text-xs font-medium text-rose-600 dark:text-rose-400 hover:underline cursor-pointer whitespace-nowrap">"ล้างคิว"</button>
                        </div>
                    </div>

                    <div class="space-y-2.5">
                        <For
                            each=move || pending_queue_tools.get()
                            key=|tool| tool.id
                            children=move |tool: &'static ITTool| {
                                let tid = tool.id;
                                let mk = format!("queue-{tid}");
                                let mk_btn = mk.clone();
                                let mk_exp = mk.clone();
                                let mk_chk = mk.clone();
                                let is_inst = Memo::new(move |_| installed_ids.with(|i| i.iter().any(|x| x == tid)));
                                let upd = Memo::new(move |_| {
                                    if is_inst.get() {
                                        available_updates.with(|m| m.get(tid).cloned())
                                    } else {
                                        None
                                    }
                                });
                                let ver = Memo::new(move |_| installed_versions.with(|m| m.get(tid).cloned()));

                                view! {
                                    <div data-testid=format!("download-queue-row-{tid}") class="px-4 sm:px-5 py-3.5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                                        <div class="flex items-center gap-3.5 min-w-0">
                                            <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                            <div class="min-w-0">
                                                <button type="button" on:click=move |_| on_open_tool.run(tid.to_string()) class="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer">{tool.name}</button>
                                                <p class="text-xs text-slate-500 dark:text-slate-400 truncate">{tool.developer}</p>
                                            </div>
                                        </div>
                                        <p class="text-xs text-slate-600 dark:text-slate-400 truncate">{tool.category_label}</p>
                                        <div class="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400 min-w-0">
                                            {move || {
                                                let os = selected_os.get();
                                                let dl = tool.downloads.get(os);
                                                if let Some(u) = upd.get() {
                                                    let txt = match ver.get().or(u.current_version) {
                                                        Some(cv) => format!("{cv} → {}", u.available_version),
                                                        None => format!("มีอัปเดต {}", u.available_version),
                                                    };
                                                    view! {
                                                        <span class="inline-flex items-center gap-1 text-blue-700 dark:text-blue-400 font-medium truncate">
                                                            <UiIcon name="refresh" class="w-3.5 h-3.5 shrink-0" />
                                                            <span class="truncate">{txt}</span>
                                                        </span>
                                                    }.into_any()
                                                } else if is_inst.get() {
                                                    view! {
                                                        <span class="inline-flex items-center gap-1 text-emerald-700 dark:text-emerald-400 font-medium truncate">
                                                            <UiIcon name="check-circle" class="w-3.5 h-3.5 shrink-0" />
                                                            <span class="truncate">{match ver.get() { Some(v) => format!("ติดตั้งแล้ว ({v})"), None => "ติดตั้งแล้ว".to_string() }}</span>
                                                        </span>
                                                    }.into_any()
                                                } else {
                                                    view! { <span class="font-mono tabular-nums truncate">{format!("{} · {}", dl.package_manager.as_str(), dl.file_size)}</span> }.into_any()
                                                }
                                            }}
                                        </div>
                                        <div class="flex items-center justify-end gap-1.5 relative">
                                            {move || {
                                                let os = selected_os.get();
                                                let inst = is_inst.get();
                                                let has_upd = upd.with(|u| u.is_some());
                                                let checking = is_checking_updates.get();
                                                let running = is_job_running.get();
                                                let can_auto = can_native_install && can_auto_install_tool_on_os(tool, os);
                                                if inst && !has_upd {
                                                    view! {
                                                        <span class="min-w-[88px] inline-flex items-center justify-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-lg bg-emerald-50/70 text-emerald-700 border border-emerald-200/80 dark:bg-emerald-950/35 dark:text-emerald-300 dark:border-emerald-900/60 whitespace-nowrap">
                                                            <UiIcon name=if checking { "refresh" } else { "check-circle" } class=if checking { "w-3 h-3 animate-spin shrink-0" } else { "w-3 h-3 shrink-0" } />
                                                            <span>{if checking { "กำลังเช็ก..." } else { "เวอร์ชันล่าสุด" }}</span>
                                                        </span>
                                                    }.into_any()
                                                } else {
                                                    let btn_label = if can_auto {
                                                        if running { if inst && has_upd { "ต่อคิวอัปเดต" } else { "ต่อคิวติดตั้ง" } }
                                                        else if inst && has_upd { "อัปเดต" } else { "ติดตั้ง" }
                                                    } else { "ดาวน์โหลด" };
                                                    view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| { if can_auto { on_native_install_tools.run(vec![tid.to_string()]); } else { on_request_manual_download.run((tool, os)); } }
                                                            class=format!(
                                                                "min-w-[88px] inline-flex items-center justify-center gap-1.5 px-3.5 py-1.5 text-xs font-medium rounded-lg border transition-colors cursor-pointer whitespace-nowrap {}",
                                                                if can_auto && inst && has_upd { "border-blue-200 dark:border-blue-800/80 text-blue-700 dark:text-blue-300 bg-blue-50/70 dark:bg-blue-950/40 hover:bg-blue-100/70 dark:hover:bg-blue-900/50" }
                                                                else { "border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800" }
                                                            )
                                                        >
                                                            <UiIcon name=if can_auto { if inst && has_upd { "refresh" } else { "play" } } else { "download" } class="w-3 h-3" />
                                                            <span>{btn_label}</span>
                                                        </button>
                                                    }.into_any()
                                                }
                                            }}
                                            <button
                                                type="button"
                                                aria-haspopup="menu"
                                                aria-expanded=move || (open_menu_key.get().as_deref() == Some(mk_exp.as_str())).to_string()
                                                on:click=move |ev| {
                                                    ev.stop_propagation();
                                                    open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) });
                                                }
                                                aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {}", tool.name)
                                                class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                            >
                                                <UiIcon name="more-horizontal" class="w-4 h-4" />
                                            </button>
                                            <Show when=move || open_menu_key.get().as_deref() == Some(mk_chk.as_str())>
                                                {move || {
                                                    let os = selected_os.get();
                                                    let policy = get_tool_uninstall_policy(tool, os);
                                                    let inst = is_inst.get();
                                                    view! {
                                                        <div role="menu" aria-label=format!("เมนูตัวเลือก {}", tool.name) on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-44 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                            <button type="button" role="menuitem" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(tid.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                <span>"ดูรายละเอียด"</span>
                                                            </button>
                                                            <button type="button" role="menuitem" on:click=move |_| { open_menu_key.set(None); on_remove_from_queue.run(tid.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 flex items-center gap-2 cursor-pointer">
                                                                <UiIcon name="trash" class="w-3.5 h-3.5" />
                                                                <span>"นำออกจากคิว"</span>
                                                            </button>
                                                            {(can_native_install && inst).then(|| view! {
                                                                <>
                                                                    <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                                    {if policy.can_auto_uninstall {
                                                                        view! {
                                                                            <button type="button" role="menuitem" on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(tid.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 flex items-center gap-2 cursor-pointer">
                                                                                <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                                <span>"ถอนการติดตั้ง"</span>
                                                                            </button>
                                                                        }.into_any()
                                                                    } else {
                                                                        view! {
                                                                            <div role="menuitem" aria-disabled="true" title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                                <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                                <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                            </div>
                                                                        }.into_any()
                                                                    }}
                                                                </>
                                                            })}
                                                        </div>
                                                    }
                                                }}
                                            </Show>
                                        </div>
                                    </div>
                                }
                            }
                        />
                    </div>
                </section>
            </Show>

            <Show when=move || can_native_install && !updatable_tools.with(|v| v.is_empty())>
                <section aria-labelledby="pending-updates-heading" data-testid="pending-updates-section" class="space-y-3">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <h2 id="pending-updates-heading" class="text-base font-semibold text-slate-900 dark:text-white">
                            {move || format!("รอการอัปเดต ({})", updatable_tools.with(|v| v.len()))}
                        </h2>
                        {move || {
                            let in_fl = in_flight_map.get();
                            let enq_ids: Vec<String> = updatable_tools.with(|list| {
                                list.iter()
                                    .filter(|t| !in_fl.contains_key(t.id))
                                    .map(|t| t.id.to_string())
                                    .collect()
                            });
                            let enq_count = enq_ids.len();
                            let running = is_job_running.get();
                            view! {
                                <button
                                    type="button"
                                    disabled=enq_count == 0
                                    on:click=move |_| on_native_install_tools.run(enq_ids.clone())
                                    class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-50 transition-colors cursor-pointer whitespace-nowrap"
                                >
                                    <UiIcon name="refresh" class="w-3.5 h-3.5" />
                                    <span>{if enq_count == 0 { "อยู่ในคิวทั้งหมดแล้ว".to_string() } else if running { format!("เพิ่มเข้าคิวอัปเดต ({enq_count})") } else { format!("อัปเดตทั้งหมด ({enq_count})") }}</span>
                                </button>
                            }
                        }}
                    </div>
                    <div class="space-y-2.5">
                        <For
                            each=move || updatable_tools.get()
                            key=|tool| tool.id
                            children=move |tool: &'static ITTool| {
                                let tid = tool.id;
                                let mk = format!("update-{tid}");
                                let mk_btn = mk.clone();
                                let mk_exp = mk.clone();
                                let mk_chk = mk.clone();
                                let in_fl_entry = Memo::new(move |_| in_flight_map.with(|m| m.get(tid).copied()));
                                let ver = Memo::new(move |_| installed_versions.with(|m| m.get(tid).cloned()));
                                let upd = Memo::new(move |_| available_updates.with(|m| m.get(tid).cloned()));

                                view! {
                                    <div data-testid=format!("pending-update-row-{tid}") class="px-4 sm:px-5 py-3.5 rounded-xl bg-white dark:bg-[#111827] border border-blue-200/80 dark:border-blue-900/70 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                                        <div class="flex items-center gap-3.5 min-w-0">
                                            <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                            <div class="min-w-0">
                                                <button type="button" on:click=move |_| on_open_tool.run(tid.to_string()) class="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer">{tool.name}</button>
                                                <p class="text-xs text-slate-500 dark:text-slate-400 truncate">{tool.developer}</p>
                                            </div>
                                        </div>
                                        <p class="text-xs text-slate-600 dark:text-slate-400 truncate">{tool.category_label}</p>
                                        <div class="flex items-center gap-1.5 text-xs font-medium min-w-0">
                                            {move || upd.get().map(|info| view! {
                                                <span class="inline-flex items-center gap-1.5 text-blue-700 dark:text-blue-400 truncate">
                                                    <UiIcon name="refresh" class="w-3.5 h-3.5 shrink-0" />
                                                    <span class="truncate">
                                                        {match ver.get().or(info.current_version) {
                                                            Some(cv) => format!("เวอร์ชัน {cv} → มีอัปเดต {}", info.available_version),
                                                            None => format!("มีอัปเดต {}", info.available_version),
                                                        }}
                                                    </span>
                                                </span>
                                            })}
                                        </div>
                                        <div class="flex items-center justify-end gap-1.5 relative">
                                            {move || {
                                                let fl = in_fl_entry.get();
                                                let in_fl = fl.is_some();
                                                let st = fl.map(|(s, _)| s);
                                                let qp = fl.and_then(|(_, p)| p);
                                                let running = is_job_running.get();
                                                view! {
                                                    <button
                                                        type="button"
                                                        disabled=in_fl
                                                        on:click=move |_| on_native_install_tools.run(vec![tid.to_string()])
                                                        class="min-w-[84px] inline-flex items-center justify-center gap-1.5 px-3.5 py-1.5 text-xs font-medium rounded-lg border border-blue-200 dark:border-blue-800/80 text-blue-700 dark:text-blue-300 bg-blue-50/60 dark:bg-blue-950/35 hover:bg-blue-100/70 dark:hover:bg-blue-900/50 disabled:opacity-60 disabled:cursor-not-allowed transition-colors cursor-pointer whitespace-nowrap"
                                                    >
                                                        <UiIcon name=if in_fl && st == Some(InstallStatus::Queued) { "clock" } else { "refresh" } class=if in_fl && st != Some(InstallStatus::Queued) { "w-3 h-3 animate-spin" } else { "w-3 h-3" } />
                                                        <span>{if in_fl { if st == Some(InstallStatus::Queued) { format!("รอคิว{}", qp.map(|p| format!(" (#{p})")).unwrap_or_default()) } else { "กำลังอัปเดต...".to_string() } } else if running { "ต่อคิวอัปเดต".to_string() } else { "อัปเดต".to_string() }}</span>
                                                    </button>
                                                }
                                            }}
                                            <button type="button" on:click=move |_| on_open_tool.run(tid.to_string()) class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดดูคู่มือ"</button>
                                            <button
                                                type="button"
                                                data-testid=format!("installed-more-btn-{tid}")
                                                aria-haspopup="menu"
                                                aria-expanded=move || (open_menu_key.get().as_deref() == Some(mk_exp.as_str())).to_string()
                                                on:click=move |ev| { ev.stop_propagation(); open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) }); }
                                                aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {}", tool.name)
                                                class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                            >
                                                <UiIcon name="more-horizontal" class="w-4 h-4" />
                                            </button>
                                            <Show when=move || open_menu_key.get().as_deref() == Some(mk_chk.as_str())>
                                                {move || {
                                                    let os = selected_os.get();
                                                    let policy = get_tool_uninstall_policy(tool, os);
                                                    let in_fl = in_fl_entry.with(|e| e.is_some());
                                                    view! {
                                                        <div role="menu" aria-label=format!("เมนูตัวเลือก {}", tool.name) on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-52 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                            <button type="button" role="menuitem" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(tid.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                <span>"ดูรายละเอียด"</span>
                                                            </button>
                                                            <button type="button" role="menuitem" on:click=move |_| copy_cli(tool, os) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                <UiIcon name="copy" class="w-3.5 h-3.5" />
                                                                <span>{move || if copied_id.get().as_deref() == Some(tid) { "คัดลอกแล้ว" } else { "คัดลอกคำสั่ง CLI" }}</span>
                                                            </button>
                                                            <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                            {if policy.can_auto_uninstall {
                                                                view! {
                                                                    <button type="button" role="menuitem" data-testid=format!("installed-uninstall-action-{tid}") disabled=in_fl on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(tid.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                        <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                        <span>"ถอนการติดตั้ง"</span>
                                                                    </button>
                                                                }.into_any()
                                                            } else {
                                                                view! {
                                                                    <div role="menuitem" aria-disabled="true" title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                        <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                        <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                    </div>
                                                                }.into_any()
                                                            }}
                                                        </div>
                                                    }
                                                }}
                                            </Show>
                                        </div>
                                    </div>
                                }
                            }
                        />
                    </div>
                </section>
            </Show>

            <section aria-labelledby="recent-downloads-heading" class="space-y-3">
                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                    <h2 id="recent-downloads-heading" class="text-base font-semibold text-slate-900 dark:text-white">"รายการล่าสุด"</h2>
                    <Show when=move || !history.with(|h| h.is_empty())>
                        <div class="flex flex-wrap items-center gap-2.5">
                            <div role="group" aria-label="กรองประวัติการดาวน์โหลด" class="inline-flex items-center gap-1 p-1 bg-slate-200/60 dark:bg-slate-800/80 rounded-lg">
                                {[
                                    (HistoryFilter::All, "ทั้งหมด"),
                                    (HistoryFilter::Completed, "สำเร็จ"),
                                    (HistoryFilter::Failed, "ไม่สำเร็จ"),
                                ].into_iter().map(|(val, lbl)| view! {
                                    <button
                                        type="button"
                                        on:click=move |_| history_filter.set(val)
                                        aria-pressed=move || (history_filter.get() == val).to_string()
                                        class=move || if history_filter.get() == val {
                                            "px-2.5 py-1 text-xs font-medium rounded-md transition-colors cursor-pointer whitespace-nowrap bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                        } else {
                                            "px-2.5 py-1 text-xs font-medium rounded-md transition-colors cursor-pointer whitespace-nowrap text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                        }
                                    >
                                        {lbl}
                                    </button>
                                }).collect_view()}
                            </div>
                            <button type="button" on:click=move |_| on_clear_history.run(()) class="text-xs font-medium text-slate-500 hover:text-rose-600 dark:text-slate-400 dark:hover:text-rose-400 cursor-pointer whitespace-nowrap">"ล้างประวัติ"</button>
                        </div>
                    </Show>
                </div>

                <Show
                    when=move || !filtered_history.with(|v| v.is_empty())
                    fallback=move || {
                        let is_totally_empty = move || history.with(|h| h.is_empty());
                        view! {
                            <div class="p-8 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 text-center space-y-3">
                                <div class="w-11 h-11 mx-auto rounded-xl bg-slate-100 dark:bg-slate-800 text-slate-500 dark:text-slate-400 flex items-center justify-center">
                                    <UiIcon name="cloud-download" class="w-5 h-5" />
                                </div>
                                <div class="space-y-1 max-w-md mx-auto">
                                    <p class="text-sm font-semibold text-slate-900 dark:text-white">
                                        {move || if is_totally_empty() { "ยังไม่มีประวัติการดาวน์โหลดหรือการติดตั้ง" } else { "ไม่พบรายการที่ตรงกับตัวกรอง" }}
                                    </p>
                                    <p class="text-xs text-slate-600 dark:text-slate-400 leading-relaxed">
                                        {move || if is_totally_empty() {
                                            "เมื่อเริ่มติดตั้งหรือดาวน์โหลดโปรแกรมผ่าน MIT รายการจะแสดงความคืบหน้าและสถานะล่าสุดที่นี่"
                                        } else {
                                            "ลองเปลี่ยนตัวกรองเป็น \"ทั้งหมด\" เพื่อดูรายการทั้งหมด"
                                        }}
                                    </p>
                                </div>
                                <Show when=is_totally_empty>
                                    <button type="button" on:click=move |_| on_browse_catalog.run(()) class="inline-flex items-center gap-1.5 px-4 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors cursor-pointer">
                                        <span>"ไปเลือกโปรแกรม"</span>
                                        <UiIcon name="arrow-right" class="w-3.5 h-3.5" />
                                    </button>
                                </Show>
                            </div>
                        }
                    }
                >
                    <div class="space-y-2.5">
                        <For
                            each=move || filtered_history.get()
                            key=|entry| entry.id.clone()
                            children=move |entry: DownloadHistoryEntry| {
                                let tool = find_tool(&entry.tool_id);
                                let is_success = entry.status == HistoryStatus::Completed;
                                let is_opened = entry.status == HistoryStatus::Opened;
                                let is_failed = entry.status == HistoryStatus::Failed;
                                let display_title = entry.title.clone().unwrap_or_else(|| tool.map(|t| t.name.to_string()).unwrap_or_else(|| entry.tool_id.clone()));
                                let display_subtitle = entry.subtitle.clone().unwrap_or_else(|| {
                                    tool.map(|t| t.developer.to_string()).unwrap_or_else(|| {
                                        if entry.method == HistoryMethod::ScriptDownload { "Batch Installer Script".to_string() } else { "Multi IT Tool".to_string() }
                                    })
                                });
                                let category_text = tool.map(|t| t.category_label).unwrap_or_else(|| {
                                    if entry.method == HistoryMethod::ScriptDownload { "สคริปต์อัตโนมัติ" } else { "โปรแกรม" }
                                });
                                let status_text = if is_success {
                                    match entry.action {
                                        Some(InstallAction::Uninstall) => "ถอนการติดตั้งสำเร็จ",
                                        Some(InstallAction::Update) if entry.message == "เป็นเวอร์ชันล่าสุดอยู่แล้ว" => "เวอร์ชันล่าสุดแล้ว",
                                        Some(InstallAction::Update) => "อัปเดตสำเร็จ",
                                        _ => "ติดตั้งสำเร็จ",
                                    }
                                } else if is_opened {
                                    if entry.method == HistoryMethod::ScriptDownload { "ดาวน์โหลดสคริปต์แล้ว" } else { "เปิดลิงก์ดาวน์โหลดแล้ว" }
                                } else if is_failed {
                                    match entry.action {
                                        Some(InstallAction::Uninstall) => "ถอนการติดตั้งไม่สำเร็จ",
                                        Some(InstallAction::Update) => "อัปเดตไม่สำเร็จ",
                                        _ => "ติดตั้งไม่สำเร็จ",
                                    }
                                } else {
                                    match entry.action {
                                        Some(InstallAction::Uninstall) => "ยกเลิกการถอนการติดตั้งแล้ว",
                                        _ => "ยกเลิกแล้ว",
                                    }
                                };
                                let mk = format!("hist-{}", entry.id);
                                let lk = mk.clone();
                                let mk_btn = mk.clone();
                                let mk_exp = mk.clone();
                                let mk_chk = mk.clone();
                                let lk_btn = lk.clone();
                                let lk_chk = lk.clone();
                                let lk_panel = lk.clone();
                                let has_logs = entry.logs.as_ref().map(|l| !l.is_empty()).unwrap_or(false);
                                let logs_text = entry.logs.as_ref().map(|l| l.join("\n")).unwrap_or_default();
                                let eid_rm = entry.id.clone();
                                let entry_ts = entry.timestamp.clone();
                                let tz_off = local_tz_offset_minutes_for_iso(&entry_ts);
                                let entry_os = entry.os;
                                let entry_status = entry.status;
                                let entry_action = entry.action;
                                let title_for_aria = display_title.clone();
                                let title_for_menu = display_title.clone();

                                view! {
                                    <div data-testid=format!("download-history-row-{}", entry.id) class="rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800">
                                        <div class="px-4 sm:px-5 py-3.5 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                                            <div class="flex items-center gap-3.5 min-w-0">
                                                {match tool {
                                                    Some(t) => view! { <ToolEmblem icon_key=t.icon_key size=EmblemSize::Sm /> }.into_any(),
                                                    None => view! {
                                                        <div class="w-9 h-9 rounded-xl bg-slate-100 dark:bg-slate-800 text-slate-600 dark:text-slate-300 flex items-center justify-center shrink-0">
                                                            <UiIcon name="terminal-square" class="w-4 h-4" />
                                                        </div>
                                                    }.into_any(),
                                                }}
                                                <div class="min-w-0">
                                                    {match tool {
                                                        Some(t) => view! {
                                                            <button type="button" on:click=move |_| on_open_tool.run(t.id.to_string()) class="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer">{display_title.clone()}</button>
                                                        }.into_any(),
                                                        None => view! {
                                                            <p class="text-sm font-semibold text-slate-900 dark:text-white truncate">{display_title.clone()}</p>
                                                        }.into_any(),
                                                    }}
                                                    <p class="text-xs text-slate-500 dark:text-slate-400 truncate">{display_subtitle}</p>
                                                </div>
                                            </div>
                                            <p class="text-xs text-slate-600 dark:text-slate-400 truncate">{category_text}</p>
                                            <div class="flex items-center flex-wrap gap-x-2 gap-y-1 text-xs">
                                                <span class=format!(
                                                    "inline-flex items-center gap-1 font-medium {}",
                                                    if is_success { "text-emerald-700 dark:text-emerald-400" }
                                                    else if is_opened { "text-blue-700 dark:text-blue-400" }
                                                    else if is_failed { "text-rose-700 dark:text-rose-400" }
                                                    else { "text-slate-600 dark:text-slate-400" }
                                                )>
                                                    <UiIcon name=if is_success { "check-circle" } else if is_opened { "download" } else if is_failed { "x-circle" } else { "clock" } class="w-3.5 h-3.5 shrink-0" />
                                                    <span>{status_text}</span>
                                                </span>
                                                <span class="text-slate-300 dark:text-slate-700" aria-hidden="true">"·"</span>
                                                <span class="text-slate-500 dark:text-slate-400">
                                                    {move || format_relative_time_thai_with_offset(&entry_ts, now_tick.get(), tz_off)}
                                                </span>
                                                <span class="px-1.5 py-0.5 rounded bg-slate-100 dark:bg-slate-800 text-[10px] font-medium text-slate-600 dark:text-slate-300">{get_platform_display_name(entry_os)}</span>
                                            </div>
                                            <div class="flex items-center justify-end gap-1.5 relative">
                                                {match tool {
                                                    Some(t) if is_failed || entry_status == HistoryStatus::Cancelled => {
                                                        let is_uninstall_entry = entry_action == Some(InstallAction::Uninstall);
                                                        view! {
                                                            {move || {
                                                                let in_fl = can_native_install && in_flight_map.with(|m| m.contains_key(t.id));
                                                                let running = is_job_running.get();
                                                                let still_installed = installed_ids.with(|i| i.iter().any(|x| x == t.id));
                                                                if is_uninstall_entry && !still_installed {
                                                                    return view! {
                                                                        <button type="button" on:click=move |_| on_open_tool.run(t.id.to_string()) class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดดูคู่มือ"</button>
                                                                    }.into_any();
                                                                }
                                                                view! {
                                                                    <button
                                                                        type="button"
                                                                        disabled=in_fl
                                                                        on:click=move |_| {
                                                                            if can_native_install {
                                                                                if is_uninstall_entry {
                                                                                    on_request_uninstall_tool.run(t.id.to_string());
                                                                                } else {
                                                                                    on_native_install_tools.run(vec![t.id.to_string()]);
                                                                                }
                                                                            } else {
                                                                                on_request_manual_download.run((t, entry_os));
                                                                            }
                                                                        }
                                                                        class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-50 transition-colors cursor-pointer whitespace-nowrap"
                                                                    >
                                                                        {if in_fl { "อยู่ในคิวแล้ว" } else if is_uninstall_entry { "ลองถอนใหม่" } else if running && can_native_install { "ต่อคิวใหม่" } else { "ลองอีกครั้ง" }}
                                                                    </button>
                                                                }.into_any()
                                                            }}
                                                        }.into_any()
                                                    }
                                                    Some(t) => view! {
                                                        <button type="button" on:click=move |_| on_open_tool.run(t.id.to_string()) class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดดูคู่มือ"</button>
                                                    }.into_any(),
                                                    None => view! {
                                                        <button type="button" on:click=move |_| on_open_script_builder.run(()) class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดสคริปต์"</button>
                                                    }.into_any(),
                                                }}
                                                <button
                                                    type="button"
                                                    aria-haspopup="menu"
                                                    aria-expanded=move || (open_menu_key.get().as_deref() == Some(mk_exp.as_str())).to_string()
                                                    on:click=move |ev| { ev.stop_propagation(); open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) }); }
                                                    aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {title_for_aria}")
                                                    class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                                >
                                                    <UiIcon name="more-horizontal" class="w-4 h-4" />
                                                </button>
                                                <Show when=move || open_menu_key.get().as_deref() == Some(mk_chk.as_str())>
                                                    {
                                                        let lk_b = lk_btn.clone();
                                                        let lk_c = lk_chk.clone();
                                                        let eid = eid_rm.clone();
                                                        let menu_lbl = format!("เมนูตัวเลือก {title_for_menu}");
                                                        move || {
                                                            let os = selected_os.get();
                                                            let lk_b2 = lk_b.clone();
                                                            let lk_c2 = lk_c.clone();
                                                            let eid2 = eid.clone();
                                                            view! {
                                                                <div role="menu" aria-label=menu_lbl.clone() on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-48 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                                    {tool.map(|t| view! {
                                                                        <button type="button" role="menuitem" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(t.id.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                            <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                            <span>"ดูรายละเอียด"</span>
                                                                        </button>
                                                                    })}
                                                                    {has_logs.then(|| view! {
                                                                        <button type="button" role="menuitem" on:click=move |_| toggle_log(lk_b2.clone()) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                            <UiIcon name="terminal" class="w-3.5 h-3.5" />
                                                                            <span>{move || if expanded_logs.with(|s| s.contains(&lk_c2)) { "ซ่อนบันทึก Log" } else { "ดูบันทึก Log" }}</span>
                                                                        </button>
                                                                    })}
                                                                    <button type="button" role="menuitem" on:click=move |_| { open_menu_key.set(None); on_remove_history_entry.run(eid2.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 flex items-center gap-2 cursor-pointer">
                                                                        <UiIcon name="trash" class="w-3.5 h-3.5" />
                                                                        <span>"ลบออกจากรายการ"</span>
                                                                    </button>
                                                                    {tool.filter(|t| can_native_install && installed_ids.with(|i| i.iter().any(|x| x == t.id))).map(|t| {
                                                                        let policy = get_tool_uninstall_policy(t, os);
                                                                        let in_fl = in_flight_map.with(|m| m.contains_key(t.id));
                                                                        view! {
                                                                            <>
                                                                                <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                                                {if policy.can_auto_uninstall {
                                                                                    view! {
                                                                                        <button type="button" role="menuitem" disabled=in_fl on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(t.id.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                                            <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                                            <span>"ถอนการติดตั้ง"</span>
                                                                                        </button>
                                                                                    }.into_any()
                                                                                } else {
                                                                                    view! {
                                                                                        <div role="menuitem" aria-disabled="true" title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                                            <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                                            <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                                        </div>
                                                                                    }.into_any()
                                                                                }}
                                                                            </>
                                                                        }
                                                                    })}
                                                                </div>
                                                            }
                                                        }
                                                    }
                                                </Show>
                                            </div>
                                        </div>
                                        <Show when=move || has_logs && expanded_logs.with(|s| s.contains(&lk_panel))>
                                            <div class="px-4 sm:px-5 pb-4">
                                                <pre class="p-3.5 rounded-xl bg-slate-950 text-slate-200 border border-slate-800 font-mono text-[11px] leading-relaxed max-h-44 overflow-auto whitespace-pre-wrap">{logs_text.clone()}</pre>
                                            </div>
                                        </Show>
                                    </div>
                                }
                            }
                        />
                    </div>
                </Show>
            </section>

            <Show when=move || !remaining_installed_tools.with(|v| v.is_empty())>
                <section aria-labelledby="installed-apps-heading" class="space-y-3">
                    <button type="button" on:click=move |_| is_installed_expanded.update(|v| *v = !*v) class="flex items-center gap-2 text-left cursor-pointer group">
                        <h2 id="installed-apps-heading" class="text-base font-semibold text-slate-900 dark:text-white group-hover:text-blue-600 dark:group-hover:text-blue-400 transition-colors">
                            {move || format!("โปรแกรมที่ติดตั้งแล้วในเครื่อง ({})", remaining_installed_tools.with(|v| v.len()))}
                        </h2>
                        {move || view! { <UiIcon name=if is_installed_expanded.get() { "chevron-up" } else { "chevron-down" } class="w-4 h-4 text-slate-400" /> }}
                    </button>
                    <Show when=move || is_installed_expanded.get()>
                        <div class="space-y-2.5">
                            <For
                                each=move || remaining_installed_tools.get()
                                key=|tool| tool.id
                                children=move |tool: &'static ITTool| {
                                    let tid = tool.id;
                                    let mk = format!("installed-{tid}");
                                    let mk_btn = mk.clone();
                                    let mk_exp = mk.clone();
                                    let mk_chk = mk.clone();
                                    let ver = Memo::new(move |_| installed_versions.with(|m| m.get(tid).cloned()));
                                    let upd = Memo::new(move |_| available_updates.with(|m| m.get(tid).cloned()));
                                    let in_fl = Memo::new(move |_| in_flight_map.with(|m| m.contains_key(tid)));

                                    view! {
                                        <div class="px-4 sm:px-5 py-3.5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                                            <div class="flex items-center gap-3.5 min-w-0">
                                                <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                                <div class="min-w-0">
                                                    <button type="button" on:click=move |_| on_open_tool.run(tid.to_string()) class="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer">{tool.name}</button>
                                                    <p class="text-xs text-slate-500 dark:text-slate-400 truncate">{tool.developer}</p>
                                                </div>
                                            </div>
                                            <p class="text-xs text-slate-600 dark:text-slate-400 truncate">{tool.category_label}</p>
                                            <div class="flex items-center gap-1.5 text-xs font-medium min-w-0">
                                                {move || match upd.get() {
                                                    Some(u) => view! {
                                                        <span class="inline-flex items-center gap-1.5 text-blue-700 dark:text-blue-400 truncate">
                                                            <UiIcon name="refresh" class="w-3.5 h-3.5 shrink-0" />
                                                            <span class="truncate">{match ver.get().or(u.current_version) { Some(cv) => format!("เวอร์ชัน {cv} → มีอัปเดต {}", u.available_version), None => format!("มีอัปเดต {}", u.available_version) }}</span>
                                                        </span>
                                                    }.into_any(),
                                                    None => view! {
                                                        <span class="inline-flex items-center gap-1.5 text-emerald-700 dark:text-emerald-400 truncate">
                                                            <UiIcon name="check-circle" class="w-3.5 h-3.5 shrink-0" />
                                                            <span class="truncate">{format!("{}{}", match ver.get() { Some(v) => format!("เวอร์ชัน {v}"), None => "ติดตั้งแล้ว".to_string() }, if has_checked_updates.get() { " · ล่าสุดแล้ว" } else { "" })}</span>
                                                        </span>
                                                    }.into_any(),
                                                }}
                                            </div>
                                            <div class="flex items-center justify-end gap-1.5 relative">
                                                <button type="button" on:click=move |_| on_open_tool.run(tid.to_string()) class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดดูคู่มือ"</button>
                                                <button
                                                    type="button"
                                                    data-testid=format!("installed-more-btn-{tid}")
                                                    aria-haspopup="menu"
                                                    aria-expanded=move || (open_menu_key.get().as_deref() == Some(mk_exp.as_str())).to_string()
                                                    on:click=move |ev| { ev.stop_propagation(); open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) }); }
                                                    aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {}", tool.name)
                                                    class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                                >
                                                    <UiIcon name="more-horizontal" class="w-4 h-4" />
                                                </button>
                                                <Show when=move || open_menu_key.get().as_deref() == Some(mk_chk.as_str())>
                                                    {move || {
                                                        let os = selected_os.get();
                                                        let policy = get_tool_uninstall_policy(tool, os);
                                                        let disabled = in_fl.get();
                                                        view! {
                                                            <div role="menu" aria-label=format!("เมนูตัวเลือก {}", tool.name) on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-52 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                                <button type="button" role="menuitem" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(tid.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                    <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                    <span>"ดูรายละเอียด"</span>
                                                                </button>
                                                                <button type="button" role="menuitem" on:click=move |_| copy_cli(tool, os) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                    <UiIcon name="copy" class="w-3.5 h-3.5" />
                                                                    <span>{move || if copied_id.get().as_deref() == Some(tid) { "คัดลอกแล้ว" } else { "คัดลอกคำสั่ง CLI" }}</span>
                                                                </button>
                                                                {can_native_install.then(|| view! {
                                                                    <>
                                                                        <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                                        {if policy.can_auto_uninstall {
                                                                            view! {
                                                                                <button type="button" role="menuitem" data-testid=format!("installed-uninstall-action-{tid}") disabled=disabled on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(tid.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                                    <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                                    <span>"ถอนการติดตั้ง"</span>
                                                                                </button>
                                                                            }.into_any()
                                                                        } else {
                                                                            view! {
                                                                                <div role="menuitem" aria-disabled="true" title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                                    <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                                    <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                                </div>
                                                                            }.into_any()
                                                                        }}
                                                                    </>
                                                                })}
                                                            </div>
                                                        }
                                                    }}
                                                </Show>
                                            </div>
                                        </div>
                                    }
                                }
                            />
                        </div>
                    </Show>
                </section>
            </Show>
        </div>
    }
}
