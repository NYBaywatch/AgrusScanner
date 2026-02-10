use std::sync::{Arc, Mutex};
use std::time::Instant;
use tauri::{ipc::Channel, State};
use tokio_util::sync::CancellationToken;

use crate::scanner::{
    dns::{batch_reverse_dns, reverse_dns_lookup},
    ip_range::parse_ip_range,
    ping::ping_sweep,
    ports::{get_port_list, parse_custom_ports},
    portscan::{scan_host_ports, scan_multiple_hosts},
    types::{PortPreset, PortResult, ScanProgress},
};

/// Managed state for scan operations
pub struct ScanState {
    pub cancel_token: Mutex<Option<CancellationToken>>,
    pub is_scanning: Mutex<bool>,
}

impl Default for ScanState {
    fn default() -> Self {
        Self {
            cancel_token: Mutex::new(None),
            is_scanning: Mutex::new(false),
        }
    }
}

/// Cancel the currently active scan
#[tauri::command]
pub fn cancel_scan(state: State<'_, ScanState>) -> Result<(), String> {
    let cancel_token = state.cancel_token.lock().unwrap();

    if let Some(token) = cancel_token.as_ref() {
        token.cancel();
        Ok(())
    } else {
        Err("No active scan to cancel".to_string())
    }
}

/// Start a ping sweep scan with progress streaming
#[tauri::command]
pub async fn start_ping_sweep(
    range: String,
    timeout_ms: u64,
    concurrency: usize,
    on_progress: Channel<ScanProgress>,
    state: State<'_, ScanState>,
) -> Result<(), String> {
    // Guard: check if scan is already running
    {
        let mut is_scanning = state.is_scanning.lock().unwrap();
        if *is_scanning {
            return Err("Scan already in progress".to_string());
        }
        *is_scanning = true;
    }

    // Ensure cleanup happens even on error or panic
    let cleanup = defer::defer(|| {
        let mut is_scanning = state.is_scanning.lock().unwrap();
        *is_scanning = false;

        let mut cancel_token = state.cancel_token.lock().unwrap();
        *cancel_token = None;
    });

    // Parse IP range
    let ips = parse_ip_range(&range).map_err(|e| format!("Failed to parse IP range: {}", e))?;
    let total_hosts = ips.len();

    // Create cancellation token and store in state
    let cancel_token = CancellationToken::new();
    {
        let mut state_token = state.cancel_token.lock().unwrap();
        *state_token = Some(cancel_token.clone());
    }

    // Send Started event
    on_progress
        .send(ScanProgress::Started { total_hosts })
        .map_err(|e| format!("Failed to send progress: {}", e))?;

    // Track progress with batching
    let scanned = Arc::new(Mutex::new(0usize));
    let last_update = Arc::new(Mutex::new(Instant::now()));
    let alive_hosts = Arc::new(Mutex::new(Vec::new()));

    let scanned_clone = Arc::clone(&scanned);
    let last_update_clone = Arc::clone(&last_update);
    let alive_hosts_clone = Arc::clone(&alive_hosts);
    let on_progress_clone = on_progress.clone();

    let start_time = Instant::now();

    // Perform ping sweep
    let alive_ips = ping_sweep(
        ips,
        timeout_ms,
        concurrency,
        cancel_token.clone(),
        move |ip, is_alive| {
            // Track scanned count
            let mut scanned_val = scanned_clone.lock().unwrap();
            *scanned_val += 1;
            let current_scanned = *scanned_val;
            drop(scanned_val);

            // If alive, track it
            if is_alive {
                let mut alive = alive_hosts_clone.lock().unwrap();
                alive.push(ip);
            }

            // Batch progress updates at 100ms intervals
            let mut last = last_update_clone.lock().unwrap();
            if last.elapsed().as_millis() >= 100 {
                *last = Instant::now();
                let percent = (current_scanned as f32 / total_hosts as f32) * 100.0;
                let _ = on_progress_clone.send(ScanProgress::Progress {
                    scanned: current_scanned,
                    total: total_hosts,
                    percent,
                });
            }
        },
    )
    .await;

    // Check if cancelled
    if cancel_token.is_cancelled() {
        let scanned_val = *scanned.lock().unwrap();
        on_progress
            .send(ScanProgress::Cancelled {
                scanned: scanned_val,
                total: total_hosts,
            })
            .map_err(|e| format!("Failed to send progress: {}", e))?;
        return Ok(());
    }

    // Perform batch reverse DNS on alive hosts
    let hostname_map = batch_reverse_dns(&alive_ips, concurrency.min(50)).await;

    // Send HostDiscovered for each alive host with hostname
    for ip in &alive_ips {
        let hostname = hostname_map.get(ip).cloned();
        on_progress
            .send(ScanProgress::HostDiscovered {
                ip: ip.to_string(),
                hostname,
            })
            .map_err(|e| format!("Failed to send progress: {}", e))?;
    }

    // Send Completed event
    let duration_ms = start_time.elapsed().as_millis() as u64;
    on_progress
        .send(ScanProgress::Completed {
            total_hosts,
            hosts_alive: alive_ips.len(),
            duration_ms,
        })
        .map_err(|e| format!("Failed to send progress: {}", e))?;

    // Cleanup handled by defer guard
    drop(cleanup);
    Ok(())
}

