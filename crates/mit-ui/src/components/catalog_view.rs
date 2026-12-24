use std::collections::HashMap;
use leptos::prelude::*;
use mit_core::catalog_data::{complexity_meta, STARTER_PACKS};
use mit_core::toolkit_logic::get_platform_download;
use mit_core::types::{
    ITTool, InstallComplexity, InstallStatusFilter, PlatformOS, ToolCategoryId, ToolUpdateInfo,
};
use crate::icons::{EmblemSize, PlatformIcon, ToolEmblem, UiIcon};

const COMPLEXITY_FILTERS: &[(Option<InstallComplexity>, &str)] = &[
    (None, "ทุกระดับการติดตั้ง"),
    (Some(InstallComplexity::Easy), "ติดตั้งง่าย"),
    (Some(InstallComplexity::Moderate), "ตั้งค่าเพิ่มเล็กน้อย"),
    (Some(InstallComplexity::Complex), "ติดตั้งซับซ้อน (มีคู่มือละเอียด)"),
];

const STATUS_FILTERS: &[(InstallStatusFilter, &str)] = &[
    (InstallStatusFilter::All, "ทุกสถานะ"),
    (InstallStatusFilter::NotInstalled, "ยังไม่ติดตั้ง"),
    (InstallStatusFilter::Installed, "ติดตั้งแล้ว"),
    (InstallStatusFilter::HasUpdate, "มีอัปเดต"),
];

