//! OS-level confinement for executing steps transcribed from a video.
//!
//! Verification runs commands that were read off an untrusted video's
//! pixels. A protocol document asking an agent to "use a throwaway
//! workspace" is a convention, not a boundary. This module is the
//! boundary: the kernel allows the work directory and a private
//! temporary directory, allows read-only access to the operating-system
//! directories a program needs in order to start, and allows nothing
//! else. The process receives a minimal environment, not the parent's.
//!
//! Confinement is mandatory. When no mechanism is available the run is
//! refused rather than silently downgraded to an unsandboxed shell.

pub mod bubblewrap;
pub mod profile;
#[cfg(windows)]
mod windows;

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};

pub use profile::Confinement;

/// The confinement mechanism available on this machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mechanism {
    /// macOS `sandbox-exec` driven by a generated seatbelt profile.
    Seatbelt,
    /// Linux `bwrap` (bubblewrap).
    Bubblewrap,
    /// Windows Less-Privileged `AppContainer` plus a kill-on-close Job Object.
    WindowsAppContainer,
}

impl Mechanism {
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Seatbelt => "macOS seatbelt (sandbox-exec)",
            Self::Bubblewrap => "bubblewrap (bwrap)",
            Self::WindowsAppContainer => "Windows Less-Privileged AppContainer (LPAC)",
        }
    }
}

/// The mechanism this machine can use, if any.
#[must_use]
pub fn detect() -> Option<Mechanism> {
    #[cfg(windows)]
    {
        Some(Mechanism::WindowsAppContainer)
    }
    #[cfg(not(windows))]
    {
        if cfg!(target_os = "macos") && which("sandbox-exec").is_some() {
            return Some(Mechanism::Seatbelt);
        }
        which("bwrap").map(|_| Mechanism::Bubblewrap)
    }
}

/// Run `command` confined to `workspace`, returning its exit code.
///
/// Fails — rather than running the command unconfined — when no
/// sandbox mechanism is present.
pub fn run(workspace: &Path, command: &[String]) -> Result<i32> {
    if command.is_empty() {
        bail!("no command given to run under the sandbox");
    }
    let Some(mechanism) = detect() else {
        bail!(
            "no sandbox mechanism available on this machine (looked for \
             sandbox-exec on macOS, bwrap on Linux) — refusing to execute \
             video-derived commands unconfined; mark the step 'unverifiable' \
             instead"
        );
    };
    let workspace = canonicalize_workspace(workspace)?;
    let tmp = PrivateTemp::create()?;
    let roots = system_read_roots();
    let root_refs: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
    let confinement = Confinement {
        workspace: &workspace,
        tmp: &tmp.0,
        system_reads: &root_refs,
    };

    let status = match mechanism {
        Mechanism::Seatbelt => run_seatbelt(&confinement, command),
        Mechanism::Bubblewrap => run_bwrap(&confinement, command),
        #[cfg(windows)]
        Mechanism::WindowsAppContainer => windows::run(&workspace, command),
        #[cfg(not(windows))]
        Mechanism::WindowsAppContainer => {
            bail!("the Windows AppContainer backend is unavailable on this platform")
        }
    }?;
    Ok(status)
}

/// The exact policy `run` would apply, rendered for inspection — the
/// confinement is only trustworthy if a user can read it.
pub fn policy_text(workspace: &Path) -> Result<String> {
    let workspace = canonicalize_workspace(workspace)?;
    let tmp = PrivateTemp::create()?;
    let roots = system_read_roots();
    let root_refs: Vec<&Path> = roots.iter().map(PathBuf::as_path).collect();
    let c = Confinement {
        workspace: &workspace,
        tmp: &tmp.0,
        system_reads: &root_refs,
    };
    match detect() {
        #[cfg(windows)]
        Some(Mechanism::WindowsAppContainer) => windows::policy_text(&workspace),
        Some(Mechanism::Bubblewrap) => Ok(bubblewrap::bwrap_args(&c, &["<command>".into()])?
            .join(" ")
            .replace(" --", "\n  --")),
        // default to showing the seatbelt policy when nothing is
        // available, so `--print-policy` still explains the intent
        _ => profile::seatbelt_profile(&c),
    }
}

fn canonicalize_workspace(workspace: &Path) -> Result<PathBuf> {
    workspace
        .canonicalize()
        .with_context(|| format!("workspace {} does not exist", workspace.display()))
}

/// A private temporary directory removed when this value is dropped.
struct PrivateTemp(PathBuf);

