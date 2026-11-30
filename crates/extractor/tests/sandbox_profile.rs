//! Seatbelt policy text. The profile grants the throwaway workspace and
//! OS runtime roots, and denies the home directory as a whole.

#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::path::Path;

use vts_extract::sandbox::profile::{seatbelt_profile, Confinement};

fn profile() -> String {
    seatbelt_profile(&Confinement {
        workspace: Path::new("/tmp/ws"),
        home: Path::new("/Users/someone"),
        tmp: Path::new("/private/var/folders/xx"),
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
    assert!(p.contains(r#"(allow file-write* (subpath "/private/var/folders/xx"))"#));
    assert!(!p.contains(r#"(allow file-write* (subpath "/Users/someone"))"#));
    assert!(!p.contains(r#"(allow file-write* (subpath "/"))"#));
}

#[test]
fn home_is_unreadable_and_runtime_roots_are_granted() {
    let p = profile();
    assert!(p.contains(r#"(deny file-read* (subpath "/Users/someone"))"#));
    assert!(p.contains(r#"(deny file-write* (subpath "/Users/someone"))"#));
    assert!(p.contains(r#"(allow file-read* (subpath "/usr"))"#));
    assert!(p.contains(r#"(allow file-read* (subpath "/System"))"#));
    assert!(p.contains(r#"(allow file-read* (subpath "/bin"))"#));
    assert!(!p.contains("(allow file-read* file-read-metadata)"));
    assert!(!p.contains(r#"(allow file-read* (subpath "/tmp"))"#));
    assert!(!p.contains(r#"(allow file-read* (subpath "/private/tmp"))"#));
    assert!(p.contains(r#"(allow file-read* (literal "/"))"#));
    assert!(p.contains(r#"(allow file-read* (literal "/tmp"))"#));
    assert!(p.contains(r#"(allow file-read* (literal "/private/var/select/sh"))"#));
    assert!(p.contains(r#"(allow file-read-metadata (literal "/private/tmp"))"#));
    let runtime = p.find(r#"(allow file-read* (subpath "/usr"))"#).unwrap();
    let deny = p
        .find(r#"(deny file-read* (subpath "/Users/someone"))"#)
        .unwrap();
    assert!(
        runtime < deny,
        "runtime allows must precede the home denial"
    );
}

#[test]
fn the_workspace_grant_follows_the_home_denial() {
    let p = profile();
    let deny = p
        .find(r#"(deny file-read* (subpath "/Users/someone"))"#)
        .unwrap();
    let allow = p.find(r#"(allow file-read* (subpath "/tmp/ws"))"#).unwrap();
    assert!(
        allow > deny,
        "a workspace under home must win the last match"
    );
}

#[test]
fn relative_paths_are_refused() {
    let err = seatbelt_profile(&Confinement {
        workspace: Path::new("relative/ws"),
        home: Path::new("/Users/someone"),
        tmp: Path::new("/tmp"),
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
        home: Path::new("/Users/someone"),
        tmp: Path::new("/tmp"),
    })
    .unwrap();
    assert!(p.contains(r#"(allow file-write* (subpath "/tmp/we\"ird"))"#));
}

#[test]
fn newlines_in_paths_are_refused() {
    let err = seatbelt_profile(&Confinement {
        workspace: Path::new("/tmp/a\n(allow network*)"),
        home: Path::new("/Users/someone"),
        tmp: Path::new("/tmp"),
    })
    .unwrap_err();
    assert!(err.to_string().contains("newline"));
}
