use std::cmp::min;
use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::Semaphore;
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use super::services::get_service_name;
use super::types::{HostResult, PortResult};

/// Scan a single port on a host using TCP connect
///
/// Returns Some(PortResult) if the port is open, None otherwise.
/// Does not log individual failures to avoid noise during full scans.
pub async fn scan_single_port(
    ip: Ipv4Addr,
    port: u16,
    timeout_ms: u64,
) -> Option<PortResult> {
    let addr = SocketAddr::from((ip, port));
    let timeout_duration = Duration::from_millis(timeout_ms);

    match timeout(timeout_duration, TcpStream::connect(&addr)).await {
        Ok(Ok(_stream)) => {
            // Connection succeeded - port is open
            Some(PortResult {
                port,
                service: get_service_name(port).to_string(),
            })
        }
        Ok(Err(_)) | Err(_) => {
            // Connection refused or timeout - port is closed or filtered
            None
        }
    }
}

/// Scan multiple ports on a single host with bounded concurrency
///
/// Parameters:
/// - ip: The host to scan
/// - ports: List of ports to check
/// - timeout_ms: Timeout per port in milliseconds
/// - concurrency: Maximum concurrent connections
/// - cancel_token: Token to stop scanning gracefully
/// - on_port_found: Optional callback invoked when an open port is discovered
///
/// Returns sorted list of open ports with service names
pub async fn scan_host_ports(
    ip: Ipv4Addr,
    ports: Vec<u16>,
    timeout_ms: u64,
    concurrency: usize,
    cancel_token: CancellationToken,
    on_port_found: Option<Arc<dyn Fn(Ipv4Addr, PortResult) + Send + Sync>>,
) -> Vec<PortResult> {
    // Cap concurrency at 100 for safety (per research)
    let max_permits = min(concurrency, 100);
    let semaphore = Arc::new(Semaphore::new(max_permits));

    let mut handles: Vec<JoinHandle<Option<PortResult>>> = Vec::new();

    for port in ports {
        // Check cancellation before spawning each task
        if cancel_token.is_cancelled() {
            break;
        }

        let sem = semaphore.clone();
        let token = cancel_token.clone();
        let callback = on_port_found.clone();

        let handle = tokio::spawn(async move {
            // Acquire permit (will be dropped when task completes)
            let _permit = sem.acquire_owned().await.ok()?;

            // Use select to respect cancellation during scan
            let result = tokio::select! {
                _ = token.cancelled() => None,
                result = scan_single_port(ip, port, timeout_ms) => result,
            };

            // If port is open and callback exists, invoke it
            if let Some(ref port_result) = result {
                if let Some(ref cb) = callback {
                    cb(ip, port_result.clone());
                }
            }

            result
        });

        handles.push(handle);
    }

    // Collect results from all tasks
    let mut open_ports = Vec::new();
    for handle in handles {
        if let Ok(Some(port_result)) = handle.await {
            open_ports.push(port_result);
        }
    }

    // Sort by port number before returning
    open_ports.sort_by_key(|p| p.port);
    open_ports
}

