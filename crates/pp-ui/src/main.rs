//! PocketPharma UI entry point.

mod app;
mod bridge;
mod components;
#[cfg(debug_assertions)]
mod demo;
mod pages;
mod state;

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(app::App);
}
