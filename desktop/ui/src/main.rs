mod app;
mod celebration;
mod charts;
mod dev_console;
mod i18n;
mod icons;
mod smooth_scroll;
mod snow;
mod tauri;

use wasm_bindgen::JsCast;

fn main() {
    console_error_panic_hook::set_once();

    let document = web_sys::window()
        .expect("window unavailable")
        .document()
        .expect("document unavailable");

    if let Some(root) = document.get_element_by_id("root")
        && let Ok(html_root) = root.dyn_into::<web_sys::HtmlElement>()
    {
        leptos::mount::mount_to(html_root, app::App).forget();
    } else {
        leptos::mount::mount_to_body(app::App);
    }
}
