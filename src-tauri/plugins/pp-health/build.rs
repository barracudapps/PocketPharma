const COMMANDS: &[&str] = &[
    "status",
    "request_permissions",
    "read",
    "write_weight",
    "open_settings",
    "open_store",
];

fn main() {
    tauri_plugin::Builder::new(COMMANDS)
        .android_path("android")
        .ios_path("ios")
        .build();
}
