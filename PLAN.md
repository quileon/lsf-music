# Plan: Opus transcoding

Reference for building the transcode feature step by step. The goal is a workspace
where library crates (`lcc-transcode`, later `lcc-lyrics`) have no clap dependency
and the binary owns all CLI types, with Cargo features gating each format.

**Status (2026-12-15): the CLI is considered done.** Its job is fast batch transcoding only. Tag
editing, cover choice, loudness measurement and lyrics belong to a separate GUI app (`lsf-tagger`).

**Workspace layout (2026-12-15):** the repo is a virtual workspace (root `Cargo.toml` has only
`[workspace]`, `members = ["apps/*", "crates/*"]`, `resolver = "3"`). Programs live in `apps/`
(`apps/lsf-transcode` = the CLI, binary `lsf-transcode`; later `apps/lsf-tagger` = the GUI), libraries
in `crates/` (`lcc-transcode`; next `lcc-metadata`). Install: `cargo install --locked --path apps/lsf-transcode`.
Planned dependency graph: `lsf-transcode -> lcc-transcode -> lcc-metadata <- lsf-tagger`. First step for
`lcc-metadata`: move the generic tag reading (FLAC/MP4 -> Vorbis-named comments + pictures) out of
`lcc-transcode/src/metadata.rs`; `lcc-transcode` keeps the Opus policy (`KEEP`, `ALIASES`, `pick_cover`,
R128). Then tag writing, then the GUI (toolkit not chosen yet).

**lcc-metadata decisions (2026-12-17):**
- `Tags::read` copies the reading code (FLAC + MP4) instead of moving it; `lcc-transcode` switches to
  `lcc-metadata` once the API is settled. `read` is faithful: keys as stored, nothing filtered, all pictures.
  Uppercasing/aliases would be an explicit `normalize()` later, never inside `read`.
- Own public types (`Tags`, `Picture`, `PictureKind { Front, Back, Other(u8) }`, `PictureFormat`), lofty stays
  internal. Fixtures live in the workspace-level `fixtures/`.
- The library format is FLAC: `Tags::write` is FLAC-only. MP4/ALAC is read-only (import; its ISRC/UPC can
  drive a MusicBrainz lookup), then converted to FLAC (lossless, audio identical). Opus files are never
  edited: they're generated from FLAC.
- `write` rejects invalid Vorbis keys (lofty would drop them silently) and skips empty values.
- Todo before tagging real files: atomic write (copy -> write tags -> rename), like the transcoder's `.part`.
- Todo for `lsf-transcode`: outputs are skipped if they exist, so tag fixes in FLAC don't reach Opus yet.
  Either re-transcode when the source is newer, or re-tag existing Opus files without re-encoding.

**Tag spec for the FLAC library (2026-12-18):** a tag is kept only if it can be fetched (MusicBrainz first;
Apple Music/Spotify as fallback for genre, ISRC, barcode), computed from the album tree, or measured from
the audio. Everything else is dropped on write, unknown tags included (no `extra` escape hatch).
- Album: `ALBUM`, `ALBUMARTIST`, `ALBUMARTISTS`, `ALBUMARTISTSORT`, `ALBUMARTISTSSORT`, `ALBUMVERSION`
  (MB disambiguation; part of Navidrome's `PID.Album`, keeps editions apart), `DATE` (release date, as
  Picard writes it), `ORIGINALDATE`, `RELEASETYPE`, `RELEASESTATUS`, `RELEASECOUNTRY`, `LABEL`,
  `CATALOGNUMBER`, `BARCODE`, `COMPILATION`, `GENRE`, `MUSICBRAINZ_ALBUMID`, `MUSICBRAINZ_ALBUMARTISTID`,
  `MUSICBRAINZ_RELEASEGROUPID`, `REPLAYGAIN_ALBUM_GAIN`/`_PEAK` (measured).
- Disc: `DISCSUBTITLE`, `MEDIA`; computed: `DISCNUMBER`, `DISCTOTAL`, `TRACKTOTAL` (tracks on this disc).
- Track: `TITLE`, `ARTIST`, `ARTISTS`, `ARTISTSORT`, `ARTISTSSORT`, `ISRC`, `MUSICBRAINZ_TRACKID`,
  `MUSICBRAINZ_RELEASETRACKID`, `MUSICBRAINZ_ARTISTID`, `REPLAYGAIN_TRACK_GAIN`/`_PEAK` (measured);
  computed: `TRACKNUMBER`.
- Dropped on purpose: `COMMENT` (free text, nothing to fetch), `R128_*` (Opus only; the transcoder derives
  them from ReplayGain), roles (`COMPOSER`, `LYRICIST`, `ARRANGER`, `MUSICBRAINZ_WORKID`; keep it simple),
  `RELEASEDATE`/recording date (only `DATE`), embedded `LYRICS`.
