//! Isomorphic Leptos SSR/WASM UI for Hytam Tech.

pub mod app;
pub mod boot;
pub mod pages;
pub mod palette;
pub mod tmux_ui;

pub use app::{App, shell};

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    console_error_panic_hook::set_once();
    leptos::mount::hydrate_body(App);
}
