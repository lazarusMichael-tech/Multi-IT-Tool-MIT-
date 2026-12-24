use std::collections::{HashMap, HashSet};
use leptos::prelude::*;
use mit_core::catalog_data::IT_TOOLS;
use mit_core::install_progress::{format_scan_timestamp_thai, get_os_display_name, is_os_mismatched};
use mit_core::system_check::{
    generate_system_check_script, merge_installed_state, parse_system_check_result,
};
use mit_core::types::{DetectedHostOS, DoctorCheckStatus, EnvDoctorReport, PlatformOS};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use crate::bridge::{local_tz_offset_minutes_for_iso, now_iso_string};
use crate::components::copy_button::CopyButton;
use crate::components::focus_trap::use_modal_focus_trap;
use crate::icons::{EmblemSize, PlatformIcon, ToolEmblem, UiIcon};

#[derive(Debug, Clone)]
pub struct SysCheckDownloadRequest {
    pub filename: String,
    pub shell_label: String,
    pub content: String,
    pub os: PlatformOS,
}

#[derive(Debug, Clone)]
pub struct ApplyScanPayload {
    pub installed_ids: Vec<String>,
    pub versions: HashMap<String, String>,
    pub scanned_at: String,
    pub detected_os: Option<PlatformOS>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModalTab {
    Scan,
    Summary,
    Doctor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatusFilter {
    All,
    Installed,
    Missing,
}

#[component]
pub fn SystemCheckModal(
    is_open: Signal<bool>,
    selected_os: Signal<PlatformOS>,
    host_os: Signal<DetectedHostOS>,
    installed_ids: Signal<Vec<String>>,
    installed_versions: Signal<HashMap<String, String>>,
    last_scanned_at: Signal<Option<String>>,
    is_auto_scanning: Signal<bool>,
    is_native_bridge: bool,
    doctor_report: Signal<Option<EnvDoctorReport>>,
    is_running_doctor: Signal<bool>,
    on_run_doctor: Callback<()>,
    on_close: Callback<()>,
    on_select_os: Callback<PlatformOS>,
    on_switch_to_host: Callback<()>,
    on_request_script_download: Callback<SysCheckDownloadRequest>,
    on_run_native_scan: Callback<()>,
    on_apply_scan_result: Callback<ApplyScanPayload>,
    on_toggle_installed: Callback<String>,
    on_clear_installed: Callback<()>,
    on_add_missing_to_queue: Callback<Vec<String>>,
    on_open_tool: Callback<String>,
) -> impl IntoView {
    let active_tab = RwSignal::new(if is_native_bridge { ModalTab::Summary } else { ModalTab::Scan });
    let raw_input = RwSignal::new(String::new());
    let sync_replace = RwSignal::new(true);
    let error_msg = RwSignal::new(Option::<String>::None);
    let status_notice = RwSignal::new(Option::<String>::None);
    let status_filter = RwSignal::new(StatusFilter::All);
    let file_input_ref = NodeRef::<leptos::html::Input>::new();
    let dialog_ref = NodeRef::<leptos::html::Div>::new();
    use_modal_focus_trap(is_open, dialog_ref);

    let apply_parsed = Callback::new(move |_: ()| {
        let all_ids: Vec<&'static str> = IT_TOOLS.iter().map(|t| t.id).collect();
        let input = raw_input.get_untracked();
        let parsed = parse_system_check_result(&input, &all_ids, &now_iso_string());
        if !parsed.ok {
            error_msg.set(parsed.error);
            status_notice.set(None);
            return;
        }
        let replace = sync_replace.get_untracked();
        let next_ids = merge_installed_state(&installed_ids.get_untracked(), &parsed.installed_ids, replace);
        let next_versions = if replace {
            parsed.versions.clone()
        } else {
            let mut merged = installed_versions.get_untracked();
            for (k, v) in parsed.versions {
                merged.insert(k, v);
            }
            merged
        };
        let ignored_note = if !parsed.ignored_ids.is_empty() {
            format!(" (ข้ามรหัสที่ไม่อยู่ในคลัง {} รายการ)", parsed.ignored_ids.len())
        } else {
            String::new()
        };
        let found_count = parsed.installed_ids.len();
        on_apply_scan_result.run(ApplyScanPayload {
            installed_ids: next_ids,
            versions: next_versions,
            scanned_at: parsed.scanned_at.unwrap_or_else(now_iso_string),
            detected_os: parsed.detected_os,
        });
        error_msg.set(None);
        raw_input.set(String::new());
        status_notice.set(Some(format!(
            "ซิงก์ผลสแกนเรียบร้อยแล้ว พบโปรแกรมที่ติดตั้งแล้ว {found_count} รายการ{ignored_note}"
        )));
        status_filter.set(StatusFilter::Installed);
        active_tab.set(ModalTab::Summary);
    });

    let on_file_change = move |ev: web_sys::Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input_el) = target.dyn_into::<web_sys::HtmlInputElement>() else { return };
        let Some(files) = input_el.files() else { return };
        let Some(file) = files.get(0) else { return };
        input_el.set_value("");
        // Use Blob::text() Promise instead of FileReader.onload.forget() to avoid closure leaks.
        spawn_local(async move {
            match JsFuture::from(file.text()).await {
                Ok(val) => {
                    if let Some(text) = val.as_string() {
                        let _ = raw_input.try_set(text);
                        let _ = error_msg.try_set(None);
                    }
                }
                Err(_) => {
                    let _ = error_msg.try_set(Some("ไม่สามารถอ่านไฟล์ที่เลือกได้".to_string()));
                }
            }
        });
    };