- Lyrics are sidecar files only (`.lrc`, `.elrc`, `.ttml`, …); the transcoder already copies them.
- Import folds aliases into the main name; if both exist the main name wins and the alias is dropped:
  `TOTALTRACKS`→`TRACKTOTAL`, `TOTALDISCS`→`DISCTOTAL`, `ORIGINALYEAR`→`ORIGINALDATE`, `YEAR`→`DATE`,
  `ALBUM ARTIST`/`ALBUM_ARTIST`→`ALBUMARTIST`, `ORGANIZATION`/`PUBLISHER`→`LABEL`,
  `MUSICBRAINZ_ALBUMCOMMENT`→`ALBUMVERSION`, `MUSICBRAINZ_ALBUMTYPE`→`RELEASETYPE`,
  `MUSICBRAINZ_ALBUMSTATUS`→`RELEASESTATUS`.
- Open: ReplayGain is kept from the file or measured (`ebur128` on the `Decoder` blocks); decide later.
- Layout idea (test on Navidrome first): `Artist/Album/` with `CD1/`, `CD2/` subfolders for multi-disc
  albums (disc art = `cover.*`/`disc*.*` in the disc folder). Library = mechanisms (takes paths), app =
  locations; cache (`~/.cache/lsf-tagger`, deletable) is kept apart from decisions (`~/.local/share/lsf-tagger`).

**CLI flattened (2026-12-15):** `lsf-transcode [-v] <input> <output>`; a directory means batch, a file means
single. The `transcode`/`opus`/`batch`/`single` subcommands and the unimplemented `metadata` stub are gone,
and the binary has no features anymore (it always enables `lcc-transcode/opus`; the library keeps its
optional `opus` feature). Steps 6-7 and the CLI code further down describe the old layout. Another
format later: `--format` (`ValueEnum`, default Opus) + `Box<dyn Transcoder>` in `run.rs`.

## Progress

- [x] 1. Create `crates/lcc-transcode`
- [x] 2. `crates/lcc-transcode/Cargo.toml` with the `opus` feature
- [x] 3. `lib.rs`: `Transcoder` trait + `batch()` (recursive walkdir, `enum Job` queue)
- [x] 4. `opus.rs`: `Opus` stub (returns `bail!` error)
- [x] 5. Root `Cargo.toml`: features + dependency
- [x] 6. `src/cli.rs`: `TranscodeCommands` + `TranscodeMode`
- [x] 7. `src/run.rs`: dispatch
- [x] 8. Build and check (both feature sets build clean; batch/single/metadata return clean errors)
- [x] 9. Fill in `Opus::transcode` (libopusenc via `opusenc`, whole-file decode, mono/stereo only, no tags yet)

## Next phase

- [x] Logging: `log` in libraries, `env_logger` in the binary, `-v`/`-vv` (`ArgAction::Count`, global).
      Our crates follow `-v`; other crates stay at Warn until `-vv`; symphonia's harmless "skipped N bytes
      of junk" (`symphonia_core::formats::probe`) only shows at `-vv`; `RUST_LOG` still overrides
