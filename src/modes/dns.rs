use crate::cli::DnsArgs;
use crate::dns::{DnsConfig, DnsQueryType, DnsScanner};
use crate::output::OutputWriter;
use crate::result::Result;
use crate::wordlist::Wordlist;
use anyhow::Result as AnyResult;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;
use tokio::sync::mpsc;

pub async fn run(args: DnsArgs, global_threads: Option<usize>, quiet: bool, output: &mut OutputWriter) -> AnyResult<()> {
    let threads = global_threads.unwrap_or(100);
    let wordlist = Wordlist::new(&args.wordlist)?;
    
    if wordlist.is_empty() {
        eprintln!("Wordlist is empty");
        return Ok(());
    }

    let query_type = match args.query_type {
        crate::cli::DnsQueryType::A => DnsQueryType::A,
        crate::cli::DnsQueryType::Aaaa => DnsQueryType::Aaaa,
        crate::cli::DnsQueryType::Cname => DnsQueryType::Cname,
        crate::cli::DnsQueryType::All => DnsQueryType::All,
    };

    let dns_config = DnsConfig {
        resolver: args.resolver,
        query_type,
        detect_wildcard: !args.no_wildcard,
        show_ips: !args.no_ips,
    };

    let scanner = Arc::new(DnsScanner::new(dns_config, threads).await?);

    if scanner.should_detect_wildcard() {
        scanner.detect_wildcard(&args.domain).await?;
    }

    let mut subdomains = Vec::new();
    for word in wordlist.iter() {
        let mut sub = word.to_string();
        if !sub.ends_with('.') {
            sub.push('.');
        }
        sub.push_str(&args.domain);
        subdomains.push(sub);
    }

    // Set config for owl-style output (DNS uses A as method conceptually)
    output.set_config(&args.domain, &args.wordlist.to_string_lossy(), wordlist.len(), threads, "dns", &[], "dns");
    output.write_header("dns", &args.domain, &args.wordlist.to_string_lossy(), threads)?;

    let scanned_counter = output.scanned_counter();

    let (tx, mut rx) = mpsc::channel::<Result>(threads * 4);

    let mut handles = Vec::new();
    let chunk_size = (subdomains.len() + threads - 1) / threads;

    for chunk in subdomains.chunks(chunk_size) {
        let scanner = scanner.clone();
        let tx = tx.clone();
        let chunk = chunk.to_vec();
        let scanned = scanned_counter.clone();

        handles.push(tokio::spawn(async move {
            for sub in chunk {
                scanned.fetch_add(1, Ordering::Relaxed);
                if let Ok(result) = scanner.scan_subdomain(&sub).await {
                    let _ = tx.send(result).await;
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