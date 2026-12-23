use std::collections::{HashMap, HashSet};
use leptos::prelude::*;
use mit_core::catalog_data::{find_tool, IT_TOOLS};
use mit_core::install_progress::{
    format_relative_time_thai, get_install_phase_label, get_os_display_name,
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
use crate::bridge::{copy_to_clipboard, now_ms, set_timeout};
use crate::icons::{EmblemSize, PlatformIcon, ToolEmblem, UiIcon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HistoryFilter {
    All,
    Completed,
    Failed,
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
    queue_ids: Signal<Vec<String>>,
    install_job: Signal<InstallJobState>,
    history: Signal<Vec<DownloadHistoryEntry>>,
    on_run_scan: Callback<()>,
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

    let copy_cli = move |tool: &'static ITTool, os: PlatformOS| {
        copy_to_clipboard(tool.downloads.get(os).cli_command);
        let id = tool.id.to_string();
        copied_id.set(Some(id.clone()));
        open_menu_key.set(None);
        set_timeout(1800, move || {
            if copied_id.get_untracked().as_deref() == Some(id.as_str()) {
                copied_id.set(None);
            }
        });
    };

    let toggle_log = move |key: String| {
        expanded_logs.update(|set| {
            if !set.remove(&key) {
                set.insert(key);
            }
        });
        open_menu_key.set(None);
    };

    view! {
        <div
            data-testid="downloads-view"
            class="max-w-6xl mx-auto px-5 sm:px-8 py-7 space-y-8"
            on:click=move |_| open_menu_key.set(None)
        >
            {move || {
                let os = selected_os.get();
                let host = host_os.get();
                let job = install_job.get();
                let installed = installed_ids.get();
                let versions = installed_versions.get();
                let updates = available_updates.get();
                let checking = is_checking_updates.get();
                let checked = has_checked_updates.get();
                let scanning = is_auto_scanning.get();
                let q_ids = queue_ids.get();
                let hist = history.get();
                let hf = history_filter.get();
                let now_i64 = now_ms() as i64;

                let installed_set: HashSet<&str> = installed.iter().map(|s| s.as_str()).collect();
                let in_flight_set: HashSet<String> = if job.is_running {
                    job.target_tool_ids
                        .iter()
                        .filter(|id| is_tool_active_or_queued_in_job(&job, id))
                        .cloned()
                        .collect()
                } else {
                    HashSet::new()
                };
                let waiting_count = get_waiting_queue_count(&job);
                let active_target_ids: Vec<String> = if !job.target_tool_ids.is_empty() && (job.is_running || job.finished) {
                    job.target_tool_ids.clone()
                } else {
                    Vec::new()
                };

                let pending_queue_tools: Vec<&'static ITTool> = q_ids
                    .iter()
                    .filter(|id| !in_flight_set.contains(*id))
                    .filter_map(|id| find_tool(id))
                    .collect();
                let auto_queue_tools: Vec<&'static ITTool> = pending_queue_tools
                    .iter()
                    .copied()
                    .filter(|t| can_auto_install_tool_on_os(t, os))
                    .collect();
                let actionable_queue_tools: Vec<&'static ITTool> = auto_queue_tools
                    .iter()
                    .copied()
                    .filter(|t| !installed_set.contains(t.id) || updates.contains_key(t.id))
                    .collect();
                let installed_auto_q_count = actionable_queue_tools
                    .iter()
                    .filter(|t| installed_set.contains(t.id))
                    .count();

                let mut installed_tools: Vec<&'static ITTool> =
                    installed.iter().filter_map(|id| find_tool(id)).collect();
                installed_tools.sort_by_key(|t| usize::from(!updates.contains_key(t.id)));

                let updatable_tools: Vec<&'static ITTool> = installed_tools
                    .iter()
                    .copied()
                    .filter(|t| can_auto_install_tool_on_os(t, os) && updates.contains_key(t.id))
                    .collect();
                let updatable_set: HashSet<&str> = updatable_tools.iter().map(|t| t.id).collect();
                let remaining_installed: Vec<&'static ITTool> = installed_tools
                    .iter()
                    .copied()
                    .filter(|t| !updatable_set.contains(t.id))
                    .collect();
                let enqueueable_updatable_ids: Vec<String> = updatable_tools
                    .iter()
                    .filter(|t| !in_flight_set.contains(t.id))
                    .map(|t| t.id.to_string())
                    .collect();

                let filtered_history: Vec<DownloadHistoryEntry> = hist
                    .iter()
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
                    .collect();

                let os_mismatch = is_os_mismatched(os, host);
                let host_label = get_os_display_name(host);
                let selected_label = get_platform_display_name(os);
                let can_switch_host = host.to_platform_os().is_some();
                let overall_has_failures = !job.failed.is_empty() || job.cancelled;

                view! {
                    <>
                        <div class="space-y-4">
                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                                <div class="space-y-1">
                                    <h1 class="text-2xl sm:text-[28px] font-bold tracking-tight text-slate-900 dark:text-white">
                                        "การดาวน์โหลดและการติดตั้ง"
                                    </h1>
                                    <p class="text-sm text-slate-600 dark:text-slate-400">
                                        {if job.is_running {
                                            if waiting_count > 0 {
                                                format!("กำลังดำเนินการ 1 รายการ · รอคิวทำต่อ {waiting_count} รายการ ({}%)", job.overall_progress)
                                            } else {
                                                format!("กำลังดำเนินการ 1 รายการ ({}%)", job.overall_progress)
                                            }
                                        } else {
                                            "ไม่มีรายการกำลังดาวน์โหลด".to_string()
                                        }}
                                        <span class="mx-1.5" aria-hidden="true">"·"</span>
                                        "รอคิว "
                                        <span class="font-mono tabular-nums">{pending_queue_tools.len()}</span>
                                        " รายการ"
                                        <span class="mx-1.5" aria-hidden="true">"·"</span>
                                        "ติดตั้งแล้ว "
                                        <span class="font-mono tabular-nums">{format!("{}/{}", installed.len(), IT_TOOLS.len())}</span>
                                        " โปรแกรม"
                                        {if checking {
                                            view! {
                                                <>
                                                    <span class="mx-1.5" aria-hidden="true">"·"</span>
                                                    <span class="text-blue-600 dark:text-blue-400 font-medium">"กำลังตรวจสอบอัปเดต..."</span>
                                                </>
                                            }.into_any()
                                        } else if !updatable_tools.is_empty() {
                                            view! {
                                                <>
                                                    <span class="mx-1.5" aria-hidden="true">"·"</span>
                                                    <span class="text-blue-600 dark:text-blue-400 font-semibold">
                                                        "มีอัปเดต "
                                                        <span class="font-mono tabular-nums">{updatable_tools.len()}</span>
                                                        " โปรแกรม"
                                                    </span>
                                                </>
                                            }.into_any()
                                        } else if checked && !installed.is_empty() {
                                            view! {
                                                <>
                                                    <span class="mx-1.5" aria-hidden="true">"·"</span>
                                                    <span class="text-emerald-700 dark:text-emerald-400 font-medium">"ทุกโปรแกรมเป็นเวอร์ชันล่าสุดแล้ว"</span>
                                                </>
                                            }.into_any()
                                        } else {
                                            view! { <span /> }.into_any()
                                        }}
                                    </p>
                                </div>

                                <div class="flex flex-wrap items-center gap-2 shrink-0">
                                    <button
                                        type="button"
                                        data-testid="downloads-scan-btn"
                                        on:click=move |_| on_run_scan.run(())
                                        disabled=scanning || checking
                                        class="inline-flex items-center justify-center gap-2 px-4 py-2 text-xs sm:text-sm font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-60 transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                                    >
                                        <UiIcon name="refresh" class=if scanning || checking { "w-4 h-4 shrink-0 animate-spin" } else { "w-4 h-4 shrink-0" } />
                                        <span>{if scanning || checking { "กำลังตรวจสอบ..." } else { "ตรวจสอบโปรแกรมในเครื่อง" }}</span>
                                    </button>
                                </div>
                            </div>

                            {os_mismatch.then(|| view! {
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
                            })}
                        </div>

                        {(!active_target_ids.is_empty()).then(|| view! {
                            <section aria-labelledby="active-downloads-heading" class="space-y-3">
                                <div class="flex flex-wrap items-center justify-between gap-3">
                                    <div class="flex flex-wrap items-baseline gap-x-2.5 gap-y-0.5">
                                        <h2 id="active-downloads-heading" class="text-base font-semibold text-slate-900 dark:text-white">"กำลังดำเนินการ"</h2>
                                        {(job.is_running && waiting_count > 0).then(|| view! {
                                            <span class="text-xs text-slate-500 dark:text-slate-400">"ทำทีละโปรแกรมตามลำดับคิวเพื่อป้องกันไฟล์ขัดกัน"</span>
                                        })}
                                    </div>
                                    {job.is_running.then(|| view! {
                                        <button
                                            type="button"
                                            on:click=move |_| on_cancel_install.run(())
                                            class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg border border-rose-200 dark:border-rose-900/80 text-rose-700 dark:text-rose-300 bg-rose-50/70 dark:bg-rose-950/35 hover:bg-rose-100 dark:hover:bg-rose-900/50 transition-colors cursor-pointer whitespace-nowrap"
                                        >
                                            <UiIcon name="square" class="w-3 h-3" />
                                            <span>"ยกเลิกทั้งหมด"</span>
                                        </button>
                                    })}
                                </div>

                                <div class="p-4 sm:p-5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-3">
                                    <div class="flex flex-wrap items-center justify-between gap-3">
                                        <div class="flex items-center gap-2.5 min-w-0 text-sm">
                                            {if job.is_running {
                                                view! { <UiIcon name="refresh" class="w-4 h-4 text-blue-600 dark:text-blue-400 animate-spin shrink-0" /> }.into_any()
                                            } else if overall_has_failures {
                                                view! { <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-600 dark:text-amber-400 shrink-0" /> }.into_any()
                                            } else {
                                                view! { <UiIcon name="check-circle" class="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0" /> }.into_any()
                                            }}
                                            <span class="font-medium text-slate-900 dark:text-white truncate">
                                                {job.status_message.clone().unwrap_or_else(|| if job.is_running { "กำลังติดตั้งโปรแกรม...".to_string() } else { "ดำเนินการเสร็จสิ้น".to_string() })}
                                            </span>
                                        </div>
                                        <div class="flex items-center gap-3 shrink-0">
                                            <span class="text-xs text-slate-500 dark:text-slate-400 font-mono tabular-nums">
                                                {format!("{}/{} สำเร็จ", job.completed_ids.len(), active_target_ids.len())}
                                            </span>
                                            <span data-testid="downloads-overall-percent" class="text-base font-bold font-mono tabular-nums text-slate-900 dark:text-white">
                                                {format!("{}%", job.overall_progress)}
                                            </span>
                                        </div>
                                    </div>
                                    <div class="w-full h-2.5 rounded-full bg-slate-100 dark:bg-slate-800 overflow-hidden">
                                        <div
                                            class=format!(
                                                "h-full rounded-full transition-all duration-300 ease-out {}",
                                                if !job.is_running && !overall_has_failures {
                                                    "bg-emerald-600 dark:bg-emerald-500"
                                                } else if !job.is_running && overall_has_failures {
                                                    "bg-amber-500"
                                                } else {
                                                    "bg-blue-600 dark:bg-blue-500"
                                                }
                                            )
                                            style=format!("width: {}%", job.overall_progress.min(100))
                                        />
                                    </div>
                                </div>

                                <div class="space-y-2.5">
                                    {active_target_ids.iter().filter_map(|tid| find_tool(tid).map(|t| (tid.clone(), t))).map(|(tid, tool)| {
                                        let item = job.items_by_tool_id.get(&tid).cloned().unwrap_or_else(|| ToolInstallProgress {
                                            tool_id: tid.clone(),
                                            action: None,
                                            status: if job.completed_ids.contains(&tid) { InstallStatus::Success } else if job.failed.iter().any(|f| f.tool_id == tid) { InstallStatus::Error } else { InstallStatus::Queued },
                                            phase: if job.completed_ids.contains(&tid) { InstallPhase::Completed } else if job.failed.iter().any(|f| f.tool_id == tid) { InstallPhase::Failed } else { InstallPhase::Queued },
                                            progress: if job.completed_ids.contains(&tid) { 100 } else { 0 },
                                            transferred_text: None,
                                            message: None,
                                            error: None,
                                            started_at: None,
                                            finished_at: None,
                                            logs: Vec::new(),
                                        });
                                        let is_row_running = job.is_running && matches!(item.status, InstallStatus::Starting | InstallStatus::Running);
                                        let is_row_queued = job.is_running && item.status == InstallStatus::Queued;
                                        let q_pos = if is_row_queued { get_waiting_queue_position(&job, &tid) } else { None };
                                        let is_done = item.status == InstallStatus::Success || item.phase == InstallPhase::Completed;
                                        let is_failed = item.status == InstallStatus::Error || item.phase == InstallPhase::Failed;
                                        let is_cancelled = item.status == InstallStatus::Cancelled || item.phase == InstallPhase::Cancelled;
                                        let menu_key = format!("active-{tid}");
                                        let log_key = menu_key.clone();
                                        let has_logs = !item.logs.is_empty();
                                        let logs_text = item.logs.join("\n");
                                        let tid_open = tid.clone();
                                        let tid_open2 = tid.clone();
                                        let tid_open3 = tid.clone();
                                        let tid_cancel = tid.clone();
                                        let tid_retry = tid.clone();
                                        let tid_rm = tid.clone();
                                        let mk_btn = menu_key.clone();
                                        let mk_chk = menu_key.clone();
                                        let lk_btn = log_key.clone();
                                        let lk_chk = log_key.clone();
                                        let is_inst = installed_set.contains(tool.id);
                                        let in_fl = in_flight_set.contains(&tid);
                                        let policy = get_tool_uninstall_policy(tool, os);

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
                                                    </div>

                                                    <div class="space-y-1.5 min-w-0">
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
                                                            {item.transferred_text.clone().or_else(|| item.error.clone()).or_else(|| item.message.clone()).unwrap_or_else(|| get_install_phase_label(item.phase, item.action.unwrap_or(InstallAction::Install)).to_string())}
                                                        </p>
                                                    </div>

                                                    <div class="flex items-center justify-end gap-1.5 relative">
                                                        {if is_row_running {
                                                            view! {
                                                                <button type="button" on:click=move |_| on_cancel_tool.run(tid_cancel.clone()) class="min-w-[84px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"ยกเลิก"</button>
                                                            }.into_any()
                                                        } else if is_row_queued {
                                                            view! {
                                                                <button type="button" data-testid=format!("download-remove-queued-{tid}") on:click=move |_| on_cancel_tool.run(tid_cancel.clone()) class="min-w-[96px] px-3 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-rose-50 hover:text-rose-700 hover:border-rose-200 dark:hover:bg-rose-950/40 dark:hover:text-rose-300 dark:hover:border-rose-900/70 transition-colors cursor-pointer whitespace-nowrap">"นำออกจากคิว"</button>
                                                            }.into_any()
                                                        } else if is_failed || is_cancelled {
                                                            view! {
                                                                <button type="button" on:click=move |_| { if can_native_install { on_native_install_tools.run(vec![tid_retry.clone()]); } else { on_request_manual_download.run((tool, os)); } } class="min-w-[84px] inline-flex items-center justify-center gap-1 px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">
                                                                    <UiIcon name="rotate-ccw" class="w-3 h-3" />
                                                                    <span>{if job.is_running { "ต่อคิวใหม่" } else { "ลองใหม่" }}</span>
                                                                </button>
                                                            }.into_any()
                                                        } else {
                                                            view! {
                                                                <button type="button" on:click=move |_| on_open_tool.run(tid_open2.clone()) class="min-w-[84px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดดูคู่มือ"</button>
                                                            }.into_any()
                                                        }}
                                                        <button
                                                            type="button"
                                                            on:click=move |ev| {
                                                                ev.stop_propagation();
                                                                open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) });
                                                            }
                                                            aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {}", tool.name)
                                                            class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                                        >
                                                            <UiIcon name="more-horizontal" class="w-4 h-4" />
                                                        </button>

                                                        {(open_menu_key.get().as_deref() == Some(mk_chk.as_str())).then(|| view! {
                                                            <div on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-48 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                                <button type="button" disabled=!has_logs on:click=move |_| toggle_log(lk_btn.clone()) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                    <UiIcon name="terminal" class="w-3.5 h-3.5" />
                                                                    <span>{if expanded_logs.get().contains(&lk_chk) { "ซ่อนบันทึก Log" } else { "ดูบันทึก Log" }}</span>
                                                                </button>
                                                                <button type="button" on:click=move |_| copy_cli(tool, os) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                    <UiIcon name="copy" class="w-3.5 h-3.5" />
                                                                    <span>{if copied_id.get().as_deref() == Some(tool.id) { "คัดลอกแล้ว" } else { "คัดลอกคำสั่ง CLI" }}</span>
                                                                </button>
                                                                <button type="button" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(tid_open3.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                    <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                    <span>"เปิดหน้ารายละเอียด"</span>
                                                                </button>
                                                                {(can_native_install && is_inst).then(|| view! {
                                                                    <>
                                                                        <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                                        {if policy.can_auto_uninstall {
                                                                            view! {
                                                                                <button type="button" disabled=in_fl on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(tid_rm.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                                    <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                                    <span>"ถอนการติดตั้ง"</span>
                                                                                </button>
                                                                            }.into_any()
                                                                        } else {
                                                                            view! {
                                                                                <div title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                                    <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                                    <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                                </div>
                                                                            }.into_any()
                                                                        }}
                                                                    </>
                                                                })}
                                                            </div>
                                                        })}
                                                    </div>
                                                </div>

                                                {(has_logs && expanded_logs.get().contains(&log_key)).then(|| view! {
                                                    <div class="px-4 sm:px-5 pb-4">
                                                        <pre class="p-3.5 rounded-xl bg-slate-950 text-slate-200 border border-slate-800 font-mono text-[11px] leading-relaxed max-h-44 overflow-auto whitespace-pre-wrap">{logs_text}</pre>
                                                    </div>
                                                })}
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </section>
                        })}

                        {(!pending_queue_tools.is_empty()).then(|| {
                            let action_ids: Vec<String> = actionable_queue_tools.iter().map(|t| t.id.to_string()).collect();
                            let action_count = action_ids.len();
                            let all_upd = installed_auto_q_count == action_count;
                            let batch_btn_label = if job.is_running {
                                if all_upd { format!("เพิ่มเข้าคิวอัปเดต ({action_count})") }
                                else if installed_auto_q_count > 0 { format!("เพิ่มเข้าคิวทั้งหมด ({action_count})") }
                                else { format!("เพิ่มเข้าคิวติดตั้ง ({action_count})") }
                            } else if all_upd { format!("อัปเดตทั้งหมด ({action_count})") }
                            else if installed_auto_q_count > 0 { format!("ติดตั้ง / อัปเดตทั้งหมด ({action_count})") }
                            else { format!("ติดตั้งทั้งหมด ({action_count})") };

                            view! {
                                <section aria-labelledby="pending-queue-heading" class="space-y-3">
                                    <div class="flex flex-wrap items-center justify-between gap-3">
                                        <h2 id="pending-queue-heading" class="text-base font-semibold text-slate-900 dark:text-white">{format!("คิวรอติดตั้ง ({})", pending_queue_tools.len())}</h2>
                                        <div class="flex flex-wrap items-center gap-2">
                                            <button type="button" on:click=move |_| on_open_script_builder.run(()) class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">
                                                <UiIcon name="terminal-square" class="w-3.5 h-3.5" />
                                                <span>"สร้างสคริปต์ติดตั้ง"</span>
                                            </button>
                                            {(can_native_install && action_count > 0).then(|| view! {
                                                <button type="button" on:click=move |_| on_native_install_tools.run(action_ids.clone()) class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors cursor-pointer whitespace-nowrap">
                                                    <UiIcon name=if all_upd { "refresh" } else { "zap" } class="w-3.5 h-3.5" />
                                                    <span>{batch_btn_label}</span>
                                                </button>
                                            })}
                                            <button type="button" on:click=move |_| on_clear_queue.run(()) class="px-2.5 py-1.5 text-xs font-medium text-rose-600 dark:text-rose-400 hover:underline cursor-pointer whitespace-nowrap">"ล้างคิว"</button>
                                        </div>
                                    </div>

                                    <div class="space-y-2.5">
                                        {pending_queue_tools.into_iter().map(|tool| {
                                            let dl = tool.downloads.get(os);
                                            let is_inst = installed_set.contains(tool.id);
                                            let upd = if is_inst { updates.get(tool.id).cloned() } else { None };
                                            let has_upd = upd.is_some();
                                            let can_auto = can_native_install && can_auto_install_tool_on_os(tool, os);
                                            let mk = format!("queue-{}", tool.id);
                                            let mk_btn = mk.clone();
                                            let mk_chk = mk.clone();
                                            let tid = tool.id.to_string();
                                            let tid_open = tid.clone();
                                            let tid_open2 = tid.clone();
                                            let tid_inst = tid.clone();
                                            let tid_rmq = tid.clone();
                                            let tid_uninst = tid.clone();
                                            let policy = get_tool_uninstall_policy(tool, os);
                                            let ver = versions.get(tool.id).cloned();

                                            view! {
                                                <div data-testid=format!("download-queue-row-{}", tool.id) class="px-4 sm:px-5 py-3.5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                                                    <div class="flex items-center gap-3.5 min-w-0">
                                                        <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                                        <div class="min-w-0">
                                                            <button type="button" on:click=move |_| on_open_tool.run(tid_open.clone()) class="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer">{tool.name}</button>
                                                            <p class="text-xs text-slate-500 dark:text-slate-400 truncate">{tool.developer}</p>
                                                        </div>
                                                    </div>
                                                    <p class="text-xs text-slate-600 dark:text-slate-400 truncate">{tool.category_label}</p>
                                                    <div class="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400 min-w-0">
                                                        {if let Some(u) = upd {
                                                            let txt = match ver.or(u.current_version) {
                                                                Some(cv) => format!("{cv} → {}", u.available_version),
                                                                None => format!("มีอัปเดต {}", u.available_version),
                                                            };
                                                            view! {
                                                                <span class="inline-flex items-center gap-1 text-blue-700 dark:text-blue-400 font-medium truncate">
                                                                    <UiIcon name="refresh" class="w-3.5 h-3.5 shrink-0" />
                                                                    <span class="truncate">{txt}</span>
                                                                </span>
                                                            }.into_any()
                                                        } else if is_inst {
                                                            view! {
                                                                <span class="inline-flex items-center gap-1 text-emerald-700 dark:text-emerald-400 font-medium truncate">
                                                                    <UiIcon name="check-circle" class="w-3.5 h-3.5 shrink-0" />
                                                                    <span class="truncate">{match ver { Some(v) => format!("ติดตั้งแล้ว ({v})"), None => "ติดตั้งแล้ว".to_string() }}</span>
                                                                </span>
                                                            }.into_any()
                                                        } else {
                                                            view! { <span class="font-mono tabular-nums truncate">{format!("{} · {}", dl.package_manager.as_str(), dl.file_size)}</span> }.into_any()
                                                        }}
                                                    </div>
                                                    <div class="flex items-center justify-end gap-1.5 relative">
                                                        {if is_inst && !has_upd {
                                                            view! {
                                                                <span class="min-w-[88px] inline-flex items-center justify-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-lg bg-emerald-50/70 text-emerald-700 border border-emerald-200/80 dark:bg-emerald-950/35 dark:text-emerald-300 dark:border-emerald-900/60 whitespace-nowrap">
                                                                    <UiIcon name=if checking { "refresh" } else { "check-circle" } class=if checking { "w-3 h-3 animate-spin shrink-0" } else { "w-3 h-3 shrink-0" } />
                                                                    <span>{if checking { "กำลังเช็ก..." } else { "เวอร์ชันล่าสุด" }}</span>
                                                                </span>
                                                            }.into_any()
                                                        } else {
                                                            let btn_label = if can_auto {
                                                                if job.is_running { if is_inst && has_upd { "ต่อคิวอัปเดต" } else { "ต่อคิวติดตั้ง" } }
                                                                else if is_inst && has_upd { "อัปเดต" } else { "ติดตั้ง" }
                                                            } else { "ดาวน์โหลด" };
                                                            view! {
                                                                <button
                                                                    type="button"
                                                                    on:click=move |_| { if can_auto { on_native_install_tools.run(vec![tid_inst.clone()]); } else { on_request_manual_download.run((tool, os)); } }
                                                                    class=format!(
                                                                        "min-w-[88px] inline-flex items-center justify-center gap-1.5 px-3.5 py-1.5 text-xs font-medium rounded-lg border transition-colors cursor-pointer whitespace-nowrap {}",
                                                                        if can_auto && is_inst && has_upd { "border-blue-200 dark:border-blue-800/80 text-blue-700 dark:text-blue-300 bg-blue-50/70 dark:bg-blue-950/40 hover:bg-blue-100/70 dark:hover:bg-blue-900/50" }
                                                                        else { "border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800" }
                                                                    )
                                                                >
                                                                    <UiIcon name=if can_auto { if is_inst && has_upd { "refresh" } else { "play" } } else { "download" } class="w-3 h-3" />
                                                                    <span>{btn_label}</span>
                                                                </button>
                                                            }.into_any()
                                                        }}
                                                        <button
                                                            type="button"
                                                            on:click=move |ev| {
                                                                ev.stop_propagation();
                                                                open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) });
                                                            }
                                                            aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {}", tool.name)
                                                            class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                                        >
                                                            <UiIcon name="more-horizontal" class="w-4 h-4" />
                                                        </button>
                                                        {(open_menu_key.get().as_deref() == Some(mk_chk.as_str())).then(|| view! {
                                                            <div on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-44 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                                <button type="button" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(tid_open2.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                    <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                    <span>"ดูรายละเอียด"</span>
                                                                </button>
                                                                <button type="button" on:click=move |_| { open_menu_key.set(None); on_remove_from_queue.run(tid_rmq.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 flex items-center gap-2 cursor-pointer">
                                                                    <UiIcon name="trash" class="w-3.5 h-3.5" />
                                                                    <span>"นำออกจากคิว"</span>
                                                                </button>
                                                                {(can_native_install && is_inst).then(|| view! {
                                                                    <>
                                                                        <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                                        {if policy.can_auto_uninstall {
                                                                            view! {
                                                                                <button type="button" on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(tid_uninst.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 flex items-center gap-2 cursor-pointer">
                                                                                    <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                                    <span>"ถอนการติดตั้ง"</span>
                                                                                </button>
                                                                            }.into_any()
                                                                        } else {
                                                                            view! {
                                                                                <div title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                                    <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                                    <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                                </div>
                                                                            }.into_any()
                                                                        }}
                                                                    </>
                                                                })}
                                                            </div>
                                                        })}
                                                    </div>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </section>
                            }
                        })}

                        {(can_native_install && !updatable_tools.is_empty()).then(|| {
                            let enq_ids = enqueueable_updatable_ids.clone();
                            let enq_count = enq_ids.len();
                            view! {
                                <section aria-labelledby="pending-updates-heading" data-testid="pending-updates-section" class="space-y-3">
                                    <div class="flex flex-wrap items-center justify-between gap-3">
                                        <h2 id="pending-updates-heading" class="text-base font-semibold text-slate-900 dark:text-white">{format!("รอการอัปเดต ({})", updatable_tools.len())}</h2>
                                        <button
                                            type="button"
                                            disabled=enq_count == 0
                                            on:click=move |_| on_native_install_tools.run(enq_ids.clone())
                                            class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-50 transition-colors cursor-pointer whitespace-nowrap"
                                        >
                                            <UiIcon name="refresh" class="w-3.5 h-3.5" />
                                            <span>{if enq_count == 0 { "อยู่ในคิวทั้งหมดแล้ว".to_string() } else if job.is_running { format!("เพิ่มเข้าคิวอัปเดต ({enq_count})") } else { format!("อัปเดตทั้งหมด ({enq_count})") }}</span>
                                        </button>
                                    </div>
                                    <div class="space-y-2.5">
                                        {updatable_tools.into_iter().map(|tool| {
                                            let u = updates.get(tool.id).cloned();
                                            let ver = versions.get(tool.id).cloned();
                                            let in_fl = in_flight_set.contains(tool.id);
                                            let st = job.items_by_tool_id.get(tool.id).map(|i| i.status);
                                            let qp = get_waiting_queue_position(&job, tool.id);
                                            let mk = format!("update-{}", tool.id);
                                            let mk_btn = mk.clone();
                                            let mk_chk = mk.clone();
                                            let tid = tool.id.to_string();
                                            let tid_open = tid.clone();
                                            let tid_open2 = tid.clone();
                                            let tid_open3 = tid.clone();
                                            let tid_upd = tid.clone();
                                            let tid_rm = tid.clone();
                                            let policy = get_tool_uninstall_policy(tool, os);

                                            view! {
                                                <div data-testid=format!("pending-update-row-{}", tool.id) class="px-4 sm:px-5 py-3.5 rounded-xl bg-white dark:bg-[#111827] border border-blue-200/80 dark:border-blue-900/70 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                                                    <div class="flex items-center gap-3.5 min-w-0">
                                                        <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                                        <div class="min-w-0">
                                                            <button type="button" on:click=move |_| on_open_tool.run(tid_open.clone()) class="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer">{tool.name}</button>
                                                            <p class="text-xs text-slate-500 dark:text-slate-400 truncate">{tool.developer}</p>
                                                        </div>
                                                    </div>
                                                    <p class="text-xs text-slate-600 dark:text-slate-400 truncate">{tool.category_label}</p>
                                                    <div class="flex items-center gap-1.5 text-xs font-medium min-w-0">
                                                        {u.map(|info| view! {
                                                            <span class="inline-flex items-center gap-1.5 text-blue-700 dark:text-blue-400 truncate">
                                                                <UiIcon name="refresh" class="w-3.5 h-3.5 shrink-0" />
                                                                <span class="truncate">
                                                                    {match ver.or(info.current_version) {
                                                                        Some(cv) => format!("เวอร์ชัน {cv} → มีอัปเดต {}", info.available_version),
                                                                        None => format!("มีอัปเดต {}", info.available_version),
                                                                    }}
                                                                </span>
                                                            </span>
                                                        })}
                                                    </div>
                                                    <div class="flex items-center justify-end gap-1.5 relative">
                                                        <button
                                                            type="button"
                                                            disabled=in_fl
                                                            on:click=move |_| on_native_install_tools.run(vec![tid_upd.clone()])
                                                            class="min-w-[84px] inline-flex items-center justify-center gap-1.5 px-3.5 py-1.5 text-xs font-medium rounded-lg border border-blue-200 dark:border-blue-800/80 text-blue-700 dark:text-blue-300 bg-blue-50/60 dark:bg-blue-950/35 hover:bg-blue-100/70 dark:hover:bg-blue-900/50 disabled:opacity-60 disabled:cursor-not-allowed transition-colors cursor-pointer whitespace-nowrap"
                                                        >
                                                            <UiIcon name=if in_fl && st == Some(InstallStatus::Queued) { "clock" } else { "refresh" } class=if in_fl && st != Some(InstallStatus::Queued) { "w-3 h-3 animate-spin" } else { "w-3 h-3" } />
                                                            <span>{if in_fl { if st == Some(InstallStatus::Queued) { format!("รอคิว{}", qp.map(|p| format!(" (#{p})")).unwrap_or_default()) } else { "กำลังอัปเดต...".to_string() } } else if job.is_running { "ต่อคิวอัปเดต".to_string() } else { "อัปเดต".to_string() }}</span>
                                                        </button>
                                                        <button type="button" on:click=move |_| on_open_tool.run(tid_open2.clone()) class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดดูคู่มือ"</button>
                                                        <button type="button" data-testid=format!("installed-more-btn-{}", tool.id) on:click=move |ev| { ev.stop_propagation(); open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) }); } aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {}", tool.name) class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer">
                                                            <UiIcon name="more-horizontal" class="w-4 h-4" />
                                                        </button>
                                                        {(open_menu_key.get().as_deref() == Some(mk_chk.as_str())).then(|| view! {
                                                            <div on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-52 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                                <button type="button" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(tid_open3.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                    <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                    <span>"ดูรายละเอียด"</span>
                                                                </button>
                                                                <button type="button" on:click=move |_| copy_cli(tool, os) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                    <UiIcon name="copy" class="w-3.5 h-3.5" />
                                                                    <span>{if copied_id.get().as_deref() == Some(tool.id) { "คัดลอกแล้ว" } else { "คัดลอกคำสั่ง CLI" }}</span>
                                                                </button>
                                                                <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                                {if policy.can_auto_uninstall {
                                                                    view! {
                                                                        <button type="button" data-testid=format!("installed-uninstall-action-{}", tool.id) disabled=in_fl on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(tid_rm.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                            <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                            <span>"ถอนการติดตั้ง"</span>
                                                                        </button>
                                                                    }.into_any()
                                                                } else {
                                                                    view! {
                                                                        <div title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                            <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                            <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                        </div>
                                                                    }.into_any()
                                                                }}
                                                            </div>
                                                        })}
                                                    </div>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </section>
                            }
                        })}

                        <section aria-labelledby="recent-downloads-heading" class="space-y-3">
                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <h2 id="recent-downloads-heading" class="text-base font-semibold text-slate-900 dark:text-white">"รายการล่าสุด"</h2>
                                {(!hist.is_empty()).then(|| view! {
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
                                                    aria-pressed=(hf == val).to_string()
                                                    class=if hf == val {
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
                                })}
                            </div>

                            {if filtered_history.is_empty() {
                                view! {
                                    <div class="p-8 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 text-center space-y-3">
                                        <div class="w-11 h-11 mx-auto rounded-xl bg-slate-100 dark:bg-slate-800 text-slate-500 dark:text-slate-400 flex items-center justify-center">
                                            <UiIcon name="cloud-download" class="w-5 h-5" />
                                        </div>
                                        <div class="space-y-1 max-w-md mx-auto">
                                            <p class="text-sm font-semibold text-slate-900 dark:text-white">
                                                {if hist.is_empty() { "ยังไม่มีประวัติการดาวน์โหลดหรือการติดตั้ง" } else { "ไม่พบรายการที่ตรงกับตัวกรอง" }}
                                            </p>
                                            <p class="text-xs text-slate-600 dark:text-slate-400 leading-relaxed">
                                                {if hist.is_empty() {
                                                    "เมื่อเริ่มติดตั้งหรือดาวน์โหลดโปรแกรมผ่าน MIT รายการจะแสดงความคืบหน้าและสถานะล่าสุดที่นี่"
                                                } else {
                                                    "ลองเปลี่ยนตัวกรองเป็น \"ทั้งหมด\" เพื่อดูรายการทั้งหมด"
                                                }}
                                            </p>
                                        </div>
                                        {hist.is_empty().then(|| view! {
                                            <button type="button" on:click=move |_| on_browse_catalog.run(()) class="inline-flex items-center gap-1.5 px-4 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors cursor-pointer">
                                                <span>"ไปเลือกโปรแกรม"</span>
                                                <UiIcon name="arrow-right" class="w-3.5 h-3.5" />
                                            </button>
                                        })}
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="space-y-2.5">
                                        {filtered_history.into_iter().map(|entry| {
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
                                            let mk_chk = mk.clone();
                                            let lk_btn = lk.clone();
                                            let lk_chk = lk.clone();
                                            let has_logs = entry.logs.as_ref().map(|l| !l.is_empty()).unwrap_or(false);
                                            let logs_text = entry.logs.as_ref().map(|l| l.join("\n")).unwrap_or_default();
                                            let eid_rm = entry.id.clone();
                                            let rel_time = format_relative_time_thai(&entry.timestamp, now_i64);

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
                                                            <span class="text-slate-500 dark:text-slate-400">{rel_time}</span>
                                                            <span class="px-1.5 py-0.5 rounded bg-slate-100 dark:bg-slate-800 text-[10px] font-medium text-slate-600 dark:text-slate-300">{get_platform_display_name(entry.os)}</span>
                                                        </div>
                                                        <div class="flex items-center justify-end gap-1.5 relative">
                                                            {match tool {
                                                                Some(t) if is_failed || entry.status == HistoryStatus::Cancelled => {
                                                                    let in_fl = can_native_install && in_flight_set.contains(t.id);
                                                                    view! {
                                                                        <button type="button" disabled=in_fl on:click=move |_| { if can_native_install { on_native_install_tools.run(vec![t.id.to_string()]); } else { on_request_manual_download.run((t, entry.os)); } } class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 disabled:opacity-50 transition-colors cursor-pointer whitespace-nowrap">
                                                                            {if in_fl { "อยู่ในคิวแล้ว" } else if job.is_running && can_native_install { "ต่อคิวใหม่" } else { "ลองอีกครั้ง" }}
                                                                        </button>
                                                                    }.into_any()
                                                                }
                                                                Some(t) => view! {
                                                                    <button type="button" on:click=move |_| on_open_tool.run(t.id.to_string()) class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดดูคู่มือ"</button>
                                                                }.into_any(),
                                                                None => view! {
                                                                    <button type="button" on:click=move |_| on_open_script_builder.run(()) class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดสคริปต์"</button>
                                                                }.into_any(),
                                                            }}
                                                            <button type="button" on:click=move |ev| { ev.stop_propagation(); open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) }); } aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {display_title}") class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer">
                                                                <UiIcon name="more-horizontal" class="w-4 h-4" />
                                                            </button>
                                                            {(open_menu_key.get().as_deref() == Some(mk_chk.as_str())).then(|| view! {
                                                                <div on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-48 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                                    {tool.map(|t| view! {
                                                                        <button type="button" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(t.id.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                            <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                            <span>"ดูรายละเอียด"</span>
                                                                        </button>
                                                                    })}
                                                                    {has_logs.then(|| view! {
                                                                        <button type="button" on:click=move |_| toggle_log(lk_btn.clone()) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                            <UiIcon name="terminal" class="w-3.5 h-3.5" />
                                                                            <span>{if expanded_logs.get().contains(&lk_chk) { "ซ่อนบันทึก Log" } else { "ดูบันทึก Log" }}</span>
                                                                        </button>
                                                                    })}
                                                                    <button type="button" on:click=move |_| { open_menu_key.set(None); on_remove_history_entry.run(eid_rm.clone()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 flex items-center gap-2 cursor-pointer">
                                                                        <UiIcon name="trash" class="w-3.5 h-3.5" />
                                                                        <span>"ลบออกจากรายการ"</span>
                                                                    </button>
                                                                    {tool.filter(|t| can_native_install && installed_set.contains(t.id)).map(|t| {
                                                                        let policy = get_tool_uninstall_policy(t, os);
                                                                        let in_fl = in_flight_set.contains(t.id);
                                                                        view! {
                                                                            <>
                                                                                <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                                                {if policy.can_auto_uninstall {
                                                                                    view! {
                                                                                        <button type="button" disabled=in_fl on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(t.id.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                                            <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                                            <span>"ถอนการติดตั้ง"</span>
                                                                                        </button>
                                                                                    }.into_any()
                                                                                } else {
                                                                                    view! {
                                                                                        <div title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                                            <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                                            <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                                        </div>
                                                                                    }.into_any()
                                                                                }}
                                                                            </>
                                                                        }
                                                                    })}
                                                                </div>
                                                            })}
                                                        </div>
                                                    </div>
                                                    {(has_logs && expanded_logs.get().contains(&lk)).then(|| view! {
                                                        <div class="px-4 sm:px-5 pb-4">
                                                            <pre class="p-3.5 rounded-xl bg-slate-950 text-slate-200 border border-slate-800 font-mono text-[11px] leading-relaxed max-h-44 overflow-auto whitespace-pre-wrap">{logs_text}</pre>
                                                        </div>
                                                    })}
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }}
                        </section>

                        {(if can_native_install { !remaining_installed.is_empty() } else { !installed_tools.is_empty() }).then(|| {
                            let display_list = if can_native_install { remaining_installed } else { installed_tools };
                            let count = display_list.len();
                            view! {
                                <section aria-labelledby="installed-apps-heading" class="space-y-3">
                                    <button type="button" on:click=move |_| is_installed_expanded.update(|v| *v = !*v) class="flex items-center gap-2 text-left cursor-pointer group">
                                        <h2 id="installed-apps-heading" class="text-base font-semibold text-slate-900 dark:text-white group-hover:text-blue-600 dark:group-hover:text-blue-400 transition-colors">
                                            {format!("โปรแกรมที่ติดตั้งแล้วในเครื่อง ({count})")}
                                        </h2>
                                        <UiIcon name=if is_installed_expanded.get() { "chevron-up" } else { "chevron-down" } class="w-4 h-4 text-slate-400" />
                                    </button>
                                    {is_installed_expanded.get().then(|| view! {
                                        <div class="space-y-2.5">
                                            {display_list.into_iter().map(|tool| {
                                                let ver = versions.get(tool.id).cloned();
                                                let upd = updates.get(tool.id).cloned();
                                                let mk = format!("installed-{}", tool.id);
                                                let mk_btn = mk.clone();
                                                let mk_chk = mk.clone();
                                                let policy = get_tool_uninstall_policy(tool, os);
                                                let in_fl = in_flight_set.contains(tool.id);

                                                view! {
                                                    <div class="px-4 sm:px-5 py-3.5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 grid grid-cols-1 md:grid-cols-[minmax(0,2.2fr)_minmax(0,1fr)_minmax(0,1.8fr)_auto] items-center gap-3 md:gap-4">
                                                        <div class="flex items-center gap-3.5 min-w-0">
                                                            <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                                            <div class="min-w-0">
                                                                <button type="button" on:click=move |_| on_open_tool.run(tool.id.to_string()) class="text-sm font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer">{tool.name}</button>
                                                                <p class="text-xs text-slate-500 dark:text-slate-400 truncate">{tool.developer}</p>
                                                            </div>
                                                        </div>
                                                        <p class="text-xs text-slate-600 dark:text-slate-400 truncate">{tool.category_label}</p>
                                                        <div class="flex items-center gap-1.5 text-xs font-medium min-w-0">
                                                            {match upd {
                                                                Some(u) => view! {
                                                                    <span class="inline-flex items-center gap-1.5 text-blue-700 dark:text-blue-400 truncate">
                                                                        <UiIcon name="refresh" class="w-3.5 h-3.5 shrink-0" />
                                                                        <span class="truncate">{match ver.or(u.current_version) { Some(cv) => format!("เวอร์ชัน {cv} → มีอัปเดต {}", u.available_version), None => format!("มีอัปเดต {}", u.available_version) }}</span>
                                                                    </span>
                                                                }.into_any(),
                                                                None => view! {
                                                                    <span class="inline-flex items-center gap-1.5 text-emerald-700 dark:text-emerald-400 truncate">
                                                                        <UiIcon name="check-circle" class="w-3.5 h-3.5 shrink-0" />
                                                                        <span class="truncate">{format!("{}{}", match ver { Some(v) => format!("เวอร์ชัน {v}"), None => "ติดตั้งแล้ว".to_string() }, if checked { " · ล่าสุดแล้ว" } else { "" })}</span>
                                                                    </span>
                                                                }.into_any(),
                                                            }}
                                                        </div>
                                                        <div class="flex items-center justify-end gap-1.5 relative">
                                                            <button type="button" on:click=move |_| on_open_tool.run(tool.id.to_string()) class="min-w-[92px] px-3.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap">"เปิดดูคู่มือ"</button>
                                                            <button type="button" data-testid=format!("installed-more-btn-{}", tool.id) on:click=move |ev| { ev.stop_propagation(); open_menu_key.update(|cur| *cur = if cur.as_deref() == Some(mk_btn.as_str()) { None } else { Some(mk_btn.clone()) }); } aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {}", tool.name) class="p-1.5 rounded-lg text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer">
                                                                <UiIcon name="more-horizontal" class="w-4 h-4" />
                                                            </button>
                                                            {(open_menu_key.get().as_deref() == Some(mk_chk.as_str())).then(|| view! {
                                                                <div on:click=move |ev| ev.stop_propagation() class="absolute right-0 top-full mt-1.5 z-30 w-52 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl">
                                                                    <button type="button" on:click=move |_| { open_menu_key.set(None); on_open_tool.run(tool.id.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                        <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                                                        <span>"ดูรายละเอียด"</span>
                                                                    </button>
                                                                    <button type="button" on:click=move |_| copy_cli(tool, os) class="w-full px-3.5 py-2 text-left text-xs text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 flex items-center gap-2 cursor-pointer">
                                                                        <UiIcon name="copy" class="w-3.5 h-3.5" />
                                                                        <span>{if copied_id.get().as_deref() == Some(tool.id) { "คัดลอกแล้ว" } else { "คัดลอกคำสั่ง CLI" }}</span>
                                                                    </button>
                                                                    {can_native_install.then(|| view! {
                                                                        <>
                                                                            <div class="my-1 border-t border-slate-100 dark:border-slate-800" />
                                                                            {if policy.can_auto_uninstall {
                                                                                view! {
                                                                                    <button type="button" data-testid=format!("installed-uninstall-action-{}", tool.id) disabled=in_fl on:click=move |_| { open_menu_key.set(None); on_request_uninstall_tool.run(tool.id.to_string()); } class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer">
                                                                                        <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                                        <span>"ถอนการติดตั้ง"</span>
                                                                                    </button>
                                                                                }.into_any()
                                                                            } else {
                                                                                view! {
                                                                                    <div title=policy.protected_reason.unwrap_or("") class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed">
                                                                                        <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                                        <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                                                    </div>
                                                                                }.into_any()
                                                                            }}
                                                                        </>
                                                                    })}
                                                                </div>
                                                            })}
                                                        </div>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    })}
                                </section>
                            }
                        })}
                    </>
                }
            }}
        </div>
    }
}
