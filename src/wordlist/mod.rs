use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

pub struct Wordlist {
    lines: Vec<String>,
}

impl Wordlist {
    pub fn new<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let file = File::open(&path)?;
        let reader = BufReader::new(file);
        let lines: Vec<String> = reader
            .lines()
            .filter_map(|l| l.ok())
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .collect();
        Ok(Self { lines })
    }

    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().map(|s| s.as_str())
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

pub fn parse_extensions(s: &str) -> Vec<String> {
    s.split(',')
        .map(|e| e.trim().to_string())
        .filter(|e| !e.is_empty())
        .map(|e| if e.starts_with('.') { e } else { format!(".{}", e) })
        .collect()
}

pub fn parse_status_codes(s: &str) -> Vec<u16> {
    s.split(',')
        .filter_map(|c| c.trim().parse().ok())
        .collect()
}

pub fn parse_headers(headers: &[String]) -> Vec<(String, String)> {
    headers
        .iter()
        .filter_map(|h| {
            let pos = h.find(':')?;
            let key = h[..pos].trim().to_string();
            let value = h[pos + 1..].trim().to_string();
            if key.is_empty() { None } else { Some((key, value)) }
        })
        .collect()
}