use std::collections::HashMap;
use leptos::prelude::*;
use mit_core::catalog_data::find_tool;
use mit_core::install_progress::get_os_display_name;
use mit_core::types::{DetectedHostOS, PlatformOS};
use mit_core::uninstall_policy::{get_tool_uninstall_policy, get_uninstall_cli_preview};
use crate::components::focus_trap::use_modal_focus_trap;
use crate::icons::{EmblemSize, ToolEmblem, UiIcon};

#[component]
pub fn UninstallConfirmModal(
    pending_tool_id: Signal<Option<String>>,
    installed_versions: Signal<HashMap<String, String>>,
    selected_os: Signal<PlatformOS>,
    host_os: Signal<DetectedHostOS>,
    is_appending_to_queue: Signal<bool>,
    on_cancel: Callback<()>,
    on_confirm: Callback<(String, bool)>,
) -> impl IntoView {
    let deep_clean = RwSignal::new(true);
    let confirmed_uninstall = RwSignal::new(false);
    let dialog_ref = NodeRef::<leptos::html::Div>::new();
    let is_open = Signal::derive(move || {
        pending_tool_id
            .get()
            .as_deref()
            .and_then(find_tool)
            .is_some()
    });
    use_modal_focus_trap(is_open, dialog_ref);

    Effect::new(move |_| {
        let default_clean = pending_tool_id
            .get()
            .as_deref()
            .and_then(find_tool)
            .map(|t| get_tool_uninstall_policy(t, selected_os.get_untracked()).deep_clean_default)
            .unwrap_or(true);
        deep_clean.set(default_clean);
        confirmed_uninstall.set(false);
    });

    view! {
        {move || {
            let Some(tid) = pending_tool_id.get() else {
                return view! { <span /> }.into_any();
            };
            let Some(tool) = find_tool(&tid) else {
                return view! { <span /> }.into_any();
            };
            let os = selected_os.get();
            let host = host_os.get();
            let version = installed_versions.get().get(tool.id).cloned();
            let policy = get_tool_uninstall_policy(tool, os);
            let cli_preview = get_uninstall_cli_preview(tool, os);
            let appending = is_appending_to_queue.get();
            let tool_id_confirm = tool.id.to_string();

            let deep_clean_warning = policy.deep_clean_warning;

            view! {
                <div
                    node_ref=dialog_ref
                    tabindex="-1"
                    data-testid="uninstall-confirm-modal"
                    class="fixed inset-0 z-[60] flex items-center justify-center p-4 sm:p-6 bg-slate-950/60 backdrop-blur-[2px] focus:outline-none"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="uninstall-confirm-title"
                >
                    <div class="w-full max-w-2xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
                        <div class="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4 shrink-0">
                            <div class="flex items-center gap-3 min-w-0">
                                <div class="w-9 h-9 rounded-xl bg-rose-50 dark:bg-rose-950/60 text-rose-600 dark:text-rose-400 flex items-center justify-center shrink-0">
                                    <UiIcon name="trash" class="w-5 h-5" />
                                </div>
                                <div class="min-w-0">
                                    <h2 id="uninstall-confirm-title" class="text-base sm:text-lg font-bold text-slate-900 dark:text-white truncate">
                                        "ยืนยันถอนการติดตั้งโปรแกรม"
                                    </h2>
                                    <p class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                                        "ตรวจสอบรายการที่จะถูกลบและข้อมูลที่ระบบยกเว้นเก็บไว้ก่อนดำเนินการ"
                                    </p>
                                </div>
                            </div>
                            <button
                                type="button"
                                on:click=move |_| on_cancel.run(())
                                aria-label="ปิดหน้าต่างยืนยันการถอนการติดตั้ง"
                                class="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
                            >
                                <UiIcon name="x" class="w-5 h-5" />
                            </button>
                        </div>

                        <div class="flex-1 overflow-y-auto p-6 space-y-4">
                            <div class="p-3.5 rounded-xl bg-slate-50/70 dark:bg-slate-900/50 border border-slate-200 dark:border-slate-800 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
                                <div class="flex items-center gap-3 min-w-0">
                                    <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                    <div class="min-w-0">
                                        <p class="text-sm font-semibold text-slate-900 dark:text-white truncate">{tool.name}</p>
                                        <p class="text-xs text-slate-500 dark:text-slate-400 truncate">
                                            {match &version {
                                                Some(v) => format!("โดย {} · เวอร์ชัน {v}", tool.developer),
                                                None => format!("โดย {}", tool.developer),
                                            }}
                                        </p>
                                    </div>
                                </div>
                                {(host != DetectedHostOS::Unknown).then(|| view! {
                                    <span class="inline-flex items-center px-2 py-0.5 rounded-full text-[11px] font-medium bg-slate-200/70 text-slate-700 dark:bg-slate-800 dark:text-slate-300 shrink-0 self-start sm:self-center">
                                        {format!("เครื่อง: {}", get_os_display_name(host))}
                                    </span>
                                })}
                            </div>

                            <div class="px-3.5 py-2.5 rounded-xl bg-slate-950 text-slate-100 border border-slate-800 flex items-center gap-2 text-[11px] font-mono overflow-x-auto">
                                <UiIcon name="terminal" class="w-3.5 h-3.5 text-slate-400 shrink-0" />
                                <code class="whitespace-nowrap">{cli_preview}</code>
                            </div>

                            {appending.then(|| view! {
                                <div class="p-3.5 rounded-xl bg-blue-50/90 dark:bg-blue-950/40 border border-blue-200 dark:border-blue-900/70 flex items-start gap-2.5 text-xs text-blue-950 dark:text-blue-200 leading-relaxed">
                                    <UiIcon name="clock" class="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0 mt-0.5" />
                                    <span>
                                        "ขณะนี้มีโปรแกรมอื่นกำลังทำงานอยู่ คำสั่งถอนการติดตั้งจะถูก "
                                        <strong>"ต่อท้ายคิวตามลำดับ"</strong>
                                        " และเริ่มทำงานเมื่อโปรแกรมก่อนหน้าเสร็จสิ้น เพื่อป้องกันไฟล์ขัดกัน"
                                    </span>
                                </div>
                            })}

                            <label class="p-3.5 rounded-xl bg-rose-50/50 dark:bg-rose-950/20 border border-rose-200/80 dark:border-rose-900/60 flex items-start gap-2.5 cursor-pointer select-none">
                                <input
                                    type="checkbox"
                                    data-testid="deep-clean-checkbox"
                                    prop:checked=move || deep_clean.get()
                                    on:change=move |ev| deep_clean.set(event_target_checked(&ev))
                                    class="mt-0.5 h-4 w-4 rounded border-rose-400 text-rose-600 focus:ring-rose-600 cursor-pointer shrink-0"
                                />
                                <span class="text-xs text-slate-800 dark:text-slate-100 leading-relaxed">
                                    <strong class="font-semibold">"ลบไฟล์ตกค้าง แคช และการตั้งค่าของโปรแกรมออกด้วย"</strong>
                                    <span class="block text-[11px] text-slate-600 dark:text-slate-400 mt-0.5">
                                        "จะดำเนินการเฉพาะเมื่อตัวจัดการแพ็กเกจถอนการติดตั้งตัวโปรแกรมหลักสำเร็จแล้วเท่านั้น"
                                    </span>
                                    {deep_clean_warning.map(|warn| view! {
                                        <span class="mt-1.5 flex items-start gap-1.5 px-2.5 py-1.5 rounded-lg bg-amber-50 dark:bg-amber-950/45 border border-amber-200 dark:border-amber-800/70 text-[11px] font-medium text-amber-950 dark:text-amber-200">
                                            <UiIcon name="alert-triangle" class="w-3.5 h-3.5 text-amber-600 dark:text-amber-400 shrink-0 mt-0.5" />
                                            <span>{warn}</span>
                                        </span>
                                    })}
                                </span>
                            </label>

                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
                                <div class="p-4 rounded-xl bg-rose-50/60 dark:bg-rose-950/25 border border-rose-200 dark:border-rose-900/60 space-y-2">
                                    <div class="flex items-center gap-2 text-xs font-semibold text-rose-900 dark:text-rose-200">
                                        <UiIcon name="alert-triangle" class="w-4 h-4 text-rose-600 dark:text-rose-400 shrink-0" />
                                        <span>"สิ่งที่จะถูกลบออก"</span>
                                    </div>
                                    <ul class="space-y-1.5 text-[11px] text-rose-950/90 dark:text-rose-200/90 leading-relaxed list-disc pl-4">
                                        <li>{format!("ตัวโปรแกรมหลัก {} ผ่านตัวจัดการแพ็กเกจทางการ", tool.name)}</li>
                                        {move || {
                                            if deep_clean.get() {
                                                policy.deep_clean_items.iter().map(|item| view! { <li>{*item}</li> }).collect_view().into_any()
                                            } else {
                                                view! { <li class="text-slate-600 dark:text-slate-400">"ไม่ล้างไฟล์แคช/การตั้งค่าตกค้าง (เก็บไว้ตามค่าที่เลือก)"</li> }.into_any()
                                            }
                                        }}
                                    </ul>
                                </div>

                                <div class="p-4 rounded-xl bg-emerald-50/70 dark:bg-emerald-950/25 border border-emerald-200 dark:border-emerald-900/60 space-y-2">
                                    <div class="flex items-center gap-2 text-xs font-semibold text-emerald-900 dark:text-emerald-200">
                                        <UiIcon name="shield-check" class="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0" />
                                        <span>"สิ่งที่ระบบยกเว้นและเก็บไว้ให้ปลอดภัย"</span>
                                    </div>
                                    <ul class="space-y-1.5 text-[11px] text-emerald-950/90 dark:text-emerald-200/90 leading-relaxed list-disc pl-4">
                                        {policy.preserved_items.iter().map(|item| view! { <li>{*item}</li> }).collect_view()}
                                    </ul>
                                </div>
                            </div>

                            <label class="pt-1 flex items-start gap-2.5 cursor-pointer select-none">
                                <input
                                    type="checkbox"
                                    data-testid="confirm-uninstall-checkbox"
                                    prop:checked=move || confirmed_uninstall.get()
                                    on:change=move |ev| confirmed_uninstall.set(event_target_checked(&ev))
                                    class="mt-0.5 h-4 w-4 rounded border-slate-400 text-rose-600 focus:ring-rose-600 cursor-pointer shrink-0"
                                />
                                <span class="text-xs font-medium text-slate-800 dark:text-slate-200 leading-relaxed">
                                    "ยืนยันว่าต้องการถอนการติดตั้ง "
                                    <strong>{tool.name}</strong>
                                    " ออกจากเครื่องนี้ (การลบไฟล์ตกค้างไม่สามารถย้อนกลับได้)"
                                </span>
                            </label>
                        </div>

                        <div class="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-end gap-2.5 shrink-0">
                            <button
                                type="button"
                                on:click=move |_| on_cancel.run(())
                                class="px-4 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                            >
                                "ยกเลิก"
                            </button>
                            <button
                                type="button"
                                data-testid="confirm-uninstall-btn"
                                disabled=move || !confirmed_uninstall.get()
                                on:click=move |_| on_confirm.run((tool_id_confirm.clone(), deep_clean.get_untracked()))
                                class="inline-flex items-center gap-1.5 px-4 py-2 text-xs font-semibold rounded-lg bg-rose-600 text-white hover:bg-rose-700 disabled:opacity-45 disabled:cursor-not-allowed transition-colors whitespace-nowrap cursor-pointer"
                            >
                                <UiIcon name="trash" class="w-3.5 h-3.5" />
                                <span>
                                    {if appending {
                                        "ยืนยันและเพิ่มเข้าคิวถอนการติดตั้ง"
                                    } else {
                                        "ยืนยันถอนการติดตั้ง"
                                    }}
                                </span>
                            </button>
                        </div>
                    </div>
                </div>
            }
            .into_any()
        }}
    }
}
