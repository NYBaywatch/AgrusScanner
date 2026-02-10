use cidr::Ipv4Cidr;
use std::net::Ipv4Addr;
use std::str::FromStr;

pub fn parse_ip_range(input: &str) -> Result<Vec<Ipv4Addr>, String> {
    let input = input.trim();

    // Try CIDR format (contains '/')
    if input.contains('/') {
        return parse_cidr(input);
    }

    // Try start-end range format (contains '-')
    if input.contains('-') {
        return parse_range(input);
    }

    // Try single IP
    match Ipv4Addr::from_str(input) {
        Ok(ip) => Ok(vec![ip]),
        Err(_) => Err(format!("Invalid IP address or range format: {}", input)),
    }
}

fn parse_cidr(input: &str) -> Result<Vec<Ipv4Addr>, String> {
    let cidr = Ipv4Cidr::from_str(input)
        .map_err(|e| format!("Invalid CIDR format '{}': {}", input, e))?;

    let prefix_len = cidr.network_length();

    // Collect all IPs
    let mut ips: Vec<Ipv4Addr> = cidr.iter().map(|inet| inet.address()).collect();

    // For /24 and larger subnets, skip network and broadcast addresses
    // /32 = single IP (1 address)
    // /31 = point-to-point (2 addresses, both usable)
    // /30 = 4 addresses (skip first and last)
    // /24 = 256 addresses (skip first and last)
    if prefix_len <= 30 && ips.len() > 2 {
        ips.remove(0); // Remove network address
        ips.pop(); // Remove broadcast address
    }

    Ok(ips)
}

fn parse_range(input: &str) -> Result<Vec<Ipv4Addr>, String> {
    let parts: Vec<&str> = input.split('-').collect();
    if parts.len() != 2 {
        return Err(format!("Invalid range format '{}'. Expected 'IP-IP' or 'IP-octet'", input));
    }

    let start_ip = Ipv4Addr::from_str(parts[0].trim())
        .map_err(|e| format!("Invalid start IP '{}': {}", parts[0].trim(), e))?;

    // Check if end part is just a number (short form) or full IP
    let end_ip = if parts[1].trim().contains('.') {
        // Full IP format
        Ipv4Addr::from_str(parts[1].trim())
            .map_err(|e| format!("Invalid end IP '{}': {}", parts[1].trim(), e))?
    } else {
        // Short form - just the last octet
        let last_octet: u8 = parts[1].trim().parse()
            .map_err(|e| format!("Invalid last octet '{}': {}", parts[1].trim(), e))?;

        let octets = start_ip.octets();
        Ipv4Addr::new(octets[0], octets[1], octets[2], last_octet)
    };

    // Convert to u32 for iteration
    let start_u32 = u32::from(start_ip);
    let end_u32 = u32::from(end_ip);

    if start_u32 > end_u32 {
        return Err(format!("Start IP {} is greater than end IP {}", start_ip, end_ip));
    }

    let ips: Vec<Ipv4Addr> = (start_u32..=end_u32)
        .map(|n| Ipv4Addr::from(n))
        .collect();

    Ok(ips)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cidr_slash_24() {
        let result = parse_ip_range("192.168.1.0/24");
        assert!(result.is_ok());
        let ips = result.unwrap();
        // Should have 254 IPs (256 - network - broadcast)
        assert_eq!(ips.len(), 254);
        assert_eq!(ips[0], Ipv4Addr::new(192, 168, 1, 1));
        assert_eq!(ips[253], Ipv4Addr::new(192, 168, 1, 254));
    }

    #[test]
    fn test_parse_cidr_slash_32() {
        let result = parse_ip_range("192.168.1.1/32");
        assert!(result.is_ok());
        let ips = result.unwrap();
        // Should have 1 IP
        assert_eq!(ips.len(), 1);
        assert_eq!(ips[0], Ipv4Addr::new(192, 168, 1, 1));
    }

    #[test]
    fn test_parse_cidr_slash_31() {
        let result = parse_ip_range("192.168.1.0/31");
        assert!(result.is_ok());
        let ips = result.unwrap();
        // Should have 2 IPs (point-to-point link, both usable)
        assert_eq!(ips.len(), 2);
        assert_eq!(ips[0], Ipv4Addr::new(192, 168, 1, 0));
        assert_eq!(ips[1], Ipv4Addr::new(192, 168, 1, 1));
    }

    #[test]
    fn test_parse_range_full() {
        let result = parse_ip_range("10.0.0.1-10.0.0.5");
        assert!(result.is_ok());
        let ips = result.unwrap();
        assert_eq!(ips.len(), 5);
        assert_eq!(ips[0], Ipv4Addr::new(10, 0, 0, 1));
        assert_eq!(ips[4], Ipv4Addr::new(10, 0, 0, 5));
    }

    #[test]
    fn test_parse_range_short_form() {
        let result = parse_ip_range("10.0.0.1-5");
        assert!(result.is_ok());
        let ips = result.unwrap();
        assert_eq!(ips.len(), 5);
        assert_eq!(ips[0], Ipv4Addr::new(10, 0, 0, 1));
        assert_eq!(ips[4], Ipv4Addr::new(10, 0, 0, 5));
    }

    #[test]
    fn test_parse_single_ip() {
        let result = parse_ip_range("192.168.1.1");
        assert!(result.is_ok());
        let ips = result.unwrap();
        assert_eq!(ips.len(), 1);
        assert_eq!(ips[0], Ipv4Addr::new(192, 168, 1, 1));
    }

    #[test]
    fn test_parse_invalid() {
        let result = parse_ip_range("invalid");
        assert!(result.is_err());
    }
}
