use anyhow::Result;
use lcc_transcode::{Transcoder, batch, opus::Opus};

use crate::cli::Cli;

pub fn run(cli: Cli) -> Result<()> {
    let transcoder = Opus::default();

    if cli.input.is_dir() {
        batch(&transcoder, &cli.input, &cli.output)
    } else {
        transcoder.transcode(&cli.input, &cli.output)
    }
}
