use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use log::{debug, error, info};
use walkdir::WalkDir;

pub mod decoder;
pub mod metadata;
#[cfg(feature = "opus")]
pub mod opus;

/// File extensions that will get queued by `batch` to get transcoded.
/// .m4a here is for ALAC, inputting AAC will gives an error (skipped) on `decoder.rs`.
const TRANSCODE_EXTENSIONS: &[&str] = &["flac", "m4a"];

/// File extension that will get queued by `batch` to be copied as they are.
const COPY_EXTENSIONS: &[&str] = &[
    "lrc", "elrc", "ttml", "srt", "yaml", "yml", "jpg", "jpeg", "png",
];

/// The requirement for codec to transcode a single file.
///
/// - `extension` method returns the extension of current codec.
/// - `transcode` method transcodes a single file from `input` to `output`.
pub trait Transcoder {
    fn extension(&self) -> &str;
    fn transcode(&self, input: &Path, output: &Path) -> Result<()>;
}

/// The individual job queue.
enum Job {
    Transcode { input: PathBuf, output: PathBuf },
    Copy { input: PathBuf, output: PathBuf },
}

impl Job {
    /// Returns the input path of the current job
    fn input(&self) -> &Path {
        match self {
            Job::Transcode { input, .. } => input,
            Job::Copy { input, .. } => input,
        }
    }

    /// Returns the output path of the current job
    fn output(&self) -> &Path {
        match self {
            Job::Transcode { output, .. } => output,
            Job::Copy { output, .. } => output,
        }
    }
}

/// Transcode every file in `input_dir` into `output_dir`
pub fn batch(transcoder: &dyn Transcoder, input_dir: &Path, output_dir: &Path) -> Result<()> {
    let mut jobs: Vec<Job> = Vec::new();

    // Step 1: Get all files in input_dir
    for entry in WalkDir::new(input_dir) {
        let entry = entry?;
        if entry.file_type().is_dir() {
            continue;
        }

        let input = entry.path().to_path_buf();
        let relative_path = input.strip_prefix(input_dir)?;
        let extension = input
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default();

        let job = if TRANSCODE_EXTENSIONS.contains(&extension) {
            let output = output_dir
                .join(relative_path)
                .with_extension(transcoder.extension());
            Job::Transcode { input, output }
        } else if COPY_EXTENSIONS.contains(&extension) {
            let output = output_dir.join(relative_path);
            Job::Copy { input, output }
        } else {
            continue;
        };

        if job.output().exists() {
            debug!("skip {}: already exists", job.output().display());
            continue;
        }

        jobs.push(job);
    }
    info!("{} job(s) to run", jobs.len());

    // Step 2: Run the collected jobs
    let mut failed = 0;
    for job in &jobs {
        if let Err(e) = run_job(transcoder, job) {
            error!("{e:#}");
            failed += 1;
        }
    }

    if failed > 0 {
        bail!("{failed} of {} job(s) failed", jobs.len());
    }

    Ok(())
}

fn run_job(transcoder: &dyn Transcoder, job: &Job) -> Result<()> {
    let input = job.input();
    let output = job.output();
    let output_temp = output.with_added_extension("part");

    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)?;
    }

    let result = match job {
        Job::Transcode { .. } => {
            info!("transcode {} -> {}", input.display(), output.display());
            transcoder
                .transcode(input, &output_temp)
                .with_context(|| format!("failed to transcode {}", input.display()))
        }
        Job::Copy { .. } => {
            info!("copy {} -> {}", input.display(), output.display());
            fs::copy(input, &output_temp)
                .map(|_| ())
                .with_context(|| format!("failed to copy {}", input.display()))
        }
    };

    if let Err(e) = result {
        let _ = fs::remove_file(&output_temp);
        return Err(e);
    }
    fs::rename(&output_temp, output)
        .with_context(|| format!("failed to rename {}", output_temp.display()))
}
