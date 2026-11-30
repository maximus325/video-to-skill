//! Seatbelt profile generation for macOS `sandbox-exec`.
//!
//! Pure: a `Confinement` in, SBPL text out, so the policy is unit-tested
//! without executing anything. Verification executes commands transcribed
//! from an untrusted video. Those commands get no network and no writes
//! outside the throwaway workspace. The user's home directory is denied
//! as a whole — the profile never names individual files inside it — and
//! only the workspace plus a short list of OS runtime roots are granted
//! back. SBPL is last-match-wins: runtime-root allows come first, the
//! home denial next, and the workspace and temp grants last.

use std::fmt::Write as _;
use std::path::Path;

use anyhow::{bail, Result};

/// OS locations a process may read so the dynamic linker, frameworks, and
/// a system toolchain can start. The home directory is not in this list,
/// and neither is the host temp tree: scratch space is `c.tmp` only.
const RUNTIME_READ_ROOTS: &[&str] = &[
    "/usr",
    "/bin",
    "/sbin",
    "/System",
    "/opt",
    "/private/var/db/dyld",
    "/Library/Frameworks",
    "/Library/Fonts",
];

/// Single nodes a process may read, without granting anything underneath.
///
/// `/` is the directory inode libsystem reads while a process starts.
/// A deny-default profile that cannot read that inode aborts the command
/// with SIGABRT (exit 134) before the program runs. It is not a subpath
/// grant, so `/Users` and the rest of the disk stay closed.
///
/// `/tmp` is a symlink to `/private/tmp`. libsystem reads the symlink
/// node itself. The directory it points at is not granted here.
///
/// `/private/var/select/sh` is the symlink `/bin/sh` reads on macOS 10.15
/// and later to re-exec the selected shell (usually `/bin/bash`, which
/// is already covered by `/bin`).
const RUNTIME_READ_LITERALS: &[&str] = &["/", "/tmp", "/private/var/select/sh"];

/// Nodes a process may stat, without granting the directory contents.
/// `/private/tmp` is the target of the `/tmp` symlink. The command's own
/// scratch directory is `c.tmp`, granted later.
const RUNTIME_STAT_LITERALS: &[&str] = &["/private", "/private/tmp", "/var", "/private/var"];

/// Character devices a normal program may read and write.
const RUNTIME_DEVICES: &[&str] = &[
    "/dev/null",
    "/dev/zero",
    "/dev/random",
    "/dev/urandom",
    "/dev/tty",
    "/dev/stdout",
    "/dev/stderr",
    "/dev/dtracehelper",
    "/dev/autofs_nowait",
];

/// What the sandboxed command may touch.
#[derive(Debug, Clone, Copy)]
pub struct Confinement<'a> {
    /// The throwaway verification workspace — the only host tree granted
    /// for both reading and writing, even when it lives under `$HOME`.
    pub workspace: &'a Path,
    /// The user's home directory. Denied as a whole.
    pub home: &'a Path,
    /// Temp dir, writable because toolchains stage files there.
    pub tmp: &'a Path,
}

/// Render the seatbelt profile for `c`.
pub fn seatbelt_profile(c: &Confinement) -> Result<String> {
    for (label, path) in [
        ("workspace", c.workspace),
        ("home", c.home),
        ("temp dir", c.tmp),
    ] {
        if !path.is_absolute() {
            bail!("{label} must be an absolute path, got {}", path.display());
        }
    }

    let mut p = String::from("(version 1)\n(deny default)\n\n");

    p.push_str("; the command must be able to start and fork\n");
    p.push_str("(allow process-exec)\n(allow process-fork)\n");
    p.push_str("(allow signal (target self))\n");
    p.push_str("(allow sysctl-read)\n(allow mach-lookup)\n(allow ipc-posix-shm)\n\n");

    p.push_str("; metadata walks and OS runtime roots, before the home denial\n");
    p.push_str("(allow file-read-metadata)\n");
    for root in RUNTIME_READ_ROOTS {
        writeln!(p, "(allow file-read* (subpath {}))", sbpl(Path::new(root))?)?;
    }
    for node in RUNTIME_READ_LITERALS {
        writeln!(p, "(allow file-read* (literal {}))", sbpl(Path::new(node))?)?;
    }
    for node in RUNTIME_STAT_LITERALS {
        writeln!(
            p,
            "(allow file-read-metadata (literal {}))",
            sbpl(Path::new(node))?
        )?;
    }
    for dev in RUNTIME_DEVICES {
        writeln!(
            p,
            "(allow file-read* file-write-data file-ioctl (literal {}))",
            sbpl(Path::new(dev))?
        )?;
    }

    p.push_str("\n; home is closed after the runtime allows, so a home under\n");
    p.push_str("; a runtime root is not reopened by a later broad allow\n");
    writeln!(p, "(deny file-read* (subpath {}))", sbpl(c.home)?)?;
    writeln!(p, "(deny file-write* (subpath {}))", sbpl(c.home)?)?;

    p.push_str("\n; the throwaway workspace and its temp dir, granted last\n");
    writeln!(p, "(allow file-read* (subpath {}))", sbpl(c.tmp)?)?;
    writeln!(p, "(allow file-write* (subpath {}))", sbpl(c.tmp)?)?;
    writeln!(p, "(allow file-read* (subpath {}))", sbpl(c.workspace)?)?;
    writeln!(p, "(allow file-write* (subpath {}))", sbpl(c.workspace)?)?;

    p.push_str("\n; nothing read in here can leave the machine\n(deny network*)\n");
    Ok(p)
}

/// Quote a path as an SBPL string literal. A path containing a quote or
/// a backslash must not be able to terminate the literal and inject
/// policy — this is the sandbox's own injection boundary.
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
