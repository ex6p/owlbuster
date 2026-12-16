use crate::result::{Result, ScanMode};
use anyhow::Result as AnyResult;
use trust_dns_resolver::config::{ResolverConfig, ResolverOpts};
use trust_dns_resolver::TokioAsyncResolver;
use trust_dns_resolver::proto::rr::{RecordType, RData, RecordData};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::sync::Semaphore;
use rand::RngCore;
use rand::rngs::OsRng;

pub struct DnsConfig {
    pub resolver: String,
    pub query_type: DnsQueryType,
    pub detect_wildcard: bool,
    pub show_ips: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DnsQueryType {
    A,
    Aaaa,
    Cname,
    All,
}

pub struct DnsScanner {
    resolver: TokioAsyncResolver,
    config: DnsConfig,
    semaphore: Arc<Semaphore>,
    wildcard_ips: Arc<parking_lot::Mutex<Vec<IpAddr>>>,
}

impl DnsScanner {
    pub async fn new(config: DnsConfig, concurrency: usize) -> AnyResult<Self> {
        let (ip_str, port_str) = config.resolver.split_once(':')
            .unwrap_or(("1.1.1.1", "53"));
        let port: u16 = port_str.parse().unwrap_or(53);
        let ip: IpAddr = ip_str.parse()?;

        let mut resolver_config = ResolverConfig::new();
        resolver_config.add_name_server(trust_dns_resolver::config::NameServerConfig::new(
            std::net::SocketAddr::new(ip, port),
            trust_dns_resolver::config::Protocol::Udp,
        ));

        let mut opts = ResolverOpts::default();
        opts.timeout = Duration::from_secs(5);
        opts.attempts = 2;

        let resolver = TokioAsyncResolver::tokio(resolver_config, opts);

        Ok(Self {
            resolver,
            config,
            semaphore: Arc::new(Semaphore::new(concurrency)),
            wildcard_ips: Arc::new(parking_lot::Mutex::new(Vec::new())),
        })
    }

    pub async fn detect_wildcard(&self, domain: &str) -> AnyResult<bool> {
        if !self.config.detect_wildcard {
            return Ok(false);
        }

        let mut rng = OsRng;
        
        for _ in 0..3 {
            let random_num = rng.next_u64() % 900000 + 100000;
            let random_sub = format!("wildcard-test-{}.{}", random_num, domain);
            if let Ok(lookup) = self.resolver.lookup_ip(&random_sub).await {
                let mut ips = self.wildcard_ips.lock();
                for ip in lookup.iter() {
                    if !ips.contains(&ip) {
                        ips.push(ip);
                    }
                }
            }
        }

        Ok(!self.wildcard_ips.lock().is_empty())
    }

    pub async fn scan_subdomain(&self, subdomain: &str) -> AnyResult<Result> {
        let _permit = self.semaphore.acquire().await?;
        
        let mut ips = Vec::new();
        let mut cname = None;
        let mut wildcard = false;

        match self.config.query_type {
            DnsQueryType::A | DnsQueryType::All => {
                if let Ok(lookup) = self.resolver.lookup_ip(subdomain).await {
                    for ip in lookup.iter() {
                        ips.push(ip.to_string());
                    }
                    wildcard = self.is_wildcard_ip(&ips);
                }
            }
            _ => {}
        }

        if self.config.query_type == DnsQueryType::Aaaa || self.config.query_type == DnsQueryType::All {
            if let Ok(lookup) = self.resolver.lookup_ip(subdomain).await {
                for ip in lookup.iter() {
                    if ip.is_ipv6() {
                        ips.push(ip.to_string());
                    }
                }
            }
        }

        if self.config.query_type == DnsQueryType::Cname || self.config.query_type == DnsQueryType::All {
            if let Ok(lookup) = self.resolver.lookup(subdomain, RecordType::CNAME).await {
                for record in lookup.iter() {
                    if let RData::CNAME(c) = record.clone().into_rdata() {
                        cname = Some(c.to_string().trim_end_matches('.').to_string());
                    }
                }
            }
        }

        Ok(Result {
            path: subdomain.to_string(),
            status: if ips.is_empty() && cname.is_none() { 0 } else { 1 },
            size: 0,
            redirect: None,
            ips: if self.config.show_ips { ips } else { vec![] },
            cname,
            wildcard,
            mode: ScanMode::Dns,
            timestamp: SystemTime::now(),
        })
    }

    fn is_wildcard_ip(&self, ips: &[String]) -> bool {
        let wildcard_ips = self.wildcard_ips.lock();
        ips.iter().any(|ip| {
            wildcard_ips.iter().any(|wip| wip.to_string() == *ip)
        })
    }

    pub fn should_detect_wildcard(&self) -> bool {
        self.config.detect_wildcard
    }
}