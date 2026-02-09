use std::path::Path;
use std::process::Command;

/// Check if Npcap is installed by looking for its installer executable.
#[tauri::command]
pub fn check_npcap_installed() -> bool {
    Path::new(r"C:\Program Files\Npcap\NPFInstall.exe").exists()
}

/// Check if Windows Firewall blocks ICMP Echo Requests.
/// Returns true if ICMP is blocked, false if allowed.
#[tauri::command]
pub async fn check_firewall_blocks_icmp() -> Result<bool, String> {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-NetFirewallRule -DisplayName 'File and Printer Sharing (Echo Request - ICMPv4-In)' | Select-Object -ExpandProperty Enabled",
        ])
        .output()
        .map_err(|e| format!("PowerShell execution failed: {}", e))?;

    let stdout = String::from_utf8_lossy(&output.stdout);

    // If any line says "True", the rule is enabled and ICMP is allowed
    let allows_icmp = stdout
        .lines()
        .any(|line| line.trim().eq_ignore_ascii_case("True"));

    Ok(!allows_icmp)
}

/// Check if the current process is running with admin (elevated) privileges.
#[tauri::command]
pub fn check_admin_privileges() -> bool {
    is_elevated::is_elevated()
}

/// Detect the local network subnet by examining network adapters.
/// Returns the subnet in "X.X.X.0/24" format.
#[tauri::command]
pub async fn get_local_subnet() -> Result<String, String> {
    let adapters =
        ipconfig::get_adapters().map_err(|e| format!("Failed to get network adapters: {}", e))?;

    for adapter in adapters {
        // Skip adapters that are not up or have no IP addresses
        let ips = adapter.ip_addresses();
        if ips.is_empty() {
            continue;
        }

        // Find the first IPv4 address
        for ip in ips {
            if let std::net::IpAddr::V4(ipv4) = ip {
                let octets = ipv4.octets();
                // Skip loopback and link-local addresses
                if octets[0] == 127 || (octets[0] == 169 && octets[1] == 254) {
                    continue;
                }
                return Ok(format!("{}.{}.{}.0/24", octets[0], octets[1], octets[2]));
            }
        }
    }

    Err("No suitable network adapter found".to_string())
}
