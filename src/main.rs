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
mod wordlist;

use clap::Parser;
use crate::cli::{Cli, Mode};
use crate::output::OutputWriter;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    let threads = cli.threads;
    let output_path = cli.output.clone();
    let format = cli.format;
    let quiet = cli.quiet;
    let verbose = cli.verbose;

    let mut output = OutputWriter::new(format, output_path, quiet)?;

    match cli.mode {
        Mode::Dir(args) => {
            crate::modes::dir::run(args, threads, quiet, verbose, &mut output).await?;
        }
        Mode::Dns(args) => {
            crate::modes::dns::run(args, threads, quiet, &mut output).await?;
        }
        Mode::Vhost(args) => {
            crate::modes::vhost::run(args, threads, quiet, &mut output).await?;
        }
        Mode::Fuzz(args) => {
            crate::modes::fuzz::run(args, threads, quiet, &mut output).await?;
        }
    }

    Ok(())
}