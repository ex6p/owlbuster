use crate::cli::OutputFormat;
use crate::result::{Result as ScanResult, ScanMode};
use anyhow::Result as AnyResult;
use csv::WriterBuilder;
use indicatif::{ProgressBar, ProgressStyle};
use serde_json::json;
use std::io::{self, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, Duration};
use colored::*;

pub struct OutputWriter {
    format: OutputFormat,
    writer: Box<dyn Write + Send>,
    csv_writer: Option<csv::Writer<Box<dyn Write + Send>>>,
    first_json: bool,
    quiet: bool,
    start_time: SystemTime,
    total_found: usize,
    total_errors: usize,
    target_url: String,
    wordlist_path: String,
    wordlist_size: usize,
    threads: usize,
    method: String,
    filter_codes: Vec<u16>,
    mode: String,
    progress_bar: Option<ProgressBar>,
    max_path_len: usize,
    scanned_counter: Arc<AtomicUsize>,
}

impl OutputWriter {
    pub fn new(format: OutputFormat, output_path: Option<std::path::PathBuf>, quiet: bool) -> AnyResult<Self> {
        let writer: Box<dyn Write + Send> = if let Some(path) = output_path {
            Box::new(std::fs::File::create(path)?)
        } else {
            Box::new(io::stdout())
        };

        let mut csv_writer = None;
        if format == OutputFormat::Csv {
            let mut w = WriterBuilder::new().from_writer(Box::new(io::stdout()) as Box<dyn Write + Send>);
            w.write_record(&["path", "status", "size", "redirect", "ips", "cname", "timestamp", "mode"])?;
            csv_writer = Some(w);
        }

        Ok(Self {
            format,
            writer,
            csv_writer,
            first_json: true,
            quiet,
            start_time: SystemTime::now(),
            total_found: 0,
            total_errors: 0,
            target_url: String::new(),
            wordlist_path: String::new(),
            wordlist_size: 0,
            threads: 0,
            method: String::new(),
            filter_codes: Vec::new(),
            mode: String::new(),
            progress_bar: None,
            max_path_len: 40,
            scanned_counter: Arc::new(AtomicUsize::new(0)),
        })
    }

    pub fn scanned_counter(&self) -> Arc<AtomicUsize> {
        self.scanned_counter.clone()
    }

