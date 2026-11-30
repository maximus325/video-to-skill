//! Deterministic benchmark media, generated on the fly: macOS `say`
//! speech for the ASR bench, ffmpeg `testsrc` + sine for the pipeline
//! bench. The narration text lives in the dev bench target
//! (`benches/speech.txt`), not in this file.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

use crate::tools::Toolchain;

/// Generate spoken narration with macOS `say`, muxed into an mp4.
/// Only meaningful on macOS — callers skip the ASR bench elsewhere.
/// `speech` is prior-transcript source for the recording, neutral
/// file-setup wording supplied by the bench target.
pub fn speech_mp4(tools: &Toolchain, dir: &Path, speech: &str) -> Result<PathBuf> {
    let aiff = dir.join("speech.aiff");
    run(
        Command::new("say").arg("-o").arg(&aiff).arg(speech),
        "generating speech with macOS `say`",
    )?;
    let mp4 = dir.join("speech.mp4");
    run(
        Command::new(&tools.ffmpeg)
            .args(["-y", "-v", "error"])
            .args(["-f", "lavfi", "-i", "color=c=black:s=320x240:r=10", "-i"])
            .arg(&aiff)
            .args(["-c:v", "mpeg4", "-c:a", "aac", "-shortest"])
            .arg(&mp4),
        "muxing generated speech into mp4",
    )?;
    Ok(mp4)
}

/// Generate a `testsrc` video with a sine audio track: 1280x720 @ 30fps
/// for `duration_secs` seconds.
pub fn testsrc_mp4(tools: &Toolchain, dir: &Path, duration_secs: u32) -> Result<PathBuf> {
    let mp4 = dir.join(format!("testsrc-{duration_secs}s.mp4"));
    let video = format!("testsrc=duration={duration_secs}:size=1280x720:rate=30");
    let audio = format!("sine=frequency=440:duration={duration_secs}");
    run(
        Command::new(&tools.ffmpeg)
            .args(["-y", "-v", "error"])
            .args(["-f", "lavfi", "-i", &video])
            .args(["-f", "lavfi", "-i", &audio])
            .args(["-c:v", "mpeg4", "-c:a", "aac", "-shortest"])
            .arg(&mp4),
        "generating the testsrc benchmark video",
    )?;
    Ok(mp4)
}

fn run(command: &mut Command, what: &str) -> Result<()> {
    let output = command.output().with_context(|| what.to_string())?;
    if !output.status.success() {
        bail!("{what} failed: {}", String::from_utf8_lossy(&output.stderr));
    }
    Ok(())
}
