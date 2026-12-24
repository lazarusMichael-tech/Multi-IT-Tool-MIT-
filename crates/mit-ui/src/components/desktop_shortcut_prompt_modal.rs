use leptos::prelude::*;
use crate::components::focus_trap::use_modal_focus_trap;
use crate::icons::{MitBrandMark, UiIcon};

#[component]
pub fn DesktopShortcutPromptModal(
    is_open: Signal<bool>,
    on_confirm: Callback<()>,
    on_dismiss: Callback<()>,
) -> impl IntoView {
    let dialog_ref = NodeRef::<leptos::html::Div>::new();
    use_modal_focus_trap(is_open, dialog_ref);

    view! {
        <Show when=move || is_open.get()>
            <div
                node_ref=dialog_ref
                tabindex="-1"
                data-testid="desktop-shortcut-prompt-modal"
                class="fixed inset-0 z-[72] flex items-center justify-center p-4 sm:p-6 bg-slate-950/60 backdrop-blur-[2px] focus:outline-none"
                role="dialog"
                aria-modal="true"
                aria-labelledby="desktop-shortcut-prompt-title"
            >
                <div class="w-full max-w-md rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
                    <div class="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-start justify-between gap-3">
                        <div class="flex items-center gap-3 min-w-0">
                            <MitBrandMark class="w-10 h-10 shrink-0" />
                            <div class="min-w-0">
                                <h2
                                    id="desktop-shortcut-prompt-title"
                                    class="text-base font-bold text-slate-900 dark:text-white"
                                >
                                    "สร้างทางลัดบนหน้า Desktop ไหม?"
                                </h2>
                                <p class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                                    "เปิด Multi IT Tool ได้สะดวกรวดเร็วขึ้น"
                                </p>
                            </div>
                        </div>

                        <button
                            type="button"
                            on:click=move |_| on_dismiss.run(())
                            aria-label="ปิดหน้าต่าง"
                            class="p-1.5 -mr-1 -mt-1 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
                        >
                            <UiIcon name="x" class="w-4 h-4" />
                        </button>
                    </div>

                    <div class="p-6 space-y-2.5 text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                        <p>
                            "แอปจาก Microsoft Store จะติดตั้งลงใน Start Menu โดยไม่สร้างไอคอนบนหน้า Desktop ให้อัตโนมัติ"
                        </p>
                        <p class="text-xs text-slate-500 dark:text-slate-400">
                            "หากคุณเลือก “ไม่ต้องถามอีก” คุณยังสามารถกดสร้างทางลัดภายหลังได้ทุกเมื่อจากปุ่มในแถบเมนูด้านซ้าย"
                        </p>
                    </div>

                    <div class="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex items-center justify-end gap-2.5">
                        <button
                            type="button"
                            data-testid="desktop-shortcut-dismiss-btn"
                            on:click=move |_| on_dismiss.run(())
                            class="px-4 py-2 text-xs font-semibold rounded-lg border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-700 transition-colors cursor-pointer"
                        >
                            "ไม่ต้องถามอีก"
                        </button>
                        <button
                            type="button"
                            data-testid="desktop-shortcut-confirm-btn"
                            on:click=move |_| on_confirm.run(())
                            class="inline-flex items-center gap-1.5 px-4 py-2 text-xs font-semibold rounded-lg bg-slate-900 text-white hover:bg-slate-800 dark:bg-blue-600 dark:hover:bg-blue-500 transition-colors cursor-pointer"
                        >
                            <UiIcon name="monitor" class="w-3.5 h-3.5 shrink-0" />
                            <span>"สร้างทางลัด"</span>
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
