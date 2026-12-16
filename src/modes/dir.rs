use crate::cli::DirArgs;
use crate::http::{HttpConfig, HttpScanner};
use crate::output::OutputWriter;
use crate::result::{Result, ScanMode};
use crate::wordlist::{Wordlist, parse_extensions, parse_headers, parse_status_codes};
use anyhow::Result as AnyResult;
use reqwest::Method;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use url::Url;

pub async fn run(args: DirArgs, global_threads: Option<usize>, quiet: bool, verbose: bool, output: &mut OutputWriter) -> AnyResult<()> {
    let threads = global_threads.unwrap_or(50);
    let wordlist = Wordlist::new(&args.wordlist)?;
    
    if wordlist.is_empty() {
        eprintln!("Wordlist is empty");
        return Ok(());
    }

    let extensions = args.extensions.as_deref().map(parse_extensions).unwrap_or_default();
    let status_codes = args.status_codes.as_deref()
        .map(parse_status_codes)
        .unwrap_or_else(|| vec![200, 204, 301, 302, 307, 403]);
    let blacklist = args.blacklist.as_deref()
        .map(parse_status_codes)
        .unwrap_or_default();
    let headers = parse_headers(&args.headers);
    let method = parse_method(&args.method);

    let base_url = Url::parse(&args.url)?;
    let host = base_url.host_str().unwrap_or("").to_string();
    let port = base_url.port().map(|p| format!(":{}", p)).unwrap_or_else(|| {
        match base_url.scheme() {
            "https" => ":443".to_string(),
            _ => ":80".to_string(),
        }
    });
    let base_path = base_url.path().to_string();

    let http_config = HttpConfig {
        method,
        user_agent: args.user_agent,
        headers,
        body: args.data,
        content_type: args.content_type,
        verify_tls: !args.insecure,
        timeout: Duration::from_secs(args.timeout),
    };

    let scanner = Arc::new(HttpScanner::new(http_config, threads)?);

    let mut all_paths = Vec::new();
    for word in wordlist.iter() {
        let mut path = word.to_string();
        if !args.no_canonicalize {
            path = canonicalize_path(&path);
        }
        if !path.starts_with('/') {
            path = format!("/{}", path);
        }
        let full_path = if base_path.ends_with('/') {
            format!("{}{}", base_path, &path[1..])
        } else {
            format!("{}{}", base_path, path)
        };
        let base_url_str = format!("{}://{}{}{}", base_url.scheme(), host, port, full_path);
        all_paths.push(base_url_str.clone());
        
        for ext in &extensions {
            let url_with_ext = format!("{}{}", base_url_str, ext);
            all_paths.push(url_with_ext);
        }
    }

    // Set config for owl-style output
    output.set_config(&args.url, &args.wordlist.to_string_lossy(), wordlist.len(), threads, &args.method, &status_codes, "dir");
    output.write_header("dir", &args.url, &args.wordlist.to_string_lossy(), threads)?;

    let scanned_counter = output.scanned_counter();

    let (tx, mut rx) = mpsc::channel::<Result>(threads * 4);
    let status_codes_arc = Arc::new(status_codes);
    let blacklist_arc = Arc::new(blacklist);

    let mut handles = Vec::new();
    let chunk_size = (all_paths.len() + threads - 1) / threads;

    for chunk in all_paths.chunks(chunk_size) {
        let scanner = scanner.clone();
        let tx = tx.clone();
        let status_codes = status_codes_arc.clone();
        let blacklist = blacklist_arc.clone();
        let scanned = scanned_counter.clone();
        let chunk = chunk.to_vec();

        handles.push(tokio::spawn(async move {
            for url in chunk {
                scanned.fetch_add(1, Ordering::Relaxed);
                if let Ok(mut result) = scanner.scan_url(&url, None).await {
                    let show = status_codes.contains(&result.status) && !blacklist.contains(&result.status);
                    
                    if show || verbose {
                        result.mode = ScanMode::Dir;
                        let _ = tx.send(result).await;
                    }
                }
            }
        }));
    }

    drop(tx);

    let mut found = 0;
    let start = Instant::now();

    while let Some(result) = rx.recv().await {
        if result.status > 0 {
            found += 1;
        }
        output.write_result(&result)?;
    }

    for handle in handles {
        let _ = handle.await;
    }

    output.write_footer(0, found, start.elapsed())?;
    Ok(())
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

fn canonicalize_path(path: &str) -> String {
    let mut result = String::with_capacity(path.len());
    let mut last_slash = false;
    
    for c in path.chars() {
        if c == '/' {
            if !last_slash {
                result.push('/');
                last_slash = true;
            }
        } else {
            result.push(c);
            last_slash = false;
        }
    }
    result
}