impl PrivateTemp {
    fn create() -> Result<Self> {
        let seq = PROFILE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("vts-sandbox-{}-{seq}", std::process::id()));
        std::fs::create_dir_all(&path)
            .with_context(|| format!("creating private temp dir {}", path.display()))?;
        let path = path.canonicalize().unwrap_or(path);
        Ok(Self(path))
    }
}

impl Drop for PrivateTemp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Operating-system directories a program may read so it can start.
/// Only directories that exist on this machine are included, and a
/// symlink is stored as its target so the mount is a real directory.
/// The user home directory is never one of them.
fn system_read_roots() -> Vec<PathBuf> {
    let mut roots = Vec::new();
    for candidate in [
        "/usr", "/bin", "/sbin", "/lib", "/lib64", "/opt", "/System", "/etc",
    ] {
        let Ok(canonical) = Path::new(candidate).canonicalize() else {
            continue;
        };
        if canonical.is_dir() && !roots.contains(&canonical) {
            roots.push(canonical);
        }
    }
    roots
}

fn apply_minimal_env(command: &mut Command, workspace: &Path, tmp: &Path) {
    command.env_clear();
    let mut path = String::new();
    for dir in [
        "/usr/bin",
        "/bin",
        "/usr/sbin",
        "/sbin",
        "/usr/local/bin",
        "/opt/homebrew/bin",
    ] {
        if Path::new(dir).is_dir() {
            if !path.is_empty() {
                path.push(':');
            }
            path.push_str(dir);
        }
    }
    command.env("PATH", path);
    command.env("HOME", workspace);
    command.env("TMPDIR", tmp);
    command.env("LANG", "C.UTF-8");
    command.env("LC_ALL", "C.UTF-8");
}

/// Distinguishes concurrent sandboxed commands within one process, so
/// two of them never share (and delete) each other's profile file.
static PROFILE_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn run_seatbelt(c: &Confinement, command: &[String]) -> Result<i32> {
    let text = profile::seatbelt_profile(c)?;
    // The profile goes in a file rather than `-p` so a long workspace
    // path can't hit the argv limit.
    let seq = PROFILE_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = c
        .tmp
        .join(format!("vts-sandbox-{}-{seq}.sb", std::process::id()));
    std::fs::write(&path, &text)
        .with_context(|| format!("writing sandbox profile to {}", path.display()))?;
    let mut sandbox = Command::new("sandbox-exec");
    apply_minimal_env(&mut sandbox, c.workspace, c.tmp);
    let status = sandbox
        .arg("-f")
        .arg(&path)
        .args(command)
        .current_dir(c.workspace)
        .status()
        .context("running sandbox-exec");
    std::fs::remove_file(&path).ok();
    Ok(exit_code(status?))
}

fn run_bwrap(c: &Confinement, command: &[String]) -> Result<i32> {
    let args = bubblewrap::bwrap_args(c, command)?;
    let mut sandbox = Command::new("bwrap");
    apply_minimal_env(&mut sandbox, c.workspace, c.tmp);
    let status = sandbox.args(&args).status().context("running bwrap")?;
    Ok(exit_code(status))
}

/// 128 + signal is the shell convention for a signalled child; without
/// it a killed command would report success.
fn exit_code(status: std::process::ExitStatus) -> i32 {
    status.code().unwrap_or({
        #[cfg(unix)]
        {
            use std::os::unix::process::ExitStatusExt;
            status.signal().map_or(1, |s| 128 + s)
        }
        #[cfg(not(unix))]
        {
            1
        }
    })
}

#[cfg(any(not(windows), test))]
fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| is_executable(candidate))
}

#[cfg(unix)]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}

#[cfg(all(not(unix), any(not(windows), test)))]
fn is_executable(path: &Path) -> bool {
    path.is_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_command_is_refused_before_anything_runs() {
        let err = run(Path::new("/"), &[]).unwrap_err();
        assert!(err.to_string().contains("no command"));
    }

    #[test]
    fn which_finds_a_ubiquitous_binary() {
        #[cfg(unix)]
        assert!(which("sh").is_some());
        #[cfg(windows)]
        assert!(which("cmd.exe").is_some());
        assert!(which("definitely-not-a-real-binary-xyzzy").is_none());
    }

    #[test]
    fn macos_always_has_a_mechanism() {
        // sandbox-exec ships with macOS, so the primary platform can
        // never silently fall through to the refusal path. Linux is
        // deliberately not asserted: bwrap is a package, and a
        // contributor without it should see skips, not failures.
        if cfg!(target_os = "macos") {
            assert_eq!(detect(), Some(Mechanism::Seatbelt));
        }
    }
}
