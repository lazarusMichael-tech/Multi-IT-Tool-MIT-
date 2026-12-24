use std::collections::HashMap;
use leptos::prelude::*;
use mit_core::catalog_data::CATEGORIES;
use mit_core::install_progress::{get_os_display_name, is_os_mismatched};
use mit_core::types::{DetectedHostOS, InstallJobState, PlatformOS, ToolCategoryId};
use crate::icons::{category_icon_name, MitBrandMark, PlatformIcon, UiIcon};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Catalog,
    Downloads,
}

#[component]
pub fn Sidebar(
    active_category: Signal<ToolCategoryId>,
    active_view: Signal<ActiveView>,
    category_counts: Memo<HashMap<ToolCategoryId, usize>>,
    selected_os: Signal<PlatformOS>,
    host_os: Signal<DetectedHostOS>,
    installed_count: Signal<usize>,
    total_tools_count: usize,
    queue_count: Signal<usize>,
    install_job: Signal<InstallJobState>,
    download_history_count: Signal<usize>,
    available_updates_count: Signal<usize>,
    is_checking_updates: Signal<bool>,
    is_auto_scanning: Signal<bool>,
    is_open_mobile: Signal<bool>,
    desktop_shortcut_supported: Signal<bool>,
    desktop_shortcut_exists: Signal<bool>,
    on_create_desktop_shortcut: Callback<()>,
    on_select_category: Callback<ToolCategoryId>,
    on_select_os: Callback<PlatformOS>,
    on_switch_to_host: Callback<()>,
    on_open_downloads: Callback<()>,
    on_open_script_builder: Callback<()>,
    on_open_system_check: Callback<()>,
    on_open_compliance: Callback<()>,
    on_close_mobile: Callback<()>,
    on_reset_home: Callback<()>,
) -> impl IntoView {
    let sidebar_body = move || {
        view! {
            <div class="flex flex-col h-full bg-white dark:bg-[#111827] border-r border-slate-200 dark:border-slate-800">
                <div class="h-14 px-5 flex items-center justify-between border-b border-slate-200/80 dark:border-slate-800 shrink-0">
                    <button
                        type="button"
                        on:click=move |_| {
                            on_reset_home.run(());
                            on_close_mobile.run(());
                        }
                        class="flex items-center gap-2.5 text-left cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600 rounded-lg"
                    >
                        <MitBrandMark class="w-8 h-8 shrink-0" />
                        <span class="text-[15px] font-bold tracking-tight text-slate-900 dark:text-white whitespace-nowrap">
                            "Multi IT Tool"
                        </span>
                    </button>

                    <button
                        type="button"
                        on:click=move |_| on_close_mobile.run(())
                        aria-label="ปิดเมนูด้านข้าง"
                        class="lg:hidden p-2 -mr-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg cursor-pointer"
                    >
                        <UiIcon name="x" class="w-5 h-5" />
                    </button>
                </div>

                <div class="px-4 py-3 border-b border-slate-200/80 dark:border-slate-800">
                    <p class="text-xs font-medium text-slate-500 dark:text-slate-400 mb-1.5">
                        "ระบบปฏิบัติการที่ใช้งาน"
                    </p>
                    <div
                        role="group"
                        aria-label="เลือกระบบปฏิบัติการ"
                        class="grid grid-cols-2 gap-1 p-1 bg-slate-100 dark:bg-slate-800/90 rounded-lg"
                    >
                        <button
                            type="button"
                            on:click=move |_| on_select_os.run(PlatformOS::Windows)
                            aria-pressed=move || (selected_os.get() == PlatformOS::Windows).to_string()
                            class=move || {
                                let active = selected_os.get() == PlatformOS::Windows;
                                format!(
                                    "flex items-center justify-center gap-1.5 py-1.5 px-2.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 {}",
                                    if active {
                                        "bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                    } else {
                                        "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-100"
                                    }
                                )
                            }
                        >
                            <PlatformIcon os=PlatformOS::Windows class="w-3.5 h-3.5 shrink-0" />
                            <span>"Windows"</span>
                        </button>
                        <button
                            type="button"
                            on:click=move |_| on_select_os.run(PlatformOS::Macos)
                            aria-pressed=move || (selected_os.get() == PlatformOS::Macos).to_string()
                            class=move || {
                                let active = selected_os.get() == PlatformOS::Macos;
                                format!(
                                    "flex items-center justify-center gap-1.5 py-1.5 px-2.5 text-xs font-semibold rounded-md transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 {}",
                                    if active {
                                        "bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                    } else {
                                        "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-100"
                                    }
                                )
                            }
                        >
                            <PlatformIcon os=PlatformOS::Macos class="w-3.5 h-3.5 shrink-0" />
                            <span>"macOS"</span>
                        </button>
                    </div>
                    {move || {
                        let sel = selected_os.get();
                        let host = host_os.get();
                        if !is_os_mismatched(sel, host) {
                            return view! { <span /> }.into_any();
                        }
                        let host_label = get_os_display_name(host);
                        let can_switch = host.to_platform_os().is_some();
                        view! {
                            <div
                                data-testid="sidebar-os-mismatch-banner"
                                class="mt-2.5 px-2.5 py-1.5 rounded-lg bg-amber-50 dark:bg-amber-950/40 border border-amber-200 dark:border-amber-900/70 flex items-center justify-between gap-2 text-[11px] text-amber-900 dark:text-amber-200"
                            >
                                <span class="flex items-center gap-1.5 min-w-0 truncate">
                                    <UiIcon name="alert-triangle" class="w-3.5 h-3.5 text-amber-600 dark:text-amber-400 shrink-0" />
                                    <span class="truncate">{format!("เครื่องนี้คือ {host_label}")}</span>
                                </span>
                                {can_switch.then(|| view! {
                                    <button
                                        type="button"
                                        on:click=move |_| on_switch_to_host.run(())
                                        class="font-semibold text-amber-800 dark:text-amber-300 hover:underline whitespace-nowrap shrink-0 cursor-pointer"
                                    >
                                        "สลับกลับ"
                                    </button>
                                })}
                            </div>
                        }.into_any()
                    }}
                </div>

                <nav aria-label="หมวดหมู่เครื่องมือ" class="flex-1 overflow-y-auto px-3 py-3 space-y-0.5">
                    <p class="px-2.5 pb-1 text-xs font-medium text-slate-500 dark:text-slate-400">
                        "คลังโปรแกรม"
                    </p>
                    {CATEGORIES.iter().map(|cat| {
                        let cat_id = cat.id;
                        let label = cat.label;
                        let icon_name = category_icon_name(cat_id);
                        view! {
                            <button
                                type="button"
                                on:click=move |_| {
                                    on_select_category.run(cat_id);
                                    on_close_mobile.run(());
                                }
                                aria-current=move || {
                                    if active_view.get() == ActiveView::Catalog && active_category.get() == cat_id {
                                        Some("page")
                                    } else {
                                        None
                                    }
                                }
                                class=move || {
                                    let active = active_view.get() == ActiveView::Catalog && active_category.get() == cat_id;
                                    format!(
                                        "w-full flex items-center justify-between gap-2 px-2.5 py-2 text-sm font-medium rounded-lg transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 {}",
                                        if active {
                                            "bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300"
                                        } else {
                                            "text-slate-700 hover:bg-slate-100 hover:text-slate-900 dark:text-slate-300 dark:hover:bg-slate-800/70 dark:hover:text-white"
                                        }
                                    )
                                }
                            >
                                <span class="flex items-center gap-2.5 min-w-0">
                                    <span class=move || {
                                        let active = active_view.get() == ActiveView::Catalog && active_category.get() == cat_id;
                                        if active {
                                            "text-blue-600 dark:text-blue-400 shrink-0"
                                        } else {
                                            "text-slate-400 dark:text-slate-500 shrink-0"
                                        }
                                    }>
                                        <UiIcon name=icon_name class="w-4 h-4" />
                                    </span>
                                    <span class="truncate">{label}</span>
                                </span>
                                <span class=move || {
                                    let active = active_view.get() == ActiveView::Catalog && active_category.get() == cat_id;
                                    if active {
                                        "text-xs font-mono tabular-nums shrink-0 text-blue-700 dark:text-blue-300 font-semibold"
                                    } else {
                                        "text-xs font-mono tabular-nums shrink-0 text-slate-400 dark:text-slate-500"
                                    }
                                }>
                                    {move || category_counts.get().get(&cat_id).copied().unwrap_or(0)}
                                </span>
                            </button>
                        }
                    }).collect_view()}
                </nav>

                <div class="px-4 py-3 border-t border-slate-200/80 dark:border-slate-800 space-y-2 shrink-0">
                    <button
                        type="button"
                        data-testid="sidebar-downloads-btn"
                        on:click=move |_| {
                            on_open_downloads.run(());
                            on_close_mobile.run(());
                        }
                        aria-current=move || if active_view.get() == ActiveView::Downloads { Some("page") } else { None }
                        class=move || {
                            let active = active_view.get() == ActiveView::Downloads;
                            format!(
                                "relative w-full overflow-hidden flex items-center justify-between gap-2 px-3 py-2.5 text-xs font-semibold rounded-lg border transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600 {}",
                                if active {
                                    "bg-blue-50 text-blue-700 border-blue-200 dark:bg-blue-950/60 dark:text-blue-300 dark:border-blue-800"
                                } else {
                                    "bg-slate-50 hover:bg-slate-100 dark:bg-slate-800/70 dark:hover:bg-slate-800 border-slate-200 dark:border-slate-700/80 text-slate-800 dark:text-slate-100"
                                }
                            )
                        }
                    >
                        <span class="flex items-center gap-2 whitespace-nowrap min-w-0">
                            {move || {
                                if install_job.get().is_running {
                                    view! { <UiIcon name="loader" class="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0 animate-spin" /> }.into_any()
                                } else {
                                    let active = active_view.get() == ActiveView::Downloads;
                                    view! {
                                        <span class=if active { "text-blue-600 dark:text-blue-400 shrink-0" } else { "text-slate-600 dark:text-slate-300 shrink-0" }>
                                            <UiIcon name="cloud-download" class="w-4 h-4" />
                                        </span>
                                    }.into_any()
                                }
                            }}
                            <span class="truncate">"การดาวน์โหลด"</span>
                        </span>
                        {move || {
                            let job = install_job.get();
                            let upd = available_updates_count.get();
                            let checking = is_checking_updates.get();
                            let qc = queue_count.get();
                            let hc = download_history_count.get();
                            let badge = if job.is_running {
                                job.target_tool_ids.len()
                            } else if qc > 0 {
                                qc
                            } else {
                                hc
                            };

                            if job.is_running {
                                view! {
                                    <span class="font-mono tabular-nums font-bold text-blue-700 dark:text-blue-300 shrink-0">
                                        {format!("{}%", job.overall_progress)}
                                    </span>
                                }.into_any()
                            } else if upd > 0 {
                                view! {
                                    <span class="font-mono tabular-nums text-[11px] font-semibold px-1.5 py-0.5 rounded bg-blue-600 text-white shrink-0">
                                        {format!("อัปเดต {upd}")}
                                    </span>
                                }.into_any()
                            } else if checking {
                                view! { <UiIcon name="refresh" class="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0 animate-spin" /> }.into_any()
                            } else if badge > 0 {
                                view! {
                                    <span class="font-mono tabular-nums text-[11px] font-semibold px-1.5 py-0.5 rounded bg-slate-200/80 dark:bg-slate-700 text-slate-700 dark:text-slate-200 shrink-0">
                                        {badge}
                                    </span>
                                }.into_any()
                            } else {
                                view! { <span /> }.into_any()
                            }
                        }}
                        {move || {
                            let job = install_job.get();
                            if !job.is_running {
                                return view! { <span /> }.into_any();
                            }
                            let w = job.overall_progress.clamp(4, 100);
                            view! {
                                <span
                                    class="absolute bottom-0 left-0 h-1 bg-blue-600 dark:bg-blue-400 transition-all duration-300 ease-out"
                                    style=format!("width: {w}%")
                                    aria-hidden="true"
                                />
                            }.into_any()
                        }}
                    </button>

                    <button
                        type="button"
                        on:click=move |_| {
                            on_open_system_check.run(());
                            on_close_mobile.run(());
                        }
                        class="w-full flex items-center justify-between gap-2 px-3 py-2 text-xs font-medium rounded-lg bg-slate-50 hover:bg-slate-100 dark:bg-slate-800/70 dark:hover:bg-slate-800 border border-slate-200 dark:border-slate-700/80 text-slate-700 dark:text-slate-200 transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                    >
                        <span class="flex items-center gap-2 whitespace-nowrap min-w-0">
                            {move || {
                                if is_auto_scanning.get() {
                                    view! { <UiIcon name="refresh" class="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0 animate-spin" /> }.into_any()
                                } else {
                                    view! { <UiIcon name="monitor-check" class="w-3.5 h-3.5 text-emerald-600 dark:text-emerald-400 shrink-0" /> }.into_any()
                                }
                            }}
                            <span class="truncate">
                                {move || if is_auto_scanning.get() { "กำลังสแกนเครื่อง..." } else { "สแกนเช็กเครื่อง" }}
                            </span>
                        </span>
                        <span
                            data-testid="sidebar-installed-count"
                            class="font-mono tabular-nums font-semibold text-slate-900 dark:text-slate-100 shrink-0"
                        >
                            {move || format!("{}/{total_tools_count}", installed_count.get())}
                        </span>
                    </button>

                    <button
                        type="button"
                        on:click=move |_| {
                            on_open_script_builder.run(());
                            on_close_mobile.run(());
                        }
                        class="w-full flex items-center justify-between gap-2 px-3.5 py-2.5 text-xs font-semibold rounded-lg bg-slate-900 text-white hover:bg-slate-800 dark:bg-blue-600 dark:hover:bg-blue-500 transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600"
                    >
                        <span class="flex items-center gap-2 whitespace-nowrap">
                            <UiIcon name="terminal-square" class="w-4 h-4 shrink-0" />
                            <span>"สร้างสคริปต์ติดตั้ง"</span>
                        </span>
                        <span class="font-mono tabular-nums text-slate-300 dark:text-blue-100">
                            {move || queue_count.get()}
                        </span>
                    </button>

                    <Show when=move || desktop_shortcut_supported.get()>
                        <button
                            type="button"
                            data-testid="sidebar-desktop-shortcut-btn"
                            on:click=move |_| {
                                on_create_desktop_shortcut.run(());
                                on_close_mobile.run(());
                            }
                            class="w-full flex items-center justify-center gap-1.5 py-1.5 text-[11px] font-medium text-slate-600 hover:text-slate-900 dark:text-slate-300 dark:hover:text-white bg-slate-50/80 hover:bg-slate-100 dark:bg-slate-800/50 dark:hover:bg-slate-800 border border-slate-200/80 dark:border-slate-700/70 transition-colors cursor-pointer rounded-md focus-visible:outline-2 focus-visible:outline-blue-600"
                        >
                            {move || {
                                if desktop_shortcut_exists.get() {
                                    view! {
                                        <UiIcon name="check-circle" class="w-3.5 h-3.5 text-emerald-600 dark:text-emerald-400 shrink-0" />
                                        <span>"มีทางลัดบน Desktop แล้ว"</span>
                                    }.into_any()
                                } else {
                                    view! {
                                        <UiIcon name="monitor" class="w-3.5 h-3.5 text-blue-600 dark:text-blue-400 shrink-0" />
                                        <span>"สร้างทางลัดบน Desktop"</span>
                                    }.into_any()
                                }
                            }}
                        </button>
                    </Show>

                    <button
                        type="button"
                        data-testid="sidebar-compliance-btn"
                        on:click=move |_| {
                            on_open_compliance.run(());
                            on_close_mobile.run(());
                        }
                        class="w-full flex items-center justify-center gap-1.5 py-1.5 text-[11px] font-medium text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-slate-100 transition-colors cursor-pointer rounded-md focus-visible:outline-2 focus-visible:outline-blue-600"
                    >
                        <UiIcon name="shield-check" class="w-3.5 h-3.5 text-emerald-600 dark:text-emerald-400 shrink-0" />
                        <span>"ความปลอดภัย & PDPA"</span>
                        <span aria-hidden="true">"·"</span>
                        <span class="font-mono tabular-nums text-[10px] text-slate-400 dark:text-slate-500">
                            {concat!("v", env!("CARGO_PKG_VERSION"))}
                        </span>
                    </button>
                </div>
            </div>
        }
    };

    view! {
        <>
            <aside class="hidden lg:block w-[264px] shrink-0 h-screen sticky top-0">
                {sidebar_body()}
            </aside>

            <Show when=move || is_open_mobile.get()>
                <div class="fixed inset-0 z-50 lg:hidden flex">
                    <div
                        class="fixed inset-0 bg-slate-950/45 backdrop-blur-[1px]"
                        on:click=move |_| on_close_mobile.run(())
                        aria-hidden="true"
                    />
                    <div class="relative w-[280px] max-w-[85vw] h-full shadow-xl z-10">
                        {sidebar_body()}
                    </div>
                </div>
            </Show>
        </>
    }
}
