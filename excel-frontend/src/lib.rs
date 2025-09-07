mod app;
mod components;
mod utils;

use leptos::*;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn run() {
    console_error_panic_hook::set_once();
    
    mount_to_body(|| {
        view! {
            <app::App/>
        }
    });
}