- [x] Batch continues on per-file errors (`run_job`, `error!` + count, fail at the end, partial output removed)
- [x] Opus encoder (step 9), moved before tests
- [x] Tags and cover for FLAC input (`metadata.rs`): content probe with lofty, raw Vorbis comments
      filtered by the `KEEP` string whitelist (chosen against Navidrome's tag mapping), front cover
      copied as-is via `add_picture_from_memory` (description must be `None`: opusenc 0.3.1 bug)
- [x] `Pcm::decode` as an associated function, to match `Metadata::read`
- [x] Atomic output in `run_job`: transcode into `<output>.opus.part`, `fs::rename` on success,
      remove the `.part` on error. Today a killed run (Ctrl+C) leaves a half `.opus` that `batch`
      then skips forever as "already exists"
- [x] ALAC input: `.m4a` in `batch`, reject lossy codecs (AAC) in the decoder, `FileType::Mp4` arm
      in `metadata.rs` via lofty's generic `ItemKey` -> Vorbis mapping
- [x] Copy jobs: `batch` queues `Job::Copy` for lyrics sidecars (`.lrc`, `.elrc`, `.ttml`, `.srt`,
      `.yaml`, `.yml`) and folder images (`.jpg`, `.jpeg`, `.png`), same name and relative path,
      skipped if the output exists, written via `.part` + rename. Navidrome finds lyrics by audio name
      + extension (`LyricsPriority`). Left out on purpose: `.cue`/`.log` (describe the lossless files),
      `.txt`, and embedded `LYRICS`/`UNSYNCEDLYRICS` tags (one line in `KEEP` if ever wanted)
- [ ] Later idea: if the GUI tagger needs generic tag read/write, move it into an `lcc-metadata` crate;
      `lcc-transcode` keeps only the carry-over policy (`KEEP`, `ALIASES`, `pick_cover`)
- [x] ReplayGain -> R128 (RFC 7845 §5.2.1): Opus output gets `R128_TRACK_GAIN`/`R128_ALBUM_GAIN`
      (Q7.8, `(RG dB - 5) * 256`), converted RG wins over existing R128, all `REPLAYGAIN_*` dropped
      (no peaks: unreliable for lossy). Only translates tags; measuring loudness is the GUI tagger's job
- [ ] Deferred (decided 2026-12-14): cover shrinking. The CLI embeds/copies covers as they are;
      choosing and resizing covers belongs to the GUI tagger (it writes the chosen cover into the
      source file, the next transcode picks it up). If ever added here: a pure `cover::shrink(bytes,
      max_px)` (`image` crate, keep small JPEGs byte-identical) behind an `Opus` option
- [x] Stream decode -> encode: `Pcm::decode` became `Decoder::open` (probe, codec check, rate/channels/bits)
      + `next_block() -> Result<Option<&[f32]>>` (one packet, reused buffer; not an `Iterator` because the
      block borrows `self`). `opus.rs` opens first (fails early), then `write_float` per block.
      5-min stereo FLAC: peak RSS 108 MB -> 7.7 MB, output byte-identical. Manual `Debug` (format/decoder
      boxes aren't `Debug`)
- [x] Tests (`cargo test --workspace`; `-p lcc-transcode` alone skips Opus tests unless `--features opus`):
  - [x] `tests/batch.rs`: fake `Transcoder` + `tempfile` (structure, .flac filter, skip existing,
        continue on failure, partial output removed)
  - [x] `tests/metadata.rs`: fixtures from `tests/fixtures/make.sh` (Shelter tag set, covers,
        no tags, bad files)
  - [x] `tests/opus.rs`: end to end on a fixture (48 kHz, channels, duration, tags, cover)
- [x] Tag aliases in `metadata.rs`, before the `KEEP` filter: `TOTALTRACKS` -> `TRACKTOTAL`,
      `TOTALDISCS` -> `DISCTOTAL`, `ORIGINALYEAR` -> `ORIGINALDATE`, each used only when the
      preferred key is missing (files tagged by tools other than Picard write only one spelling).
      Needs a fixture with only the alternative spellings, plus a test
- `decode.rs` (always compiled): `symphonia` 0.6 (features: flac, alac, isomp4). It opens any
  supported input and yields the spec (rate, channels, bit depth) plus interleaved `f32` blocks.
  Opus *input* isn't supported by symphonia; that needs a libopus decoder later (low priority).
- `metadata.rs` (done for FLAC): `lofty` reads tags and pictures from FLAC, MP4/ALAC and Opus into
  generic items, mapped to Vorbis comment keys for Opus/FLAC output. Until then, `Comments::create()` stays empty.
- `opus.rs` (`opus` feature): `opus = ["dep:opusenc"]`, with `opusenc` built with
  `features = ["encoder-options"]`. System library `libopusenc` (installed, 0.3); it resamples internally.

`Opus::transcode`:
1. Tags and cover from `metadata.rs` go into `opusenc::Comments` (`add_string`, `add_picture_from_memory`).
2. Open the input with `decode.rs` to get the rate, channels and bits.
3. `Encoder::create_file(output, &comments, rate, channels, MappingFamily::MonoStereo)`, then
   `set_bitrate(self.bitrate_kbps * 1000)`, `set_serialno(fixed)`, `set_lsb_depth(bits)`.
4. For each decoded block, call `write_float`.
5. `drain()`.

`batch` input filter: extend from `flac` to the supported input extensions (flac, m4a, ...).

## Encoder requirements

- Opus at 128 kbps
- Same Vorbis comments as the source FLAC
- Cover art carried over (in Opus it's a base64 `METADATA_BLOCK_PICTURE` comment)
- Ogg serial: left to libopusenc (fixed serial dropped; tests don't compare hashes). Add an
  `Option<i32>` field later if byte-exact output is ever needed
- Output must be valid Opus with the same channel count and about the same duration

## Layout

```
lsf-music/
├── Cargo.toml              # binary + [workspace]
├── src/                    # main.rs, cli.rs, run.rs
└── crates/
    ├── lcc-lyrics/         # later: standalone, reusable from a GTK app
    └── lcc-transcode/
        ├── Cargo.toml      # features: opus (later flac)
        └── src/
            ├── lib.rs      # Transcoder trait + batch()
            ├── opus.rs     # #[cfg(feature = "opus")]
            └── flac.rs     # later, #[cfg(feature = "flac")]
```

Rule: library crates never depend on clap. CLI types stay in `src/cli.rs`.

## 1. Create the crate

```sh
cargo new --lib crates/lcc-transcode
```

## 2. `crates/lcc-transcode/Cargo.toml`

```toml
[package]
name = "lcc-transcode"
version = "0.1.0"
edition = "2024"

[features]
opus = []          # later: ["dep:<encoder crate>"]

[dependencies]
anyhow = "1"
```

## 3. `crates/lcc-transcode/src/lib.rs`

Flat version (one directory, no recursion):

```rust
use std::path::Path;

use anyhow::Result;

#[cfg(feature = "opus")]
pub mod opus;

/// A format that can transcode a single lossless file.
pub trait Transcoder {
    /// Extension of the output files, without the dot.
    fn extension(&self) -> &str;
    fn transcode(&self, input: &Path, output: &Path) -> Result<()>;
}

/// Transcode every file in `input_dir` into `output_dir`.
pub fn batch(t: &dyn Transcoder, input_dir: &Path, output_dir: &Path) -> Result<()> {
    std::fs::create_dir_all(output_dir)?;
    for entry in std::fs::read_dir(input_dir)? {
        let input = entry?.path();
        if !input.is_file() {
            continue;
        }
        let Some(stem) = input.file_stem() else { continue };
        let output = output_dir.join(stem).with_extension(t.extension());
        t.transcode(&input, &output)?;
    }
    Ok(())
}
```

## 4. `crates/lcc-transcode/src/opus.rs`

```rust
use std::path::Path;

use anyhow::Result;

use crate::Transcoder;

/// Opus encoder. Its settings stay private; users only get `Default`.
pub struct Opus {
    bitrate_kbps: u32,
}

impl Default for Opus {
    fn default() -> Self {
        Self { bitrate_kbps: 128 }
    }
}

impl Transcoder for Opus {
    fn extension(&self) -> &str {
        "opus"
    }

    fn transcode(&self, input: &Path, output: &Path) -> Result<()> {
        let _ = self.bitrate_kbps;
        todo!("encode {} -> {}", input.display(), output.display())
    }
}
```

## 5. Root `Cargo.toml`

```toml
[features]
default = ["opus"]
opus = ["lcc-transcode/opus"]

[dependencies]
anyhow = "1.0.104"
clap = { version = "4.6.7", features = ["derive"] }
lcc-transcode = { path = "crates/lcc-transcode", default-features = false }
```

## 6. `src/cli.rs`

```rust
#[derive(Subcommand)]
pub enum Commands {
    /// Transcode lossless files to another format.
    #[cfg(feature = "opus")]          // later: any(feature = "opus", feature = "flac")
    Transcode {
        #[command(subcommand)]
        transcode: TranscodeCommands,
    },
    /// Get and search music metadata.
    Metadata {
        #[command(subcommand)]
        metadata: MetadataCommands,
    },
}

#[derive(Subcommand)]
pub enum TranscodeCommands {
    /// Transcode to Opus.
    #[cfg(feature = "opus")]
    Opus {
        #[command(subcommand)]
        mode: TranscodeMode,
    },
}

#[derive(Subcommand)]
pub enum TranscodeMode {
    /// Transcode one file.
    Single { input: PathBuf, output: PathBuf },
    /// Transcode every file in a directory.
    Batch { input_dir: PathBuf, output_dir: PathBuf },
}
```

Delete `OpusCommands`; `TranscodeMode` replaces it.

## 7. `src/run.rs`

```rust
use anyhow::Result;

use crate::cli::*;

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        #[cfg(feature = "opus")]
        Some(Commands::Transcode { transcode }) => transcode_cmd(transcode),
        Some(Commands::Metadata { .. }) => todo!("lyrics"),
        None => Ok(()),
    }
}

#[cfg(feature = "opus")]
fn transcode_cmd(cmd: TranscodeCommands) -> Result<()> {
    use lcc_transcode::{Transcoder, batch};

    let (t, mode): (Box<dyn Transcoder>, TranscodeMode) = match cmd {
        TranscodeCommands::Opus { mode } => (Box::new(lcc_transcode::opus::Opus::default()), mode),
    };

    match mode {
        TranscodeMode::Single { input, output } => t.transcode(&input, &output),
        TranscodeMode::Batch { input_dir, output_dir } => batch(t.as_ref(), &input_dir, &output_dir),
    }
}
```

`Box<dyn Transcoder>` is there so adding FLAC is one extra match arm.

## 8. Check

```sh
cargo build
cargo build --no-default-features      # transcode should vanish
cargo run -- transcode opus --help
```

## 9. Encoder options

- **External program** (`opusenc` / `ffmpeg`) via `std::process::Command`: no Rust deps,
  takes FLAC directly, copies tags. Quickest; users must have the program installed.
- **Pure Rust**: decode with `symphonia` or `claxon`, encode with `audiopus` (libopus),
  mux with `ogg`. Self-contained, but more work (resample to 48 kHz, copy metadata).
