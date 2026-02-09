pub mod platform;

pub use platform::check_admin_privileges;
pub use platform::check_firewall_blocks_icmp;
pub use platform::check_npcap_installed;
pub use platform::get_local_subnet;
