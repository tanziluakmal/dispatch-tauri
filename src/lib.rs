mod commands;

use commands::fs_ops::save_text_file;
use commands::http::make_http_request;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![make_http_request, save_text_file])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
