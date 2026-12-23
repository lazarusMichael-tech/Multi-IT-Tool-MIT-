mod app;
mod bridge;
mod components;
mod icons;
mod simple_icons_data;

use leptos::prelude::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(start)]
pub fn main_js() {
    bridge::init_external_link_interceptor();
    let doc = window().document().expect("document should exist");
    if let Some(root) = doc.get_element_by_id("root") {
        let html_root: web_sys::HtmlElement = root.unchecked_into();
        mount_to(html_root, app::App).forget();
    } else {
        mount_to_body(app::App);
    }
}
