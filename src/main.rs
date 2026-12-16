mod cli;
mod dns;
mod http;
mod modes {
    pub mod dir;
    pub mod dns;
    pub mod vhost;
    pub mod fuzz;
}
mod output;
mod result;
mod update;
mod wordlist;

use clap::Parser;
use crate::cli::{Cli, Mode};
use crate::output::OutputWriter;
use crate::update::{check_update, install_update, show_update_warning};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.mode {
        Mode::Dir(args) => {
            // Check for updates before running
            if let Ok(Some(version)) = check_update().await {
                show_update_warning(&version);
            }
            
            let threads = cli.threads;
            let output_path = cli.output.clone();
            let format = cli.format;
            let quiet = cli.quiet;
            let verbose = cli.verbose;

            let mut output = OutputWriter::new(format, output_path, quiet)?;
            crate::modes::dir::run(args, threads, quiet, verbose, &mut output).await?;
        }
        Mode::Dns(args) => {
            if let Ok(Some(version)) = check_update().await {
                show_update_warning(&version);
            }
            
            let threads = cli.threads;
            let output_path = cli.output.clone();
            let format = cli.format;
            let quiet = cli.quiet;

            let mut output = OutputWriter::new(format, output_path, quiet)?;
            crate::modes::dns::run(args, threads, quiet, &mut output).await?;
        }
        Mode::Vhost(args) => {
            if let Ok(Some(version)) = check_update().await {
                show_update_warning(&version);
            }
            
            let threads = cli.threads;
            let output_path = cli.output.clone();
            let format = cli.format;
            let quiet = cli.quiet;

            let mut output = OutputWriter::new(format, output_path, quiet)?;
            crate::modes::vhost::run(args, threads, quiet, &mut output).await?;
        }
        Mode::Fuzz(args) => {
            if let Ok(Some(version)) = check_update().await {
                show_update_warning(&version);
            }
            
            let threads = cli.threads;
            let output_path = cli.output.clone();
            let format = cli.format;
            let quiet = cli.quiet;

            let mut output = OutputWriter::new(format, output_path, quiet)?;
            crate::modes::fuzz::run(args, threads, quiet, &mut output).await?;
        }
        Mode::Update(args) => {
            if args.install {
                install_update().await?;
            } else if args.check {
                if let Ok(Some(version)) = check_update().await {
                    println!("New version available: {} (current: {})", version, env!("CARGO_PKG_VERSION"));
                } else {
                    println!("Already up to date (version {})", env!("CARGO_PKG_VERSION"));
                }
            } else {
                // Default: check and install
                install_update().await?;
            }
        }
    }

    Ok(())
}