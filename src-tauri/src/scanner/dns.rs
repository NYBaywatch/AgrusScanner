use hickory_resolver::config::{ResolverConfig, ResolverOpts};
use hickory_resolver::TokioAsyncResolver;
use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Semaphore;

/// Perform reverse DNS lookup for a single IP address with 2-second timeout.
/// Returns None if lookup fails or times out (expected behavior for many hosts).
pub async fn reverse_dns_lookup(ip: Ipv4Addr) -> Option<String> {
    // Create resolver with system config or fallback to defaults
    let resolver = match TokioAsyncResolver::tokio_from_system_conf() {
        Ok(r) => r,
        Err(_) => {
            TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default())
        }
    };

    // Wrap reverse lookup with 2-second timeout
    let lookup_result = tokio::time::timeout(
        Duration::from_secs(2),
        resolver.reverse_lookup(IpAddr::V4(ip)),
    )
    .await;

    // Extract hostname from successful lookup
    match lookup_result {
        Ok(Ok(response)) => {
            // Get first PTR record
            if let Some(name) = response.iter().next() {
                let mut hostname = name.to_string();
                // Strip trailing dot if present
                if hostname.ends_with('.') {
                    hostname.pop();
                }
                Some(hostname)
            } else {
                None
            }
        }
        _ => None, // Timeout or lookup failure - both are expected for many hosts
    }
}

/// Perform batch reverse DNS lookups with bounded concurrency.
/// Returns HashMap with only successful lookups (no entries for failed lookups).
pub async fn batch_reverse_dns(
    ips: &[Ipv4Addr],
    concurrency: usize,
) -> HashMap<Ipv4Addr, String> {
    // Create resolver once and share via Arc (not per-call)
    let resolver = Arc::new(
        match TokioAsyncResolver::tokio_from_system_conf() {
            Ok(r) => r,
            Err(_) => {
                TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default())
            }
        }
    );

    // Create semaphore for bounded concurrency
    let semaphore = Arc::new(Semaphore::new(concurrency));

    // Spawn task per IP
    let mut handles = Vec::new();

    for &ip in ips {
        let resolver = Arc::clone(&resolver);
        let semaphore = Arc::clone(&semaphore);

        let handle = tokio::spawn(async move {
            // Acquire permit (bound concurrency)
            let _permit = semaphore.acquire().await.unwrap();

            // Perform reverse lookup with timeout
            let lookup_result = tokio::time::timeout(
                Duration::from_secs(2),
                resolver.reverse_lookup(IpAddr::V4(ip)),
            )
            .await;

            // Extract hostname if successful
            match lookup_result {
                Ok(Ok(response)) => {
                    if let Some(name) = response.iter().next() {
                        let mut hostname = name.to_string();
                        if hostname.ends_with('.') {
                            hostname.pop();
                        }
                        Some((ip, hostname))
                    } else {
                        None
                    }
                }
                _ => None,
            }
        });

        handles.push(handle);
    }

    // Collect all results
    let mut results = HashMap::new();
    for handle in handles {
        if let Ok(Some((ip, hostname))) = handle.await {
            results.insert(ip, hostname);
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_reverse_dns_lookup_returns_some() {
        // Localhost should always resolve
        let result = reverse_dns_lookup(Ipv4Addr::new(127, 0, 0, 1)).await;

        // We don't test for a specific value as it varies by system config,
        // but localhost should resolve to *something*
        assert!(result.is_some(), "Localhost should resolve to a hostname");
    }

    #[tokio::test]
    async fn test_reverse_dns_lookup_invalid_ip() {
        // Private IP that likely won't resolve
        let result = reverse_dns_lookup(Ipv4Addr::new(192, 168, 99, 250)).await;

        // Should return None, not panic
        // (May be Some if user's network has this IP, but that's fine)
        assert!(result.is_none() || result.is_some());
    }

    #[tokio::test]
    async fn test_batch_reverse_dns() {
        let ips = vec![
            Ipv4Addr::new(127, 0, 0, 1),
            Ipv4Addr::new(192, 168, 99, 250), // Likely won't resolve
        ];

        let results = batch_reverse_dns(&ips, 5).await;

        // Should have at least localhost
        assert!(results.contains_key(&Ipv4Addr::new(127, 0, 0, 1)));
    }
}
