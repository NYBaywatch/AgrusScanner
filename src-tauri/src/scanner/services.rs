pub fn get_service_name(port: u16) -> &'static str {
    match port {
        // Standard services
        20 => "FTP-Data",
        21 => "FTP",
        22 => "SSH",
        23 => "Telnet",
        25 => "SMTP",
        53 => "DNS",
        67 => "DHCP-Server",
        68 => "DHCP-Client",
        80 => "HTTP",
        110 => "POP3",
        123 => "NTP",
        135 => "MS-RPC",
        137 => "NetBIOS-NS",
        138 => "NetBIOS-DGM",
        139 => "NetBIOS-SSN",
        143 => "IMAP",
        161 => "SNMP",
        162 => "SNMP-Trap",
        389 => "LDAP",
        443 => "HTTPS",
        445 => "SMB",
        465 => "SMTP/S",
        514 => "Syslog",
        515 => "LPD",
        587 => "SMTP-Submit",
        636 => "LDAPS",
        993 => "IMAPS",
        995 => "POP3S",
        1433 => "MSSQL",
        1521 => "Oracle",
        1723 => "PPTP",
        3306 => "MySQL",
        3389 => "RDP",
        5432 => "PostgreSQL",
        5900 => "VNC",
        6379 => "Redis",
        8080 => "HTTP-Proxy",
        8443 => "HTTPS-Alt",

        // AI-specific services
        1234 => "LM Studio",
        5001 => "LocalAI",
        6006 => "TensorBoard",
        7681 => "text-gen-webui",
        7860 => "Gradio",
        8188 => "ComfyUI",
        8501 => "Streamlit",
        8888 => "Jupyter",
        11434 => "Ollama",

        // Other common services
        2375 => "Docker",
        2376 => "Docker-TLS",
        5672 => "RabbitMQ",
        6443 => "Kubernetes",
        9200 => "Elasticsearch",
        9300 => "Elasticsearch-Transport",
        11211 => "Memcached",
        27017 => "MongoDB",

        // Web development
        4200 => "Angular",
        5173 => "Vite",
        8081 => "HTTP-Alt",

        // Ambiguous ports - prioritize most common use
        3000 => "Grafana/ComfyUI",  // Also used by Node.js dev servers
        5000 => "MLflow/Flask",
        8000 => "vLLM/Django",
        9090 => "Prometheus",

        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_service_name_standard() {
        assert_eq!(get_service_name(22), "SSH");
        assert_eq!(get_service_name(80), "HTTP");
        assert_eq!(get_service_name(443), "HTTPS");
        assert_eq!(get_service_name(3389), "RDP");
    }

    #[test]
    fn test_get_service_name_ai() {
        assert_eq!(get_service_name(11434), "Ollama");
        assert_eq!(get_service_name(8888), "Jupyter");
        assert_eq!(get_service_name(7860), "Gradio");
        assert_eq!(get_service_name(1234), "LM Studio");
    }

    #[test]
    fn test_get_service_name_database() {
        assert_eq!(get_service_name(3306), "MySQL");
        assert_eq!(get_service_name(5432), "PostgreSQL");
        assert_eq!(get_service_name(27017), "MongoDB");
        assert_eq!(get_service_name(6379), "Redis");
    }

    #[test]
    fn test_get_service_name_unknown() {
        assert_eq!(get_service_name(12345), "Unknown");
        assert_eq!(get_service_name(65000), "Unknown");
    }
}
