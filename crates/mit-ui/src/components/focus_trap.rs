use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

use crate::bridge::{doc, schedule_timeout, TimeoutHandle};

const FOCUSABLE_SELECTOR: &str = concat!(
    "a[href],",
    "button:not([disabled]),",
    "textarea:not([disabled]),",
    "input:not([disabled]):not([type=\"hidden\"]),",
    "select:not([disabled]),",
    "[tabindex]:not([tabindex=\"-1\"])"
);

fn is_element_visible(el: &HtmlElement) -> bool {
    if el.hidden() {
        return false;
    }
    if el.get_attribute("aria-hidden").as_deref() == Some("true") {
        return false;
    }
    // Elements with `display: none` or inside hidden parents have `offset_parent() == None`
    // (except position:fixed elements themselves).
    el.offset_parent().is_some() || el.offset_width() > 0 || el.offset_height() > 0
}

fn collect_focusable_elements(container: &web_sys::Element) -> Vec<HtmlElement> {
    let Ok(list) = container.query_selector_all(FOCUSABLE_SELECTOR) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for i in 0..list.length() {
        if let Some(node) = list.item(i) {
            if let Ok(he) = node.dyn_into::<HtmlElement>() {
                if he.tab_index() >= 0 && is_element_visible(&he) {
                    out.push(he);
                }
            }
        }
    }
    out
}

fn is_topmost_modal(dialog_el: &web_sys::Element) -> bool {
    let Ok(dialogs) = doc().query_selector_all("[role=\"dialog\"][aria-modal=\"true\"]") else {
        return true;
    };
    let len = dialogs.length();
    if len == 0 {
        return false;
    }
    dialogs
        .item(len - 1)
        .map(|last| last.is_same_node(Some(dialog_el.as_ref())))
        .unwrap_or(true)
}

/// Traps keyboard focus (`Tab` / `Shift+Tab`) inside a modal dialog while `is_open` is true,
/// moves initial focus into the dialog on open, and restores focus to the previously focused
/// element when closed. Cleans up all listeners and timers without leaking closures.
type KeydownCb = Closure<dyn Fn(web_sys::KeyboardEvent)>;

pub fn use_modal_focus_trap(is_open: Signal<bool>, dialog_ref: NodeRef<leptos::html::Div>) {
    let previous_focus: StoredValue<Option<HtmlElement>, LocalStorage> =
        StoredValue::new_local(None);
    let keydown_listener: StoredValue<Option<KeydownCb>, LocalStorage> =
        StoredValue::new_local(None);
    let initial_focus_timer: StoredValue<Option<TimeoutHandle>, LocalStorage> =
        StoredValue::new_local(None);

    let detach_listener = move || {
        let _ = initial_focus_timer.try_update_value(|slot| *slot = None);
        let _ = keydown_listener.try_update_value(|slot| {
            if let Some(cb) = slot.take() {
                let _ = doc().remove_event_listener_with_callback(
                    "keydown",
                    cb.as_ref().unchecked_ref(),
                );
            }
        });
    };

    Effect::new(move |_| {
        let open = is_open.get();
        if open {
            // Capture the element that triggered the modal only once per open cycle.
            let _ = previous_focus.try_update_value(|slot| {
                if slot.is_none() {
                    *slot = doc()
                        .active_element()
                        .and_then(|el| el.dyn_into::<HtmlElement>().ok());
                }
            });

            // Schedule initial focus after Leptos commits the dialog DOM.
            let timer = schedule_timeout(0, move || {
                let Some(dialog) = dialog_ref.get_untracked() else {
                    return;
                };
                let el: &web_sys::Element = dialog.as_ref();
                if !is_topmost_modal(el) {
                    return;
                }
                if let Ok(Some(auto_el)) = el.query_selector("[data-autofocus]") {
                    if let Ok(he) = auto_el.dyn_into::<HtmlElement>() {
                        if is_element_visible(&he) {
                            let _ = he.focus();
                            return;
                        }
                    }
                }
                let focusables = collect_focusable_elements(el);
                if let Some(first) = focusables.first() {
                    let _ = first.focus();
                } else {
                    let he: &HtmlElement = dialog.as_ref();
                    let _ = he.focus();
                }
            });
            let _ = initial_focus_timer.try_update_value(|slot| *slot = timer);

            // Attach Tab/Shift+Tab trapping listener once while open.
            let already_attached = keydown_listener
                .try_with_value(|slot| slot.is_some())
                .unwrap_or(false);
            if !already_attached {
                let cb = Closure::<dyn Fn(web_sys::KeyboardEvent)>::new(
                    move |ev: web_sys::KeyboardEvent| {
                        if ev.key() != "Tab" {
                            return;
                        }
                        let Some(dialog) = dialog_ref.get_untracked() else {
                            return;
                        };
                        let dialog_el: &web_sys::Element = dialog.as_ref();
                        if !is_topmost_modal(dialog_el) {
                            return;
                        }
                        let focusables = collect_focusable_elements(dialog_el);
                        if focusables.is_empty() {
                            ev.prevent_default();
                            let he: &HtmlElement = dialog.as_ref();
                            let _ = he.focus();
                            return;
                        }
                        let first = &focusables[0];
                        let last = &focusables[focusables.len() - 1];
                        let active = doc().active_element();
                        let active_inside = active
                            .as_ref()
                            .map(|a| dialog_el.contains(Some(a.as_ref())))
                            .unwrap_or(false);

                        if ev.shift_key() {
                            let on_first = active
                                .as_ref()
                                .map(|a| a.is_same_node(Some(first.as_ref())))
                                .unwrap_or(false);
                            if !active_inside || on_first {
                                ev.prevent_default();
                                let _ = last.focus();
                            }
                        } else {
                            let on_last = active
                                .as_ref()
                                .map(|a| a.is_same_node(Some(last.as_ref())))
                                .unwrap_or(false);
                            if !active_inside || on_last {
                                ev.prevent_default();
                                let _ = first.focus();
                            }
                        }
                    },
                );
                let _ = doc().add_event_listener_with_callback(
                    "keydown",
                    cb.as_ref().unchecked_ref(),
                );
                let _ = keydown_listener.try_update_value(|slot| *slot = Some(cb));
            }
        } else {
            detach_listener();
            let prev = previous_focus
                .try_update_value(|slot| slot.take())
                .flatten();
            if let Some(el) = prev {
                if el.is_connected() {
                    let _ = el.focus();
                }
            }
        }
    });

    on_cleanup(move || {
        detach_listener();
    });
}
