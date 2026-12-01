//! Seatbelt profile generation for macOS `sandbox-exec`.
//!
//! Pure: a `Confinement` in, SBPL text out, so the policy is unit-tested
//! without executing anything. The policy is an allowlist. A command may
//! read and write its work directory and a private temporary directory,
//! and it may read the operating-system directories needed to start a
//! program. Nothing else is visible, including the user's home directory.
//! The profile does not name individual files to hide.

use std::fmt::Write as _;
use std::path::Path;

use anyhow::{bail, Result};

/// Character devices a normal program may write to.
const WRITABLE_DEVICES: &[&str] = &[
    "/dev/null",
    "/dev/zero",
    "/dev/random",
    "/dev/urandom",
    "/dev/tty",
    "/dev/stdout",
    "/dev/stderr",
    "/dev/dtracehelper",
];

/// What the sandboxed command may touch.
#[derive(Debug, Clone, Copy)]
pub struct Confinement<'a> {
    /// The throwaway verification workspace. Read-write.
    pub workspace: &'a Path,
    /// A private temporary directory. Read-write.
    pub tmp: &'a Path,
    /// Operating-system directories the process may read so it can start.
    /// The caller's home directory is never included.
    pub system_reads: &'a [&'a Path],
}

/// Render the seatbelt profile for `c`.
pub fn seatbelt_profile(c: &Confinement) -> Result<String> {
    for (label, path) in [("workspace", c.workspace), ("temp dir", c.tmp)] {
        if !path.is_absolute() {
            bail!("{label} must be an absolute path, got {}", path.display());
        }
    }
    for path in c.system_reads {
        if !path.is_absolute() {
            bail!("system read path must be absolute, got {}", path.display());
        }
    }

    let mut p = String::from("(version 1)\n(deny default)\n\n");

    p.push_str("; the command must be able to start and fork\n");
    p.push_str("(allow process-exec)\n(allow process-fork)\n");
    p.push_str("(allow signal (target self))\n");
    p.push_str("(allow sysctl-read)\n(allow mach-lookup)\n(allow ipc-posix-shm)\n\n");

    p.push_str("; reads: the work directory, the private temp dir, and OS roots\n");
    writeln!(p, "(allow file-read* (subpath {}))", sbpl(c.workspace)?)?;
    writeln!(p, "(allow file-read* (subpath {}))", sbpl(c.tmp)?)?;
    for path in c.system_reads {
        writeln!(p, "(allow file-read* (subpath {}))", sbpl(path)?)?;
    }

    p.push_str("\n; writes: the work directory and the private temp dir only\n");
    writeln!(p, "(allow file-write* (subpath {}))", sbpl(c.workspace)?)?;
    writeln!(p, "(allow file-write* (subpath {}))", sbpl(c.tmp)?)?;
    for dev in WRITABLE_DEVICES {
        writeln!(
            p,
            "(allow file-write-data file-ioctl (literal {}))",
            sbpl(Path::new(dev))?
        )?;
    }

    p.push_str("\n; nothing read in here can leave the machine\n(deny network*)\n");
    Ok(p)
}

/// Quote a path as an SBPL string literal. A path containing a quote or
/// a backslash must not be able to terminate the literal and inject
/// policy. This is the sandbox's own injection boundary.
fn sbpl(path: &Path) -> Result<String> {
    let Some(text) = path.to_str() else {
        bail!("path is not valid UTF-8: {}", path.display());
    };
    if text.contains('\n') || text.contains('\r') {
        bail!("path contains a newline, refusing to build a profile: {text}");
    }
    let escaped = text.replace('\\', r"\\").replace('"', "\\\"");
    Ok(format!("\"{escaped}\""))
}

#[cfg(test)]
#[cfg(unix)] // the fixtures below are Unix absolute paths
mod tests {
    use super::*;

    fn profile() -> String {
        seatbelt_profile(&Confinement {
            workspace: Path::new("/tmp/ws"),
            tmp: Path::new("/tmp/vts-private"),
            system_reads: &[Path::new("/usr"), Path::new("/bin")],
        })
        .unwrap()
    }

    #[test]
    fn denies_by_default_and_denies_network() {
        let p = profile();
        assert!(p.contains("(deny default)"));
        assert!(p.contains("(deny network*)"));
        assert!(!p.contains("(allow network"));
    }

    #[test]
    fn only_the_workspace_and_temp_are_writable_trees() {
        let p = profile();
        assert!(p.contains(r#"(allow file-write* (subpath "/tmp/ws"))"#));
        assert!(p.contains(r#"(allow file-write* (subpath "/tmp/vts-private"))"#));
        assert!(!p.contains(r#"(allow file-write* (subpath "/usr"))"#));
        assert!(!p.contains(r#"(allow file-write* (subpath "/"))"#));
    }

    #[test]
    fn reads_are_the_work_trees_and_the_named_system_roots() {
        let p = profile();
        assert!(p.contains(r#"(allow file-read* (subpath "/tmp/ws"))"#));
        assert!(p.contains(r#"(allow file-read* (subpath "/tmp/vts-private"))"#));
        assert!(p.contains(r#"(allow file-read* (subpath "/usr"))"#));
        assert!(p.contains(r#"(allow file-read* (subpath "/bin"))"#));
        assert!(!p.contains("(allow file-read* file-read-metadata)"));
        assert!(!p.contains("(allow file-read* (subpath \"/\"))"));
    }

    #[test]
    fn relative_paths_are_refused() {
        let err = seatbelt_profile(&Confinement {
            workspace: Path::new("relative/ws"),
            tmp: Path::new("/tmp"),
            system_reads: &[],
        })
        .unwrap_err();
        assert!(err
            .to_string()
            .contains("workspace must be an absolute path"));
    }

    #[test]
    fn quotes_in_paths_cannot_escape_the_literal() {
        let p = seatbelt_profile(&Confinement {
            workspace: Path::new(r#"/tmp/we"ird"#),
            tmp: Path::new("/tmp"),
            system_reads: &[],
        })
        .unwrap();
        assert!(p.contains(r#"(allow file-write* (subpath "/tmp/we\"ird"))"#));
    }

    #[test]
    fn newlines_in_paths_are_refused() {
        let err = seatbelt_profile(&Confinement {
            workspace: Path::new("/tmp/a\n(allow network*)"),
            tmp: Path::new("/tmp"),
            system_reads: &[],
        })
        .unwrap_err();
        assert!(err.to_string().contains("newline"));
    }
}
