use leptos::prelude::*;
use mit_core::install_progress::{get_os_display_name, get_platform_display_name};
use mit_core::types::{DetectedHostOS, PlatformOS};
use crate::components::focus_trap::use_modal_focus_trap;
use crate::icons::{PlatformIcon, UiIcon};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OsMismatchAction {
    SwitchOS { target_os: PlatformOS },
    ToolDownload { tool_id: String, os: PlatformOS, label: String },
    ScriptDownload { filename: String, shell_label: String, content: String, os: PlatformOS, tool_count: usize },
    SystemCheckScriptDownload { filename: String, shell_label: String, content: String, os: PlatformOS },
    NativeInstall { tool_ids: Vec<String>, open_downloads: bool },
    NativeUninstall { tool_id: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OsMismatchRequest {
    pub target_os: PlatformOS,
    pub action: OsMismatchAction,
}

impl OsMismatchRequest {
    pub fn is_native_mode(&self) -> bool {
        matches!(
            self.action,
            OsMismatchAction::NativeInstall { .. } | OsMismatchAction::NativeUninstall { .. }
        )
    }

    pub fn is_switch_mode(&self) -> bool {
        matches!(self.action, OsMismatchAction::SwitchOS { .. })
    }

    pub fn action_label(&self) -> Option<String> {
        match &self.action {
            OsMismatchAction::ToolDownload { label, .. } => Some(label.clone()),
            OsMismatchAction::ScriptDownload { filename, .. } => {
                Some(format!("ดาวน์โหลดสคริปต์ {filename}"))
            }
            OsMismatchAction::SystemCheckScriptDownload { filename, .. } => {
                Some(format!("ดาวน์โหลดสคริปต์สแกนเครื่อง {filename}"))
            }
            _ => None,
        }
    }
}

#[component]
pub fn OSMismatchConfirmModal(
    request: Signal<Option<OsMismatchRequest>>,
    host_os: Signal<DetectedHostOS>,
    on_close: Callback<()>,
    on_confirm_proceed: Callback<OsMismatchRequest>,
    on_switch_to_host: Callback<OsMismatchRequest>,
) -> impl IntoView {
    let dialog_ref = NodeRef::<leptos::html::Div>::new();
    let is_open = Signal::derive(move || request.get().is_some());
    use_modal_focus_trap(is_open, dialog_ref);

    view! {
        {move || {
            let Some(req) = request.get() else {
                return view! { <span /> }.into_any();
            };
            let host = host_os.get();
            let host_label = get_os_display_name(host);
            let target_label = get_platform_display_name(req.target_os);
            let host_platform = host.to_platform_os();
            let has_supported_host = host_platform.is_some();
            let is_native = req.is_native_mode();
            let is_native_uninstall = matches!(req.action, OsMismatchAction::NativeUninstall { .. });
            let is_switch = req.is_switch_mode();
            let action_label = req.action_label().unwrap_or_else(|| "ดาวน์โหลดไฟล์".to_string());
            let req_proceed = req.clone();
            let req_switch = req.clone();

            let footer_grid = if !is_native && has_supported_host {
                "px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 grid gap-3 grid-cols-1 sm:grid-cols-2"
            } else {
                "px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 grid gap-3 grid-cols-1"
            };

            let host_btn_text = if is_switch {
                format!("คงใช้โหมด {host_label} (แนะนำ)")
            } else if is_native {
                format!("สลับเป็นโหมด {host_label} และดำเนินการต่อ (แนะนำ)")
            } else {
                format!("สลับเป็นโหมด {host_label} (แนะนำ)")
            };

            let proceed_btn_text = if is_switch {
                format!("ยืนยันเปลี่ยนเป็นโหมด {target_label}")
            } else {
                "ยืนยันดำเนินการต่อ".to_string()
            };

            view! {
                <div
                    node_ref=dialog_ref
                    tabindex="-1"
                    data-testid="os-mismatch-modal"
                    class="fixed inset-0 z-[70] flex items-center justify-center p-4 sm:p-6 bg-slate-950/60 backdrop-blur-[2px] focus:outline-none"
                    role="dialog"
                    aria-modal="true"
                    aria-labelledby="os-mismatch-title"
                >
                    <div class="w-full max-w-lg flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
                        <div class="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4">
                            <div class="flex items-center gap-3 min-w-0">
                                <div class="w-9 h-9 rounded-full bg-amber-100 dark:bg-amber-950/70 text-amber-700 dark:text-amber-400 flex items-center justify-center shrink-0">
                                    <UiIcon name="alert-triangle" class="w-5 h-5" />
                                </div>
                                <div class="min-w-0">
                                    <h2
                                        id="os-mismatch-title"
                                        class="text-base font-bold text-slate-900 dark:text-white leading-snug"
                                    >
                                        "ตรวจพบความไม่สอดคล้องของระบบปฏิบัติการ"
                                    </h2>
                                    <p class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                                        "กรุณาตรวจสอบแพลตฟอร์มก่อนดำเนินการเพื่อป้องกันข้อผิดพลาด"
                                    </p>
                                </div>
                            </div>

                            <button
                                type="button"
                                on:click=move |_| on_close.run(())
                                aria-label="ปิดหน้าต่างแจ้งเตือนระบบปฏิบัติการ"
                                class="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
                            >
                                <UiIcon name="x" class="w-5 h-5" />
                            </button>
                        </div>

                        <div class="p-6 space-y-5">
                            <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                                <div class="p-3.5 rounded-xl bg-emerald-50/80 dark:bg-emerald-950/30 border border-emerald-200/80 dark:border-emerald-900/70 space-y-1.5">
                                    <div class="flex items-center gap-1.5 text-[11px] font-medium text-emerald-800 dark:text-emerald-300">
                                        <UiIcon name="check-circle" class="w-3.5 h-3.5 shrink-0" />
                                        <span>"ระบบของเครื่องปัจจุบัน"</span>
                                    </div>
                                    <div class="flex items-center gap-2 text-sm font-bold text-slate-900 dark:text-white">
                                        {match host_platform {
                                            Some(hp) => view! { <PlatformIcon os=hp class="w-4 h-4 text-emerald-700 dark:text-emerald-400 shrink-0" /> }.into_any(),
                                            None => view! { <UiIcon name="monitor" class="w-4 h-4 text-emerald-700 dark:text-emerald-400 shrink-0" /> }.into_any(),
                                        }}
                                        <span>{host_label}</span>
                                    </div>
                                </div>

                                <div class="p-3.5 rounded-xl bg-amber-50/80 dark:bg-amber-950/30 border border-amber-200/80 dark:border-amber-900/70 space-y-1.5">
                                    <div class="flex items-center gap-1.5 text-[11px] font-medium text-amber-800 dark:text-amber-300">
                                        <UiIcon name="alert-triangle" class="w-3.5 h-3.5 shrink-0" />
                                        <span>"โหมดที่เลือก"</span>
                                    </div>
                                    <div class="flex items-center gap-2 text-sm font-bold text-slate-900 dark:text-white">
                                        <PlatformIcon os=req.target_os class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0" />
                                        <span>{target_label}</span>
                                    </div>
                                </div>
                            </div>

                            <div class="space-y-3 text-sm text-slate-700 dark:text-slate-300 leading-relaxed">
                                {if is_switch {
                                    view! {
                                        <>
                                            <p>
                                                "อุปกรณ์ปัจจุบันของคุณทำงานบนระบบ "
                                                <strong class="font-semibold text-slate-900 dark:text-white">{host_label}</strong>
                                                " ซึ่งไม่ตรงกับโหมด "
                                                <strong class="font-semibold text-slate-900 dark:text-white">{target_label}</strong>
                                                " ที่คุณกำลังจะเลือก"
                                            </p>
                                            <p>{format!("ตัวติดตั้ง คำสั่ง Terminal และสคริปต์ในโหมด {target_label} อาจไม่สามารถใช้งานหรือติดตั้งบนเครื่องนี้ได้")}</p>
                                            <div class="flex items-start gap-2.5 p-3.5 rounded-xl bg-slate-50 dark:bg-slate-900/70 border border-slate-200/80 dark:border-slate-800 text-xs text-slate-600 dark:text-slate-300">
                                                <UiIcon name="info" class="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0 mt-0.5" />
                                                <span>{format!("หากต้องการดูคู่มือหรือเตรียมสคริปต์สำหรับนำไปใช้งานกับเครื่อง {target_label} เครื่องอื่น สามารถยืนยันเพื่อดำเนินการต่อได้")}</span>
                                            </div>
                                        </>
                                    }.into_any()
                                } else if is_native {
                                    view! {
                                        <>
                                            <p>
                                                "โหมดที่เลือกอยู่คือ "
                                                <strong class="font-semibold text-slate-900 dark:text-white">{target_label}</strong>
                                                {format!(" ซึ่งไม่ตรงกับระบบปฏิบัติการของเครื่องนี้ ({host_label})")}
                                            </p>
                                            <p>
                                                {if is_native_uninstall {
                                                    "การถอนการติดตั้งโปรแกรมอัตโนมัติออกจากเครื่องจำเป็นต้องใช้ชุดคำสั่งที่ตรงกับระบบ "
                                                } else {
                                                    "การติดตั้งโปรแกรมอัตโนมัติลงในเครื่องจำเป็นต้องใช้ชุดคำสั่งที่ตรงกับระบบ "
                                                }}
                                                <strong class="font-semibold text-slate-900 dark:text-white">{host_label}</strong>
                                                " เท่านั้นเพื่อความปลอดภัยและความเข้ากันได้ของระบบ"
                                            </p>
                                        </>
                                    }.into_any()
                                } else {
                                    view! {
                                        <>
                                            <p>
                                                "คุณกำลังจะดำเนินการ "
                                                <strong class="font-semibold text-slate-900 dark:text-white">{format!("“{action_label}”")}</strong>
                                                " สำหรับระบบ "
                                                <strong class="font-semibold text-slate-900 dark:text-white">{target_label}</strong>
                                                " ในขณะที่อุปกรณ์ของคุณทำงานบน "
                                                <strong class="font-semibold text-slate-900 dark:text-white">{host_label}</strong>
                                            </p>
                                            <p>"ไฟล์ตัวติดตั้งหรือสคริปต์ที่ได้รับอาจไม่รองรับการทำงานบนเครื่องปัจจุบันของคุณ กรุณาตรวจสอบให้แน่ใจก่อนดำเนินการต่อ"</p>
                                        </>
                                    }.into_any()
                                }}
                            </div>
                        </div>

                        <div class=footer_grid>
                            {(!is_native).then(|| view! {
                                <button
                                    type="button"
                                    data-testid="os-mismatch-confirm-btn"
                                    on:click=move |_| {
                                        on_confirm_proceed.run(req_proceed.clone());
                                        on_close.run(());
                                    }
                                    class="w-full inline-flex items-center justify-center px-4 py-2.5 text-xs sm:text-[13px] font-semibold rounded-xl border border-amber-300 dark:border-amber-700/80 bg-amber-50 dark:bg-amber-950/50 text-amber-900 dark:text-amber-200 hover:bg-amber-100 dark:hover:bg-amber-900/60 transition-colors text-center cursor-pointer"
                                >
                                    {proceed_btn_text}
                                </button>
                            })}

                            {has_supported_host.then(|| view! {
                                <button
                                    type="button"
                                    data-testid="os-mismatch-switch-host-btn"
                                    on:click=move |_| {
                                        on_switch_to_host.run(req_switch.clone());
                                        on_close.run(());
                                    }
                                    class="w-full inline-flex items-center justify-center px-4 py-2.5 text-xs sm:text-[13px] font-semibold rounded-xl border border-transparent bg-blue-600 text-white hover:bg-blue-700 transition-colors text-center cursor-pointer"
                                >
                                    {host_btn_text}
                                </button>
                            })}
                        </div>
                    </div>
                </div>
            }
            .into_any()
        }}
    }
}
