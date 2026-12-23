use std::collections::HashSet;
use leptos::prelude::*;
use mit_core::catalog_data::{find_tool, STARTER_PACKS};
use mit_core::install_progress::{get_install_phase_label, get_os_display_name, is_os_mismatched};
use mit_core::install_queue::is_tool_active_or_queued_in_job;
use mit_core::toolkit_logic::{can_auto_install_tool_on_os, generate_install_script};
use mit_core::types::{
    DetectedHostOS, ITTool, InstallAction, InstallJobState, InstallStatus, PlatformOS,
};
use crate::components::copy_button::CopyButton;
use crate::icons::{EmblemSize, PlatformIcon, ToolEmblem, UiIcon};

#[derive(Debug, Clone)]
pub struct ScriptDownloadRequest {
    pub filename: String,
    pub shell_label: String,
    pub content: String,
    pub os: PlatformOS,
    pub tool_count: usize,
}

#[component]
pub fn ScriptBuilderModal(
    is_open: Signal<bool>,
    selected_os: Signal<PlatformOS>,
    host_os: Signal<DetectedHostOS>,
    queue_ids: Signal<Vec<String>>,
    installed_ids: Signal<Vec<String>>,
    available_update_ids: Signal<Option<Vec<String>>>,
    can_native_install: bool,
    install_job: Signal<InstallJobState>,
    on_close: Callback<()>,
    on_select_os: Callback<PlatformOS>,
    on_switch_to_host: Callback<()>,
    on_remove_from_queue: Callback<String>,
    on_clear_queue: Callback<()>,
    on_apply_starter_pack: Callback<&'static str>,
    on_native_install_batch: Callback<Vec<String>>,
    on_request_script_download: Callback<ScriptDownloadRequest>,
    on_open_downloads: Callback<()>,
    on_cancel_install: Callback<()>,
) -> impl IntoView {
    view! {
        <Show when=move || is_open.get()>
            {move || {
                let os = selected_os.get();
                let host = host_os.get();
                let q_ids = queue_ids.get();
                let queued_tools: Vec<&'static ITTool> =
                    q_ids.iter().filter_map(|id| find_tool(id)).collect();
                let installed = installed_ids.get();
                let upd_ids_opt = available_update_ids.get();
                let script = generate_install_script(
                    &queued_tools,
                    os,
                    &installed,
                    upd_ids_opt.as_deref(),
                );
                let job = install_job.get();

                let installed_set: HashSet<&str> = installed.iter().map(|s| s.as_str()).collect();
                let update_set: Option<HashSet<&str>> = upd_ids_opt
                    .as_ref()
                    .map(|ids| ids.iter().map(|s| s.as_str()).collect());

                let auto_tools: Vec<&'static ITTool> = queued_tools
                    .iter()
                    .copied()
                    .filter(|t| can_auto_install_tool_on_os(t, os))
                    .collect();
                let actionable_tools: Vec<&'static ITTool> = auto_tools
                    .iter()
                    .copied()
                    .filter(|t| {
                        !installed_set.contains(t.id)
                            || update_set.as_ref().map(|s| s.contains(t.id)).unwrap_or(true)
                    })
                    .collect();
                let enqueueable_ids: Vec<String> = actionable_tools
                    .iter()
                    .filter(|t| !is_tool_active_or_queued_in_job(&job, t.id))
                    .map(|t| t.id.to_string())
                    .collect();
                let installed_auto_count = actionable_tools
                    .iter()
                    .filter(|t| installed_set.contains(t.id))
                    .count();
                let all_auto_updates = !actionable_tools.is_empty()
                    && installed_auto_count == actionable_tools.len();
                let has_auto_updates = installed_auto_count > 0;
                let os_mismatch = is_os_mismatched(os, host);
                let host_label = get_os_display_name(host);
                let can_switch_host = host.to_platform_os().is_some();

                let script_dl_req = ScriptDownloadRequest {
                    filename: script.filename.to_string(),
                    shell_label: script.shell_label.to_string(),
                    content: script.content.clone(),
                    os,
                    tool_count: queued_tools.len(),
                };
                let script_content_sig = Signal::derive({
                    let c = script.content.clone();
                    move || c.clone()
                });
                let enqueue_for_btn = enqueueable_ids.clone();
                let current_tool_info = job.current_tool_id.as_deref().and_then(|cid| {
                    let name = find_tool(cid).map(|t| t.name).unwrap_or(cid);
                    let prog = job.items_by_tool_id.get(cid)?;
                    Some((name.to_string(), prog.clone()))
                });

                let native_btn_label = if actionable_tools.is_empty() {
                    "ทุกโปรแกรมเป็นเวอร์ชันล่าสุดแล้ว".to_string()
                } else if enqueueable_ids.is_empty() {
                    "ทุกรายการอยู่ในคิวแล้ว".to_string()
                } else if job.is_running {
                    format!("เพิ่มเข้าคิวทันที ({})", enqueueable_ids.len())
                } else if all_auto_updates {
                    format!("อัปเดตทั้งหมดทันที ({})", enqueueable_ids.len())
                } else if has_auto_updates {
                    format!("ติดตั้ง / อัปเดตทั้งหมด ({})", enqueueable_ids.len())
                } else {
                    format!("ติดตั้งทั้งหมดทันที ({})", enqueueable_ids.len())
                };

                view! {
                    <div
                        class="fixed inset-0 z-50 flex items-center justify-center p-4 sm:p-6 bg-slate-950/55 backdrop-blur-[2px]"
                        role="dialog"
                        aria-modal="true"
                        aria-labelledby="script-modal-title"
                    >
                        <div class="w-full max-w-5xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
                            <div class="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4 shrink-0">
                                <div>
                                    <h2 id="script-modal-title" class="text-lg font-bold text-slate-900 dark:text-white">
                                        "ตัวสร้างสคริปต์ติดตั้งอัตโนมัติ (Batch Script)"
                                    </h2>
                                    <p class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                                        {format!("ติดตั้งโปรแกรมที่เลือกหลายตัวพร้อมกันในครั้งเดียวด้วย {}", script.shell_label)}
                                    </p>
                                </div>
                                <button
                                    type="button"
                                    on:click=move |_| on_close.run(())
                                    aria-label="ปิดหน้าต่างตัวสร้างสคริปต์"
                                    class="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                >
                                    <UiIcon name="x" class="w-5 h-5" />
                                </button>
                            </div>

                            <div class="flex-1 overflow-y-auto p-6 space-y-6">
                                {os_mismatch.then(|| view! {
                                    <div class="px-4 py-3 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-2.5 text-xs text-amber-950 dark:text-amber-200">
                                        <span class="flex items-start sm:items-center gap-2">
                                            <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
                                            <span>
                                                "สคริปต์นี้กำลังสร้างสำหรับ "
                                                <strong>{get_os_display_name(match os { PlatformOS::Windows => DetectedHostOS::Windows, PlatformOS::Macos => DetectedHostOS::Macos })}</strong>
                                                " ซึ่งไม่ตรงกับเครื่องปัจจุบันของคุณ ("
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

                                <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                                    <div role="group" aria-label="เลือกระบบสำหรับสคริปต์" class="inline-flex items-center gap-1 p-1 bg-slate-100 dark:bg-slate-800 rounded-lg self-start">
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
                                            <span>"Windows (.ps1)"</span>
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
                                            <span>"macOS (.sh)"</span>
                                        </button>
                                    </div>

                                    <div class="flex flex-wrap items-center gap-2">
                                        <span class="text-xs text-slate-500 dark:text-slate-400">"โหลดชุดแนะนำ:"</span>
                                        {STARTER_PACKS.iter().map(|pack| {
                                            let pid = pack.id;
                                            view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| on_apply_starter_pack.run(pid)
                                                    class="px-2.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors whitespace-nowrap cursor-pointer"
                                                >
                                                    {pack.name}
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>

                                <div class="grid grid-cols-1 lg:grid-cols-5 gap-6">
                                    <div class="lg:col-span-2 space-y-3">
                                        <div class="flex items-center justify-between">
                                            <h3 class="text-xs font-semibold text-slate-700 dark:text-slate-300">
                                                "โปรแกรมในคิว ("
                                                <span class="font-mono tabular-nums">{queued_tools.len()}</span>
                                                ")"
                                            </h3>
                                            {(!queued_tools.is_empty()).then(|| view! {
                                                <button
                                                    type="button"
                                                    on:click=move |_| on_clear_queue.run(())
                                                    class="text-xs text-rose-600 dark:text-rose-400 hover:underline cursor-pointer"
                                                >
                                                    "ล้างคิวทั้งหมด"
                                                </button>
                                            })}
                                        </div>

                                        {if queued_tools.is_empty() {
                                            view! {
                                                <div class="p-5 rounded-xl border border-dashed border-slate-300 dark:border-slate-700 text-center space-y-2">
                                                    <p class="text-xs text-slate-600 dark:text-slate-400 leading-relaxed">
                                                        "ยังไม่ได้เลือกโปรแกรมเข้าคิว สามารถกดเลือกชุดแนะนำด้านบน หรือกด \"เพิ่มลงสคริปต์\" จากหน้าโปรแกรมได้เลย"
                                                    </p>
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <ul class="divide-y divide-slate-100 dark:divide-slate-800 border border-slate-200 dark:border-slate-800 rounded-xl overflow-hidden bg-slate-50/50 dark:bg-slate-900/40">
                                                    {queued_tools.iter().map(|tool| {
                                                        let tid = tool.id.to_string();
                                                        let is_inst = installed_set.contains(tool.id);
                                                        let has_upd = is_inst && update_set.as_ref().map(|s| s.contains(tool.id)).unwrap_or(true);
                                                        let is_latest = is_inst && update_set.is_some() && !has_upd;
                                                        let in_active = is_tool_active_or_queued_in_job(&job, tool.id);
                                                        let active_status = job.items_by_tool_id.get(tool.id).map(|i| i.status);
                                                        let sub_text = if is_latest {
                                                            "เป็นเวอร์ชันล่าสุดแล้ว".to_string()
                                                        } else {
                                                            format!(
                                                                "{}{}",
                                                                tool.downloads.get(os).package_manager.as_str(),
                                                                if has_upd { " upgrade" } else { "" }
                                                            )
                                                        };
                                                        view! {
                                                            <li class="px-3.5 py-2.5 flex items-center justify-between gap-2.5">
                                                                <div class="flex items-center gap-2.5 min-w-0">
                                                                    <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                                                    <div class="min-w-0">
                                                                        <div class="flex items-center gap-1.5 min-w-0">
                                                                            <p class="text-xs font-semibold text-slate-900 dark:text-white truncate">{tool.name}</p>
                                                                            {if in_active {
                                                                                view! { <span class="px-1.5 py-0.5 rounded bg-amber-50 text-amber-700 dark:bg-amber-950/60 dark:text-amber-300 text-[10px] font-semibold shrink-0">{if active_status == Some(InstallStatus::Queued) { "รอคิว" } else { "กำลังทำ" }}</span> }.into_any()
                                                                            } else if has_upd {
                                                                                view! { <span class="px-1.5 py-0.5 rounded bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300 text-[10px] font-semibold shrink-0">"อัปเดต"</span> }.into_any()
                                                                            } else if is_latest {
                                                                                view! { <span class="px-1.5 py-0.5 rounded bg-emerald-50 text-emerald-700 dark:bg-emerald-950/60 dark:text-emerald-300 text-[10px] font-semibold shrink-0">"ล่าสุดแล้ว"</span> }.into_any()
                                                                            } else {
                                                                                view! { <span /> }.into_any()
                                                                            }}
                                                                        </div>
                                                                        <p class="text-[11px] font-mono text-slate-500 dark:text-slate-400 truncate">{sub_text}</p>
                                                                    </div>
                                                                </div>
                                                                <button
                                                                    type="button"
                                                                    on:click=move |_| on_remove_from_queue.run(tid.clone())
                                                                    aria-label=format!("นำ {} ออกจากคิว", tool.name)
                                                                    class="p-1.5 text-slate-400 hover:text-rose-600 dark:hover:text-rose-400 rounded-md cursor-pointer"
                                                                >
                                                                    <UiIcon name="trash" class="w-3.5 h-3.5" />
                                                                </button>
                                                            </li>
                                                        }
                                                    }).collect_view()}
                                                </ul>
                                            }.into_any()
                                        }}
                                    </div>

                                    <div class="lg:col-span-3 flex flex-col space-y-2.5">
                                        <div class="flex items-center justify-between gap-2">
                                            <span class="text-xs font-mono text-slate-600 dark:text-slate-400">{script.filename}</span>
                                            <CopyButton
                                                text=script_content_sig
                                                label="คัดลอกสคริปต์"
                                                aria_label="คัดลอกสคริปต์ทั้งหมด"
                                            />
                                        </div>
                                        <pre
                                            data-testid="generated-script-preview"
                                            class="flex-1 min-h-[260px] max-h-[360px] p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 font-mono text-xs leading-relaxed overflow-auto whitespace-pre"
                                        >
                                            <code>{script.content.clone()}</code>
                                        </pre>
                                    </div>
                                </div>

                                {(can_native_install && (job.is_running || job.finished)).then(|| {
                                    let bar_color = if !job.is_running && job.failed.is_empty() {
                                        "bg-emerald-500"
                                    } else if !job.is_running && !job.failed.is_empty() {
                                        "bg-amber-500"
                                    } else {
                                        "bg-blue-500"
                                    };
                                    let recent_logs = if job.logs.len() > 10 {
                                        job.logs[job.logs.len() - 10..].join("\n")
                                    } else {
                                        job.logs.join("\n")
                                    };
                                    view! {
                                        <div data-testid="batch-install-progress" class="p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 space-y-3">
                                            <div class="flex flex-wrap items-center justify-between gap-3">
                                                <div class="flex items-center gap-2 text-xs font-medium min-w-0">
                                                    {if job.is_running {
                                                        view! { <UiIcon name="loader" class="w-4 h-4 text-blue-400 animate-spin shrink-0" /> }.into_any()
                                                    } else if !job.failed.is_empty() {
                                                        view! { <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-400 shrink-0" /> }.into_any()
                                                    } else {
                                                        view! { <UiIcon name="check-circle" class="w-4 h-4 text-emerald-400 shrink-0" /> }.into_any()
                                                    }}
                                                    <span class="truncate">
                                                        {job.status_message.clone().unwrap_or_else(|| {
                                                            if job.is_running { "กำลังติดตั้งชุดโปรแกรม...".to_string() } else { "ติดตั้งชุดโปรแกรมเสร็จสิ้น".to_string() }
                                                        })}
                                                    </span>
                                                    {(job.total > 0).then(|| view! {
                                                        <span class="font-mono tabular-nums text-slate-400 shrink-0">
                                                            {format!("({}/{})", job.completed_ids.len(), job.total)}
                                                        </span>
                                                    })}
                                                </div>
                                                <div class="flex items-center gap-2.5 shrink-0">
                                                    <span class="font-mono tabular-nums text-sm font-bold text-white">{format!("{}%", job.overall_progress)}</span>
                                                    {job.is_running.then(|| view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| on_cancel_install.run(())
                                                            class="inline-flex items-center gap-1 px-2.5 py-1 text-xs font-medium rounded-md bg-rose-600/20 text-rose-300 hover:bg-rose-600/30 border border-rose-500/40 whitespace-nowrap shrink-0 cursor-pointer"
                                                        >
                                                            <UiIcon name="square" class="w-3 h-3" />
                                                            <span>"ยกเลิก"</span>
                                                        </button>
                                                    })}
                                                </div>
                                            </div>
                                            <div class="w-full h-2 rounded-full bg-slate-800 overflow-hidden">
                                                <div
                                                    class=format!("h-full rounded-full transition-all duration-300 ease-out {bar_color}")
                                                    style=format!("width: {}%", job.overall_progress.min(100))
                                                />
                                            </div>
                                            {current_tool_info.map(|(cname, cprog)| view! {
                                                <div class="flex items-center justify-between gap-2 text-[11px] text-slate-300">
                                                    <span class="truncate">
                                                        {format!(
                                                            "{cname} · {}{}",
                                                            get_install_phase_label(cprog.phase, cprog.action.unwrap_or(InstallAction::Install)),
                                                            cprog.transferred_text.as_deref().map(|t| format!(" ({t})")).unwrap_or_default()
                                                        )}
                                                    </span>
                                                    <span class="font-mono tabular-nums shrink-0">{format!("{}%", cprog.progress)}</span>
                                                </div>
                                            })}
                                            {(!recent_logs.is_empty()).then(|| view! {
                                                <pre class="max-h-32 overflow-auto font-mono text-[11px] text-slate-300 leading-relaxed whitespace-pre-wrap">{recent_logs}</pre>
                                            })}
                                            <div class="pt-1 flex justify-end">
                                                <button
                                                    type="button"
                                                    on:click=move |_| {
                                                        on_close.run(());
                                                        on_open_downloads.run(());
                                                    }
                                                    class="inline-flex items-center gap-1 text-[11px] font-semibold text-blue-400 hover:text-blue-300 hover:underline cursor-pointer"
                                                >
                                                    <span>"เปิดหน้าการดาวน์โหลด"</span>
                                                    <UiIcon name="arrow-right" class="w-3 h-3" />
                                                </button>
                                            </div>
                                        </div>
                                    }
                                })}
                            </div>

                            <div class="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-between gap-3 shrink-0">
                                <p class="text-xs text-slate-500 dark:text-slate-400">
                                    {if can_native_install {
                                        "โหมด Desktop: กดติดตั้งทั้งหมดได้ทันที หรือดาวน์โหลดสคริปต์เก็บไว้ใช้ภายหลัง"
                                    } else if os == PlatformOS::Windows {
                                        "รองรับ Windows 10/11 ที่มี App Installer (winget) ในตัว"
                                    } else {
                                        "หากเครื่องยังไม่มี Homebrew สคริปต์จะติดตั้งให้อัตโนมัติ"
                                    }}
                                </p>
                                <div class="flex items-center gap-2.5">
                                    <button
                                        type="button"
                                        on:click=move |_| on_close.run(())
                                        class="px-4 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                    >
                                        "ปิดหน้าต่าง"
                                    </button>
                                    <button
                                        type="button"
                                        on:click=move |_| on_request_script_download.run(script_dl_req.clone())
                                        disabled=queued_tools.is_empty()
                                        class=if can_native_install {
                                            "inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg transition-colors whitespace-nowrap cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed border border-slate-300 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-100 dark:hover:bg-slate-800"
                                        } else {
                                            "inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg transition-colors whitespace-nowrap cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed bg-blue-600 text-white hover:bg-blue-700"
                                        }
                                    >
                                        <UiIcon name="download" class="w-3.5 h-3.5" />
                                        <span>{format!("ดาวน์โหลดไฟล์ {}", script.filename)}</span>
                                    </button>
                                    {can_native_install.then(|| view! {
                                        <button
                                            type="button"
                                            data-testid="native-batch-install-btn"
                                            on:click=move |_| on_native_install_batch.run(enqueue_for_btn.clone())
                                            disabled=enqueueable_ids.is_empty()
                                            class="inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-45 disabled:cursor-not-allowed transition-colors whitespace-nowrap cursor-pointer"
                                        >
                                            <UiIcon name=if all_auto_updates { "refresh" } else { "zap" } class="w-3.5 h-3.5" />
                                            <span>{native_btn_label}</span>
                                        </button>
                                    })}
                                </div>
                            </div>
                        </div>
                    </div>
                }
            }}
        </Show>
    }
}