#[component]
pub fn CatalogView(
    active_category: Signal<ToolCategoryId>,
    category_label: Signal<&'static str>,
    tools: Memo<Vec<&'static ITTool>>,
    selected_os: Signal<PlatformOS>,
    search_query: Signal<String>,
    complexity_filter: Signal<Option<InstallComplexity>>,
    status_filter: Signal<InstallStatusFilter>,
    hide_unsupported_os: Signal<bool>,
    favorites: Signal<Vec<String>>,
    installed_ids: Signal<Vec<String>>,
    installed_versions: Signal<HashMap<String, String>>,
    available_updates: Signal<HashMap<String, ToolUpdateInfo>>,
    queue_ids: Signal<Vec<String>>,
    on_select_tool: Callback<String>,
    on_select_complexity: Callback<Option<InstallComplexity>>,
    on_select_status: Callback<InstallStatusFilter>,
    on_toggle_hide_unsupported_os: Callback<()>,
    on_search_all_categories: Callback<()>,
    on_toggle_favorite: Callback<String>,
    on_toggle_queue: Callback<String>,
    on_apply_starter_pack: Callback<&'static str>,
    on_open_script_builder: Callback<()>,
    on_clear_search: Callback<()>,
) -> impl IntoView {
    let show_all_packs = RwSignal::new(false);
    let show_starter_packs = move || {
        search_query.get().trim().is_empty()
            && active_category.get() == ToolCategoryId::All
            && complexity_filter.get().is_none()
            && status_filter.get() == InstallStatusFilter::All
    };

    view! {
        <div class="max-w-6xl mx-auto px-5 sm:px-8 py-7 space-y-7">
            <div class="flex flex-col sm:flex-row sm:items-end justify-between gap-4 pb-5 border-b border-slate-200 dark:border-slate-800">
                <div class="space-y-1.5">
                    <h1 class="text-2xl sm:text-[28px] font-bold tracking-tight text-slate-900 dark:text-white">
                        {move || {
                            let q = search_query.get();
                            if !q.trim().is_empty() {
                                format!("ผลการค้นหา \"{}\"", q.trim())
                            } else {
                                category_label.get().to_string()
                            }
                        }}
                    </h1>
                    <p class="text-sm text-slate-600 dark:text-slate-400">
                        "รวมโปรแกรมจำเป็นสำหรับนักเรียน IT พร้อมคู่มือติดตั้งละเอียด วิธีใช้งาน และคำสั่งสำหรับ "
                        <span class="font-semibold text-slate-900 dark:text-slate-200">
                            {move || if selected_os.get() == PlatformOS::Windows { "Windows (winget / .exe)" } else { "macOS (Homebrew / .dmg)" }}
                        </span>
                    </p>
                </div>

                <div class="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400 shrink-0">
                    {move || view! { <PlatformIcon os=selected_os.get() class="w-3.5 h-3.5 text-slate-700 dark:text-slate-300" /> }}
                    <span>{move || if selected_os.get() == PlatformOS::Windows { "โหมด Windows" } else { "โหมด macOS" }}</span>
                    <span aria-hidden="true">"·"</span>
                    <span class="font-mono tabular-nums">{move || format!("{} โปรแกรม", tools.get().len())}</span>
                </div>
            </div>

            <Show when=show_starter_packs>
                <section aria-labelledby="starter-packs-heading" class="space-y-3">
                    <div class="flex items-center justify-between gap-4">
                        <h2 id="starter-packs-heading" class="text-sm font-semibold text-slate-900 dark:text-slate-100">
                            "ชุดติดตั้งด่วนตามสายการเรียน (Starter Packs)"
                        </h2>
                        <div class="flex items-center gap-2">
                            <button
                                type="button"
                                on:click=move |_| show_all_packs.update(|v| *v = !*v)
                                class="inline-flex items-center px-2.5 py-1.5 rounded-lg text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600"
                            >
                                {move || if show_all_packs.get() {
                                    "ย่อเหลือ 3 ชุด".to_string()
                                } else {
                                    format!("แสดงครบทั้ง {} ชุด", STARTER_PACKS.len())
                                }}
                            </button>
                            <button
                                type="button"
                                on:click=move |_| on_open_script_builder.run(())
                                class="inline-flex items-center px-2.5 py-1.5 -mr-2.5 rounded-lg text-xs font-medium text-blue-600 dark:text-blue-400 hover:bg-blue-50 dark:hover:bg-blue-950/50 hover:underline transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600"
                            >
                                "ตัวสร้างสคริปต์ →"
                            </button>
                        </div>
                    </div>

                    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                        {move || {
                            let limit = if show_all_packs.get() { STARTER_PACKS.len() } else { 3 };
                            STARTER_PACKS.iter().take(limit).map(|pack| {
                                let pack_id = pack.id;
                                view! {
                                    <button
                                        type="button"
                                        on:click=move |_| on_apply_starter_pack.run(pack_id)
                                        class="group text-left p-4 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 hover:border-blue-400 dark:hover:border-blue-500 transition-colors duration-150 cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 flex flex-col justify-between gap-3"
                                    >
                                        <div class="space-y-1">
                                            <div class="flex items-center justify-between gap-2">
                                                <span class="text-sm font-semibold text-slate-900 dark:text-white group-hover:text-blue-600 dark:group-hover:text-blue-400 transition-colors">
                                                    {pack.name}
                                                </span>
                                                <UiIcon name="terminal-square" class="w-4 h-4 text-slate-400 group-hover:text-blue-600 dark:group-hover:text-blue-400 shrink-0 transition-colors" />
                                            </div>
                                            <p class="text-xs text-slate-600 dark:text-slate-400 leading-relaxed">
                                                {pack.subtitle}
                                            </p>
                                        </div>
                                        <div class="flex items-center justify-between text-xs text-slate-500 dark:text-slate-400 pt-2 border-t border-slate-100 dark:border-slate-800/80">
                                            <span class="font-mono tabular-nums">{format!("{} โปรแกรม", pack.tool_ids.len())}</span>
                                            <span class="font-medium text-blue-600 dark:text-blue-400 flex items-center gap-1">
                                                "เปิดสคริปต์ติดตั้ง"
                                                <UiIcon name="arrow-right" class="w-3.5 h-3.5 transition-transform group-hover:translate-x-0.5" />
                                            </span>
                                        </div>
                                    </button>
                                }
                            }).collect_view()
                        }}
                    </div>
                </section>
            </Show>

            <Show when=move || !search_query.get().trim().is_empty() && active_category.get() != ToolCategoryId::All>
                <div class="px-4 py-2.5 rounded-xl bg-blue-50/80 dark:bg-blue-950/35 border border-blue-200/80 dark:border-blue-900/70 flex flex-wrap items-center justify-between gap-2 text-xs text-blue-900 dark:text-blue-200">
                    <span>
                        "กำลังค้นหาภายในหมวด "
                        <strong>{move || category_label.get()}</strong>
                    </span>
                    <button
                        type="button"
                        on:click=move |_| on_search_all_categories.run(())
                        class="font-semibold text-blue-700 dark:text-blue-300 hover:underline cursor-pointer whitespace-nowrap"
                    >
                        "ค้นหาในโปรแกรมทั้งหมด →"
                    </button>
                </div>
            </Show>

            <div class="space-y-2.5">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div
                        role="group"
                        aria-label="กรองตามระดับความซับซ้อนในการติดตั้ง"
                        class="inline-flex items-center gap-1 p-1 bg-slate-200/60 dark:bg-slate-800/80 rounded-lg overflow-x-auto max-w-full"
                    >
                        {COMPLEXITY_FILTERS.iter().map(|(val, label)| {
                            let filter_val = *val;
                            let text = *label;
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| on_select_complexity.run(filter_val)
                                    aria-pressed=move || (complexity_filter.get() == filter_val).to_string()
                                    class=move || {
                                        let active = complexity_filter.get() == filter_val;
                                        format!(
                                            "px-3 py-1.5 text-xs font-medium rounded-md transition-colors whitespace-nowrap shrink-0 cursor-pointer {}",
                                            if active {
                                                "bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                            } else {
                                                "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                            }
                                        )
                                    }
                                >
                                    {text}
                                </button>
                            }
                        }).collect_view()}
                    </div>

                    <span class="text-xs text-slate-500 dark:text-slate-400 font-mono tabular-nums">
                        {move || format!("แสดง {} รายการ", tools.get().len())}
                    </span>
                </div>

                <div class="flex flex-wrap items-center justify-between gap-2.5">
                    <div
                        role="group"
                        aria-label="กรองตามสถานะการติดตั้งในเครื่อง"
                        class="inline-flex items-center gap-1 p-1 bg-slate-200/60 dark:bg-slate-800/80 rounded-lg overflow-x-auto max-w-full"
                    >
                        {STATUS_FILTERS.iter().map(|(val, label)| {
                            let filter_val = *val;
                            let text = *label;
                            view! {
                                <button
                                    type="button"
                                    on:click=move |_| on_select_status.run(filter_val)
                                    aria-pressed=move || (status_filter.get() == filter_val).to_string()
                                    class=move || {
                                        let active = status_filter.get() == filter_val;
                                        format!(
                                            "px-2.5 py-1 text-xs font-medium rounded-md transition-colors whitespace-nowrap shrink-0 cursor-pointer {}",
                                            if active {
                                                "bg-white text-slate-900 shadow-xs dark:bg-slate-950 dark:text-white"
                                            } else {
                                                "text-slate-600 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white"
                                            }
                                        )
                                    }
                                >
                                    {text}
                                </button>
                            }
                        }).collect_view()}
                    </div>

                    <button
                        type="button"
                        data-testid="toggle-hide-unsupported-os"
                        on:click=move |_| on_toggle_hide_unsupported_os.run(())
                        aria-pressed=move || hide_unsupported_os.get().to_string()
                        class=move || format!(
                            "inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-lg border transition-colors whitespace-nowrap cursor-pointer {}",
                            if hide_unsupported_os.get() {
                                "bg-blue-50 text-blue-700 border-blue-200 dark:bg-blue-950/60 dark:text-blue-300 dark:border-blue-800"
                            } else {
                                "bg-white text-slate-600 border-slate-200 hover:bg-slate-50 dark:bg-[#111827] dark:text-slate-300 dark:border-slate-800 dark:hover:bg-slate-800"
                            }
                        )
                    >
                        <UiIcon name=if hide_unsupported_os.get() { "check-circle" } else { "circle" } class="w-3.5 h-3.5 shrink-0" />
                        <span>
                            {move || format!(
                                "แสดงเฉพาะที่รองรับ {}",
                                if selected_os.get() == PlatformOS::Windows { "Windows" } else { "macOS" }
                            )}
                        </span>
                    </button>
                </div>
            </div>

            <Show
                when=move || !tools.with(|list| list.is_empty())
                fallback=move || {
                    let is_fav_empty = move || {
                        category_label.get() == "รายการที่บันทึกไว้"
                            && search_query.get().trim().is_empty()
                    };
                    view! {
                        <div
                            data-testid="empty-catalog-state"
                            class="py-16 px-6 text-center rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 space-y-4"
                        >
                            <div class="w-12 h-12 mx-auto rounded-xl bg-slate-100 dark:bg-slate-800 flex items-center justify-center text-slate-500 dark:text-slate-400">
                                {move || view! { <UiIcon name=if is_fav_empty() { "layers" } else { "search-x" } class="w-6 h-6" /> }}
                            </div>
                            <div class="space-y-1 max-w-md mx-auto">
                                <h2 class="text-base font-semibold text-slate-900 dark:text-white">
                                    {move || if is_fav_empty() { "ยังไม่มีโปรแกรมที่บันทึกไว้" } else { "ไม่พบโปรแกรมหรือคำสั่งที่ตรงกับเงื่อนไข" }}
                                </h2>
                                <p class="text-sm text-slate-600 dark:text-slate-400">
                                    {move || if is_fav_empty() {
                                        "กดไอคอนบุ๊กมาร์กบนโปรแกรมที่ใช้บ่อย เพื่อกลับมาเปิดดูคำสั่งและดาวน์โหลดได้เร็วขึ้น"
                                    } else {
                                        "ลองล้างตัวกรองหรือค้นหาด้วยชื่อโปรแกรม เช่น Docker, Flutter, Burp Suite, XAMPP"
                                    }}
                                </p>
                            </div>
                            <button
                                type="button"
                                on:click=move |_| on_clear_search.run(())
                                class="inline-flex items-center justify-center px-4 py-2 text-sm font-medium rounded-lg bg-blue-600 text-white hover:bg-blue-700 transition-colors cursor-pointer"
                            >
                                "แสดงโปรแกรมทั้งหมด"
                            </button>
                        </div>
                    }
                }
            >
                <section aria-label="รายการโปรแกรม">
                    <div data-testid="tool-grid" class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4">
                        <For
                            each=move || tools.get()
                            key=|tool| tool.id
                            children=move |tool: &'static ITTool| {
                                let tool_id = tool.id;
                                let complexity_info = complexity_meta(tool.install_complexity);
                                let is_favorite = Memo::new(move |_| {
                                    favorites.with(|favs| favs.iter().any(|f| f == tool_id))
                                });
                                let is_installed = Memo::new(move |_| {
                                    installed_ids.with(|inst| inst.iter().any(|i| i == tool_id))
                                });
                                let is_in_queue = Memo::new(move |_| {
                                    queue_ids.with(|q| q.iter().any(|item| item == tool_id))
                                });
                                let ver_opt = Memo::new(move |_| {
                                    installed_versions.with(|m| m.get(tool_id).cloned())
                                });
                                let has_update = Memo::new(move |_| {
                                    available_updates.with(|m| m.contains_key(tool_id))
                                });
                                let only_os = tool.supported_os.and_then(|s| (s.len() == 1).then_some(s[0]));

                                view! {
                                    <article
                                        data-testid=format!("tool-card-{tool_id}")
                                        class="group relative flex flex-col justify-between p-5 rounded-xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 hover:border-slate-300 dark:hover:border-slate-700 transition-colors duration-150"
                                    >
                                        <div class="space-y-3.5">
                                            <div class="flex items-start justify-between gap-3">
                                                <button
                                                    type="button"
                                                    on:click=move |_| on_select_tool.run(tool_id.to_string())
                                                    class="flex items-center gap-3.5 text-left min-w-0 cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 rounded-lg"
                                                >
                                                    <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Md />
                                                    <div class="min-w-0">
                                                        <h3 class="text-[15px] font-semibold text-slate-900 dark:text-white group-hover:text-blue-600 dark:group-hover:text-blue-400 transition-colors truncate">
                                                            {tool.name}
                                                        </h3>
                                                        <p class="text-xs text-slate-500 dark:text-slate-400 truncate mt-0.5">
                                                            {move || {
                                                                let platform = get_platform_download(tool, selected_os.get());
                                                                format!("{} · {}", tool.category_label, platform.file_size)
                                                            }}
                                                        </p>
                                                    </div>
                                                </button>

                                                <button
                                                    type="button"
                                                    on:click=move |_| on_toggle_favorite.run(tool_id.to_string())
                                                    aria-label=move || if is_favorite.get() {
                                                        format!("นำ {} ออกจากรายการที่บันทึกไว้", tool.name)
                                                    } else {
                                                        format!("บันทึก {} ไว้ในรายการโปรด", tool.name)
                                                    }
                                                    aria-pressed=move || is_favorite.get().to_string()
                                                    class=move || if is_favorite.get() {
                                                        "p-2 -mr-1.5 -mt-1 rounded-lg transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 text-blue-600 dark:text-blue-400 bg-blue-50 dark:bg-blue-950/50"
                                                    } else {
                                                        "p-2 -mr-1.5 -mt-1 rounded-lg transition-colors cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 text-slate-400 hover:text-slate-700 dark:hover:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800"
                                                    }
                                                >
                                                    {move || view! {
                                                        <UiIcon name=if is_favorite.get() { "bookmark-filled" } else { "bookmark" } class="w-4 h-4" />
                                                    }}
                                                </button>
                                            </div>

                                            <p class="text-[13px] text-slate-600 dark:text-slate-300 leading-relaxed line-clamp-2">
                                                {tool.short_desc}
                                            </p>

                                            <div class="flex items-center flex-wrap gap-x-2 gap-y-1 text-xs text-slate-500 dark:text-slate-400">
                                                {if tool.install_complexity == InstallComplexity::Complex {
                                                    view! {
                                                        <span class="inline-flex items-center gap-1 text-amber-700 dark:text-amber-400 font-medium">
                                                            <UiIcon name="wrench" class="w-3.5 h-3.5 shrink-0" />
                                                            <span>{complexity_info.short_label}</span>
                                                            <span class="font-mono tabular-nums">
                                                                {move || format!("({} ขั้น)", tool.detailed_install.get(selected_os.get()).steps.len())}
                                                            </span>
                                                        </span>
                                                    }.into_any()
                                                } else {
                                                    view! { <span>{complexity_info.short_label}</span> }.into_any()
                                                }}
                                                <span aria-hidden="true">"·"</span>
                                                <span class="font-mono tabular-nums">{format!("{} คำสั่ง", tool.commands.len())}</span>
                                                {only_os.map(|os_only| view! {
                                                    <>
                                                        <span aria-hidden="true">"·"</span>
                                                        <span class="text-slate-600 dark:text-slate-300 font-medium">
                                                            {if os_only == PlatformOS::Macos { "เฉพาะ macOS" } else { "เฉพาะ Windows" }}
                                                        </span>
                                                    </>
                                                })}
                                                <Show when=move || is_installed.get()>
                                                    <span aria-hidden="true">"·"</span>
                                                    <span class="inline-flex items-center gap-1 text-emerald-700 dark:text-emerald-400 font-medium">
                                                        <UiIcon name="check-circle" class="w-3.5 h-3.5 shrink-0" />
                                                        <span>
                                                            "ติดตั้งแล้ว"
                                                            {move || ver_opt.get().map(|v| view! {
                                                                <span class="font-mono tabular-nums ml-1">{v}</span>
                                                            })}
                                                        </span>
                                                    </span>
                                                    <Show when=move || has_update.get()>
                                                        <span class="inline-flex items-center px-1.5 py-0.5 rounded bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300 text-[10px] font-semibold">
                                                            "มีอัปเดต"
                                                        </span>
                                                    </Show>
                                                </Show>
                                            </div>
                                        </div>

                                        <div class="mt-5 pt-3.5 border-t border-slate-100 dark:border-slate-800/90 flex items-center justify-between gap-2">
                                            <button
                                                type="button"
                                                on:click=move |_| on_toggle_queue.run(tool_id.to_string())
                                                aria-label=move || if is_in_queue.get() {
                                                    format!("นำ {} ออกจากคิวสคริปต์ติดตั้ง", tool.name)
                                                } else {
                                                    format!("เพิ่ม {} เข้าคิวสคริปต์ติดตั้ง", tool.name)
                                                }
                                                aria-pressed=move || is_in_queue.get().to_string()
                                                class=move || if is_in_queue.get() {
                                                    "inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium rounded-lg transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300"
                                                } else {
                                                    "inline-flex items-center gap-1.5 px-2.5 py-1.5 text-xs font-medium rounded-lg transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600 text-slate-600 hover:bg-slate-100 hover:text-slate-900 dark:text-slate-400 dark:hover:bg-slate-800 dark:hover:text-slate-100"
                                                }
                                            >
                                                {move || view! {
                                                    <UiIcon name=if is_in_queue.get() { "check" } else { "plus" } class="w-3.5 h-3.5" />
                                                }}
                                                <span>{move || if is_in_queue.get() { "อยู่ในคิวแล้ว" } else { "เพิ่มลงสคริปต์" }}</span>
                                            </button>

                                            <button
                                                type="button"
                                                on:click=move |_| on_select_tool.run(tool_id.to_string())
                                                aria-label=format!("เปิดดู {} — ดาวน์โหลด วิธีติดตั้ง และคำสั่ง", tool.name)
                                                class="inline-flex items-center gap-1.5 px-3 py-1.5 text-xs font-semibold text-blue-600 dark:text-blue-400 hover:bg-blue-50 dark:hover:bg-blue-950/50 rounded-lg transition-colors whitespace-nowrap cursor-pointer focus-visible:outline-2 focus-visible:outline-blue-600"
                                            >
                                                <span>"โหลด & คู่มือ"</span>
                                                <UiIcon name="arrow-right" class="w-3.5 h-3.5" />
                                            </button>
                                        </div>
                                    </article>
                                }
                            }
                        />
                    </div>
                </section>
            </Show>
        </div>
    }
}
