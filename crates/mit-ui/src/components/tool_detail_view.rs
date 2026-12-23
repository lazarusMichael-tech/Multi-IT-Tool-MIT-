use std::collections::HashMap;
use leptos::prelude::*;
use mit_core::catalog_data::complexity_meta;
use mit_core::compliance::is_cybersecurity_tool;
use mit_core::install_progress::get_install_phase_label;
use mit_core::install_queue::get_waiting_queue_position;
use mit_core::toolkit_logic::{
    can_auto_install_tool_on_os, filter_commands, get_platform_download, is_tool_supported_on_os,
};
use mit_core::types::{
    CommandGroup, ITTool, InstallAction, InstallComplexity, InstallJobState, InstallStatus,
    PlatformOS, ToolUpdateInfo,
};
use mit_core::uninstall_policy::get_tool_uninstall_policy;
use crate::components::copy_button::{CopyButton, CopyVariant};
use crate::icons::{EmblemSize, PlatformIcon, ToolEmblem, UiIcon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum DetailTab {
    Overview,
    Install,
    Guide,
    Commands,
}

fn group_label(group: Option<CommandGroup>) -> &'static str {
    match group {
        None => "ทั้งหมด",
        Some(CommandGroup::Cli) => "คำสั่ง CLI",
        Some(CommandGroup::Shortcut) => "คีย์ลัด",
        Some(CommandGroup::Config) => "ตั้งค่า & ฟิลเตอร์",
    }
}

