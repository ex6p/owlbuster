use serde::{Deserialize, Serialize};
use std::time::SystemTime;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Result {
    pub path: String,
    pub status: u16,
    pub size: u64,
    pub redirect: Option<String>,
    pub ips: Vec<String>,
    pub cname: Option<String>,
    pub wildcard: bool,
    pub mode: ScanMode,
    pub timestamp: SystemTime,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ScanMode {
    Dir,
    Dns,
    Vhost,
    Fuzz,
}

impl std::fmt::Display for ScanMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScanMode::Dir => write!(f, "dir"),
            ScanMode::Dns => write!(f, "dns"),
            ScanMode::Vhost => write!(f, "vhost"),
            ScanMode::Fuzz => write!(f, "fuzz"),
        }
    }
}