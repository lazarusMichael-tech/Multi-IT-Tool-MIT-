use leptos::prelude::*;
use crate::bridge::{copy_to_clipboard, schedule_timeout, TimeoutHandle};
use crate::icons::UiIcon;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyVariant {
    Subtle,
    Solid,
}

#[component]
pub fn CopyButton(
    #[prop(into)] text: Signal<String>,
    #[prop(default = "คัดลอก")] label: &'static str,
    #[prop(default = "คัดลอกแล้ว")] copied_label: &'static str,
    #[prop(optional, into)] aria_label: Option<String>,
    #[prop(default = CopyVariant::Subtle)] variant: CopyVariant,
) -> impl IntoView {
    let copied = RwSignal::new(false);
    let reset_timer: StoredValue<Option<TimeoutHandle>, LocalStorage> = StoredValue::new_local(None);

    on_cleanup(move || {
        let _ = reset_timer.try_update_value(|slot| *slot = None);
    });

    let on_click = move |_| {
        copy_to_clipboard(&text.get_untracked());
        copied.set(true);
        let handle = schedule_timeout(1800, move || {
            let _ = copied.try_set(false);
        });
        let _ = reset_timer.try_update_value(|slot| *slot = handle);
    };

    let base = "inline-flex items-center justify-center gap-1.5 px-3 py-1.5 text-xs font-medium rounded-lg transition-colors duration-150 whitespace-nowrap shrink-0 cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-600";

    let btn_class = move || {
        let extra = match (variant, copied.get()) {
            (CopyVariant::Solid, true) => "bg-emerald-600 text-white",
            (CopyVariant::Solid, false) => {
                "bg-slate-900 text-white hover:bg-slate-800 dark:bg-slate-100 dark:text-slate-900 dark:hover:bg-white"
            }
            (CopyVariant::Subtle, true) => {
                "bg-emerald-50 text-emerald-700 border border-emerald-200 dark:bg-emerald-950/60 dark:text-emerald-300 dark:border-emerald-800"
            }
            (CopyVariant::Subtle, false) => {
                "bg-white text-slate-700 border border-slate-200 hover:bg-slate-50 hover:text-slate-900 dark:bg-slate-800 dark:text-slate-200 dark:border-slate-700 dark:hover:bg-slate-700"
            }
        };
        format!("{base} {extra}")
    };

    let aria = move || {
        aria_label
            .clone()
            .unwrap_or_else(|| format!("{label}: {}", text.get()))
    };

    view! {
        <button
            type="button"
            on:click=on_click
            aria-label=aria
            class=btn_class
        >
            {move || {
                if copied.get() {
                    view! { <UiIcon name="check" class="w-3.5 h-3.5" /> }.into_any()
                } else {
                    view! { <UiIcon name="copy" class="w-3.5 h-3.5" /> }.into_any()
                }
            }}
            <span>{move || if copied.get() { copied_label } else { label }}</span>
        </button>
    }
}