#[component]
pub fn ToolDetailView(
    tool: &'static ITTool,
    selected_os: Signal<PlatformOS>,
    favorites: Signal<Vec<String>>,
    installed_ids: Signal<Vec<String>>,
    installed_versions: Signal<HashMap<String, String>>,
    available_updates: Signal<HashMap<String, ToolUpdateInfo>>,
    is_checking_updates: Signal<bool>,
    queue_ids: Signal<Vec<String>>,
    can_native_install: bool,
    install_job: Signal<InstallJobState>,
    on_back: Callback<()>,
    on_select_os: Callback<PlatformOS>,
    on_toggle_favorite: Callback<String>,
    on_toggle_installed: Callback<String>,
    on_toggle_queue: Callback<String>,
    on_native_install_tool: Callback<String>,
    on_request_uninstall_tool: Callback<String>,
    on_cancel_tool: Callback<String>,
    on_open_compliance: Callback<()>,
    on_request_download_link: Callback<(&'static ITTool, PlatformOS)>,
    on_open_downloads: Callback<()>,
) -> impl IntoView {
    let active_tab = RwSignal::new(DetailTab::Overview);
    let command_query = RwSignal::new(String::new());
    let command_group = RwSignal::new(Option::<CommandGroup>::None);
    let is_more_menu_open = RwSignal::new(false);

    let mut avail_groups: Vec<Option<CommandGroup>> = vec![None];
    if tool.commands.iter().any(|c| c.group == CommandGroup::Cli) {
        avail_groups.push(Some(CommandGroup::Cli));
    }
    if tool.commands.iter().any(|c| c.group == CommandGroup::Shortcut) {
        avail_groups.push(Some(CommandGroup::Shortcut));
    }
    if tool.commands.iter().any(|c| c.group == CommandGroup::Config) {
        avail_groups.push(Some(CommandGroup::Config));
    }

    let tool_id = tool.id;
    let complexity_info = complexity_meta(tool.install_complexity);

    view! {
        <div class="max-w-5xl mx-auto px-5 sm:px-8 py-6 space-y-6">
            <div class="flex flex-wrap items-center justify-between gap-3">
                <button
                    type="button"
                    on:click=move |_| on_back.run(())
                    class="inline-flex items-center gap-2 text-sm font-medium text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 rounded-md"
                >
                    <UiIcon name="arrow-left" class="w-4 h-4" />
                    <span>"กลับไปหน้ารวมโปรแกรม"</span>
                </button>

                <div role="group" aria-label="สลับแพลตฟอร์มของหน้านี้" class="inline-flex items-center gap-1 p-1 bg-slate-200/70 dark:bg-slate-800 rounded-lg">
                    <button
                        type="button"
                        on:click=move |_| on_select_os.run(PlatformOS::Windows)
                        aria-pressed=move || (selected_os.get() == PlatformOS::Windows).to_string()
                        class=move || if selected_os.get() == PlatformOS::Windows {
                            "inline-flex items-center gap-1.5 px-3 py-1 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                        } else {
                            "inline-flex items-center gap-1.5 px-3 py-1 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                        }
                    >
                        <PlatformIcon os=PlatformOS::Windows class="w-3.5 h-3.5" />
                        <span>"Windows"</span>
                    </button>
                    <button
                        type="button"
                        on:click=move |_| on_select_os.run(PlatformOS::Macos)
                        aria-pressed=move || (selected_os.get() == PlatformOS::Macos).to_string()
                        class=move || if selected_os.get() == PlatformOS::Macos {
                            "inline-flex items-center gap-1.5 px-3 py-1 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                        } else {
                            "inline-flex items-center gap-1.5 px-3 py-1 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                        }
                    >
                        <PlatformIcon os=PlatformOS::Macos class="w-3.5 h-3.5" />
                        <span>"macOS"</span>
                    </button>
                </div>
            </div>

            {move || {
                let os = selected_os.get();
                let platform = get_platform_download(tool, os);
                let install_guide = tool.detailed_install.get(os);
                let is_favorite = favorites.get().iter().any(|f| f == tool_id);
                let is_installed = installed_ids.get().iter().any(|i| i == tool_id);
                let installed_version = installed_versions.get().get(tool_id).cloned();
                let available_update = available_updates.get().get(tool_id).cloned();
                let checking_upd = is_checking_updates.get();
                let is_in_queue = queue_ids.get().iter().any(|q| q == tool_id);
                let is_supported = is_tool_supported_on_os(tool, os);
                let can_auto = can_auto_install_tool_on_os(tool, os);
                let job = install_job.get();
                let tool_progress = job.items_by_tool_id.get(tool_id).cloned();
                let is_running = job.is_running
                    && (job.current_tool_id.as_deref() == Some(tool_id)
                        || matches!(
                            tool_progress.as_ref().map(|p| p.status),
                            Some(InstallStatus::Starting | InstallStatus::Running)
                        ));
                let is_queued = job.is_running
                    && tool_progress.as_ref().map(|p| p.status) == Some(InstallStatus::Queued);
                let queue_pos = get_waiting_queue_position(&job, tool_id);
                let is_another_running = job.is_running && !is_running && !is_queued;
                let is_uninstalling =
                    tool_progress.as_ref().and_then(|p| p.action) == Some(InstallAction::Uninstall);
                let uninstall_policy = get_tool_uninstall_policy(tool, os);
                let display_progress = tool_progress
                    .as_ref()
                    .map(|p| p.progress)
                    .unwrap_or_else(|| {
                        if job.completed_ids.iter().any(|id| id == tool_id) {
                            100
                        } else {
                            job.overall_progress
                        }
                    });
                let display_phase_label = tool_progress
                    .as_ref()
                    .map(|p| {
                        get_install_phase_label(
                            p.phase,
                            p.action.unwrap_or(if is_installed {
                                InstallAction::Update
                            } else {
                                InstallAction::Install
                            }),
                        )
                    })
                    .unwrap_or_else(|| {
                        if job.is_running {
                            if is_installed {
                                "กำลังดำเนินการอัปเดต..."
                            } else {
                                "กำลังดำเนินการติดตั้ง..."
                            }
                        } else {
                            "ดำเนินการเสร็จสิ้น"
                        }
                    });
                let has_failed = job.failed.iter().any(|f| f.tool_id == tool_id)
                    || tool_progress.as_ref().map(|p| p.status) == Some(InstallStatus::Error);
                let is_cancelled =
                    tool_progress.as_ref().map(|p| p.status) == Some(InstallStatus::Cancelled);

                let cli_cmd_sig = Signal::derive(move || platform.cli_command.to_string());
                let cur_tab = active_tab.get();

                view! {
                    <>
                        <section class="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-5">
                            <div class="flex flex-col lg:flex-row lg:items-start justify-between gap-6">
                                <div class="flex items-start gap-4 min-w-0">
                                    <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Lg />
                                    <div class="min-w-0 space-y-1.5">
                                        <h1 class="text-2xl sm:text-3xl font-bold tracking-tight text-slate-900 dark:text-white">
                                            {tool.name}
                                        </h1>
                                        <div class="flex items-center flex-wrap gap-x-2 gap-y-1 text-xs sm:text-sm text-slate-500 dark:text-slate-400">
                                            <span>{format!("โดย {}", tool.developer)}</span>
                                            <span aria-hidden="true">"·"</span>
                                            <span>{tool.category_label}</span>
                                            <span aria-hidden="true">"·"</span>
                                            <span>{tool.license}</span>
                                            <span aria-hidden="true">"·"</span>
                                            <span class=if tool.install_complexity == InstallComplexity::Complex {
                                                "text-amber-700 dark:text-amber-400 font-medium"
                                            } else {
                                                ""
                                            }>
                                                {complexity_info.short_label}
                                            </span>
                                        </div>
                                        <p class="text-sm text-slate-600 dark:text-slate-300 leading-relaxed max-w-2xl pt-1">
                                            {tool.short_desc}
                                        </p>
                                    </div>
                                </div>

                                <div class="flex flex-col sm:flex-row lg:flex-col items-stretch sm:items-center lg:items-end gap-2 shrink-0">
                                    {if !is_supported {
                                        let only_mac = tool.supported_os.map(|s| s[0] == PlatformOS::Macos).unwrap_or(false);
                                        view! {
                                            <>
                                                <span class="inline-flex items-center justify-center gap-2 px-4 py-2 text-xs font-semibold rounded-xl bg-amber-50 text-amber-800 border border-amber-200 dark:bg-amber-950/40 dark:text-amber-300 dark:border-amber-900/60 whitespace-nowrap shrink-0">
                                                    <UiIcon name="info" class="w-4 h-4 shrink-0" />
                                                    <span>{if only_mac { "รองรับเฉพาะ macOS" } else { "รองรับเฉพาะ Windows" }}</span>
                                                </span>
                                                <a
                                                    href=platform.url
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                    on:click=move |ev| {
                                                        ev.prevent_default();
                                                        on_request_download_link.run((tool, os));
                                                    }
                                                    class="text-xs font-medium text-blue-600 dark:text-blue-400 hover:underline whitespace-nowrap lg:text-right"
                                                >
                                                    "เปิดเว็บไซต์ทางการ"
                                                </a>
                                            </>
                                        }.into_any()
                                    } else if can_native_install && can_auto {
                                        let cta_text = if is_running {
                                            format!(
                                                "{} {display_progress}%",
                                                if is_uninstalling { "กำลังถอนการติดตั้ง..." } else if is_installed { "กำลังอัปเดต..." } else { "กำลังติดตั้ง..." }
                                            )
                                        } else if is_queued {
                                            format!(
                                                "{} (#{})",
                                                if is_uninstalling { "รอคิวถอนการติดตั้ง" } else if is_installed { "รอคิวอัปเดต" } else { "รอคิวติดตั้ง" },
                                                queue_pos.unwrap_or(1)
                                            )
                                        } else if is_another_running {
                                            if let Some(ref u) = available_update {
                                                if is_installed { format!("เพิ่มเข้าคิวอัปเดต ({})", u.available_version) } else { format!("เพิ่มเข้าคิวติดตั้ง ({})", if os == PlatformOS::Windows { "winget" } else { "Homebrew" }) }
                                            } else {
                                                format!("เพิ่มเข้าคิวติดตั้ง ({})", if os == PlatformOS::Windows { "winget" } else { "Homebrew" })
                                            }
                                        } else if is_installed {
                                            if let Some(ref u) = available_update {
                                                format!("อัปเดตทันที ({})", u.available_version)
                                            } else {
                                                String::new()
                                            }
                                        } else {
                                            format!("ติดตั้งทันที ({})", if os == PlatformOS::Windows { "winget" } else { "Homebrew" })
                                        };

                                        view! {
                                            <>
                                                {if is_installed && available_update.is_none() && !is_running && !is_queued {
                                                    view! {
                                                        <span
                                                            data-testid="native-up-to-date-badge"
                                                            class="inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-xl bg-emerald-50 text-emerald-700 border border-emerald-200 dark:bg-emerald-950/45 dark:text-emerald-300 dark:border-emerald-800/80 whitespace-nowrap shrink-0"
                                                        >
                                                            {if checking_upd {
                                                                view! { <UiIcon name="loader" class="w-4 h-4 shrink-0 animate-spin" /> }.into_any()
                                                            } else {
                                                                view! { <UiIcon name="check-circle" class="w-4 h-4 shrink-0" /> }.into_any()
                                                            }}
                                                            <span>{if checking_upd { "ติดตั้งแล้ว · กำลังเช็กอัปเดต..." } else { "ติดตั้งแล้ว · เวอร์ชันล่าสุด" }}</span>
                                                        </span>
                                                    }.into_any()
                                                } else {
                                                    let icon = if is_running {
                                                        "loader"
                                                    } else if is_queued {
                                                        "clock"
                                                    } else if is_installed && available_update.is_some() {
                                                        "refresh"
                                                    } else {
                                                        "zap"
                                                    };
                                                    view! {
                                                        <button
                                                            type="button"
                                                            data-testid="native-one-click-install"
                                                            disabled=is_running || is_queued
                                                            on:click=move |_| on_native_install_tool.run(tool_id.to_string())
                                                            class="inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-xl bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-55 disabled:cursor-not-allowed transition-colors whitespace-nowrap shrink-0 cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                                                        >
                                                            <UiIcon name=icon class=if is_running { "w-4 h-4 shrink-0 animate-spin" } else { "w-4 h-4 shrink-0" } />
                                                            <span class=if is_running { "font-mono tabular-nums" } else { "" }>{cta_text}</span>
                                                        </button>
                                                    }.into_any()
                                                }}
                                                <div class="flex items-center flex-wrap justify-end gap-x-2 gap-y-1 text-xs text-slate-500 dark:text-slate-400">
                                                    {(is_installed && available_update.is_some() && !is_running && !is_queued).then(|| {
                                                        let label = match &installed_version {
                                                            Some(v) => format!("ติดตั้งแล้ว ({v})"),
                                                            None => "ติดตั้งแล้ว".to_string(),
                                                        };
                                                        view! {
                                                            <>
                                                                <span class="inline-flex items-center gap-1 text-emerald-700 dark:text-emerald-400 font-medium whitespace-nowrap">
                                                                    <UiIcon name="check-circle" class="w-3.5 h-3.5 shrink-0" />
                                                                    <span>{label}</span>
                                                                </span>
                                                                <span aria-hidden="true">"·"</span>
                                                            </>
                                                        }
                                                    })}
                                                    {(is_installed && available_update.is_none()).then(|| installed_version.clone().map(|v| view! {
                                                        <>
                                                            <span class="font-mono tabular-nums text-slate-600 dark:text-slate-300 whitespace-nowrap">{v}</span>
                                                            <span aria-hidden="true">"·"</span>
                                                        </>
                                                    }))}
                                                    <a
                                                        href=platform.url
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                        on:click=move |ev| {
                                                            ev.prevent_default();
                                                            on_request_download_link.run((tool, os));
                                                        }
                                                        class="font-medium text-blue-600 dark:text-blue-400 hover:underline whitespace-nowrap"
                                                    >
                                                        {if is_installed { "ดาวน์โหลดตัวติดตั้งอีกครั้ง" } else { "ดาวน์โหลดตัวติดตั้งเอง" }}
                                                    </a>
                                                    <span aria-hidden="true">"·"</span>
                                                    <span class="font-mono tabular-nums">{platform.file_size}</span>
                                                </div>
                                            </>
                                        }.into_any()
                                    } else if is_installed {
                                        view! {
                                            <>
                                                <span
                                                    data-testid="installed-status-badge"
                                                    class="inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-xl bg-emerald-50 text-emerald-700 border border-emerald-200 dark:bg-emerald-950/45 dark:text-emerald-300 dark:border-emerald-800/80 whitespace-nowrap shrink-0"
                                                >
                                                    <UiIcon name="check-circle" class="w-4 h-4 shrink-0" />
                                                    <span>
                                                        {match &installed_version {
                                                            Some(v) => format!("ติดตั้งแล้ว ({v})"),
                                                            None => "ติดตั้งแล้วในเครื่อง".to_string(),
                                                        }}
                                                    </span>
                                                </span>
                                                <div class="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
                                                    <a
                                                        href=platform.url
                                                        target="_blank"
                                                        rel="noopener noreferrer"
                                                        on:click=move |ev| {
                                                            ev.prevent_default();
                                                            on_request_download_link.run((tool, os));
                                                        }
                                                        class="font-medium text-blue-600 dark:text-blue-400 hover:underline whitespace-nowrap"
                                                    >
                                                        "ดาวน์โหลดตัวติดตั้งอีกครั้ง"
                                                    </a>
                                                    <span aria-hidden="true">"·"</span>
                                                    <span class="font-mono tabular-nums">{platform.file_size}</span>
                                                </div>
                                            </>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <>
                                                <a
                                                    href=platform.url
                                                    target="_blank"
                                                    rel="noopener noreferrer"
                                                    on:click=move |ev| {
                                                        ev.prevent_default();
                                                        on_request_download_link.run((tool, os));
                                                    }
                                                    class="inline-flex items-center justify-center gap-2 px-5 py-2.5 text-sm font-semibold rounded-xl bg-blue-600 text-white hover:bg-blue-700 transition-colors whitespace-nowrap shrink-0 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                                                >
                                                    <UiIcon name="download" class="w-4 h-4 shrink-0" />
                                                    <span>{format!("ดาวน์โหลดสำหรับ {}", if os == PlatformOS::Windows { "Windows" } else { "macOS" })}</span>
                                                </a>
                                                <span class="text-xs text-slate-500 dark:text-slate-400 font-mono tabular-nums lg:text-right">
                                                    {format!("{} · {}", platform.installer_label, platform.file_size)}
                                                </span>
                                            </>
                                        }.into_any()
                                    }}
                                </div>
                            </div>

                            {(can_native_install && job.target_tool_ids.iter().any(|id| id == tool_id) && (job.is_running || job.finished)).then(|| {
                                let bar_cls = if !is_running && !is_queued && !is_cancelled && !has_failed {
                                    "bg-emerald-500"
                                } else if has_failed {
                                    "bg-rose-500"
                                } else if is_cancelled {
                                    "bg-slate-500"
                                } else {
                                    "bg-blue-500"
                                };
                                let logs_slice = tool_progress
                                    .as_ref()
                                    .filter(|p| !p.logs.is_empty())
                                    .map(|p| &p.logs)
                                    .unwrap_or(&job.logs);
                                let tail = if logs_slice.len() > 8 {
                                    logs_slice[logs_slice.len() - 8..].join("\n")
                                } else {
                                    logs_slice.join("\n")
                                };
                                let msg_line = if is_queued {
                                    Some("รอโปรแกรมก่อนหน้าเสร็จสิ้น จะเริ่มอัตโนมัติทันทีเพื่อป้องกันไฟล์ขัดกัน".to_string())
                                } else {
                                    tool_progress
                                        .as_ref()
                                        .and_then(|p| p.error.clone().or_else(|| p.message.clone()))
                                        .or_else(|| job.status_message.clone())
                                };
                                view! {
                                    <div data-testid="native-install-progress" class="p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 space-y-3">
                                        <div class="flex flex-wrap items-center justify-between gap-3">
                                            <div class="flex items-center gap-2 text-xs font-medium min-w-0">
                                                {if is_running {
                                                    view! { <UiIcon name="loader" class="w-3.5 h-3.5 text-blue-400 animate-spin shrink-0" /> }.into_any()
                                                } else if is_queued || is_cancelled {
                                                    view! { <UiIcon name="clock" class="w-3.5 h-3.5 text-slate-300 shrink-0" /> }.into_any()
                                                } else if has_failed {
                                                    view! { <UiIcon name="alert-triangle" class="w-3.5 h-3.5 text-rose-400 shrink-0" /> }.into_any()
                                                } else {
                                                    view! { <UiIcon name="check-circle" class="w-3.5 h-3.5 text-emerald-400 shrink-0" /> }.into_any()
                                                }}
                                                <span class="truncate">
                                                    {display_phase_label}
                                                    {if is_queued { format!(" (#{})", queue_pos.unwrap_or(1)) } else { String::new() }}
                                                    {tool_progress.as_ref().and_then(|p| p.transferred_text.clone()).map(|t| view! {
                                                        <span class="font-mono tabular-nums text-slate-300">{format!(" · {t}")}</span>
                                                    })}
                                                </span>
                                            </div>
                                            <div class="flex items-center gap-2.5 shrink-0">
                                                <span class="font-mono tabular-nums text-sm font-bold text-white">{format!("{display_progress}%")}</span>
                                                {(is_running || is_queued).then(|| view! {
                                                    <button
                                                        type="button"
                                                        on:click=move |_| on_cancel_tool.run(tool_id.to_string())
                                                        class="inline-flex items-center gap-1 px-2.5 py-1 text-[11px] font-medium rounded-md bg-rose-600/20 text-rose-300 hover:bg-rose-600/30 border border-rose-500/40 whitespace-nowrap shrink-0 cursor-pointer"
                                                    >
                                                        <UiIcon name="square" class="w-3 h-3" />
                                                        <span>{if is_queued { "นำออกจากคิว" } else { "ยกเลิก" }}</span>
                                                    </button>
                                                })}
                                            </div>
                                        </div>
                                        <div class="w-full h-2 rounded-full bg-slate-800 overflow-hidden">
                                            <div class=format!("h-full rounded-full transition-all duration-300 ease-out {bar_cls}") style=format!("width: {}%", display_progress.min(100)) />
                                        </div>
                                        {msg_line.map(|m| view! { <p class="text-[11px] text-slate-400 truncate">{m}</p> })}
                                        {(!tail.is_empty()).then(|| view! {
                                            <pre class="max-h-28 overflow-auto font-mono text-[11px] text-slate-300 leading-relaxed whitespace-pre-wrap">{tail}</pre>
                                        })}
                                        <div class="pt-1 flex justify-end">
                                            <button
                                                type="button"
                                                on:click=move |_| on_open_downloads.run(())
                                                class="inline-flex items-center gap-1 text-[11px] font-semibold text-blue-400 hover:text-blue-300 hover:underline cursor-pointer"
                                            >
                                                <span>"ดูทั้งหมดในหน้าการดาวน์โหลด"</span>
                                                <UiIcon name="arrow-right" class="w-3 h-3" />
                                            </button>
                                        </div>
                                    </div>
                                }
                            })}

                            {(tool.install_complexity == InstallComplexity::Complex && cur_tab != DetailTab::Install).then(|| view! {
                                <div class="px-4 py-3 rounded-xl bg-amber-50/80 dark:bg-amber-950/30 border border-amber-200/80 dark:border-amber-900/70 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                    <div class="flex items-start sm:items-center gap-2.5 text-xs sm:text-sm text-amber-950 dark:text-amber-200">
                                        <UiIcon name="wrench" class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
                                        <span>
                                            {format!(
                                                "โปรแกรมนี้ต้องตั้งค่าระบบเพิ่มเติม ({} ขั้นตอน · ใช้เวลา {})",
                                                install_guide.steps.len(),
                                                install_guide.estimated_time
                                            )}
                                        </span>
                                    </div>
                                    <button
                                        type="button"
                                        on:click=move |_| active_tab.set(DetailTab::Install)
                                        class="inline-flex items-center gap-1.5 text-xs font-semibold text-amber-900 dark:text-amber-300 hover:underline whitespace-nowrap shrink-0 cursor-pointer"
                                    >
                                        <span>"ดูวิธีติดตั้งแบบละเอียด"</span>
                                        <UiIcon name="arrow-right" class="w-3.5 h-3.5" />
                                    </button>
                                </div>
                            })}

                            {is_cybersecurity_tool(tool_id).then(|| view! {
                                <div data-testid="cybersecurity-legal-notice" class="px-4 py-3 rounded-xl bg-slate-50 dark:bg-slate-900/80 border border-slate-200/90 dark:border-slate-700/80 flex flex-col sm:flex-row sm:items-center justify-between gap-2.5">
                                    <div class="flex items-start sm:items-center gap-2.5 text-xs text-slate-700 dark:text-slate-300">
                                        <UiIcon name="shield-alert" class="w-4 h-4 text-amber-600 dark:text-amber-400 shrink-0 mt-0.5 sm:mt-0" />
                                        <span>"เพื่อการศึกษาเท่านั้น: ใช้เครื่องมือนี้ทดสอบเฉพาะเครื่องของตนเองหรือระบบที่ได้รับอนุญาตตาม พ.ร.บ. คอมพิวเตอร์ฯ"</span>
                                    </div>
                                    <button
                                        type="button"
                                        on:click=move |_| on_open_compliance.run(())
                                        class="text-xs font-semibold text-blue-600 dark:text-blue-400 hover:underline whitespace-nowrap shrink-0 cursor-pointer text-left sm:text-right"
                                    >
                                        "อ่านข้อตกลง & ความปลอดภัย"
                                    </button>
                                </div>
                            })}

                            <div class="p-4 rounded-xl bg-slate-50 dark:bg-slate-900/90 border border-slate-200/80 dark:border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <div class="min-w-0 space-y-1">
                                    <p class="text-xs font-medium text-slate-500 dark:text-slate-400">
                                        {if os == PlatformOS::Windows {
                                            "ติดตั้งผ่าน Terminal (Windows PowerShell)"
                                        } else {
                                            "ติดตั้งผ่าน Terminal (macOS Terminal · Homebrew)"
                                        }}
                                    </p>
                                    <code data-testid="quick-install-cli" class="block font-mono text-xs sm:text-[13px] text-slate-900 dark:text-slate-100 overflow-x-auto whitespace-nowrap">
                                        {platform.cli_command}
                                    </code>
                                </div>
                                <CopyButton
                                    text=cli_cmd_sig
                                    label="คัดลอกคำสั่ง"
                                    aria_label=format!("คัดลอกคำสั่งติดตั้ง {}", tool.name)
                                    variant=CopyVariant::Solid
                                />
                            </div>

                            <div class="flex flex-wrap items-center justify-between gap-3 pt-1 border-t border-slate-100 dark:border-slate-800/80">
                                <div class="flex flex-wrap items-center gap-2">
                                    <button
                                        type="button"
                                        on:click=move |_| on_toggle_installed.run(tool_id.to_string())
                                        aria-pressed=is_installed.to_string()
                                        class=if is_installed {
                                            "inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer bg-emerald-50 text-emerald-800 border-emerald-200 dark:bg-emerald-950/50 dark:text-emerald-300 dark:border-emerald-800"
                                        } else {
                                            "inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-700 border-slate-200 hover:bg-slate-50 dark:bg-slate-900 dark:text-slate-300 dark:border-slate-700 dark:hover:bg-slate-800"
                                        }
                                    >
                                        <UiIcon name="check-circle" class="w-3.5 h-3.5" />
                                        <span>
                                            {if is_installed {
                                                match &installed_version {
                                                    Some(v) => format!("ติดตั้งแล้ว ({v})"),
                                                    None => "ติดตั้งแล้วในเครื่อง".to_string(),
                                                }
                                            } else {
                                                "ทำเครื่องหมายว่าติดตั้งแล้ว".to_string()
                                            }}
                                        </span>
                                    </button>

                                    <button
                                        type="button"
                                        on:click=move |_| on_toggle_favorite.run(tool_id.to_string())
                                        aria-pressed=is_favorite.to_string()
                                        class=if is_favorite {
                                            "inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer bg-blue-50 text-blue-700 border-blue-200 dark:bg-blue-950/50 dark:text-blue-300 dark:border-blue-800"
                                        } else {
                                            "inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-700 border-slate-200 hover:bg-slate-50 dark:bg-slate-900 dark:text-slate-300 dark:border-slate-700 dark:hover:bg-slate-800"
                                        }
                                    >
                                        <UiIcon name=if is_favorite { "bookmark-filled" } else { "bookmark" } class="w-3.5 h-3.5" />
                                        <span>{if is_favorite { "บันทึกไว้แล้ว" } else { "บันทึกไว้" }}</span>
                                    </button>

                                    <button
                                        type="button"
                                        on:click=move |_| on_toggle_queue.run(tool_id.to_string())
                                        aria-pressed=is_in_queue.to_string()
                                        class=if is_in_queue {
                                            "inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer bg-slate-900 text-white border-slate-900 dark:bg-slate-100 dark:text-slate-900 dark:border-slate-100"
                                        } else {
                                            "inline-flex items-center gap-1.5 px-3 py-2 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer bg-white text-slate-700 border-slate-200 hover:bg-slate-50 dark:bg-slate-900 dark:text-slate-300 dark:border-slate-700 dark:hover:bg-slate-800"
                                        }
                                    >
                                        <UiIcon name=if is_in_queue { "check" } else { "plus" } class="w-3.5 h-3.5" />
                                        <span>{if is_in_queue { "อยู่ในสคริปต์ติดตั้งแล้ว" } else { "เพิ่มลงสคริปต์ติดตั้ง" }}</span>
                                    </button>
                                </div>

                                <div class="flex items-center gap-2 shrink-0">
                                    <a
                                        href=tool.docs_url
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        class="inline-flex items-center gap-1.5 text-xs font-medium text-slate-600 hover:text-blue-600 dark:text-slate-400 dark:hover:text-blue-400 transition-colors whitespace-nowrap"
                                    >
                                        <span>"เอกสารทางการ (Official Docs)"</span>
                                        <UiIcon name="external-link" class="w-3.5 h-3.5" />
                                    </a>

                                    {(can_native_install && is_installed).then(|| view! {
                                        <div class="relative">
                                            <button
                                                type="button"
                                                data-testid="tool-detail-more-btn"
                                                on:click=move |ev| {
                                                    ev.stop_propagation();
                                                    is_more_menu_open.update(|v| *v = !*v);
                                                }
                                                aria-label=format!("ตัวเลือกเพิ่มเติมสำหรับ {}", tool.name)
                                                class="p-2 rounded-lg border border-slate-200 dark:border-slate-700 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                            >
                                                <UiIcon name="more-horizontal" class="w-4 h-4" />
                                            </button>
                                            <Show when=move || is_more_menu_open.get()>
                                                <div
                                                    on:click=move |ev| ev.stop_propagation()
                                                    class="absolute right-0 top-full mt-1.5 z-30 w-56 py-1 rounded-xl bg-white dark:bg-slate-900 border border-slate-200 dark:border-slate-700 shadow-xl"
                                                >
                                                    {if uninstall_policy.can_auto_uninstall {
                                                        view! {
                                                            <button
                                                                type="button"
                                                                data-testid="tool-detail-uninstall-action"
                                                                disabled=is_running || is_queued
                                                                on:click=move |_| {
                                                                    is_more_menu_open.set(false);
                                                                    on_request_uninstall_tool.run(tool_id.to_string());
                                                                }
                                                                class="w-full px-3.5 py-2 text-left text-xs text-rose-600 dark:text-rose-400 hover:bg-rose-50 dark:hover:bg-rose-950/40 disabled:opacity-45 flex items-center gap-2 cursor-pointer"
                                                            >
                                                                <UiIcon name="trash" class="w-3.5 h-3.5 shrink-0" />
                                                                <span>"ถอนการติดตั้ง"</span>
                                                            </button>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <div
                                                                title=uninstall_policy.protected_reason.unwrap_or("")
                                                                class="px-3.5 py-2 text-[11px] text-slate-400 dark:text-slate-500 flex items-center gap-2 cursor-not-allowed"
                                                            >
                                                                <UiIcon name="lock" class="w-3.5 h-3.5 shrink-0" />
                                                                <span>"ปกป้องไว้ (ยกเว้นการลบ)"</span>
                                                            </div>
                                                        }.into_any()
                                                    }}
                                                </div>
                                            </Show>
                                        </div>
                                    })}
                                </div>
                            </div>
                        </section>

                        <div role="tablist" aria-label="รายละเอียดโปรแกรม" class="flex items-center gap-1 border-b border-slate-200 dark:border-slate-800 overflow-x-auto">
                            <button
                                type="button"
                                role="tab"
                                aria-selected=(cur_tab == DetailTab::Overview).to_string()
                                on:click=move |_| active_tab.set(DetailTab::Overview)
                                class=if cur_tab == DetailTab::Overview {
                                    "inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400"
                                } else {
                                    "inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-200"
                                }
                            >
                                <UiIcon name="info" class="w-4 h-4" />
                                <span>"ภาพรวม & ดาวน์โหลด"</span>
                            </button>
                            <button
                                type="button"
                                role="tab"
                                aria-selected=(cur_tab == DetailTab::Install).to_string()
                                on:click=move |_| active_tab.set(DetailTab::Install)
                                class=if cur_tab == DetailTab::Install {
                                    "inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400"
                                } else {
                                    "inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-200"
                                }
                            >
                                <UiIcon name="wrench" class="w-4 h-4" />
                                <span>"วิธีติดตั้งแบบละเอียด"</span>
                                <span class="text-xs font-mono tabular-nums opacity-75">{format!("({})", install_guide.steps.len())}</span>
                            </button>
                            <button
                                type="button"
                                role="tab"
                                aria-selected=(cur_tab == DetailTab::Guide).to_string()
                                on:click=move |_| active_tab.set(DetailTab::Guide)
                                class=if cur_tab == DetailTab::Guide {
                                    "inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400"
                                } else {
                                    "inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-200"
                                }
                            >
                                <UiIcon name="book-open" class="w-4 h-4" />
                                <span>"วิธีการใช้งาน"</span>
                                <span class="text-xs font-mono tabular-nums opacity-75">{format!("({})", tool.guide_steps.len())}</span>
                            </button>
                            <button
                                type="button"
                                role="tab"
                                aria-selected=(cur_tab == DetailTab::Commands).to_string()
                                on:click=move |_| active_tab.set(DetailTab::Commands)
                                class=if cur_tab == DetailTab::Commands {
                                    "inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-blue-600 text-blue-600 dark:border-blue-400 dark:text-blue-400"
                                } else {
                                    "inline-flex items-center gap-2 px-4 py-3 text-sm font-semibold border-b-2 transition-colors whitespace-nowrap shrink-0 cursor-pointer border-transparent text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-200"
                                }
                            >
                                <UiIcon name="terminal" class="w-4 h-4" />
                                <span>"คำสั่ง & คีย์ลัด"</span>
                                <span class="text-xs font-mono tabular-nums opacity-75">{format!("({})", tool.commands.len())}</span>
                            </button>
                        </div>

                        {match cur_tab {
                            DetailTab::Overview => view! {
                                <div role="tabpanel" class="grid grid-cols-1 lg:grid-cols-3 gap-6">
                                    <div class="lg:col-span-2 space-y-6">
                                        <section class="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-3">
                                            <h2 class="text-base font-semibold text-slate-900 dark:text-white">
                                                {format!("ทำไมนักเรียน IT ควรมี {}", tool.name)}
                                            </h2>
                                            <p class="text-sm text-slate-600 dark:text-slate-300 leading-relaxed">{tool.overview}</p>
                                            <div class="pt-3 space-y-2.5">
                                                <h3 class="text-xs font-semibold text-slate-500 dark:text-slate-400">"การใช้งานจริงในห้องเรียนและโปรเจกต์"</h3>
                                                <ul class="space-y-2">
                                                    {tool.student_use_cases.iter().enumerate().map(|(idx, uc)| view! {
                                                        <li class="flex items-start gap-3 text-sm text-slate-700 dark:text-slate-200">
                                                            <span class="font-mono tabular-nums text-xs font-semibold text-blue-600 dark:text-blue-400 mt-0.5 shrink-0">
                                                                {format!("0{}.", idx + 1)}
                                                            </span>
                                                            <span>{*uc}</span>
                                                        </li>
                                                    }).collect_view()}
                                                </ul>
                                            </div>
                                        </section>

                                        {(!tool.recommended_addons.is_empty()).then(|| view! {
                                            <section class="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-4">
                                                <h2 class="text-base font-semibold text-slate-900 dark:text-white">"ส่วนเสริมและเครื่องมือคู่กันที่แนะนำ"</h2>
                                                <div class="divide-y divide-slate-100 dark:divide-slate-800">
                                                    {tool.recommended_addons.iter().map(|addon| view! {
                                                        <div class="py-3 first:pt-0 last:pb-0 space-y-0.5">
                                                            <p class="text-sm font-semibold text-slate-900 dark:text-slate-100">{addon.name}</p>
                                                            <p class="text-xs sm:text-sm text-slate-600 dark:text-slate-400">{addon.detail}</p>
                                                        </div>
                                                    }).collect_view()}
                                                </div>
                                            </section>
                                        })}
                                    </div>

                                    <aside class="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-5 h-fit">
                                        <div class="flex items-center gap-2 text-slate-900 dark:text-white">
                                            <PlatformIcon os=os class="w-4 h-4 text-blue-600 dark:text-blue-400" />
                                            <h2 class="text-sm font-semibold">
                                                {format!("ข้อมูลการติดตั้ง ({})", if os == PlatformOS::Windows { "Windows" } else { "macOS" })}
                                            </h2>
                                        </div>
                                        <dl class="space-y-4 text-sm divide-y divide-slate-100 dark:divide-slate-800">
                                            <div class="pt-0">
                                                <dt class="text-xs text-slate-500 dark:text-slate-400">"ระดับความยากในการติดตั้ง"</dt>
                                                <dd class="font-medium text-slate-900 dark:text-slate-100 mt-1">{format!("{} ({})", complexity_info.label, install_guide.estimated_time)}</dd>
                                            </div>
                                            <div class="pt-3.5">
                                                <dt class="text-xs text-slate-500 dark:text-slate-400">"รูปแบบตัวติดตั้ง"</dt>
                                                <dd class="font-medium text-slate-900 dark:text-slate-100 mt-1">{platform.installer_label}</dd>
                                            </div>
                                            <div class="pt-3.5">
                                                <dt class="text-xs text-slate-500 dark:text-slate-400">"ขนาดไฟล์โดยประมาณ"</dt>
                                                <dd class="font-mono tabular-nums font-medium text-slate-900 dark:text-slate-100 mt-1">{platform.file_size}</dd>
                                            </div>
                                            <div class="pt-3.5">
                                                <dt class="text-xs text-slate-500 dark:text-slate-400">"ความต้องการระบบ"</dt>
                                                <dd class="text-slate-700 dark:text-slate-300 mt-1 leading-relaxed">{platform.requirements}</dd>
                                            </div>
                                            <div class="pt-3.5">
                                                <dt class="text-xs text-slate-500 dark:text-slate-400">"ข้อแนะนำเพิ่มเติม"</dt>
                                                <dd class="text-slate-700 dark:text-slate-300 mt-1 leading-relaxed">{platform.architecture_note}</dd>
                                            </div>
                                        </dl>
                                    </aside>
                                </div>
                            }.into_any(),
                            DetailTab::Install => view! {
                                <div role="tabpanel" data-testid="detailed-install-panel" class="space-y-5">
                                    <section class="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-4">
                                        <div class="flex flex-wrap items-center justify-between gap-3 pb-4 border-b border-slate-100 dark:border-slate-800">
                                            <div class="flex items-center gap-2.5">
                                                <PlatformIcon os=os class="w-4 h-4 text-blue-600 dark:text-blue-400" />
                                                <h2 class="text-base font-semibold text-slate-900 dark:text-white">
                                                    {format!("คู่มือติดตั้ง {} สำหรับ {}", tool.name, if os == PlatformOS::Windows { "Windows" } else { "macOS" })}
                                                </h2>
                                            </div>
                                            <div class="flex items-center gap-3 text-xs text-slate-500 dark:text-slate-400">
                                                <span class="inline-flex items-center gap-1">
                                                    <UiIcon name="clock" class="w-3.5 h-3.5" />
                                                    <span>{format!("เวลาโดยประมาณ {}", install_guide.estimated_time)}</span>
                                                </span>
                                                <span aria-hidden="true">"·"</span>
                                                <span>{complexity_info.label}</span>
                                            </div>
                                        </div>
                                        <div class="space-y-2.5">
                                            <h3 class="flex items-center gap-2 text-xs font-semibold text-slate-700 dark:text-slate-300">
                                                <UiIcon name="list-checks" class="w-4 h-4 text-blue-600 dark:text-blue-400" />
                                                <span>"สิ่งที่ต้องเตรียมก่อนเริ่มติดตั้ง (Prerequisites)"</span>
                                            </h3>
                                            <ul class="space-y-2 pl-1">
                                                {install_guide.prerequisites.iter().map(|req| view! {
                                                    <li class="flex items-start gap-2.5 text-sm text-slate-700 dark:text-slate-300">
                                                        <UiIcon name="check" class="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0 mt-0.5" />
                                                        <span>{*req}</span>
                                                    </li>
                                                }).collect_view()}
                                            </ul>
                                        </div>
                                    </section>

                                    <div class="space-y-4">
                                        {install_guide.steps.iter().enumerate().map(|(idx, step)| view! {
                                            <section class="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-3.5">
                                                <div class="flex items-start gap-3.5">
                                                    <span class="w-7 h-7 rounded-lg bg-blue-50 dark:bg-blue-950/60 text-blue-700 dark:text-blue-300 font-mono tabular-nums text-xs font-bold flex items-center justify-center shrink-0 mt-0.5">
                                                        {idx + 1}
                                                    </span>
                                                    <div class="space-y-1.5 min-w-0 flex-1">
                                                        <h3 class="text-base font-semibold text-slate-900 dark:text-white">{step.title}</h3>
                                                        <p class="text-sm text-slate-600 dark:text-slate-300 leading-relaxed">{step.detail}</p>
                                                    </div>
                                                </div>
                                                {step.command.map(|cmd| view! {
                                                    <div class="sm:ml-10 p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                                        <pre class="font-mono text-xs sm:text-[13px] leading-relaxed overflow-x-auto whitespace-pre-wrap break-all"><code>{cmd}</code></pre>
                                                        <CopyButton text=Signal::derive(move || cmd.to_string()) label="คัดลอก" aria_label=format!("คัดลอกคำสั่งติดตั้งขั้นที่ {}", idx + 1) />
                                                    </div>
                                                })}
                                                {step.warning.map(|w| view! {
                                                    <div class="sm:ml-10 flex items-start gap-2.5 text-xs sm:text-sm text-amber-950 dark:text-amber-200 bg-amber-50/80 dark:bg-amber-950/35 px-4 py-3 rounded-xl border border-amber-200/80 dark:border-amber-900/70">
                                                        <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5" />
                                                        <span><strong class="font-semibold">"ข้อควรระวัง: "</strong>{w}</span>
                                                    </div>
                                                })}
                                            </section>
                                        }).collect_view()}
                                    </div>

                                    {install_guide.verify_command.map(|vcmd| view! {
                                        <section class="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-emerald-200 dark:border-emerald-900/70 space-y-3">
                                            <div class="flex items-center gap-2 text-emerald-800 dark:text-emerald-300">
                                                <UiIcon name="check-circle" class="w-4 h-4 shrink-0" />
                                                <h3 class="text-sm font-semibold">"ตรวจสอบว่าการติดตั้งสำเร็จแล้ว"</h3>
                                            </div>
                                            <div class="p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                                <pre class="font-mono text-xs sm:text-[13px] overflow-x-auto whitespace-pre-wrap break-all"><code>{vcmd}</code></pre>
                                                <CopyButton text=Signal::derive(move || vcmd.to_string()) label="คัดลอก" aria_label="คัดลอกคำสั่งตรวจสอบการติดตั้ง" />
                                            </div>
                                            {install_guide.verify_expected.map(|exp| view! {
                                                <p class="text-xs sm:text-sm text-slate-600 dark:text-slate-300">
                                                    <span class="font-semibold text-slate-900 dark:text-slate-100">"ผลลัพธ์ที่ถูกต้อง: "</span>
                                                    {exp}
                                                </p>
                                            })}
                                        </section>
                                    })}

                                    {(!install_guide.troubleshooting.is_empty()).then(|| view! {
                                        <section class="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-4">
                                            <h3 class="text-base font-semibold text-slate-900 dark:text-white">"ปัญหาที่พบบ่อยและวิธีแก้ไข (Troubleshooting)"</h3>
                                            <div class="divide-y divide-slate-100 dark:divide-slate-800">
                                                {install_guide.troubleshooting.iter().map(|item| view! {
                                                    <div class="py-4 first:pt-0 last:pb-0 space-y-2.5">
                                                        <p class="text-sm font-semibold text-rose-700 dark:text-rose-400">{format!("ปัญหา: {}", item.problem)}</p>
                                                        <p class="text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                                                            <span class="font-semibold text-slate-900 dark:text-slate-100">"วิธีแก้: "</span>
                                                            {item.solution}
                                                        </p>
                                                        {item.command.map(|cmd| view! {
                                                            <div class="p-3.5 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                                                <pre class="font-mono text-xs overflow-x-auto whitespace-pre-wrap break-all"><code>{cmd}</code></pre>
                                                                <CopyButton text=Signal::derive(move || cmd.to_string()) label="คัดลอก" aria_label=format!("คัดลอกคำสั่งแก้ปัญหา {}", item.problem) />
                                                            </div>
                                                        })}
                                                    </div>
                                                }).collect_view()}
                                            </div>
                                        </section>
                                    })}
                                </div>
                            }.into_any(),
                            DetailTab::Guide => view! {
                                <div role="tabpanel" class="space-y-4">
                                    {tool.guide_steps.iter().enumerate().map(|(idx, step)| view! {
                                        <section class="p-6 rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-3.5">
                                            <div class="flex items-start gap-3.5">
                                                <span class="w-7 h-7 rounded-lg bg-blue-50 dark:bg-blue-950/60 text-blue-700 dark:text-blue-300 font-mono tabular-nums text-xs font-bold flex items-center justify-center shrink-0 mt-0.5">
                                                    {idx + 1}
                                                </span>
                                                <div class="space-y-1.5 min-w-0 flex-1">
                                                    <h2 class="text-base font-semibold text-slate-900 dark:text-white">{step.title}</h2>
                                                    <p class="text-sm text-slate-600 dark:text-slate-300 leading-relaxed">{step.description}</p>
                                                </div>
                                            </div>
                                            {step.code_snippet.map(|sn| {
                                                let code = sn.get(os);
                                                view! {
                                                    <div class="sm:ml-10 p-4 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                                        <pre class="font-mono text-xs sm:text-[13px] leading-relaxed overflow-x-auto whitespace-pre-wrap break-all"><code>{code}</code></pre>
                                                        <CopyButton text=Signal::derive(move || code.to_string()) label="คัดลอก" aria_label=format!("คัดลอกโค้ดขั้นตอนที่ {}", idx + 1) />
                                                    </div>
                                                }
                                            })}
                                            {step.tip.map(|tip| view! {
                                                <p class="sm:ml-10 text-xs sm:text-sm text-slate-600 dark:text-slate-400 bg-slate-50 dark:bg-slate-900/70 px-4 py-3 rounded-xl border border-slate-200/80 dark:border-slate-800">
                                                    <span class="font-semibold text-slate-900 dark:text-slate-200">"เคล็ดลับ: "</span>
                                                    {tip}
                                                </p>
                                            })}
                                        </section>
                                    }).collect_view()}
                                </div>
                            }.into_any(),
                            DetailTab::Commands => {
                                let groups_clone = avail_groups.clone();
                                view! {
                                    <div role="tabpanel" class="space-y-4">
                                        <div class="flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                            <div class="relative flex-1 max-w-md">
                                                <UiIcon name="search" class="w-4 h-4 text-slate-400 absolute left-3.5 top-1/2 -translate-y-1/2 pointer-events-none" />
                                                <label for="command-search" class="sr-only">{format!("ค้นหาคำสั่งใน {}", tool.name)}</label>
                                                <input
                                                    id="command-search"
                                                    type="search"
                                                    prop:value=move || command_query.get()
                                                    on:input=move |ev| command_query.set(event_target_value(&ev))
                                                    placeholder=format!("ค้นหาคำสั่งหรือคีย์ลัดของ {}...", tool.name)
                                                    class="w-full pl-10 pr-4 py-2 text-sm rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 text-slate-900 dark:text-white placeholder:text-slate-400 focus:outline-none focus:border-blue-500"
                                                />
                                            </div>

                                            {(groups_clone.len() > 2).then(|| view! {
                                                <div role="group" aria-label="กรองประเภทคำสั่ง" class="flex items-center gap-1 p-1 bg-slate-200/60 dark:bg-slate-800/80 rounded-lg overflow-x-auto">
                                                    {groups_clone.into_iter().map(|grp| view! {
                                                        <button
                                                            type="button"
                                                            on:click=move |_| command_group.set(grp)
                                                            aria-pressed=move || (command_group.get() == grp).to_string()
                                                            class=move || if command_group.get() == grp {
                                                                "px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap shrink-0 cursor-pointer bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                                            } else {
                                                                "px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap shrink-0 cursor-pointer text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                                            }
                                                        >
                                                            {group_label(grp)}
                                                        </button>
                                                    }).collect_view()}
                                                </div>
                                            })}
                                        </div>

                                        {move || {
                                            let q = command_query.get();
                                            let g = command_group.get();
                                            let filtered = filter_commands(tool.commands, &q, g, os);
                                            if filtered.is_empty() {
                                                return view! {
                                                    <div class="p-10 text-center rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-2">
                                                        <p class="text-sm font-medium text-slate-900 dark:text-white">{format!("ไม่พบคำสั่งที่ตรงกับ \"{q}\"")}</p>
                                                        <button
                                                            type="button"
                                                            on:click=move |_| {
                                                                command_query.set(String::new());
                                                                command_group.set(None);
                                                            }
                                                            class="text-xs font-semibold text-blue-600 dark:text-blue-400 hover:underline cursor-pointer"
                                                        >
                                                            "ล้างตัวกรองคำสั่ง"
                                                        </button>
                                                    </div>
                                                }.into_any();
                                            }
                                            view! {
                                                <div class="rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 divide-y divide-slate-200/80 dark:divide-slate-800 overflow-hidden">
                                                    {filtered.into_iter().map(|cmd| {
                                                        let cmd_str = cmd.command.get(os);
                                                        view! {
                                                            <div data-testid=format!("command-row-{}", cmd.id) class="p-5 flex flex-col md:flex-row md:items-center justify-between gap-4 hover:bg-slate-50/70 dark:hover:bg-slate-900/40 transition-colors">
                                                                <div class="space-y-1 min-w-0">
                                                                    <div class="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
                                                                        <span class="font-medium text-slate-900 dark:text-white text-sm">{cmd.label}</span>
                                                                        <span aria-hidden="true">"·"</span>
                                                                        <span>{group_label(Some(cmd.group))}</span>
                                                                    </div>
                                                                    <p class="text-xs sm:text-sm text-slate-600 dark:text-slate-400">{cmd.description}</p>
                                                                </div>
                                                                <div class="flex items-center gap-2.5 shrink-0 max-w-full">
                                                                    <pre class="px-3.5 py-2 rounded-lg bg-slate-100 dark:bg-slate-900 border border-slate-200/80 dark:border-slate-800 font-mono text-xs text-slate-900 dark:text-slate-100 overflow-x-auto max-w-[75vw] md:max-w-[360px]">
                                                                        <code>{cmd_str}</code>
                                                                    </pre>
                                                                    <CopyButton text=Signal::derive(move || cmd_str.to_string()) aria_label=format!("คัดลอกคำสั่ง {}", cmd.label) />
                                                                </div>
                                                            </div>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            }.into_any()
                                        }}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </>
                }
            }}
        </div>
    }
}
