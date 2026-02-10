use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpStream;
use tokio::sync::Semaphore;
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
