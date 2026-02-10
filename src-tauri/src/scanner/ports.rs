use crate::scanner::types::PortPreset;

pub const TOP_100_PORTS: &[u16] = &[
    7, 9, 13, 21, 22, 23, 25, 26, 37, 53, 79, 80, 81, 88, 106, 110, 111, 113, 119, 135, 139, 143,
    144, 179, 199, 389, 427, 443, 444, 445, 465, 513, 514, 515, 543, 544, 548, 554, 587, 631, 646,
    873, 990, 993, 995, 1025, 1026, 1027, 1028, 1029, 1110, 1433, 1720, 1723, 1755, 1900, 2000,
    2001, 2049, 2121, 2717, 3000, 3128, 3306, 3389, 3986, 4899, 5000, 5009, 5051, 5060, 5101,
    5190, 5357, 5432, 5631, 5666, 5800, 5900, 6000, 6001, 6646, 7070, 8000, 8008, 8009, 8080,
    8081, 8443, 8888, 9100, 9999, 10000, 32768, 49152, 49153, 49154, 49155, 49156, 49157,
];

pub const AI_PORTS: &[u16] = &[
    11434, // Ollama
    1234,  // LM Studio
    8888,  // Jupyter
    8000,  // vLLM
    6006,  // TensorBoard
    5000,  // MLflow
    7860,  // Gradio
    8501,  // Streamlit
    3000,  // ComfyUI alternate
    8188,  // ComfyUI
    7681,  // text-generation-webui
    5001,  // LocalAI
    8080,  // generic AI
    9090,  // Prometheus/ML monitoring
];

pub fn get_port_list(preset: &PortPreset, custom_ports: Option<&[u16]>) -> Vec<u16> {
    match preset {
        PortPreset::Simple => TOP_100_PORTS.to_vec(),
        PortPreset::Full => (1u16..=65535).collect(),
        PortPreset::AiPorts => AI_PORTS.to_vec(),
        PortPreset::Custom => custom_ports.unwrap_or(&[]).to_vec(),
    }
}

pub fn parse_custom_ports(input: &str) -> Result<Vec<u16>, String> {
    let mut ports = Vec::new();

    for part in input.split(',') {
        let part = part.trim();

        if part.contains('-') {
            // Parse range
            let range_parts: Vec<&str> = part.split('-').collect();
            if range_parts.len() != 2 {
                return Err(format!("Invalid port range: {}", part));
            }

            let start: u16 = range_parts[0]
                .trim()
                .parse()
                .map_err(|e| format!("Invalid port '{}': {}", range_parts[0].trim(), e))?;

            let end: u16 = range_parts[1]
                .trim()
                .parse()
                .map_err(|e| format!("Invalid port '{}': {}", range_parts[1].trim(), e))?;

            if start > end {
                return Err(format!("Invalid range: start {} > end {}", start, end));
            }

            ports.extend(start..=end);
        } else {
            // Parse single port
            let port: u16 = part
                .parse()
                .map_err(|e| format!("Invalid port '{}': {}", part, e))?;

            ports.push(port);
        }
    }

    // Deduplicate and sort
    ports.sort_unstable();
    ports.dedup();

    Ok(ports)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_port_list_simple() {
        let ports = get_port_list(&PortPreset::Simple, None);
        assert_eq!(ports.len(), 100);
        assert!(ports.contains(&22)); // SSH
        assert!(ports.contains(&80)); // HTTP
        assert!(ports.contains(&443)); // HTTPS
    }

    #[test]
    fn test_get_port_list_full() {
        let ports = get_port_list(&PortPreset::Full, None);
        assert_eq!(ports.len(), 65535);
        assert_eq!(ports[0], 1);
        assert_eq!(ports[65534], 65535);
    }

    #[test]
    fn test_get_port_list_ai_ports() {
        let ports = get_port_list(&PortPreset::AiPorts, None);
        assert_eq!(ports.len(), 14);
        assert!(ports.contains(&11434)); // Ollama
        assert!(ports.contains(&8888)); // Jupyter
    }

    #[test]
    fn test_get_port_list_custom() {
        let custom = vec![80, 443, 8080];
        let ports = get_port_list(&PortPreset::Custom, Some(&custom));
        assert_eq!(ports, custom);
    }

    #[test]
    fn test_parse_custom_ports_simple() {
        let result = parse_custom_ports("80,443,8080");
        assert!(result.is_ok());
        let ports = result.unwrap();
        assert_eq!(ports, vec![80, 443, 8080]);
    }

    #[test]
    fn test_parse_custom_ports_range() {
        let result = parse_custom_ports("8000-8002");
        assert!(result.is_ok());
        let ports = result.unwrap();
        assert_eq!(ports, vec![8000, 8001, 8002]);
    }

    #[test]
    fn test_parse_custom_ports_mixed() {
        let result = parse_custom_ports("80,443,8000-8002");
        assert!(result.is_ok());
        let ports = result.unwrap();
        assert_eq!(ports, vec![80, 443, 8000, 8001, 8002]);
    }

    #[test]
    fn test_parse_custom_ports_dedup() {
        let result = parse_custom_ports("80,443,80,443");
        assert!(result.is_ok());
        let ports = result.unwrap();
        assert_eq!(ports, vec![80, 443]);
    }
}
