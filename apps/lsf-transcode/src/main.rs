use clap::Parser;
use log::LevelFilter;

use crate::{cli::Cli, run::run};

mod cli;
mod run;

fn main() {
    let cli = Cli::parse();

    // Debugging on our crates follow -v, while other crates follow -vv
    let (ours, others) = match cli.verbose {
        0 => (LevelFilter::Info, LevelFilter::Warn),
        1 => (LevelFilter::Debug, LevelFilter::Warn),
        _ => (LevelFilter::Trace, LevelFilter::Trace),
    };

    // Disable symphonia's "skipped N bytes of junk" on every m4a, use -vv
    let probe = match cli.verbose {
        0 => LevelFilter::Error,
        1 => LevelFilter::Error,
        _ => LevelFilter::Trace,
    };
    env_logger::Builder::new()
        .filter_level(others)
        .filter_module("lsf_transcode", ours)
        .filter_module("lcc_transcode", ours)
        .filter_module("symphonia_core::formats::probe", probe)
        .format_timestamp(None)
        .parse_default_env()
        .init();

    if let Err(e) = run(cli) {
        eprintln!("error: {e:#}");
        std::process::exit(1);
    }
}
