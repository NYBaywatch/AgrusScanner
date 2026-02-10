use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PortPreset {
    Simple,
    Full,
    #[serde(rename = "aiports")]
    AiPorts,
    Custom,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ScanConfig {
    pub ip_range: String,
    pub port_preset: PortPreset,
    pub custom_ports: Option<Vec<u16>>,
    #[serde(default = "default_timeout")]
    pub timeout_ms: u64,
    #[serde(default = "default_concurrency")]
    pub concurrency: usize,
}

fn default_timeout() -> u64 {
    500
}

fn default_concurrency() -> usize {
    50
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PortResult {
    pub port: u16,
    pub service: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HostResult {
    pub ip: String,
    pub hostname: Option<String>,
    pub open_ports: Vec<PortResult>,
    pub is_alive: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum ScanProgress {
    Started {
        total_hosts: usize,
    },
    HostDiscovered {
        ip: String,
        hostname: Option<String>,
    },
    HostScanned {
        ip: String,
        hostname: Option<String>,
        open_ports: Vec<PortResult>,
    },
    Progress {
        scanned: usize,
        total: usize,
        percent: f32,
    },
    Completed {
        total_hosts: usize,
        hosts_alive: usize,
        duration_ms: u64,
    },
    Cancelled {
        scanned: usize,
        total: usize,
    },
    Error {
        message: String,
    },
}
