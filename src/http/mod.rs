use crate::result::{Result, ScanMode};
use anyhow::Result as AnyResult;
use reqwest::{Client, ClientBuilder, Method, Response};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::sync::Semaphore;

pub struct HttpConfig {
    pub method: Method,
    pub user_agent: String,
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
    pub content_type: String,
    pub verify_tls: bool,
    pub timeout: Duration,
}

pub struct HttpScanner {
    client: Client,
    config: HttpConfig,
    semaphore: Arc<Semaphore>,
}

impl HttpScanner {
    pub fn new(config: HttpConfig, concurrency: usize) -> AnyResult<Self> {
        let mut builder = ClientBuilder::new()
            .user_agent(&config.user_agent)
            .timeout(config.timeout)
            .redirect(reqwest::redirect::Policy::none())
            .danger_accept_invalid_certs(!config.verify_tls)
            .gzip(true)
            .brotli(true)
            .deflate(true)
            .pool_max_idle_per_host(concurrency)
            .pool_idle_timeout(Duration::from_secs(30))
            .tcp_keepalive(Duration::from_secs(30))
            .tcp_nodelay(true)
            .http1_only();

        let mut headers = HeaderMap::new();
        for (k, v) in &config.headers {
            if let (Ok(name), Ok(value)) = (k.parse::<HeaderName>(), v.parse::<HeaderValue>()) {
                headers.insert(name, value);
            }
        }
        builder = builder.default_headers(headers);

        let client = builder.build()?;
        
        Ok(Self {
            client,
            config,
            semaphore: Arc::new(Semaphore::new(concurrency)),
        })
    }

    pub async fn scan_url(&self, url: &str, extra_headers: Option<Vec<(String, String)>>) -> AnyResult<Result> {
        let _permit = self.semaphore.acquire().await?;
        
        let mut req = self.client.request(self.config.method.clone(), url);
        
        if let Some(extra) = extra_headers {
            for (k, v) in extra {
                req = req.header(k, v);
            }
        }

        if let Some(body) = &self.config.body {
            req = req.header("Content-Type", &self.config.content_type)
                .body(body.clone());
        }

        let resp = req.send().await;
        
        match resp {
            Ok(response) => self.handle_response(url, response).await,
            Err(_) => Ok(Result {
                path: url.to_string(),
                status: 0,
                size: 0,
                redirect: None,
                ips: vec![],
                cname: None,
                wildcard: false,
                mode: ScanMode::Dir,
                timestamp: SystemTime::now(),
            })
        }
    }

    async fn handle_response(&self, url: &str, response: Response) -> AnyResult<Result> {
        let status = response.status().as_u16();
        let size = response.content_length().unwrap_or(0);
        let redirect = response.headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .map(|s| s.to_string());

        let body = response.bytes().await?;
        let actual_size = body.len() as u64;

        Ok(Result {
            path: url.to_string(),
            status,
            size: actual_size,
            redirect,
            ips: vec![],
            cname: None,
            wildcard: false,
            mode: ScanMode::Dir,
            timestamp: SystemTime::now(),
        })
    }
}

fn parse_method(s: &str) -> Method {
    match s.to_uppercase().as_str() {
        "GET" => Method::GET,
        "POST" => Method::POST,
        "PUT" => Method::PUT,
        "DELETE" => Method::DELETE,
        "HEAD" => Method::HEAD,
        "OPTIONS" => Method::OPTIONS,
        "PATCH" => Method::PATCH,
        _ => Method::GET,
    }
}