    pub fn increment_scanned(&self) {
        self.scanned_counter.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get_scanned(&self) -> usize {
        self.scanned_counter.load(Ordering::Relaxed)
    }

    pub fn set_config(&mut self, target: &str, wordlist: &str, wordlist_size: usize, threads: usize, method: &str, filter_codes: &[u16], mode: &str) {
        self.target_url = target.to_string();
        self.wordlist_path = wordlist.to_string();
        self.wordlist_size = wordlist_size;
        self.threads = threads;
        self.method = method.to_uppercase();
        self.filter_codes = filter_codes.to_vec();
        self.mode = mode.to_string();
    }

    fn clean_url(&self, url: &str) -> String {
        // Simple string-based port stripping for standard ports
        if url.starts_with("https://") {
            url.replace(":443/", "/").replace(":443", "")
        } else if url.starts_with("http://") {
            url.replace(":80/", "/").replace(":80", "")
        } else {
            url.to_string()
        }
    }

    fn colorize_status(&self, status: u16) -> String {
        let s = status.to_string();
        match status {
            200..=299 => s.bright_green().bold().to_string(),
            300..=399 => s.bright_yellow().bold().to_string(),
            400..=499 => s.bright_red().bold().to_string(),
            500..=599 => s.bright_magenta().bold().to_string(),
            _ => s.white().to_string(),
        }
    }

    fn colorize_url(&self, url: &str) -> String {
        url.bright_blue().to_string()
    }

    fn colorize_redirect(&self, redirect: &str) -> String {
        redirect.bright_cyan().to_string()
    }

    fn colorize_header(&self, text: &str) -> String {
        text.bright_cyan().bold().to_string()
    }

    fn colorize_key(&self, text: &str) -> String {
        text.bright_blue().bold().to_string()
    }

    fn colorize_value(&self, text: &str) -> String {
        text.white().to_string()
    }

    pub fn init_progress(&mut self) {
        if self.quiet || self.format != OutputFormat::Txt {
            return;
        }
        
        let pb = ProgressBar::with_draw_target(
            Some(self.wordlist_size as u64),
            indicatif::ProgressDrawTarget::stderr_with_hz(10)
        );
        pb.set_style(ProgressStyle::default_bar()
            .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({per_sec}) | {msg}")
            .unwrap()
            .progress_chars("=> "));
        self.progress_bar = Some(pb);
    }

    pub fn update_progress(&mut self) {
        if let Some(pb) = &self.progress_bar {
            let scanned = self.get_scanned();
            pb.set_position(scanned as u64);
            let found = self.total_found;
            let errors = self.total_errors;
            pb.set_message(format!("scanned: {} | found: {} | errors: {}", scanned, found, errors));
        }
    }

    pub fn finish_progress(&mut self) {
        if let Some(pb) = self.progress_bar.take() {
            pb.finish();
        }
    }

    pub fn write_header(&mut self, _mode: &str, _target: &str, _wordlist: &str, threads: usize) -> AnyResult<()> {
        if self.quiet { return Ok(()); }
        
        match self.format {
            OutputFormat::Txt => {
                writeln!(self.writer, "{}", "    ,_,".bright_cyan())?;
                writeln!(self.writer, "{}", "   (.,.)".bright_cyan())?;
                writeln!(self.writer, "{}", "   (   ) [github.com/ex6p/owlbuster]".bright_cyan())?;
                writeln!(self.writer, "{}", "<<-\"-\"---owlbuster->>".bright_cyan())?;
                
                let filter_str = if self.filter_codes.is_empty() {
                    String::new()
                } else {
                    self.filter_codes.iter()
                        .map(|c| c.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                };
                
                let protocol = match self.mode.as_str() {
                    "dns" => "dns",
                    _ => if self.target_url.starts_with("https") { "https" } else { "http" },
                };
                
                writeln!(self.writer, "{} {}", self.colorize_key("method:"), self.colorize_value(&self.method.to_lowercase()))?;
                writeln!(self.writer, "{} {}", self.colorize_key("protocol:"), self.colorize_value(protocol))?;
                if !filter_str.is_empty() {
                    writeln!(self.writer, "{} {}", self.colorize_key("filter:"), self.colorize_value(&filter_str))?;
                }
                writeln!(self.writer, "{} {} [{} words]", self.colorize_key("wordlist:"), self.colorize_value(&self.wordlist_path), self.colorize_value(&self.wordlist_size.to_string()))?;
                writeln!(self.writer, "{} {}", self.colorize_key("mode:"), self.colorize_value(&self.mode))?;
                writeln!(self.writer, "{} {}", self.colorize_key("threads:"), self.colorize_value(&threads.to_string()))?;
                
                writeln!(self.writer, "{}", "<<-----start------->>".bright_cyan())?;
                writeln!(self.writer, "{}", "starting owlbuster 1.0...".bright_green())?;
                
                self.init_progress();
            }
            OutputFormat::Json => {
                writeln!(self.writer, "[")?;
            }
            OutputFormat::Csv => {}
        }
        self.writer.flush()?;
        Ok(())
    }

    pub fn write_result(&mut self, result: &ScanResult) -> AnyResult<()> {
        self.increment_scanned();
        if result.status > 0 {
            self.total_found += 1;
        }
        if result.status == 0 {
            self.total_errors += 1;
        }
        
        self.update_progress();
        
        match self.format {
            OutputFormat::Txt => {
                if result.status > 0 {
                    let (status_code, size_str, extra_str, full_url) = match result.mode {
                        ScanMode::Dns => {
                            let ip_str = if !result.ips.is_empty() {
                                format!("--[ip: {}]", result.ips.join(","))
                            } else { String::new() };
                            let cname_str = result.cname.as_ref().map(|c| format!("--[cname: {}]", c)).unwrap_or_default();
                            let url = format!("dns://{}", result.path);
                            (200, String::new(), format!("{}{}", ip_str, cname_str), url)
                        }
                        ScanMode::Vhost => {
                            let size_str = if result.size > 0 { format!("--[size: {}]", result.size) } else { String::new() };
                            let url = format!("{}://{}", if self.target_url.starts_with("https") { "https" } else { "http" }, result.path);
                            (result.status, size_str, String::new(), url)
                        }
                        _ => {
                            let size_str = if result.size > 0 { format!("--[size: {}]", result.size) } else { String::new() };
                            let redirect_str = result.redirect.as_ref().map(|r| format!(" -> {}", r)).unwrap_or_default();
                            let url = if result.path.starts_with("http") {
                                result.path.clone()
                            } else if self.target_url.starts_with("http") {
                                if let Ok(mut u) = url::Url::parse(&self.target_url) {
                                    let path = if result.path.starts_with("http") {
                                        if let Ok(parsed) = url::Url::parse(&result.path) { parsed.path().to_string() }
                                        else { result.path.clone() }
                                    } else { result.path.clone() };
                                    u.set_path(&path); u.to_string()
                                } else { format!("{}/{}", self.target_url.trim_end_matches('/'), result.path.trim_start_matches('/')) }
                            } else { result.path.clone() };
                            (result.status, size_str, redirect_str, url)
                        }
                    };
                    
                    let display_path = if result.path.starts_with("http") {
                        if let Ok(url) = url::Url::parse(&result.path) { url.path().to_string() }
                        else { result.path.clone() }
                    } else { result.path.clone() };
                    
                    self.max_path_len = self.max_path_len.max(display_path.len()).min(60);
                    let padded_path = format!("{:<width$}", display_path, width = self.max_path_len);
                    
                    let colored_status = self.colorize_status(status_code);
                    let cleaned_url = self.clean_url(&full_url);
                    let colored_url = self.colorize_url(&cleaned_url);
                    
                    let mut line = format!("{}  [{}] {}--[{}]", padded_path, colored_status, size_str, colored_url);
                    if !extra_str.is_empty() { 
                        let colored_redirect = self.colorize_redirect(&extra_str);
                        line.push_str(&colored_redirect); 
                    }
                    
                    if let Some(pb) = &self.progress_bar {
                        pb.println(line);
                    } else {
                        writeln!(self.writer, "{}", line)?;
                    }
                }
            }
            OutputFormat::Json => {
                if !self.first_json { writeln!(self.writer, ",")?; }
                self.first_json = false;
                let json = json!({ "path": result.path, "status": result.status, "size": result.size, "redirect": result.redirect, "ips": result.ips, "cname": result.cname, "wildcard": result.wildcard, "mode": format!("{:?}", result.mode).to_lowercase() });
                write!(self.writer, "{}", serde_json::to_string_pretty(&json)?)?;
            }
            OutputFormat::Csv => {
                if let Some(w) = &mut self.csv_writer {
                    let ips = result.ips.join(";");
                    w.write_record(&[&result.path, &result.status.to_string(), &result.size.to_string(), result.redirect.as_deref().unwrap_or(""), &ips, result.cname.as_deref().unwrap_or(""), &chrono::Utc::now().to_rfc3339(), &format!("{:?}", result.mode).to_lowercase()])?;
                }
            }
        }
        self.writer.flush()?;
        Ok(())
    }

    pub fn write_footer(&mut self, _total: usize, _found: usize, elapsed: std::time::Duration) -> AnyResult<()> {
        if self.quiet { return Ok(()); }
        self.finish_progress();
        let scanned = self.get_scanned();
        match self.format {
            OutputFormat::Txt => {
                writeln!(self.writer, "{}", "<<------end-------->>".bright_cyan())?;
                writeln!(self.writer, "{} {}  {} {}  {} {:.1}s  {} {}", 
                    self.colorize_key("found:"), self.colorize_value(&self.total_found.to_string()),
                    self.colorize_key("scanned:"), self.colorize_value(&scanned.to_string()),
                    self.colorize_key("time:"), elapsed.as_secs_f64(),
                    self.colorize_key("errors:"), self.colorize_value(&self.total_errors.to_string())
                )?;
            }
            OutputFormat::Json => { writeln!(self.writer)?; writeln!(self.writer, "]")?; }
            OutputFormat::Csv => { if let Some(w) = &mut self.csv_writer { w.flush()?; } }
        }
        self.writer.flush()?;
        Ok(())
    }
}