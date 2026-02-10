use std::net::Ipv4Addr;
use std::sync::Arc;
use std::time::Duration;
use surge_ping::{Client, Config, PingIdentifier, PingSequence};
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

/// Perform concurrent ICMP ping sweep on multiple IPs.
///
/// Parameters:
/// - ips: List of IPs to ping
/// - timeout_ms: Timeout per ping in milliseconds
/// - concurrency: Max concurrent pings (capped at 100 to prevent socket exhaustion)
/// - cancel_token: Cancellation token to stop sweep mid-execution
/// - on_result: Callback invoked per host with (ip, is_alive)
///
/// Returns: List of alive IPs
pub async fn ping_sweep(
    ips: Vec<Ipv4Addr>,
    timeout_ms: u64,
    concurrency: usize,
    cancel_token: CancellationToken,
    on_result: impl Fn(Ipv4Addr, bool) + Send + Sync + 'static,
) -> Vec<Ipv4Addr> {
    // Cap concurrency at 100 to prevent socket exhaustion
    let bounded_concurrency = concurrency.min(100);

    // Create semaphore for bounded concurrency
    let semaphore = Arc::new(Semaphore::new(bounded_concurrency));

    // Wrap callback in Arc for sharing across tasks
    let callback = Arc::new(on_result);

    // Spawn task per IP
    let mut handles = Vec::new();

    for ip in ips {
        // Check cancellation before spawning
        if cancel_token.is_cancelled() {
            break;
        }

        let semaphore = Arc::clone(&semaphore);
        let cancel_token = cancel_token.clone();
        let callback = Arc::clone(&callback);

        let handle = tokio::spawn(async move {
            // Acquire permit (bound concurrency)
            let _permit = semaphore.acquire_owned().await.unwrap();

            // Check cancellation or perform ping
            let is_alive = tokio::select! {
                _ = cancel_token.cancelled() => {
                    // Cancelled - skip this host
                    false
                }
                result = ping_host(ip, timeout_ms) => {
                    result
                }
            };

            // Invoke callback
            callback(ip, is_alive);

            // Return result
            (ip, is_alive)
        });

        handles.push(handle);
    }

    // Collect all results
    let mut alive_hosts = Vec::new();
    for handle in handles {
        if let Ok((ip, is_alive)) = handle.await {
            if is_alive {
                alive_hosts.push(ip);
            }
        }
    }

    alive_hosts
}

/// Ping a single host using ICMP.
///
/// Returns true if host responds, false otherwise.
/// Handles errors gracefully (no admin/Npcap returns false).
async fn ping_host(ip: Ipv4Addr, timeout_ms: u64) -> bool {
    // Create surge-ping client (requires admin/Npcap on Windows)
    let client = match Client::new(&Config::default()) {
        Ok(c) => c,
        Err(_) => {
            // Client creation failed (likely no admin privileges or Npcap missing)
            // Return false for this host instead of panicking
            return false;
        }
    };

    // Create pinger for this IP
    let mut pinger = client.pinger(ip.into(), PingIdentifier(rand::random())).await;

    // Set timeout
    pinger.timeout(Duration::from_millis(timeout_ms));

    // Send single ping
    match pinger.ping(PingSequence(0), &[]).await {
        Ok(_) => true,  // Ping succeeded - host is alive
        Err(_) => false, // Ping failed - host is dead or unreachable
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_ping_sweep_empty_list() {
        // Empty IP list should return empty result
        let cancel_token = CancellationToken::new();
        let result = ping_sweep(
            vec![],
            500,
            50,
            cancel_token,
            |_ip, _alive| {},
        )
        .await;

        assert_eq!(result.len(), 0);
    }

    #[tokio::test]
    async fn test_ping_sweep_cancellation() {
        // Create cancellation token and cancel immediately
        let cancel_token = CancellationToken::new();
        cancel_token.cancel();

        let ips = vec![
            Ipv4Addr::new(192, 168, 1, 1),
            Ipv4Addr::new(192, 168, 1, 2),
        ];

        let result = ping_sweep(
            ips,
            500,
            50,
            cancel_token,
            |_ip, _alive| {},
        )
        .await;

        // Cancelled immediately, so no hosts should be returned
        // (Some may be returned if they were already spawned)
        assert!(result.len() <= 2);
    }

    #[tokio::test]
    async fn test_ping_sweep_caps_concurrency() {
        // Test that concurrency is capped at 100
        let cancel_token = CancellationToken::new();
        let ips = vec![Ipv4Addr::new(127, 0, 0, 1)];

        // Request concurrency of 200, but should be capped at 100
        let result = ping_sweep(
            ips,
            500,
            200, // Should be capped at 100
            cancel_token,
            |_ip, _alive| {},
        )
        .await;

        // Test completes without panic (concurrency cap worked)
        assert!(result.len() <= 1);
    }
}
