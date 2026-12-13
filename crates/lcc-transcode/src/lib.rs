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
/// .m4a here is for ALAC, inputting AAC will gives an error on `decoder.rs`.
const TRANSCODE_EXTENSIONS: &[&str] = &["flac", "m4a"];

/// The requirement for codec to transcode a single file.
///
/// - `extension` method returns the extension of current codec.
/// - `transcode` method transcodes a single file from `input` to `output`.
pub trait Transcoder {
    fn extension(&self) -> &str;
    fn transcode(&self, input: &Path, output: &Path) -> Result<()>;
}

/// The individual job queue.
#[allow(dead_code)]
enum Job {
    Transcode { input: PathBuf, output: PathBuf },
    Copy { input: PathBuf, output: PathBuf },
}

/// Transcode every file in `input_dir` into `output_dir`
pub fn batch(t: &dyn Transcoder, input_dir: &Path, output_dir: &Path) -> Result<()> {
    let mut jobs: Vec<Job> = Vec::new();

    // Step 1: Get all files in input_dir
    for entry in WalkDir::new(input_dir) {
        let entry = entry?;
        if entry.file_type().is_dir() {
            continue;
        }

        let input = entry.path();
        if !input
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| TRANSCODE_EXTENSIONS.contains(&ext))
        {
            continue;
        }

        let output = output_dir
            .join(input.strip_prefix(input_dir)?)
            .with_extension(t.extension());
        if output.exists() {
            debug!("skip {}: already exists", output.display());
            continue;
        }

        jobs.push(Job::Transcode {
            input: input.to_path_buf(),
            output,
        });
    }
    info!("{} job(s) to run", jobs.len());

    // Step 2: Transcode collected files to output_dir
    let mut failed = 0;
    for job in &jobs {
        if let Err(e) = run_job(t, job) {
            error!("{e:#}");
            failed += 1;
        }
    }

    if failed > 0 {
        bail!("{failed} of {} job(s) failed", jobs.len());
    }

    Ok(())
}

fn run_job(t: &dyn Transcoder, job: &Job) -> Result<()> {
    match job {
        Job::Copy { input, output } => {
            if let Some(parent) = output.parent() {
                fs::create_dir_all(parent)?;
            }
            info!("copy {} -> {}", input.display(), output.display());
            fs::copy(input, output)
                .with_context(|| format!("failed to copy {}", input.display()))?;
        }
        Job::Transcode { input, output } => {
            if let Some(parent) = output.parent() {
                fs::create_dir_all(parent)?;
            }
            info!("transcode {} -> {}", input.display(), output.display());
            let output_temp = output.with_added_extension("part");
            if let Err(e) = t.transcode(input, &output_temp) {
                let _ = fs::remove_file(&output_temp);
                return Err(e.context(format!("failed to transcode {}", input.display())));
            }
            fs::rename(&output_temp, output)
                .with_context(|| format!("failed to rename {}", output_temp.display()))?;
        }
    }

    Ok(())
}