    view! {
        <Show when=move || is_open.get()>
            {move || {
                let os = selected_os.get();
                let host = host_os.get();
                let installed = installed_ids.get();
                let versions = installed_versions.get();
                let installed_set: HashSet<&str> = installed.iter().map(|s| s.as_str()).collect();
                let missing_ids: Vec<String> = IT_TOOLS
                    .iter()
                    .filter(|t| !installed_set.contains(t.id))
                    .map(|t| t.id.to_string())
                    .collect();
                let missing_count = missing_ids.len();
                let script = generate_system_check_script(IT_TOOLS, os);
                let script_sig = Signal::derive({
                    let c = script.content.clone();
                    move || c.clone()
                });
                let dl_req = SysCheckDownloadRequest {
                    filename: script.filename.to_string(),
                    shell_label: script.shell_label.to_string(),
                    content: script.content.clone(),
                    os,
                };
                let formatted_scan = last_scanned_at.get().as_deref().and_then(|iso| {
                    format_scan_timestamp_thai(Some(iso), local_tz_offset_minutes_for_iso(iso))
                });
                let os_mismatch = is_os_mismatched(os, host);
                let host_label = get_os_display_name(host);
                let can_switch_host = host.to_platform_os().is_some();
                let scanning = is_auto_scanning.get();
                let cur_tab = active_tab.get();
                let cur_filter = status_filter.get();

                let visible_tools: Vec<_> = IT_TOOLS
                    .iter()
                    .filter(|t| match cur_filter {
                        StatusFilter::All => true,
                        StatusFilter::Installed => installed_set.contains(t.id),
                        StatusFilter::Missing => !installed_set.contains(t.id),
                    })
                    .collect();

                view! {
                    <div
                        node_ref=dialog_ref
                        tabindex="-1"
                        class="fixed inset-0 z-50 flex items-center justify-center p-4 sm:p-6 bg-slate-950/55 backdrop-blur-[2px] focus:outline-none"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="system-check-modal-title"
                    >
                        <div class="w-full max-w-5xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
                            <div class="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4 shrink-0">
                                <div class="min-w-0">
                                    <h2 id="system-check-modal-title" class="text-lg font-bold text-slate-900 dark:text-white flex items-center gap-2">
                                        <UiIcon name="monitor-check" class="w-5 h-5 text-blue-600 dark:text-blue-400 shrink-0" />
                                        <span>"System Check — ตรวจเช็กโปรแกรมในเครื่อง"</span>
                                    </h2>
                                    <p class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                                        {format!("ตรวจสอบทั้ง {} โปรแกรมในเครื่องแบบอ่านอย่างเดียว (Read-Only) และซิงก์สถานะติดตั้งเข้าแอปทันที", IT_TOOLS.len())}
                                    </p>
                                </div>
                                <button
                                    type="button"
                                    on:click=move |_| on_close.run(())
                                    aria-label="ปิดหน้าต่าง System Check"
                                    class="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
                                >
                                    <UiIcon name="x" class="w-5 h-5" />
                                </button>
                            </div>

                            <div class="px-6 pt-3 border-b border-slate-200 dark:border-slate-800 flex flex-wrap items-center justify-between gap-3 shrink-0 bg-slate-50/50 dark:bg-slate-900/30">
                                <div role="tablist" aria-label="โหมดของ System Check" class="flex items-center gap-1">
                                    <button
                                        type="button"
                                        role="tab"
                                        aria-selected=(cur_tab == ModalTab::Scan).to_string()
                                        on:click=move |_| active_tab.set(ModalTab::Scan)
                                        class=if cur_tab == ModalTab::Scan {
                                            "px-3.5 py-2.5 text-xs font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400"
                                        } else {
                                            "px-3.5 py-2.5 text-xs font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                        }
                                    >
                                        "สแกนเครื่อง & นำเข้าผลลัพธ์"
                                    </button>
                                    <button
                                        type="button"
                                        role="tab"
                                        aria-selected=(cur_tab == ModalTab::Summary).to_string()
                                        on:click=move |_| active_tab.set(ModalTab::Summary)
                                        class=if cur_tab == ModalTab::Summary {
                                            "px-3.5 py-2.5 text-xs font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400"
                                        } else {
                                            "px-3.5 py-2.5 text-xs font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                        }
                                    >
                                        {format!("สรุปสถานะในเครื่อง ({}/{})", installed.len(), IT_TOOLS.len())}
                                    </button>
                                    <button
                                        type="button"
                                        role="tab"
                                        data-testid="system-check-doctor-tab"
                                        aria-selected=(cur_tab == ModalTab::Doctor).to_string()
                                        on:click=move |_| {
                                            active_tab.set(ModalTab::Doctor);
                                            if is_native_bridge && doctor_report.with_untracked(|r| r.is_none()) {
                                                on_run_doctor.run(());
                                            }
                                        }
                                        class=if cur_tab == ModalTab::Doctor {
                                            "px-3.5 py-2.5 text-xs font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400"
                                        } else {
                                            "px-3.5 py-2.5 text-xs font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                        }
                                    >
                                        "ตรวจสุขภาพเครื่อง (Env Doctor)"
                                    </button>
                                </div>

                                <div class="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400 pb-2.5">
                                    <span>
                                        "พบแล้ว "
                                        <strong class="font-mono tabular-nums text-emerald-700 dark:text-emerald-400">{installed.len()}</strong>
                                        {format!("/{}", IT_TOOLS.len())}
                                    </span>
                                    {formatted_scan.map(|ts| view! {
                                        <>
                                            <span aria-hidden="true">"·"</span>
                                            <span>{format!("สแกนล่าสุด {ts}")}</span>
                                        </>
                                    })}
                                </div>
                            </div>

                            <div class="flex-1 overflow-y-auto p-6 space-y-5">
                                {move || status_notice.get().map(|notice| view! {
                                    <div role="status" class="p-3.5 rounded-xl bg-emerald-50 dark:bg-emerald-950/40 border border-emerald-200 dark:border-emerald-900/60 flex items-center justify-between gap-3 text-xs text-emerald-800 dark:text-emerald-300">
                                        <span class="flex items-center gap-2 font-medium">
                                            <UiIcon name="check-circle" class="w-4 h-4 shrink-0" />
                                            <span>{notice}</span>
                                        </span>
                                        <button
                                            type="button"
                                            on:click=move |_| status_notice.set(None)
                                            aria-label="ปิดข้อความแจ้งเตือน"
                                            class="text-emerald-700 dark:text-emerald-400 hover:underline whitespace-nowrap shrink-0 cursor-pointer"
                                        >
                                            "ปิด"
                                        </button>
                                    </div>
                                })}

                                {if cur_tab == ModalTab::Doctor {
                                    let running_doc = is_running_doctor.get();
                                    let report_opt = doctor_report.get();
                                    view! {
                                        <div data-testid="env-doctor-panel" class="space-y-4">
                                            <div class="flex flex-wrap items-center justify-between gap-3">
                                                <div class="space-y-0.5">
                                                    <h3 class="text-sm font-semibold text-slate-900 dark:text-white">
                                                        "Environment Doctor — ตรวจสุขภาพสภาพแวดล้อมนักพัฒนา (Read-Only)"
                                                    </h3>
                                                    <p class="text-xs text-slate-500 dark:text-slate-400">
                                                        "ตรวจสอบ winget/Homebrew, การตั้งค่า Git, JAVA_HOME, ลำดับ Python PATH, พอร์ตชนกัน และ WSL/Xcode CLT โดยไม่แก้ไขระบบ"
                                                    </p>
                                                </div>
                                                {is_native_bridge.then(|| view! {
                                                    <button
                                                        type="button"
                                                        on:click=move |_| on_run_doctor.run(())
                                                        disabled=running_doc
                                                        class="inline-flex items-center gap-1.5 px-3.5 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-50 transition-colors whitespace-nowrap cursor-pointer"
                                                    >
                                                        <UiIcon name="refresh" class=if running_doc { "w-3.5 h-3.5 animate-spin" } else { "w-3.5 h-3.5" } />
                                                        <span>{if running_doc { "กำลังตรวจ..." } else { "ตรวจสุขภาพเครื่องซ้ำ" }}</span>
                                                    </button>
                                                })}
                                            </div>

                                            {if !is_native_bridge {
                                                view! {
                                                    <div class="p-8 text-center rounded-xl border border-dashed border-slate-300 dark:border-slate-700 space-y-2">
                                                        <p class="text-sm font-semibold text-slate-900 dark:text-white">"ฟีเจอร์นี้ทำงานอัตโนมัติในแอป Desktop (Tauri)"</p>
                                                        <p class="text-xs text-slate-500 dark:text-slate-400">"เปิดแอป Multi IT Tool บน Windows หรือ macOS เพื่อตรวจสุขภาพเครื่องแบบ Read-Only ทันที"</p>
                                                    </div>
                                                }.into_any()
                                            } else if running_doc && report_opt.is_none() {
                                                view! {
                                                    <div class="p-10 text-center rounded-xl border border-slate-200 dark:border-slate-800 space-y-2">
                                                        <UiIcon name="loader" class="w-6 h-6 mx-auto text-blue-600 dark:text-blue-400 animate-spin" />
                                                        <p class="text-xs text-slate-600 dark:text-slate-400">"กำลังตรวจสอบสภาพแวดล้อมเครื่อง..."</p>
                                                    </div>
                                                }.into_any()
                                            } else if let Some(report) = report_opt {
                                                view! {
                                                    <div class="space-y-3">
                                                        {report.checks.into_iter().map(|chk| {
                                                            let (badge_cls, badge_lbl, icon_name) = match chk.status {
                                                                DoctorCheckStatus::Ok => (
                                                                    "bg-emerald-50 text-emerald-700 border-emerald-200 dark:bg-emerald-950/50 dark:text-emerald-300 dark:border-emerald-900/70",
                                                                    "พร้อมใช้งาน",
                                                                    "check-circle",
                                                                ),
                                                                DoctorCheckStatus::Warn => (
                                                                    "bg-amber-50 text-amber-800 border-amber-200 dark:bg-amber-950/45 dark:text-amber-300 dark:border-amber-900/70",
                                                                    "คำแนะนำ",
                                                                    "alert-triangle",
                                                                ),
                                                                DoctorCheckStatus::Error => (
                                                                    "bg-rose-50 text-rose-700 border-rose-200 dark:bg-rose-950/45 dark:text-rose-300 dark:border-rose-900/70",
                                                                    "ควรแก้ไข",
                                                                    "x-circle",
                                                                ),
                                                            };
                                                            view! {
                                                                <div class="p-4 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/50 space-y-2">
                                                                    <div class="flex flex-wrap items-start justify-between gap-2">
                                                                        <div class="space-y-0.5 min-w-0">
                                                                            <p class="text-xs sm:text-sm font-semibold text-slate-900 dark:text-white">{chk.title}</p>
                                                                            <p class="text-xs font-medium text-slate-700 dark:text-slate-300">{chk.summary}</p>
                                                                        </div>
                                                                        <span class=format!("inline-flex items-center gap-1 px-2 py-0.5 rounded-full text-[11px] font-semibold border shrink-0 {badge_cls}")>
                                                                            <UiIcon name=icon_name class="w-3 h-3 shrink-0" />
                                                                            <span>{badge_lbl}</span>
                                                                        </span>
                                                                    </div>
                                                                    {chk.detail.map(|d| view! {
                                                                        <p class="text-xs text-slate-500 dark:text-slate-400 leading-relaxed">{d}</p>
                                                                    })}
                                                                    {chk.fix_command.map(|cmd| {
                                                                        let cmd_sig = Signal::derive({
                                                                            let c = cmd.clone();
                                                                            move || c.clone()
                                                                        });
                                                                        view! {
                                                                            <div class="p-2.5 rounded-lg bg-slate-950 text-slate-100 border border-slate-800 flex items-center justify-between gap-2">
                                                                                <code class="font-mono text-[11px] overflow-x-auto whitespace-nowrap">{cmd}</code>
                                                                                <CopyButton text=cmd_sig label="คัดลอก" aria_label="คัดลอกคำสั่งแก้ไข" />
                                                                            </div>
                                                                        }
                                                                    })}
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div class="p-8 text-center rounded-xl border border-dashed border-slate-300 dark:border-slate-700 space-y-3">
                                                        <p class="text-xs text-slate-600 dark:text-slate-400">"กดปุ่มด้านบนเพื่อเริ่มตรวจสอบสภาพแวดล้อมของเครื่อง"</p>
                                                    </div>
                                                }.into_any()
                                            }}
                                        </div>
                                    }.into_any()
                                } else if cur_tab == ModalTab::Scan {
                                    view! {
                                        <div class="space-y-5">
                                            {os_mismatch.then(|| view! {
                                                <div class="px-4 py-3 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-2.5 text-xs text-amber-950 dark:text-amber-200">
                                                    <span class="flex items-start sm:items-center gap-2">
                                                        <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
                                                        <span>
                                                            "สคริปต์สแกนถูกเลือกเป็น "
                                                            <strong>{if os == PlatformOS::Windows { "Windows" } else { "macOS" }}</strong>
                                                            " ซึ่งไม่ตรงกับเครื่องปัจจุบัน ("
                                                            <strong>{host_label}</strong>
                                                            ")"
                                                        </span>
                                                    </span>
                                                    {can_switch_host.then(|| view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| on_switch_to_host.run(())
                                                            class="font-semibold text-amber-900 dark:text-amber-300 hover:underline whitespace-nowrap shrink-0 cursor-pointer"
                                                        >
                                                            {format!("สลับเป็นโหมด {host_label}")}
                                                        </button>
                                                    })}
                                                </div>
                                            })}

                                            <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                                <div role="group" aria-label="เลือกระบบสำหรับสคริปต์สแกน" class="inline-flex items-center gap-1 p-1 bg-slate-100 dark:bg-slate-800 rounded-lg self-start">
                                                    <button
                                                        type="button"
                                                        on:click=move |_| on_select_os.run(PlatformOS::Windows)
                                                        aria-pressed=(os == PlatformOS::Windows).to_string()
                                                        class=if os == PlatformOS::Windows {
                                                            "inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                                        } else {
                                                            "inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                                        }
                                                    >
                                                        <PlatformIcon os=PlatformOS::Windows class="w-3.5 h-3.5" />
                                                        <span>"Windows (PowerShell)"</span>
                                                    </button>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| on_select_os.run(PlatformOS::Macos)
                                                        aria-pressed=(os == PlatformOS::Macos).to_string()
                                                        class=if os == PlatformOS::Macos {
                                                            "inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                                        } else {
                                                            "inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                                        }
                                                    >
                                                        <PlatformIcon os=PlatformOS::Macos class="w-3.5 h-3.5" />
                                                        <span>"macOS (Terminal)"</span>
                                                    </button>
                                                </div>

                                                {if is_native_bridge {
                                                    view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| on_run_native_scan.run(())
                                                            disabled=scanning
                                                            class="inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg bg-emerald-600 text-white hover:bg-emerald-700 disabled:opacity-50 transition-colors whitespace-nowrap shrink-0 cursor-pointer"
                                                        >
                                                            <UiIcon name="refresh" class=if scanning { "w-3.5 h-3.5 animate-spin" } else { "w-3.5 h-3.5" } />
                                                            <span>{if scanning { "กำลังสแกนเครื่อง..." } else { "สแกนเครื่องอัตโนมัติ (Desktop)" }}</span>
                                                        </button>
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <span class="text-xs text-slate-500 dark:text-slate-400">
                                                            "รองรับ Desktop Bridge (Tauri Rust) อัตโนมัติเมื่อเปิดในแอปเดสก์ท็อป"
                                                        </span>
                                                    }.into_any()
                                                }}
                                            </div>

                                            <div class="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
                                                <section class="lg:col-span-7 space-y-3">
                                                    <div>
                                                        <h3 class="text-sm font-semibold text-slate-900 dark:text-white">
                                                            {format!("1. รันสคริปต์สแกนใน {}", script.shell_label)}
                                                        </h3>
                                                        <p class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                                                            "อ่านตรวจเฉพาะโปรแกรมที่ติดตั้งไว้ (ไม่แก้ระบบ) และคัดลอกผลลงคลิปบอร์ดให้อัตโนมัติ"
                                                        </p>
                                                    </div>

                                                    <div class="flex flex-wrap items-center justify-between gap-2">
                                                        <span class="inline-flex items-center gap-1.5 text-xs font-mono text-slate-600 dark:text-slate-400">
                                                            <UiIcon name="terminal" class="w-3.5 h-3.5" />
                                                            {script.filename}
                                                        </span>
                                                        <div class="flex items-center gap-2">
                                                            <button
                                                                type="button"
                                                                on:click=move |_| on_request_script_download.run(dl_req.clone())
                                                                class="inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors whitespace-nowrap cursor-pointer"
                                                            >
                                                                <UiIcon name="download" class="w-3.5 h-3.5" />
                                                                <span>"ดาวน์โหลดไฟล์"</span>
                                                            </button>
                                                            <CopyButton
                                                                text=script_sig
                                                                label="คัดลอกสคริปต์"
                                                                aria_label="คัดลอกสคริปต์ System Check"
                                                            />
                                                        </div>
                                                    </div>

                                                    <pre
                                                        data-testid="system-check-script-preview"
                                                        class="h-[290px] p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 font-mono text-xs leading-relaxed overflow-auto whitespace-pre"
                                                    >
                                                        <code>{script.content.clone()}</code>
                                                    </pre>
                                                </section>

                                                <section class="lg:col-span-5 space-y-3">
                                                    <div>
                                                        <h3 class="text-sm font-semibold text-slate-900 dark:text-white">
                                                            "2. วางผลลัพธ์ที่ได้จาก Terminal"
                                                        </h3>
                                                        <p class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                                                            {format!("กด {} ในช่องด้านล่าง หรืออัปโหลดไฟล์ผลลัพธ์เพื่อซิงก์ทันที", if os == PlatformOS::Windows { "Ctrl+V" } else { "Cmd+V" })}
                                                        </p>
                                                    </div>

                                                    <div>
                                                        <label for="system-check-result-input" class="sr-only">
                                                            "ผลลัพธ์ JSON จาก System Check"
                                                        </label>
                                                        <textarea
                                                            id="system-check-result-input"
                                                            data-testid="system-check-input"
                                                            rows="8"
                                                            prop:value=move || raw_input.get()
                                                            on:input=move |ev| {
                                                                raw_input.set(event_target_value(&ev));
                                                                if error_msg.get_untracked().is_some() {
                                                                    error_msg.set(None);
                                                                }
                                                            }
                                                            placeholder="วางผลลัพธ์ที่นี่ เช่น\n{\"mitSystemCheck\":1,\"os\":\"windows\",\"installed\":[\"vscode\",\"git\",\"nodejs\"],\"versions\":{\"nodejs\":\"v22.12.0\"}}"
                                                            class="w-full p-3.5 rounded-xl bg-slate-50 dark:bg-slate-900 border border-slate-200 dark:border-slate-700 focus:border-blue-500 focus:bg-white dark:focus:bg-slate-950 font-mono text-xs text-slate-900 dark:text-slate-100 placeholder:text-slate-400 focus:outline-none resize-none leading-relaxed"
                                                        />
                                                    </div>

                                                    <div class="flex items-center gap-4 text-xs text-slate-600 dark:text-slate-400">
                                                        <label class="inline-flex items-center gap-1.5 cursor-pointer">
                                                            <input
                                                                type="radio"
                                                                name="sync-mode"
                                                                prop:checked=move || sync_replace.get()
                                                                on:change=move |_| sync_replace.set(true)
                                                                class="accent-blue-600"
                                                            />
                                                            <span>"แทนที่เช็กลิสต์เดิม"</span>
                                                        </label>
                                                        <label class="inline-flex items-center gap-1.5 cursor-pointer">
                                                            <input
                                                                type="radio"
                                                                name="sync-mode"
                                                                prop:checked=move || !sync_replace.get()
                                                                on:change=move |_| sync_replace.set(false)
                                                                class="accent-blue-600"
                                                            />
                                                            <span>"รวมเพิ่มกับของเดิม"</span>
                                                        </label>
                                                    </div>

                                                    {move || error_msg.get().map(|err| view! {
                                                        <div role="alert" data-testid="system-check-error" class="p-3 rounded-lg bg-rose-50 dark:bg-rose-950/40 border border-rose-200 dark:border-rose-900/60 flex items-start gap-2 text-xs text-rose-700 dark:text-rose-300">
                                                            <UiIcon name="alert-circle" class="w-4 h-4 shrink-0 mt-0.5" />
                                                            <span>{err}</span>
                                                        </div>
                                                    })}

                                                    <div class="flex flex-wrap items-center gap-2.5 pt-1">
                                                        <button
                                                            type="button"
                                                            on:click=move |_| apply_parsed.run(())
                                                            class="flex-1 inline-flex items-center justify-center gap-2 px-4 py-2.5 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                                                        >
                                                            <UiIcon name="monitor-check" class="w-4 h-4" />
                                                            <span>"นำเข้าผลสแกน"</span>
                                                        </button>
                                                        <input
                                                            node_ref=file_input_ref
                                                            type="file"
                                                            accept=".json,.txt"
                                                            on:change=on_file_change
                                                            class="hidden"
                                                        />
                                                        <button
                                                            type="button"
                                                            on:click=move |_| {
                                                                if let Some(el) = file_input_ref.get() {
                                                                    el.click();
                                                                }
                                                            }
                                                            class="inline-flex items-center gap-1.5 px-3.5 py-2.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors whitespace-nowrap cursor-pointer"
                                                        >
                                                            <UiIcon name="upload" class="w-3.5 h-3.5" />
                                                            <span>"อัปโหลด .json"</span>
                                                        </button>
                                                    </div>
                                                </section>
                                            </div>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div class="space-y-4">
                                            <div class="flex flex-wrap items-center justify-between gap-3">
                                                <div role="group" aria-label="กรองสถานะโปรแกรมในเครื่อง" class="inline-flex items-center gap-1 p-1 bg-slate-100 dark:bg-slate-800 rounded-lg">
                                                    <button
                                                        type="button"
                                                        on:click=move |_| status_filter.set(StatusFilter::All)
                                                        aria-pressed=(cur_filter == StatusFilter::All).to_string()
                                                        class=if cur_filter == StatusFilter::All {
                                                            "px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                                        } else {
                                                            "px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap cursor-pointer text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                                        }
                                                    >
                                                        {format!("ทั้งหมด ({})", IT_TOOLS.len())}
                                                    </button>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| status_filter.set(StatusFilter::Installed)
                                                        aria-pressed=(cur_filter == StatusFilter::Installed).to_string()
                                                        class=if cur_filter == StatusFilter::Installed {
                                                            "px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                                        } else {
                                                            "px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap cursor-pointer text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                                        }
                                                    >
                                                        {format!("ติดตั้งแล้ว ({})", installed.len())}
                                                    </button>
                                                    <button
                                                        type="button"
                                                        on:click=move |_| status_filter.set(StatusFilter::Missing)
                                                        aria-pressed=(cur_filter == StatusFilter::Missing).to_string()
                                                        class=if cur_filter == StatusFilter::Missing {
                                                            "px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                                        } else {
                                                            "px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap cursor-pointer text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                                        }
                                                    >
                                                        {format!("ยังไม่ติดตั้ง ({missing_count})")}
                                                    </button>
                                                </div>

                                                <div class="flex items-center gap-2">
                                                    {is_native_bridge.then(|| view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| on_run_native_scan.run(())
                                                            disabled=scanning
                                                            class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold rounded-lg bg-emerald-600 text-white hover:bg-emerald-700 disabled:opacity-50 transition-colors whitespace-nowrap cursor-pointer"
                                                        >
                                                            <UiIcon name="refresh" class=if scanning { "w-3.5 h-3.5 animate-spin" } else { "w-3.5 h-3.5" } />
                                                            <span>{if scanning { "กำลังสแกน..." } else { "สแกนอัตโนมัติซ้ำ" }}</span>
                                                        </button>
                                                    })}
                                                    {(!installed.is_empty()).then(|| view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| {
                                                                on_clear_installed.run(());
                                                                status_notice.set(None);
                                                            }
                                                            class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 rounded-lg transition-colors whitespace-nowrap cursor-pointer"
                                                        >
                                                            <UiIcon name="trash" class="w-3.5 h-3.5" />
                                                            <span>"ล้างสถานะทั้งหมด"</span>
                                                        </button>
                                                    })}
                                                </div>
                                            </div>

                                            {if visible_tools.is_empty() {
                                                view! {
                                                    <div class="py-12 px-6 text-center rounded-xl border border-dashed border-slate-300 dark:border-slate-700 space-y-2">
                                                        <p class="text-sm font-medium text-slate-900 dark:text-white">
                                                            {if cur_filter == StatusFilter::Installed { "ยังไม่มีรายการที่ตรวจพบว่าติดตั้งแล้ว" } else { "ติดตั้งครบทุกโปรแกรมในคลังแล้ว!" }}
                                                        </p>
                                                        <p class="text-xs text-slate-500 dark:text-slate-400">
                                                            {if cur_filter == StatusFilter::Installed {
                                                                "กลับไปที่แท็บ \"สแกนเครื่อง & นำเข้าผลลัพธ์\" เพื่อรันสคริปต์ตรวจเช็ก หรือกดติ๊กเองจากรายการทั้งหมด"
                                                            } else {
                                                                "เครื่องของคุณมีครบทุกโปรแกรมในคลัง MIT"
                                                            }}
                                                        </p>
                                                    </div>
                                                }.into_any()
                                            } else {
                                                view! {
                                                    <div data-testid="system-check-summary-list" class="grid grid-cols-1 md:grid-cols-2 gap-2.5">
                                                        {visible_tools.into_iter().map(|tool| {
                                                            let is_inst = installed_set.contains(tool.id);
                                                            let ver = versions.get(tool.id).cloned();
                                                            let tid_open = tool.id.to_string();
                                                            let tid_tog = tool.id.to_string();
                                                            view! {
                                                                <div class="px-3.5 py-2.5 rounded-xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-900/50 flex items-center justify-between gap-3">
                                                                    <div class="flex items-center gap-3 min-w-0">
                                                                        <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                                                        <div class="min-w-0">
                                                                            <button
                                                                                type="button"
                                                                                on:click=move |_| {
                                                                                    on_close.run(());
                                                                                    on_open_tool.run(tid_open.clone());
                                                                                }
                                                                                class="text-xs font-semibold text-slate-900 dark:text-white hover:text-blue-600 dark:hover:text-blue-400 truncate block text-left cursor-pointer"
                                                                            >
                                                                                {tool.name}
                                                                            </button>
                                                                            <p class="text-[11px] text-slate-500 dark:text-slate-400 truncate">
                                                                                {tool.category_label}
                                                                                {ver.map(|v| view! {
                                                                                    <span class="font-mono text-emerald-700 dark:text-emerald-400">{format!(" · {v}")}</span>
                                                                                })}
                                                                            </p>
                                                                        </div>
                                                                    </div>
                                                                    <button
                                                                        type="button"
                                                                        on:click=move |_| on_toggle_installed.run(tid_tog.clone())
                                                                        aria-pressed=is_inst.to_string()
                                                                        aria-label=if is_inst {
                                                                            format!("ยกเลิกสถานะติดตั้งแล้วของ {}", tool.name)
                                                                        } else {
                                                                            format!("ทำเครื่องหมายว่าติดตั้ง {} แล้ว", tool.name)
                                                                        }
                                                                        class=if is_inst {
                                                                            "inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium rounded-lg transition-colors whitespace-nowrap shrink-0 cursor-pointer text-emerald-700 bg-emerald-50 hover:bg-emerald-100 dark:text-emerald-300 dark:bg-emerald-950/60 dark:hover:bg-emerald-950"
                                                                        } else {
                                                                            "inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium rounded-lg transition-colors whitespace-nowrap shrink-0 cursor-pointer text-slate-600 hover:bg-slate-100 dark:text-slate-400 dark:hover:bg-slate-800"
                                                                        }
                                                                    >
                                                                        <UiIcon name=if is_inst { "check-circle" } else { "circle" } class="w-3.5 h-3.5" />
                                                                        <span>{if is_inst { "ติดตั้งแล้ว" } else { "ยังไม่ติดตั้ง" }}</span>
                                                                    </button>
                                                                </div>
                                                            }
                                                        }).collect_view()}
                                                    </div>
                                                }.into_any()
                                            }}
                                        </div>
                                    }.into_any()
                                }}
                            </div>

                            <div class="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-between gap-3 shrink-0">
                                <p class="text-xs text-slate-500 dark:text-slate-400">
                                    "สถานะการติดตั้งจะถูกบันทึกไว้ในเครื่องนี้โดยอัตโนมัติ และเปิดดูได้ตลอดเวลา"
                                </p>
                                <div class="flex items-center gap-2.5">
                                    {(cur_tab == ModalTab::Summary && missing_count > 0 && missing_count < IT_TOOLS.len()).then(|| {
                                        let batch: Vec<String> = missing_ids.iter().take(8).cloned().collect();
                                        view! {
                                            <button
                                                type="button"
                                                on:click=move |_| {
                                                    on_add_missing_to_queue.run(batch.clone());
                                                    on_close.run(());
                                                }
                                                class="px-3.5 py-2 text-xs font-semibold rounded-lg border border-blue-200 dark:border-blue-800 text-blue-700 dark:text-blue-300 hover:bg-blue-50 dark:hover:bg-blue-950/50 transition-colors whitespace-nowrap cursor-pointer"
                                            >
                                                "เพิ่มโปรแกรมที่ยังไม่มีเข้าสคริปต์"
                                            </button>
                                        }
                                    })}
                                    <button
                                        type="button"
                                        on:click=move |_| on_close.run(())
                                        class="px-4 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                    >
                                        "ปิดหน้าต่าง"
                                    </button>
                                </div>
                            </div>
                        </div>
                    </div>
                }
            }}
        </Show>
    }
}
