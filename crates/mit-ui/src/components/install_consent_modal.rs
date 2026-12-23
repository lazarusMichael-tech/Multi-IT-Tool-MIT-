use std::collections::HashSet;
use leptos::prelude::*;
use mit_core::catalog_data::find_tool;
use mit_core::compliance::analyze_install_consent;
use mit_core::install_progress::get_os_display_name;
use mit_core::toolkit_logic::get_upgrade_cli_command;
use mit_core::types::{DetectedHostOS, ITTool, PlatformOS};
use crate::components::focus_trap::use_modal_focus_trap;
use crate::icons::{EmblemSize, ToolEmblem, UiIcon};

#[component]
pub fn InstallConsentModal(
    pending_tool_ids: Signal<Option<Vec<String>>>,
    installed_ids: Signal<Vec<String>>,
    selected_os: Signal<PlatformOS>,
    host_os: Signal<DetectedHostOS>,
    is_appending_to_queue: Signal<bool>,
    on_cancel: Callback<()>,
    on_confirm: Callback<Vec<String>>,
    on_open_compliance: Callback<()>,
) -> impl IntoView {
    let accepted_security_terms = RwSignal::new(false);
    let dialog_ref = NodeRef::<leptos::html::Div>::new();
    let is_open = Signal::derive(move || {
        pending_tool_ids
            .get()
            .map(|ids| ids.iter().any(|id| find_tool(id).is_some()))
            .unwrap_or(false)
    });
    use_modal_focus_trap(is_open, dialog_ref);

    Effect::new(move |_| {
        let _ = pending_tool_ids.get();
        accepted_security_terms.set(false);
    });

    view! {
        {move || {
            let Some(ids) = pending_tool_ids.get() else {
                return view! { <span /> }.into_any();
            };
            let tools: Vec<&'static ITTool> = ids.iter().filter_map(|id| find_tool(id)).collect();
            if tools.is_empty() {
                return view! { <span /> }.into_any();
            }

            let os = selected_os.get();
            let host = host_os.get();
            let installed_vec = installed_ids.get();
            let installed_set: HashSet<&str> = installed_vec.iter().map(|s| s.as_str()).collect();
            let summary = analyze_install_consent(&tools, os);
            let update_count = tools.iter().filter(|t| installed_set.contains(t.id)).count();
            let all_updates = update_count == tools.len();
            let is_mixed = update_count > 0 && update_count < tools.len();
            let appending = is_appending_to_queue.get();
            let total_count = summary.total_count;
            let has_security = summary.has_security_tools;
            let security_names_str = summary.security_tool_names.join(", ");
            let pm_label = summary.package_manager_label;
            let requires_admin = summary.requires_admin_prompt;
            let confirm_ids: Vec<String> = tools.iter().map(|t| t.id.to_string()).collect();

            let title_text = if all_updates {
                "ยืนยันก่อนอัปเดตโปรแกรมในเครื่อง"
            } else if is_mixed {
                "ยืนยันก่อนติดตั้งและอัปเดตโปรแกรม"
            } else {
                "ยืนยันก่อนติดตั้งโปรแกรมลงในเครื่อง"
            };

            let list_heading = if all_updates {
                format!("โปรแกรมที่จะอัปเดต ({total_count} รายการ)")
            } else if is_mixed {
                format!(
                    "รายการที่จะดำเนินการ ({total_count} รายการ · อัปเดต {update_count}, ติดตั้งใหม่ {})",
                    total_count - update_count
                )
            } else {
                format!("โปรแกรมที่จะติดตั้ง ({total_count} รายการ)")
            };

            let confirm_label = if appending {
                if all_updates {
                    format!("ยืนยันและเพิ่มเข้าคิวอัปเดต ({total_count})")
                } else if is_mixed {
                    format!("ยืนยันและเพิ่มเข้าคิว ({total_count})")
                } else {
                    format!("ยืนยันและเพิ่มเข้าคิวติดตั้ง ({total_count})")
                }
            } else if all_updates {
                format!("ยืนยันและเริ่มอัปเดต ({total_count})")
            } else if is_mixed {
                format!("ยืนยันติดตั้ง / อัปเดต ({total_count})")
            } else {
                format!("ยืนยันและเริ่มติดตั้ง ({total_count})")
            };

            view! {
                <div
                    node_ref=dialog_ref
                    tabindex="-1"
                    data-testid="install-consent-modal"
                    class="fixed inset-0 z-[60] flex items-center justify-center p-4 sm:p-6 bg-slate-950/60 backdrop-blur-[2px] focus:outline-none"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="install-consent-title"
                >
                    <div class="w-full max-w-2xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
                        <div class="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4 shrink-0">
                            <div class="flex items-center gap-3 min-w-0">
                                <div class="w-9 h-9 rounded-xl bg-blue-50 dark:bg-blue-950/60 text-blue-600 dark:text-blue-400 flex items-center justify-center shrink-0">
                                    <UiIcon name="shield-check" class="w-5 h-5" />
                                </div>
                                <div class="min-w-0">
                                    <h2 id="install-consent-title" class="text-base sm:text-lg font-bold text-slate-900 dark:text-white truncate">
                                        {title_text}
                                    </h2>
                                    <p class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                                        {format!("ตรวจสอบรายการและสิทธิ์ระบบก่อนรันผ่าน {pm_label}")}
                                    </p>
                                </div>
                            </div>
                            <button
                                type="button"
                                on:click=move |_| on_cancel.run(())
                                aria-label="ปิดหน้าต่างยืนยันการติดตั้ง"
                                class="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
                            >
                                <UiIcon name="x" class="w-5 h-5" />
                            </button>
                        </div>

                        <div class="flex-1 overflow-y-auto p-6 space-y-5">
                            <div class="space-y-2.5">
                                <div class="flex items-center justify-between text-xs">
                                    <span class="font-semibold text-slate-700 dark:text-slate-300">{list_heading}</span>
                                    <span class="text-slate-500 dark:text-slate-400">"ดาวน์โหลดตรงจากคลังทางการ"</span>
                                </div>
                                <ul class="divide-y divide-slate-100 dark:divide-slate-800 border border-slate-200 dark:border-slate-800 rounded-xl overflow-hidden bg-slate-50/50 dark:bg-slate-900/40 max-h-52 overflow-y-auto">
                                    {tools.iter().map(|tool| {
                                        let is_upd = installed_set.contains(tool.id);
                                        let raw_cli = tool.downloads.get(os).cli_command;
                                        let full_cmd = if is_upd {
                                            get_upgrade_cli_command(raw_cli)
                                        } else {
                                            raw_cli.to_string()
                                        };
                                        let full_cmd_title = full_cmd.clone();
                                        view! {
                                            <li class="px-3.5 py-2.5 flex items-center justify-between gap-3">
                                                <div class="flex items-center gap-2.5 min-w-0">
                                                    <ToolEmblem icon_key=tool.icon_key size=EmblemSize::Sm />
                                                    <div class="min-w-0">
                                                        <div class="flex items-center gap-1.5 min-w-0">
                                                            <p class="text-xs font-semibold text-slate-900 dark:text-white truncate">{tool.name}</p>
                                                            {if is_upd {
                                                                view! { <span class="px-1.5 py-0.5 rounded bg-blue-50 text-blue-700 dark:bg-blue-950/60 dark:text-blue-300 text-[10px] font-semibold shrink-0">"อัปเดต"</span> }.into_any()
                                                            } else if is_mixed {
                                                                view! { <span class="px-1.5 py-0.5 rounded bg-emerald-50 text-emerald-700 dark:bg-emerald-950/60 dark:text-emerald-300 text-[10px] font-semibold shrink-0">"ติดตั้งใหม่"</span> }.into_any()
                                                            } else {
                                                                view! { <span /> }.into_any()
                                                            }}
                                                        </div>
                                                        <p class="text-[11px] text-slate-500 dark:text-slate-400 truncate">
                                                            {format!("โดย {} · {}", tool.developer, tool.license)}
                                                        </p>
                                                    </div>
                                                </div>
                                                <code
                                                    title=full_cmd_title
                                                    class="hidden sm:inline-block max-w-[300px] truncate px-2 py-1 rounded bg-slate-100 dark:bg-slate-800 font-mono text-[11px] text-slate-600 dark:text-slate-300 shrink-0"
                                                >
                                                    {full_cmd}
                                                </code>
                                            </li>
                                        }
                                    }).collect_view()}
                                </ul>
                            </div>

                            {appending.then(|| view! {
                                <div
                                    data-testid="install-consent-queue-notice"
                                    class="p-3.5 rounded-xl bg-blue-50/90 dark:bg-blue-950/40 border border-blue-200 dark:border-blue-900/70 flex items-start gap-2.5 text-xs text-blue-950 dark:text-blue-200 leading-relaxed"
                                >
                                    <UiIcon name="clock" class="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0 mt-0.5" />
                                    <span>
                                        "ขณะนี้มีโปรแกรมอื่นกำลังทำงานอยู่ รายการเหล่านี้จะถูก "
                                        <strong>"เพิ่มเข้าคิวต่อท้ายตามลำดับ"</strong>
                                        " และเริ่มทำงานอัตโนมัติเมื่อโปรแกรมก่อนหน้าเสร็จสิ้น เพื่อป้องกันไฟล์และการติดตั้งขัดกัน"
                                    </span>
                                </div>
                            })}

                            <div class="p-4 rounded-xl bg-slate-50 dark:bg-slate-900/80 border border-slate-200/90 dark:border-slate-800 space-y-2">
                                <div class="flex flex-wrap items-center justify-between gap-2">
                                    <div class="flex items-center gap-2 text-xs font-semibold text-slate-900 dark:text-white">
                                        <UiIcon name="terminal" class="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0" />
                                        <span>"สิทธิ์ระบบปฏิบัติการและแหล่งที่มาของไฟล์"</span>
                                    </div>
                                    {(host != DetectedHostOS::Unknown).then(|| view! {
                                        <span class="inline-flex items-center px-2 py-0.5 rounded-full text-[11px] font-medium bg-emerald-50 text-emerald-800 border border-emerald-200/80 dark:bg-emerald-950/50 dark:text-emerald-300 dark:border-emerald-900/70">
                                            {format!("ติดตั้งลงบนเครื่อง: {}", get_os_display_name(host))}
                                        </span>
                                    })}
                                </div>
                                <ul class="space-y-1.5 text-xs text-slate-600 dark:text-slate-300 leading-relaxed list-disc pl-4">
                                    <li>
                                        "แอปจะเรียกใช้คำสั่งทางการที่กำหนดตายตัวผ่าน "
                                        <span class="font-semibold text-slate-900 dark:text-slate-100">{pm_label}</span>
                                        " โดยดาวน์โหลดตรงจากผู้พัฒนาต้นทาง"
                                    </li>
                                    {requires_admin.then(|| view! {
                                        <li>
                                            {if os == PlatformOS::Windows {
                                                "บางโปรแกรมจำเป็นต้องใช้สิทธิ์ผู้ดูแลระบบ (Windows UAC) ระบบปฏิบัติการอาจแสดงหน้าต่างให้คุณกดยืนยัน (Yes) ระหว่างติดตั้ง"
                                            } else {
                                                "บางโปรแกรมอาจขอรหัสผ่านเครื่อง macOS (Administrator Password) เพื่อติดตั้งลงโฟลเดอร์ระบบ"
                                            }}
                                        </li>
                                    })}
                                    <li>"การใช้งานแต่ละโปรแกรมอยู่ภายใต้ข้อตกลงสิทธิ์การใช้งาน (License / EULA) ของผู้พัฒนาโปรแกรมนั้นๆ"</li>
                                </ul>
                            </div>

                            {has_security.then(|| view! {
                                <div
                                    data-testid="security-tools-consent-box"
                                    class="p-4 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 space-y-3"
                                >
                                    <div class="flex items-start gap-2.5">
                                        <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0 mt-0.5" />
                                        <div class="space-y-1 text-xs text-amber-950 dark:text-amber-200 leading-relaxed">
                                            <p class="font-semibold">
                                                {format!("ข้อกำหนดสำหรับเครื่องมือสาย Network & Cybersecurity ({security_names_str})")}
                                            </p>
                                            <p>"เครื่องมือกลุ่มนี้ใช้สำหรับการศึกษา การทำแล็บ และการทดสอบระบบที่เป็นของตนเองหรือได้รับอนุญาตเป็นลายลักษณ์อักษรเท่านั้น ห้ามนำไปใช้สแกน ดักจับข้อมูล หรือเข้าถึงระบบผู้อื่นโดยไม่ได้รับอนุญาตตาม พ.ร.บ. คอมพิวเตอร์ฯ"</p>
                                        </div>
                                    </div>
                                    <label class="flex items-start gap-2.5 pt-1 cursor-pointer select-none">
                                        <input
                                            type="checkbox"
                                            data-testid="security-consent-checkbox"
                                            prop:checked=move || accepted_security_terms.get()
                                            on:change=move |ev| accepted_security_terms.set(event_target_checked(&ev))
                                            class="mt-0.5 h-4 w-4 rounded border-amber-400 text-blue-600 focus:ring-blue-600 cursor-pointer shrink-0"
                                        />
                                        <span class="text-xs font-medium text-amber-950 dark:text-amber-100 leading-relaxed">
                                            "รับทราบและยืนยันว่าจะใช้งานเครื่องมือดังกล่าวเพื่อการศึกษา หรือทดสอบเฉพาะในระบบที่ได้รับอนุญาตเท่านั้น"
                                        </span>
                                    </label>
                                </div>
                            })}
                        </div>

                        <div class="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex flex-wrap items-center justify-between gap-3 shrink-0">
                            <button
                                type="button"
                                on:click=move |_| on_open_compliance.run(())
                                class="text-xs font-medium text-slate-600 hover:text-blue-600 dark:text-slate-400 dark:hover:text-blue-400 hover:underline cursor-pointer"
                            >
                                "อ่านนโยบายความปลอดภัย & ข้อตกลงฉบับเต็ม"
                            </button>

                            <div class="flex items-center gap-2.5">
                                <button
                                    type="button"
                                    on:click=move |_| on_cancel.run(())
                                    class="px-4 py-2 text-xs font-medium rounded-lg border border-slate-200 dark:border-slate-700 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer"
                                >
                                    "ยกเลิก"
                                </button>
                                <button
                                    type="button"
                                    data-testid="confirm-native-install-btn"
                                    disabled=move || has_security && !accepted_security_terms.get()
                                    on:click=move |_| on_confirm.run(confirm_ids.clone())
                                    class="inline-flex items-center gap-1.5 px-4 py-2 text-xs font-semibold rounded-lg bg-blue-600 text-white hover:bg-blue-700 disabled:opacity-45 disabled:cursor-not-allowed transition-colors whitespace-nowrap cursor-pointer"
                                >
                                    <UiIcon name=if all_updates { "refresh" } else { "zap" } class="w-3.5 h-3.5" />
                                    <span>{confirm_label}</span>
                                </button>
                            </div>
                        </div>
                    </div>
                </div>
            }
            .into_any()
        }}
    }
}
