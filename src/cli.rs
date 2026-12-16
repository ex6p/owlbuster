use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "owlbuster", version, about = "Fast directory/DNS/vhost fuzzer")]
pub struct Cli {
    #[command(subcommand)]
    pub mode: Mode,

    #[arg(short, long, global = true, help = "Number of threads (default: CPU cores * 2)")]
    pub threads: Option<usize>,

    #[arg(short, long, global = true, help = "Output file")]
    pub output: Option<PathBuf>,

    #[arg(short, long, global = true, value_enum, default_value = "txt", help = "Output format")]
    pub format: OutputFormat,

    #[arg(short, long, global = true, help = "Quiet mode - only show found results")]
    pub quiet: bool,

    #[arg(short, long, global = true, help = "Verbose mode - show all requests")]
    pub verbose: bool,
}

#[derive(Subcommand, Debug)]
pub enum Mode {
    /// Directory/file enumeration (HTTP)
    Dir(DirArgs),

    /// Subdomain enumeration (DNS)
    Dns(DnsArgs),

    /// Virtual host enumeration (HTTP Host header)
    Vhost(VhostArgs),

    /// General fuzzing (replace FUZZ marker)
    Fuzz(FuzzArgs),

    /// Check for updates and optionally install
    Update(UpdateArgs),
}

#[derive(Parser, Debug)]
pub struct UpdateArgs {
    #[arg(long, help = "Install update if available")]
    pub install: bool,

    #[arg(long, help = "Check for updates only (don't install)")]
    pub check: bool,
}

#[derive(Parser, Debug)]
pub struct DirArgs {
    #[arg(short, long, help = "Target URL (required)")]
    pub url: String,

    #[arg(short, long, help = "Wordlist file (required)")]
    pub wordlist: PathBuf,

    #[arg(short, long, help = "Extensions (comma-separated: php,html,txt)")]
    pub extensions: Option<String>,

    #[arg(short, long, help = "Status codes to show (default: 200,204,301,302,307,403)")]
    pub status_codes: Option<String>,

    #[arg(long, help = "Status codes to hide")]
    pub blacklist: Option<String>,

    #[arg(long, help = "Continue on wildcard responses")]
    pub wildcard: bool,

    #[arg(long, help = "Don't normalize URL paths")]
    pub no_canonicalize: bool,

    #[arg(short = 'H', long, help = "Add header (repeatable: -H 'Key: Value')")]
    pub headers: Vec<String>,

    #[arg(short, long, help = "Skip TLS verification")]
    pub insecure: bool,

    #[arg(long, default_value = "10", help = "Request timeout in seconds")]
    pub timeout: u64,

    #[arg(short = 'a', long, default_value = "owlbuster/1.0", help = "User-Agent")]
    pub user_agent: String,

    #[arg(short = 'm', long, default_value = "GET", help = "HTTP method")]
    pub method: String,

    #[arg(long, help = "Request body")]
    pub data: Option<String>,

    #[arg(long, default_value = "application/x-www-form-urlencoded", help = "Content-Type")]
    pub content_type: String,
}

#[derive(Parser, Debug)]
pub struct DnsArgs {
    #[arg(short, long, help = "Target domain (required)")]
    pub domain: String,

    #[arg(short, long, help = "Wordlist file (required)")]
    pub wordlist: PathBuf,

    #[arg(long, default_value = "1.1.1.1:53", help = "DNS resolver (ip:port)")]
    pub resolver: String,

    #[arg(short = 'Q', long, value_enum, default_value = "a", help = "Query type")]
    pub query_type: DnsQueryType,

    #[arg(long, help = "Disable wildcard detection")]
    pub no_wildcard: bool,

    #[arg(long, help = "Hide IPs in output")]
    pub no_ips: bool,
}

#[derive(Parser, Debug)]
pub struct VhostArgs {
    #[arg(short, long, help = "Target URL (required)")]
    pub url: String,

    #[arg(short, long, help = "Wordlist file (required)")]
    pub wordlist: PathBuf,

    #[arg(short, long, help = "Status codes to show (default: 200,204,301,302,307,403)")]
    pub status_codes: Option<String>,

    #[arg(long, help = "Status codes to hide")]
    pub blacklist: Option<String>,

    #[arg(short = 'H', long, help = "Add header (repeatable)")]
    pub headers: Vec<String>,

    #[arg(short = 'a', long, default_value = "owlbuster/1.0", help = "User-Agent")]
    pub user_agent: String,

    #[arg(short = 'm', long, default_value = "GET", help = "HTTP method")]
    pub method: String,

    #[arg(long, help = "Request body")]
    pub data: Option<String>,

    #[arg(long, default_value = "application/x-www-form-urlencoded", help = "Content-Type")]
    pub content_type: String,

    #[arg(short, long, help = "Skip TLS verification")]
    pub insecure: bool,

    #[arg(long, default_value = "10", help = "Request timeout in seconds")]
    pub timeout: u64,
}

#[derive(Parser, Debug)]
pub struct FuzzArgs {
    #[arg(short, long, help = "Target URL with FUZZ marker (required)")]
    pub url: String,

    #[arg(short, long, help = "Wordlist file (required)")]
    pub wordlist: PathBuf,

    #[arg(long, default_value = "FUZZ", help = "Fuzz marker")]
    pub fuzz_marker: String,

    #[arg(short, long, help = "Status codes to show (default: 200,204,301,302,307,403)")]
    pub status_codes: Option<String>,

    #[arg(long, help = "Status codes to hide")]
    pub blacklist: Option<String>,

    #[arg(short = 'H', long, help = "Add header (repeatable)")]
    pub headers: Vec<String>,

    #[arg(short = 'a', long, default_value = "owlbuster/1.0", help = "User-Agent")]
    pub user_agent: String,

    #[arg(short = 'm', long, default_value = "GET", help = "HTTP method")]
    pub method: String,

    #[arg(long, help = "Request body")]
    pub data: Option<String>,

    #[arg(long, default_value = "application/x-www-form-urlencoded", help = "Content-Type")]
    pub content_type: String,

    #[arg(short, long, help = "Skip TLS verification")]
    pub insecure: bool,

    #[arg(long, default_value = "10", help = "Request timeout in seconds")]
    pub timeout: u64,
}

#[derive(Copy, Clone, Debug, ValueEnum, PartialEq, Eq)]
pub enum OutputFormat {
    Txt,
    Json,
    Csv,
}

#[derive(Copy, Clone, Debug, ValueEnum, PartialEq, Eq)]
pub enum DnsQueryType {
    A,
    Aaaa,
    Cname,
    All,
}