/// Scan multiple hosts with intelligent concurrency distribution
///
/// For full scans (65535 ports), hosts are scanned sequentially with per-host concurrency.
/// For smaller port lists, multiple hosts can scan in parallel.
///
/// Parameters:
/// - hosts: List of hosts to scan
/// - ports: List of ports to check on each host
/// - timeout_ms: Timeout per port in milliseconds
/// - concurrency: Total concurrent connections (capped at 100)
/// - cancel_token: Token to stop scanning gracefully
/// - on_host_complete: Callback invoked when each host completes
///
/// Returns list of HostResults with open ports and service names
pub async fn scan_multiple_hosts(
    hosts: Vec<Ipv4Addr>,
    ports: Vec<u16>,
    timeout_ms: u64,
    concurrency: usize,
    cancel_token: CancellationToken,
    on_host_complete: impl Fn(Ipv4Addr, Vec<PortResult>) + Send + Sync + 'static,
) -> Vec<HostResult> {
    let mut results = Vec::new();
    let port_count = ports.len();

    // For full scans or large port lists, scan hosts sequentially
    // to avoid total socket explosion
    let is_full_scan = port_count > 1000;

    if is_full_scan {
        // Sequential host scanning with per-host concurrency
        for host in hosts {
            if cancel_token.is_cancelled() {
                break;
            }

            let open_ports = scan_host_ports(
                host,
                ports.clone(),
                timeout_ms,
                concurrency,
                cancel_token.clone(),
                None, // No per-port callback for batch operations
            )
            .await;

            on_host_complete(host, open_ports.clone());

            results.push(HostResult {
                ip: host.to_string(),
                hostname: None, // DNS resolution done separately
                is_alive: !open_ports.is_empty(),
                open_ports,
            });
        }
    } else {
        // For smaller port lists, scan multiple hosts in parallel
        // Distribute concurrency across hosts
        let hosts_at_once = if port_count > 0 {
            min(concurrency / port_count, hosts.len()).max(1)
        } else {
            1
        };

        let semaphore = Arc::new(Semaphore::new(hosts_at_once));
        let callback = Arc::new(on_host_complete);
        let mut handles = Vec::new();

        for host in hosts {
            if cancel_token.is_cancelled() {
                break;
            }

            let sem = semaphore.clone();
            let token = cancel_token.clone();
            let ports_clone = ports.clone();
            let cb = callback.clone();

            let handle = tokio::spawn(async move {
                let _permit = sem.acquire_owned().await.ok()?;

                if token.is_cancelled() {
                    return None;
                }

                let open_ports = scan_host_ports(
                    host,
                    ports_clone,
                    timeout_ms,
                    concurrency,
                    token,
                    None,
                )
                .await;

                cb(host, open_ports.clone());

                Some(HostResult {
                    ip: host.to_string(),
                    hostname: None,
                    is_alive: !open_ports.is_empty(),
                    open_ports,
                })
            });

            handles.push(handle);
        }

        // Collect all results
        for handle in handles {
            if let Ok(Some(host_result)) = handle.await {
                results.push(host_result);
            }
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[tokio::test]
    async fn test_scan_host_ports_empty_list() {
        let ip = Ipv4Addr::new(127, 0, 0, 1);
        let ports = vec![];
        let cancel_token = CancellationToken::new();

        let results = scan_host_ports(ip, ports, 500, 50, cancel_token, None).await;

        assert_eq!(results.len(), 0, "Empty port list should return empty results");
    }

    #[tokio::test]
    async fn test_scan_host_ports_cancelled_immediately() {
        let ip = Ipv4Addr::new(127, 0, 0, 1);
        let ports = vec![80, 443, 8080];
        let cancel_token = CancellationToken::new();

        // Cancel before scanning
        cancel_token.cancel();

        let results = scan_host_ports(ip, ports, 500, 50, cancel_token, None).await;

        assert_eq!(
            results.len(),
            0,
            "Cancelled token should return empty results immediately"
        );
    }

    #[tokio::test]
    async fn test_scan_single_port_closed() {
        let ip = Ipv4Addr::new(127, 0, 0, 1);
        let port = 19999; // Unlikely to be open
        let timeout_ms = 100;

        let result = scan_single_port(ip, port, timeout_ms).await;

        assert!(
            result.is_none(),
            "Closed port should return None"
        );
    }

    #[tokio::test]
    async fn test_scan_host_ports_results_sorted() {
        let ip = Ipv4Addr::new(127, 0, 0, 1);
        // Use ports in random order
        let ports = vec![8080, 80, 443, 22];
        let cancel_token = CancellationToken::new();

        let results = scan_host_ports(ip, ports, 100, 10, cancel_token, None).await;

        // Verify results are sorted by port number
        for i in 1..results.len() {
            assert!(
                results[i - 1].port < results[i].port,
                "Results should be sorted by port number"
            );
        }
    }
}
