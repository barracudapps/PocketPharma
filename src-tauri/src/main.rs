// Desktop entry point (mobile uses the `mobile_entry_point` in lib.rs).
// Prevents an additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    pocketpharma_lib::run()
}
