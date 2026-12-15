use std::path::PathBuf;

use clap::{ArgAction, Parser};

/// Transcode lossless music (FLAC, ALAC) to Opus, keeping tags, cover, and folder structure
#[derive(Parser)]
#[command(arg_required_else_help = true)]
pub struct Cli {
    #[arg(short, long, action = ArgAction::Count)]
    /// Show more information of each action.
    pub verbose: u8,
    /// A lossless file, or a directory to transcode recursively.
    pub input: PathBuf,
    /// The transcoded Opus file, or the directory to mirror the input into.
    pub output: PathBuf,
}
