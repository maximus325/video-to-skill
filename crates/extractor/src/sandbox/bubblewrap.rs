//! Bubblewrap (`bwrap`) confinement for Linux.
//!
//! The same allowlist the seatbelt profile expresses on macOS: no
//! network, and the only writable trees are the work directory and a
//! private temporary directory. Operating-system directories needed to
//! start a program are mounted read-only. The user's home directory is
//! not mounted, so it is not visible.
//!
//! Pure argv construction so the policy is unit-tested without `bwrap`
//! installed. Mounts are applied in argv order, so a work directory that
//! lives under a read-only system root is bound afterwards and stays
//! writable.

use std::path::Path;

use anyhow::{bail, Result};

use super::profile::Confinement;

/// Build the `bwrap` argv (excluding the `bwrap` program name itself)
/// that runs `command` under confinement.
pub fn bwrap_args(c: &Confinement, command: &[String]) -> Result<Vec<String>> {
    if command.is_empty() {
        bail!("no command given to run under the sandbox");
    }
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
    let text = |p: &Path| -> Result<String> {
        p.to_str()
            .map(ToOwned::to_owned)
            .ok_or_else(|| anyhow::anyhow!("path is not valid UTF-8: {}", p.display()))
    };

    let workspace = text(c.workspace)?;
    let tmp = text(c.tmp)?;
    let mut args = vec![
        "--unshare-net".to_string(),
        "--unshare-ipc".to_string(),
        "--unshare-uts".to_string(),
        "--die-with-parent".to_string(),
        "--new-session".to_string(),
        "--clearenv".to_string(),
    ];
    for (name, value) in minimal_env(&workspace, &tmp) {
        args.push("--setenv".to_string());
        args.push(name);
        args.push(value);
    }
    for path in c.system_reads {
        let rendered = text(path)?;
        args.push("--ro-bind".to_string());
        args.push(rendered.clone());
        args.push(rendered);
    }
    // A merged /usr keeps /bin and /lib as symlinks. The read-only bind
    // follows them to /usr, so recreate the links or /bin/sh is missing.
    for (link, target) in merged_usr_links() {
        args.push("--symlink".to_string());
        args.push(target);
        args.push(link);
    }
    args.extend(
        ["--dev", "/dev", "--proc", "/proc", "--bind"]
            .into_iter()
            .map(ToOwned::to_owned),
    );
    args.push(tmp.clone());
    args.push(tmp);
    args.push("--bind".to_string());
    args.push(workspace.clone());
    args.push(workspace.clone());
    args.push("--chdir".to_string());
    args.push(workspace);
    args.push("--".to_string());
    args.extend(command.iter().cloned());
    Ok(args)
}

fn merged_usr_links() -> Vec<(String, String)> {
    let mut links = Vec::new();
    for name in ["/bin", "/sbin", "/lib", "/lib64"] {
        let path = Path::new(name);
        if path.is_symlink() {
            if let Ok(target) = path.read_link() {
                links.push((name.to_string(), target.to_string_lossy().into_owned()));
            }
        }
    }
    links
}

fn minimal_env(workspace: &str, tmp: &str) -> Vec<(String, String)> {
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
    vec![
        ("PATH".to_string(), path),
        ("HOME".to_string(), workspace.to_string()),
        ("TMPDIR".to_string(), tmp.to_string()),
        ("LANG".to_string(), "C.UTF-8".to_string()),
        ("LC_ALL".to_string(), "C.UTF-8".to_string()),
    ]
}

#[cfg(test)]
#[cfg(unix)]
mod tests {
    use super::*;

    fn args() -> Vec<String> {
        bwrap_args(
            &Confinement {
                workspace: Path::new("/tmp/ws"),
                tmp: Path::new("/tmp/vts-private"),
                system_reads: &[Path::new("/usr"), Path::new("/lib")],
            },
            &["sh".to_string(), "-c".to_string(), "echo hi".to_string()],
        )
        .unwrap()
    }

    fn index_of(args: &[String], needle: &str) -> usize {
        args.iter().position(|a| a == needle).expect(needle)
    }

    #[test]
    fn network_is_unshared_and_the_environment_is_replaced() {
        let a = args();
        assert!(a.contains(&"--unshare-net".to_string()));
        assert!(a.contains(&"--clearenv".to_string()));
        let home = index_of(&a, "HOME");
        assert_eq!(a[home - 1], "--setenv");
        assert_eq!(a[home + 1], "/tmp/ws");
    }

    #[test]
    fn system_roots_are_read_only_and_the_work_trees_are_writable() {
        let a = args();
        let ro = index_of(&a, "--ro-bind");
        assert_eq!(a[ro + 1], "/usr");
        assert_eq!(a[ro + 2], "/usr");
        assert!(!a.windows(3).any(|w| w[0] == "--ro-bind" && w[1] == "/"));
        assert!(a.windows(3).any(|w| w == ["--bind", "/tmp/ws", "/tmp/ws"]));
        assert!(a
            .windows(3)
            .any(|w| w == ["--bind", "/tmp/vts-private", "/tmp/vts-private"]));
    }

    #[test]
    fn the_workspace_bind_follows_the_read_only_roots() {
        let a = args();
        let ro = index_of(&a, "--ro-bind");
        let ws = a
            .windows(2)
            .position(|w| w[0] == "--bind" && w[1] == "/tmp/ws")
            .expect("workspace bind");
        assert!(
            ws > ro,
            "workspace bind must come after the read-only roots"
        );
    }

    #[test]
    fn the_command_follows_a_double_dash() {
        let a = args();
        let sep = index_of(&a, "--");
        assert_eq!(&a[sep + 1..], &["sh", "-c", "echo hi"]);
    }

    #[test]
    fn an_empty_command_is_refused() {
        let err = bwrap_args(
            &Confinement {
                workspace: Path::new("/tmp/ws"),
                tmp: Path::new("/tmp/vts-private"),
                system_reads: &[],
            },
            &[],
        )
        .unwrap_err();
        assert!(err.to_string().contains("no command"));
    }

    #[test]
    fn relative_paths_are_refused() {
        let err = bwrap_args(
            &Confinement {
                workspace: Path::new("ws"),
                tmp: Path::new("/tmp"),
                system_reads: &[],
            },
            &["sh".to_string()],
        )
        .unwrap_err();
        assert!(err
            .to_string()
            .contains("workspace must be an absolute path"));
    }
}