/// Start a port scan with progress streaming
#[tauri::command]
pub async fn start_port_scan(
    range: String,
    port_preset: String,
    custom_ports: Option<String>,
    timeout_ms: u64,
    concurrency: usize,
    on_progress: Channel<ScanProgress>,
    state: State<'_, ScanState>,
) -> Result<(), String> {
    // Guard: check if scan is already running
    {
        let mut is_scanning = state.is_scanning.lock().unwrap();
        if *is_scanning {
            return Err("Scan already in progress".to_string());
        }
        *is_scanning = true;
    }

    // Ensure cleanup happens even on error or panic
    let cleanup = defer::defer(|| {
        let mut is_scanning = state.is_scanning.lock().unwrap();
        *is_scanning = false;

        let mut cancel_token = state.cancel_token.lock().unwrap();
        *cancel_token = None;
    });

    // Parse IP range
    let hosts = parse_ip_range(&range).map_err(|e| format!("Failed to parse IP range: {}", e))?;
    let total_hosts = hosts.len();

    // Parse port preset
    let preset = match port_preset.to_lowercase().as_str() {
        "simple" => PortPreset::Simple,
        "full" => PortPreset::Full,
        "aiports" | "ai_ports" => PortPreset::AiPorts,
        "custom" => PortPreset::Custom,
        _ => return Err(format!("Invalid port preset: {}", port_preset)),
    };

    // Parse custom ports if custom preset
    let custom_ports_vec = if matches!(preset, PortPreset::Custom) {
        if let Some(ports_str) = custom_ports {
            Some(parse_custom_ports(&ports_str)
                .map_err(|e| format!("Failed to parse custom ports: {}", e))?)
        } else {
            return Err("Custom port preset requires custom_ports parameter".to_string());
        }
    } else {
        None
    };

    // Get port list
    let ports = get_port_list(&preset, custom_ports_vec.as_deref());
    if ports.is_empty() {
        return Err("Port list is empty".to_string());
    }

    // Create cancellation token and store in state
    let cancel_token = CancellationToken::new();
    {
        let mut state_token = state.cancel_token.lock().unwrap();
        *state_token = Some(cancel_token.clone());
    }

    // Send Started event
    on_progress
        .send(ScanProgress::Started { total_hosts })
        .map_err(|e| format!("Failed to send progress: {}", e))?;

    // Track progress with batching
    let scanned = Arc::new(Mutex::new(0usize));
    let last_update = Arc::new(Mutex::new(Instant::now()));

    let scanned_clone = Arc::clone(&scanned);
    let last_update_clone = Arc::clone(&last_update);
    let on_progress_clone = on_progress.clone();

    let start_time = Instant::now();

    // Perform port scan
    let _results = scan_multiple_hosts(
        hosts.clone(),
        ports,
        timeout_ms,
        concurrency,
        cancel_token.clone(),
        move |ip, open_ports| {
            // Track scanned count
            let mut scanned_val = scanned_clone.lock().unwrap();
            *scanned_val += 1;
            let current_scanned = *scanned_val;
            drop(scanned_val);

            // Batch progress updates at 100ms intervals
            let mut last = last_update_clone.lock().unwrap();
            if last.elapsed().as_millis() >= 100 {
                *last = Instant::now();
                let percent = (current_scanned as f32 / total_hosts as f32) * 100.0;
                let _ = on_progress_clone.send(ScanProgress::Progress {
                    scanned: current_scanned,
                    total: total_hosts,
                    percent,
                });
            }

            // Send HostScanned event for this host (spawn task to avoid blocking)
            let ip_str = ip.to_string();
            let open_ports_clone = open_ports.clone();
            let on_progress_clone2 = on_progress_clone.clone();

            tokio::spawn(async move {
                // Resolve hostname
                let hostname = reverse_dns_lookup(ip).await;

                // Send HostScanned event
                let _ = on_progress_clone2.send(ScanProgress::HostScanned {
                    ip: ip_str,
                    hostname,
                    open_ports: open_ports_clone,
                });
            });
        },
    )
    .await;

    // Check if cancelled
    if cancel_token.is_cancelled() {
        let scanned_val = *scanned.lock().unwrap();
        on_progress
            .send(ScanProgress::Cancelled {
                scanned: scanned_val,
                total: total_hosts,
            })
            .map_err(|e| format!("Failed to send progress: {}", e))?;
        return Ok(());
    }

    // Send Completed event
    let duration_ms = start_time.elapsed().as_millis() as u64;
    let scanned_val = *scanned.lock().unwrap();
    on_progress
        .send(ScanProgress::Completed {
            total_hosts,
            hosts_alive: scanned_val,
            duration_ms,
        })
        .map_err(|e| format!("Failed to send progress: {}", e))?;

    // Cleanup handled by defer guard
    drop(cleanup);
    Ok(())
}

// Simple defer implementation for cleanup
mod defer {
    pub struct Defer<F: FnOnce()>(Option<F>);

    impl<F: FnOnce()> Drop for Defer<F> {
        fn drop(&mut self) {
            if let Some(f) = self.0.take() {
                f();
            }
        }
    }

    pub fn defer<F: FnOnce()>(f: F) -> Defer<F> {
        Defer(Some(f))
    }
}
