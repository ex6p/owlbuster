use crate::cli::FuzzArgs;
use crate::http::{HttpConfig, HttpScanner};
use crate::output::OutputWriter;
use crate::result::{Result, ScanMode};
use crate::wordlist::{Wordlist, parse_headers, parse_status_codes};
use anyhow::Result as AnyResult;
use reqwest::Method;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

pub async fn run(args: FuzzArgs, global_threads: Option<usize>, quiet: bool, output: &mut OutputWriter) -> AnyResult<()> {
    let threads = global_threads.unwrap_or(50);
    let wordlist = Wordlist::new(&args.wordlist)?;
    
    if wordlist.is_empty() {
        eprintln!("Wordlist is empty");
        return Ok(());
    }

    let headers = parse_headers(&args.headers);
    let method = parse_method(&args.method);
    let status_codes = args.status_codes.as_deref()
        .map(parse_status_codes)
        .unwrap_or_else(|| vec![200, 204, 301, 302, 307, 403]);
    let blacklist = args.blacklist.as_deref()
        .map(parse_status_codes)
        .unwrap_or_default();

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

    let mut payloads = Vec::new();
    for word in wordlist.iter() {
        payloads.push(word.to_string());
    }

    // Set config for owl-style output
    output.set_config(&args.url, &args.wordlist.to_string_lossy(), wordlist.len(), threads, &args.method, &status_codes, "fuzz");
    output.write_header("fuzz", &args.url, &args.wordlist.to_string_lossy(), threads)?;

    let (tx, mut rx) = mpsc::channel::<Result>(threads * 4);
    let status_codes_arc = Arc::new(status_codes);
    let blacklist_arc = Arc::new(blacklist);

    let scanned_counter = output.scanned_counter();

    let mut handles = Vec::new();
    let chunk_size = (payloads.len() + threads - 1) / threads;

    for chunk in payloads.chunks(chunk_size) {
        let scanner = scanner.clone();
        let tx = tx.clone();
        let chunk = chunk.to_vec();
        let base_url = args.url.clone();
        let marker = args.fuzz_marker.clone();
        let status_codes = status_codes_arc.clone();
        let blacklist = blacklist_arc.clone();
        let scanned = scanned_counter.clone();

        handles.push(tokio::spawn(async move {
            for payload in chunk {
                scanned.fetch_add(1, Ordering::Relaxed);
                let url = base_url.replace(&marker, &payload);
                
                if let Ok(mut result) = scanner.scan_url(&url, None).await {
                    let show = status_codes.contains(&result.status) && !blacklist.contains(&result.status);
                    
                    if show {
                        result.path = url;
                        result.mode = ScanMode::Fuzz;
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