use leptos::prelude::*;
use crate::components::focus_trap::use_modal_focus_trap;
use crate::icons::UiIcon;

#[component]
pub fn ComplianceModal(
    is_open: Signal<bool>,
    on_close: Callback<()>,
) -> impl IntoView {
    let dialog_ref = NodeRef::<leptos::html::Div>::new();
    use_modal_focus_trap(is_open, dialog_ref);

    view! {
        <Show when=move || is_open.get()>
            <div
                node_ref=dialog_ref
                tabindex="-1"
                data-testid="compliance-modal"
                class="fixed inset-0 z-[70] flex items-center justify-center p-4 sm:p-6 bg-slate-950/60 backdrop-blur-[2px] focus:outline-none"
                role="dialog"
                aria-modal="true"
                aria-labelledby="compliance-modal-title"
            >
                <div class="w-full max-w-3xl max-h-[90vh] flex flex-col rounded-2xl bg-white dark:bg-[#111827] border border-slate-200 dark:border-slate-800 shadow-2xl overflow-hidden">
                    <div class="px-6 py-4 border-b border-slate-200 dark:border-slate-800 flex items-center justify-between gap-4 shrink-0">
                        <div class="flex items-center gap-3 min-w-0">
                            <div class="w-9 h-9 rounded-xl bg-emerald-50 dark:bg-emerald-950/60 text-emerald-700 dark:text-emerald-400 flex items-center justify-center shrink-0">
                                <UiIcon name="shield-check" class="w-5 h-5" />
                            </div>
                            <div class="min-w-0">
                                <h2
                                    id="compliance-modal-title"
                                    class="text-base sm:text-lg font-bold text-slate-900 dark:text-white truncate"
                                >
                                    "ความปลอดภัย ความเป็นส่วนตัว และข้อตกลงการใช้งาน"
                                </h2>
                                <p class="text-xs text-slate-500 dark:text-slate-400 mt-0.5">
                                    "Multi IT Tool (MIT) — มาตรฐานความปลอดภัย PDPA ลิขสิทธิ์ซอฟต์แวร์ และข้อปฏิบัติการใช้งาน"
                                </p>
                            </div>
                        </div>

                        <button
                            type="button"
                            on:click=move |_| on_close.run(())
                            aria-label="ปิดหน้าต่างความปลอดภัยและข้อตกลง"
                            class="p-2 text-slate-500 hover:text-slate-900 dark:text-slate-400 dark:hover:text-white rounded-lg hover:bg-slate-100 dark:hover:bg-slate-800 transition-colors cursor-pointer shrink-0"
                        >
                            <UiIcon name="x" class="w-5 h-5" />
                        </button>
                    </div>

                    <div class="flex-1 overflow-y-auto p-6 space-y-5">
                        <section class="p-5 rounded-xl bg-slate-50/80 dark:bg-slate-900/70 border border-slate-200 dark:border-slate-800 space-y-3">
                            <div class="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
                                <UiIcon name="lock" class="w-4 h-4 text-blue-600 dark:text-blue-400 shrink-0" />
                                <h3>"1. ระบบป้องกันความปลอดภัยในตัวแอป (Security Architecture)"</h3>
                            </div>
                            <ul class="space-y-2 text-xs sm:text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                                <li class="flex items-start gap-2.5">
                                    <UiIcon name="check-circle" class="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0 mt-0.5" />
                                    <span>
                                        <strong class="font-semibold text-slate-900 dark:text-slate-100">"แยกหน้าจอกับระบบปฏิบัติการเด็ดขาด: "</strong>
                                        "หน้าจอแอปทำงานในสภาพแวดล้อมปิด (Sandbox) ไม่สามารถเข้าถึงไฟล์ระบบโดยตรง และตรวจสอบแหล่งที่มาของทุกคำสั่งก่อนทำงาน"
                                    </span>
                                </li>
                                <li class="flex items-start gap-2.5">
                                    <UiIcon name="check-circle" class="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0 mt-0.5" />
                                    <span>
                                        <strong class="font-semibold text-slate-900 dark:text-slate-100">"ล็อกคำสั่งติดตั้งเฉพาะโปรแกรมทางการในคลัง: "</strong>
                                        "ระบบติดตั้งในแอป Desktop อนุญาตเฉพาะรายการคำสั่งมาตรฐานที่กำหนดไว้ล่วงหน้าและไม่รันผ่าน Shell อิสระ ป้องกันการแทรกคำสั่งอันตราย"
                                    </span>
                                </li>
                                <li class="flex items-start gap-2.5">
                                    <UiIcon name="check-circle" class="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0 mt-0.5" />
                                    <span>
                                        <strong class="font-semibold text-slate-900 dark:text-slate-100">"ปิดสิทธิ์ฮาร์ดแวร์และจำกัดลิงก์เฉพาะ HTTPS: "</strong>
                                        "ปฏิเสธคำขอใช้กล้อง ไมโครโฟน พิกัด และการแจ้งเตือนโดยอัตโนมัติ พร้อมเปิดลิงก์ดาวน์โหลดเฉพาะโปรโตคอลที่เข้ารหัส ("
                                        <code class="font-mono text-xs">"https://"</code>
                                        ") เท่านั้น"
                                    </span>
                                </li>
                            </ul>
                        </section>

                        <section class="p-5 rounded-xl bg-slate-50/80 dark:bg-slate-900/70 border border-slate-200 dark:border-slate-800 space-y-2.5">
                            <div class="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
                                <UiIcon name="shield-check" class="w-4 h-4 text-emerald-600 dark:text-emerald-400 shrink-0" />
                                <h3>"2. ความเป็นส่วนตัวและ PDPA (Offline-First)"</h3>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                                "Multi IT Tool ออกแบบให้ทำงานบนเครื่องของผู้ใช้เป็นหลัก "
                                <strong class="font-semibold text-slate-900 dark:text-slate-100">
                                    "ไม่มีการเก็บบัญชีผู้ใช้ ไม่มีการเก็บข้อมูลส่วนบุคคล และไม่ส่งข้อมูลการสแกนเครื่องออกไปเซิร์ฟเวอร์ภายนอก"
                                </strong>
                                " รายการโปรด คิวสคริปต์ และสถานะโปรแกรมที่ติดตั้งแล้วจะบันทึกไว้เฉพาะในเครื่องของคุณเท่านั้น และคุณสามารถกดล้างข้อมูลได้ตลอดเวลา"
                            </p>
                        </section>

                        <section class="p-5 rounded-xl bg-slate-50/80 dark:bg-slate-900/70 border border-slate-200 dark:border-slate-800 space-y-2.5">
                            <div class="flex items-center gap-2 text-sm font-semibold text-slate-900 dark:text-white">
                                <UiIcon name="file-text" class="w-4 h-4 text-slate-600 dark:text-slate-300 shrink-0" />
                                <h3>"3. ลิขสิทธิ์ซอฟต์แวร์และเครื่องหมายการค้า"</h3>
                            </div>
                            <p class="text-xs sm:text-sm text-slate-600 dark:text-slate-300 leading-relaxed">
                                "แอปนี้ไม่ได้ดัดแปลง รวมไฟล์ หรือแจกจ่ายตัวติดตั้งของบุคคลที่สามโดยตรง แต่ทำหน้าที่เป็นคู่มือและเชื่อมต่อไปยังเว็บไซต์ทางการหรือคลังแพ็กเกจมาตรฐาน ("
                                <code class="font-mono text-xs">"winget"</code>
                                " / "
                                <code class="font-mono text-xs">"Homebrew"</code>
                                ") ของผู้พัฒนาแต่ละราย ชื่อโปรแกรม โลโก้ และเครื่องหมายการค้าทั้งหมดเป็นกรรมสิทธิ์ของเจ้าของผลิตภัณฑ์นั้นๆ"
                            </p>
                        </section>

                        <section class="p-5 rounded-xl bg-amber-50/90 dark:bg-amber-950/35 border border-amber-200 dark:border-amber-900/70 space-y-2.5">
                            <div class="flex items-center gap-2 text-sm font-semibold text-amber-950 dark:text-amber-200">
                                <UiIcon name="alert-triangle" class="w-4 h-4 text-amber-700 dark:text-amber-400 shrink-0" />
                                <h3>"4. ข้อปฏิบัติการใช้งานเครื่องมือสาย Network & Cybersecurity"</h3>
                            </div>
                            <p class="text-xs sm:text-sm text-amber-950/90 dark:text-amber-200/90 leading-relaxed">
                                "เครื่องมือวิเคราะห์เครือข่ายและความปลอดภัย เช่น Wireshark, Nmap, Burp Suite และ Kali Linux มีไว้เพื่อการศึกษา การเรียนรู้ในห้องแล็บ และการทดสอบความปลอดภัยบนระบบของตนเองหรือระบบที่ได้รับอนุญาตเป็นลายลักษณ์อักษรเท่านั้น ผู้ใช้ต้องปฏิบัติตาม "
                                <strong class="font-semibold">
                                    "พ.ร.บ. ว่าด้วยการกระทำความผิดเกี่ยวกับคอมพิวเตอร์"
                                </strong>
                                " และกฎหมายที่เกี่ยวข้องอย่างเคร่งครัด"
                            </p>
                        </section>
                    </div>

                    <div class="px-6 py-4 border-t border-slate-200 dark:border-slate-800 bg-slate-50/70 dark:bg-slate-900/50 flex items-center justify-between gap-3 shrink-0">
                        <span class="text-xs text-slate-500 dark:text-slate-400">
                            {concat!("Multi IT Tool (MIT) v", env!("CARGO_PKG_VERSION"), " · สำหรับการศึกษาด้านเทคโนโลยีสารสนเทศ")}
                        </span>
                        <button
                            type="button"
                            on:click=move |_| on_close.run(())
                            class="px-4 py-2 text-xs font-semibold rounded-lg bg-slate-900 text-white hover:bg-slate-800 dark:bg-blue-600 dark:hover:bg-blue-500 transition-colors cursor-pointer"
                        >
                            "รับทราบและปิดหน้าต่าง"
                        </button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
