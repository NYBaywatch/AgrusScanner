mod commands;
mod scanner;

use commands::{
    check_admin_privileges, check_firewall_blocks_icmp, check_npcap_installed, get_local_subnet,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            check_npcap_installed,
            check_firewall_blocks_icmp,
            check_admin_privileges,
            get_local_subnet,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
