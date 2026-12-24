use std::collections::{HashMap, HashSet};
use leptos::prelude::*;
use mit_core::catalog_data::{find_tool, IT_TOOLS, STARTER_PACKS};
use mit_core::install_progress::{get_install_phase_label, get_os_display_name, is_os_mismatched};
use mit_core::install_queue::is_tool_active_or_queued_in_job;
use mit_core::toolkit_logic::{
    can_auto_install_tool_on_os, export_custom_pack_json, generate_install_script,
    parse_custom_pack_json,
};
use mit_core::types::{
    DetectedHostOS, ITTool, InstallAction, InstallJobState, InstallStatus, PlatformOS,
};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use crate::bridge::{now_iso_string, trigger_text_download};
use crate::components::copy_button::CopyButton;
use crate::components::focus_trap::use_modal_focus_trap;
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
    on_apply_starter_pack: Callback<(&'static str, bool)>,
    on_import_pack: Callback<(Vec<String>, bool, Option<String>)>,
    on_export_pack_notice: Callback<usize>,
    on_native_install_batch: Callback<Vec<String>>,
    on_request_script_download: Callback<ScriptDownloadRequest>,
    on_open_downloads: Callback<()>,
    on_cancel_install: Callback<()>,
) -> impl IntoView {
    let dialog_ref = NodeRef::<leptos::html::Div>::new();
    let pack_file_ref = NodeRef::<leptos::html::Input>::new();
    let append_pack_mode = RwSignal::new(false);
    let pack_feedback = RwSignal::new(Option::<(bool, String)>::None);
    use_modal_focus_trap(is_open, dialog_ref);

    let on_pack_file_change = move |ev: web_sys::Event| {
        let Some(target) = ev.target() else { return };
        let Ok(input_el) = target.dyn_into::<web_sys::HtmlInputElement>() else { return };
        let Some(files) = input_el.files() else { return };
        let Some(file) = files.get(0) else { return };
        input_el.set_value("");
        let append = append_pack_mode.get_untracked();
        spawn_local(async move {
            match JsFuture::from(file.text()).await {
                Ok(val) => {
                    let Some(text) = val.as_string() else {
                        let _ = pack_feedback.try_set(Some((false, "ไม่สามารถอ่านข้อความจากไฟล์โปรไฟล์ได้".to_string())));
                        return;
                    };
                    let valid_ids: Vec<&'static str> = IT_TOOLS.iter().map(|t| t.id).collect();
                    let parsed = parse_custom_pack_json(&text, &valid_ids);
                    if !parsed.ok {
                        let _ = pack_feedback.try_set(Some((
                            false,
                            parsed.error.unwrap_or_else(|| "รูปแบบไฟล์โปรไฟล์ไม่ถูกต้อง".to_string()),
                        )));
                        return;
                    }
                    let count = parsed.tool_ids.len();
                    let ignored_note = if !parsed.ignored_ids.is_empty() {
                        format!(" (ข้ามรหัสที่ไม่รองรับ {} รายการ)", parsed.ignored_ids.len())
                    } else {
                        String::new()
                    };
                    let label = parsed
                        .name
                        .clone()
                        .unwrap_or_else(|| "Custom Pack".to_string());
                    on_import_pack.run((parsed.tool_ids, append, parsed.name));
                    let _ = pack_feedback.try_set(Some((
                        true,
                        format!(
                            "นำเข้าโปรไฟล์ \"{label}\" แล้ว ({count} โปรแกรม · {}){ignored_note}",
                            if append { "เพิ่มต่อท้ายคิว" } else { "แทนที่คิวเดิม" }
                        ),
                    )));
                }
                Err(_) => {
                    let _ = pack_feedback.try_set(Some((false, "ไม่สามารถอ่านไฟล์ที่เลือกได้".to_string())));
                }
            }
        });
    };

    // Fine-grained memos decoupled from per-tick progress updates on `install_job`.
    let is_job_running = Memo::new(move |_| install_job.with(|j| j.is_running));
    let show_progress_box = Memo::new(move |_| {
        can_native_install && install_job.with(|j| j.is_running || j.finished)
    });
    let active_statuses = Memo::new(move |_| {
        install_job.with(|job| {
            let mut map = HashMap::<String, InstallStatus>::new();
            if job.is_running {
                for id in &job.target_tool_ids {
                    if is_tool_active_or_queued_in_job(job, id) {
                        if let Some(item) = job.items_by_tool_id.get(id) {
                            map.insert(id.clone(), item.status);
                        }
                    }
                }
            }
            map
        })
    });

    let queued_tools = Memo::new(move |_| {
        queue_ids.with(|q| {
            q.iter()
                .filter_map(|id| find_tool(id))
                .collect::<Vec<&'static ITTool>>()
        })
    });

    let generated_script = Memo::new(move |_| {
        let tools = queued_tools.get();
        let os = selected_os.get();
        let installed = installed_ids.get();
        let upd_ids_opt = available_update_ids.get();
        generate_install_script(&tools, os, &installed, upd_ids_opt.as_deref())
    });

    let script_content_sig = Signal::derive(move || generated_script.with(|s| s.content.clone()));

    let action_summary = Memo::new(move |_| {
        let tools = queued_tools.get();
        let os = selected_os.get();
        let installed = installed_ids.get();
        let upd_ids_opt = available_update_ids.get();
        let in_flight = active_statuses.get();

        let installed_set: HashSet<&str> = installed.iter().map(|s| s.as_str()).collect();
        let update_set: Option<HashSet<&str>> = upd_ids_opt
            .as_ref()
            .map(|ids| ids.iter().map(|s| s.as_str()).collect());

        let actionable_tools: Vec<&'static ITTool> = tools
            .iter()
            .copied()
            .filter(|t| can_auto_install_tool_on_os(t, os))
            .filter(|t| {
                !installed_set.contains(t.id)
                    || update_set.as_ref().map(|s| s.contains(t.id)).unwrap_or(true)
            })
            .collect();

        let enqueueable_ids: Vec<String> = actionable_tools
            .iter()
            .filter(|t| !in_flight.contains_key(t.id))
            .map(|t| t.id.to_string())
            .collect();
        let installed_auto_count = actionable_tools
            .iter()
            .filter(|t| installed_set.contains(t.id))
            .count();
        let all_auto_updates =
            !actionable_tools.is_empty() && installed_auto_count == actionable_tools.len();
        let has_auto_updates = installed_auto_count > 0;

        (
            actionable_tools.len(),
            enqueueable_ids,
            all_auto_updates,
            has_auto_updates,
        )
    });

    view! {
        <Show when=move || is_open.get()>
            <div
                node_ref=dialog_ref
                tabindex="-1"
                class="fixed inset-0 z-50 flex items-center justify-center p-4 sm:p-6 bg-slate-950/55 backdrop-blur-[2px] focus:outline-none"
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
                                {move || format!("ติดตั้งโปรแกรมที่เลือกหลายตัวพร้อมกันในครั้งเดียวด้วย {}", generated_script.with(|s| s.shell_label))}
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
                        <Show when=move || is_os_mismatched(selected_os.get(), host_os.get())>
                            {move || {
                                let os = selected_os.get();
                                let host = host_os.get();
                                let host_label = get_os_display_name(host);
                                let can_switch_host = host.to_platform_os().is_some();
                                let sel_label = get_os_display_name(match os {
                                    PlatformOS::Windows => DetectedHostOS::Windows,
                                    PlatformOS::Macos => DetectedHostOS::Macos,
                                });
                                view! {
                                    <div class="px-4 py-3 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-2.5 text-xs text-amber-950 dark:text-amber-200">
                                        <span class="flex items-start sm:items-center gap-2">
                                            <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
                                            <span>
                                                "สคริปต์นี้กำลังสร้างสำหรับ "
                                                <strong>{sel_label}</strong>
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
                                }
                            }}
                        </Show>

                        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
                            <div role="group" aria-label="เลือกระบบสำหรับสคริปต์" class="inline-flex items-center gap-1 p-1 bg-slate-100 dark:bg-slate-800 rounded-lg self-start">
                                <button
                                    type="button"
                                    on:click=move |_| on_select_os.run(PlatformOS::Windows)
                                    aria-pressed=move || (selected_os.get() == PlatformOS::Windows).to_string()
                                    class=move || if selected_os.get() == PlatformOS::Windows {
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
                                    aria-pressed=move || (selected_os.get() == PlatformOS::Macos).to_string()
                                    class=move || if selected_os.get() == PlatformOS::Macos {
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
                                <span class="text-xs text-slate-500 dark:text-slate-400">"ชุดแนะนำ:"</span>
                                <div role="group" aria-label="โหมดการโหลดชุดแนะนำ" class="inline-flex items-center p-0.5 bg-slate-100 dark:bg-slate-800 rounded-md text-[11px]">
                                    <button
                                        type="button"
                                        on:click=move |_| append_pack_mode.set(false)
                                        aria-pressed=move || (!append_pack_mode.get()).to_string()
                                        class=move || if !append_pack_mode.get() {
                                            "px-2 py-0.5 font-semibold rounded bg-white text-slate-900 shadow-2xs dark:bg-slate-950 dark:text-white cursor-pointer"
                                        } else {
                                            "px-2 py-0.5 text-slate-600 dark:text-slate-400 cursor-pointer"
                                        }
                                    >
                                        "แทนที่คิว"
                                    </button>
                                    <button
                                        type="button"
                                        on:click=move |_| append_pack_mode.set(true)
                                        aria-pressed=move || append_pack_mode.get().to_string()
                                        class=move || if append_pack_mode.get() {
                                            "px-2 py-0.5 font-semibold rounded bg-white text-slate-900 shadow-2xs dark:bg-slate-950 dark:text-white cursor-pointer"
                                        } else {
                                            "px-2 py-0.5 text-slate-600 dark:text-slate-400 cursor-pointer"
                                        }
                                    >
                                        "เพิ่มเข้าคิว"
                                    </button>
                                </div>
                                {STARTER_PACKS.iter().map(|pack| {
                                    let pid = pack.id;
                                    view! {
                                        <button
                                            type="button"
                                            on:click=move |_| {
                                                pack_feedback.set(None);
                                                on_apply_starter_pack.run((pid, append_pack_mode.get_untracked()));
                                            }
                                            class="px-2.5 py-1.5 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors whitespace-nowrap cursor-pointer"
                                        >
                                            {pack.name}
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>

                        {move || pack_feedback.get().map(|(ok, msg)| view! {
                            <div
                                role=if ok { "status" } else { "alert" }
                                class=if ok {
                                    "px-3.5 py-2.5 rounded-xl bg-emerald-50 dark:bg-emerald-950/40 border border-emerald-200 dark:border-emerald-900/60 flex items-center justify-between gap-3 text-xs text-emerald-800 dark:text-emerald-300"
                                } else {
                                    "px-3.5 py-2.5 rounded-xl bg-rose-50 dark:bg-rose-950/40 border border-rose-200 dark:border-rose-900/60 flex items-center justify-between gap-3 text-xs text-rose-700 dark:text-rose-300"
                                }
                            >
                                <span>{msg}</span>
                                <button type="button" on:click=move |_| pack_feedback.set(None) class="font-semibold hover:underline cursor-pointer shrink-0">"ปิด"</button>
                            </div>
                        })}

                        <div class="grid grid-cols-1 lg:grid-cols-5 gap-6">
                            <div class="lg:col-span-2 space-y-3">
                                <div class="flex flex-wrap items-center justify-between gap-2">
                                    <h3 class="text-xs font-semibold text-slate-700 dark:text-slate-300">
                                        "โปรแกรมในคิว ("
                                        <span class="font-mono tabular-nums">{move || queued_tools.with(|t| t.len())}</span>
                                        ")"
                                    </h3>
                                    <div class="flex items-center gap-2">
                                        <input
                                            node_ref=pack_file_ref
                                            type="file"
                                            accept=".json,.mitpack.json"
                                            on:change=on_pack_file_change
                                            class="hidden"
                                        />
                                        <button
                                            type="button"
                                            data-testid="import-pack-btn"
                                            on:click=move |_| {
                                                if let Some(el) = pack_file_ref.get() {
                                                    el.click();
                                                }
                                            }
                                            title="นำเข้าชุดโปรแกรมจากไฟล์ .mitpack.json"
                                            class="inline-flex items-center gap-1 px-2 py-1 text-[11px] font-medium rounded-md border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                        >
                                            <UiIcon name="upload" class="w-3 h-3" />
                                            <span>"นำเข้าชุด"</span>
                                        </button>
                                        <button
                                            type="button"
                                            data-testid="export-pack-btn"
                                            disabled=move || queued_tools.with(|t| t.is_empty())
                                            on:click=move |_| {
                                                let ids = queue_ids.get_untracked();
                                                let valid_ids: Vec<&'static str> = IT_TOOLS.iter().map(|t| t.id).collect();
                                                let json = export_custom_pack_json(
                                                    "MIT Lab Pack",
                                                    &ids,
                                                    &valid_ids,
                                                    selected_os.get_untracked(),
                                                    &now_iso_string(),
                                                );
                                                trigger_text_download("mit-lab-pack.mitpack.json", &json);
                                                on_export_pack_notice.run(ids.len());
                                            }
                                            title="ส่งออกคิวปัจจุบันเป็นไฟล์ .mitpack.json สำหรับแชร์ให้เพื่อนหรือห้องแล็บ"
                                            class="inline-flex items-center gap-1 px-2 py-1 text-[11px] font-medium rounded-md border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 disabled:opacity-45 transition-colors cursor-pointer"
                                        >
                                            <UiIcon name="download" class="w-3 h-3" />
                                            <span>"ส่งออก .mitpack"</span>
                                        </button>
                                        <Show when=move || !queued_tools.with(|t| t.is_empty())>
                                            <button
                                                type="button"
                                                on:click=move |_| on_clear_queue.run(())
                                                class="text-xs text-rose-600 dark:text-rose-400 hover:underline cursor-pointer"
                                            >
                                                "ล้างคิว"
                                            </button>
                                        </Show>
                                    </div>
                                </div>

                                <Show
                                    when=move || !queued_tools.with(|t| t.is_empty())
                                    fallback=move || view! {
                                        <div class="p-5 rounded-xl border border-dashed border-slate-300 dark:border-slate-700 text-center space-y-2">
                                            <p class="text-xs text-slate-600 dark:text-slate-400 leading-relaxed">
                                                "ยังไม่ได้เลือกโปรแกรมเข้าคิว สามารถกดเลือกชุดแนะนำด้านบน หรือกด \"เพิ่มลงสคริปต์\" จากหน้าโปรแกรมได้เลย"
                                            </p>
                                        </div>
                                    }
                                >
                                    <ul class="divide-y divide-slate-100 dark:divide-slate-800 border border-slate-200 dark:border-slate-800 rounded-xl overflow-hidden bg-slate-50/50 dark:bg-slate-900/40">
                                        <For
                                            each=move || queued_tools.get()
                                            key=|tool| tool.id
                                            children=move |tool: &'static ITTool| {
                                                let tid = tool.id;
                                                let item_state = Memo::new(move |_| {
                                                    let os = selected_os.get();
                                                    let is_inst = installed_ids.with(|i| i.iter().any(|x| x == tid));
                                                    let upd_opt = available_update_ids.get();
                                                    let has_upd = is_inst
                                                        && upd_opt
                                                            .as_ref()
                                                            .map(|u| u.iter().any(|x| x == tid))
                                                            .unwrap_or(true);
                                                    let is_latest = is_inst && upd_opt.is_some() && !has_upd;
                                                    let active_st = active_statuses.with(|m| m.get(tid).copied());
                                                    let sub = if is_latest {
                                                        "เป็นเวอร์ชันล่าสุดแล้ว".to_string()
                                                    } else {
                                                        format!(
                                                            "{}{}",
                                                            tool.downloads.get(os).package_manager.as_str(),
                                                            if has_upd { " upgrade" } else { "" }
                                                        )
                                                    };
                                                    (active_st, has_upd, is_latest, sub)
                                                });

                                                view! {
                                                    <li class="px-3.5 py-2.5 flex items-center justify-between gap-2.5">
                                                        <div class="flex items-center gap-2.5 min-w-0">
                                                            <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                                            <div class="min-w-0">
                                                                <div class="flex items-center gap-1.5 min-w-0">
                                                                    <p class="text-xs font-semibold text-slate-900 dark:text-white truncate">{tool.name}</p>
                                                                    {move || {
                                                                        let (active_st, has_upd, is_latest, _) = item_state.get();
                                                                        if let Some(st) = active_st {
                                                                            view! { <span class="px-1.5 py-0.5 rounded bg-amber-50 text-amber-700 dark:bg-amber-950/60 dark:text-amber-300 text-[10px] font-semibold shrink-0">{if st == InstallStatus::Queued { "รอคิว" } else { "กำลังทำ" }}</span> }.into_any()
                                                                        } else if has_upd {
                                                                            view! { <span class="px-1.5 py-0.5 rounded bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300 text-[10px] font-semibold shrink-0">"อัปเดต"</span> }.into_any()
                                                                        } else if is_latest {
                                                                            view! { <span class="px-1.5 py-0.5 rounded bg-emerald-50 text-emerald-700 dark:bg-emerald-950/60 dark:text-emerald-300 text-[10px] font-semibold shrink-0">"ล่าสุดแล้ว"</span> }.into_any()
                                                                        } else {
                                                                            view! { <span /> }.into_any()
                                                                        }
                                                                    }}
                                                                </div>
                                                                <p class="text-[11px] font-mono text-slate-500 dark:text-slate-400 truncate">
                                                                    {move || item_state.with(|(_, _, _, s)| s.clone())}
                                                                </p>
                                                            </div>
                                                        </div>
                                                        <button
                                                            type="button"
                                                            on:click=move |_| on_remove_from_queue.run(tid.to_string())
                                                            aria-label=format!("นำ {} ออกจากคิว", tool.name)
                                                            class="p-1.5 text-slate-400 hover:text-rose-600 dark:hover:text-rose-400 rounded-md cursor-pointer"
                                                        >
                                                            <UiIcon name="trash" class="w-3.5 h-3.5" />
                                                        </button>
                                                    </li>
                                                }
                                            }
                                        />
                                    </ul>
                                </Show>
                            </div>

                            <div class="lg:col-span-3 flex flex-col space-y-2.5">
                                <div class="flex items-center justify-between gap-2">
                                    <span class="text-xs font-mono text-slate-600 dark:text-slate-400">
                                        {move || generated_script.with(|s| s.filename)}
                                    </span>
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
                                    <code>{move || generated_script.with(|s| s.content.clone())}</code>
                                </pre>
                            </div>
                        </div>

                        <Show when=move || show_progress_box.get()>
                            {move || {
                                let job = install_job.get();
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
                                let current_tool_info = job.current_tool_id.as_deref().and_then(|cid| {
                                    let name = find_tool(cid).map(|t| t.name).unwrap_or(cid);
                                    let prog = job.items_by_tool_id.get(cid)?;
                                    Some((name.to_string(), prog.clone()))
                                });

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
                            }}
                        </Show>
                    </div>

                    <div class="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-between gap-3 shrink-0">
                        <p class="text-xs text-slate-500 dark:text-slate-400">
                            {move || if can_native_install {
                                "โหมด Desktop: กดติดตั้งทั้งหมดได้ทันที หรือดาวน์โหลดสคริปต์เก็บไว้ใช้ภายหลัง"
                            } else if selected_os.get() == PlatformOS::Windows {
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
                                on:click=move |_| {
                                    let script = generated_script.get_untracked();
                                    let os = selected_os.get_untracked();
                                    let count = queued_tools.with_untracked(|t| t.len());
                                    on_request_script_download.run(ScriptDownloadRequest {
                                        filename: script.filename.to_string(),
                                        shell_label: script.shell_label.to_string(),
                                        content: script.content,
                                        os,
                                        tool_count: count,
                                    });
                                }
                                disabled=move || queued_tools.with(|t| t.is_empty())
                                class=if can_native_install {
                                    "inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg transition-colors whitespace-nowrap cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed border border-slate-300 dark:border-slate-700 text-slate-800 dark:text-slate-100 hover:bg-slate-100 dark:hover:bg-slate-800"
                                } else {
                                    "inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg transition-colors whitespace-nowrap cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed bg-blue-600 text-white hover:bg-blue-700"
                                }
                            >
                                <UiIcon name="download" class="w-3.5 h-3.5" />
                                <span>{move || format!("ดาวน์โหลดไฟล์ {}", generated_script.with(|s| s.filename))}</span>
                            </button>
                            {can_native_install.then(|| view! {
                                <button
                                    type="button"
                                    data-testid="native-batch-install-btn"
                                    on:click=move |_| {
                                        let (_, ids, _, _) = action_summary.get_untracked();
                                        if !ids.is_empty() {
                                            on_native_install_batch.run(ids);
                                        }
                                    }
                                    disabled=move || action_summary.with(|(_, ids, _, _)| ids.is_empty())
                                    class="inline-flex items-center gap-2 px-4 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-45 disabled:cursor-not-allowed transition-colors whitespace-nowrap cursor-pointer"
                                >
                                    {move || {
                                        let (_, _, all_upd, _) = action_summary.get();
                                        view! { <UiIcon name=if all_upd { "refresh" } else { "zap" } class="w-3.5 h-3.5" /> }
                                    }}
                                    <span>
                                        {move || {
                                            let (actionable_len, enqueueable_ids, all_auto_updates, has_auto_updates) = action_summary.get();
                                            let running = is_job_running.get();
                                            if actionable_len == 0 {
                                                "ทุกโปรแกรมเป็นเวอร์ชันล่าสุดแล้ว".to_string()
                                            } else if enqueueable_ids.is_empty() {
                                                "ทุกรายการอยู่ในคิวแล้ว".to_string()
                                            } else if running {
                                                format!("เพิ่มเข้าคิวทันที ({})", enqueueable_ids.len())
                                            } else if all_auto_updates {
                                                format!("อัปเดตทั้งหมดทันที ({})", enqueueable_ids.len())
                                            } else if has_auto_updates {
                                                format!("ติดตั้ง / อัปเดตทั้งหมด ({})", enqueueable_ids.len())
                                            } else {
                                                format!("ติดตั้งทั้งหมดทันที ({})", enqueueable_ids.len())
                                            }
                                        }}
                                    </span>
                                </button>
                            })}
                        </div>
                    </div>
                </div>
            </div>
        </Show>
    }
}
