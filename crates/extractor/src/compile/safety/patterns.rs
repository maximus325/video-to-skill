//! Secret and fetch-exec detection: the regex layer.
//!
//! Motivated by a security audit finding (Snyk HIGH W007): steps are
//! transcribed "verbatim from pixels", so a credential visible on
//! screen in the source video would otherwise be compiled straight
//! into an installed skill. The walk over the IR lives in the parent
//! module; this file only decides whether a given string is dangerous.

use anyhow::Result;
use regex::Regex;

use super::injection::Injection;

/// Secret classes scanned wherever video-derived text lands.
const SECRET_CLASSES: &[(&str, &str)] = &[
    ("aws access key id", r"\bAKIA[0-9A-Z]{16}\b"),
    ("github token", r"\bgh[pousr]_[A-Za-z0-9]{20,}\b"),
    ("slack token", r"\bxox[baprs]-[A-Za-z0-9-]{10,}"),
    ("openai-style api key", r"\bsk-[A-Za-z0-9_-]{20,}\b"),
    ("stripe live key", r"\b[srp]k_live_[0-9A-Za-z]{16,}\b"),
    ("google api key", r"\bAIza[0-9A-Za-z_-]{35}\b"),
    ("gitlab token", r"\bglpat-[A-Za-z0-9_-]{16,}\b"),
    ("npm token", r"\bnpm_[A-Za-z0-9]{30,}\b"),
    (
        "sendgrid key",
        r"\bSG\.[A-Za-z0-9_-]{16,}\.[A-Za-z0-9_-]{16,}\b",
    ),
    (
        "json web token",
        r"\beyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\b",
    ),
    ("private key block", r"-----BEGIN .*PRIVATE KEY-----"),
    (
        "bearer token",
        r"(?i)\bbearer\s+[A-Za-z0-9._~+/-]{20,}={0,2}",
    ),
    // postgres://user:hunter2@host — credentials inside a URL
    (
        "credentials in a url",
        r"\b[a-zA-Z][a-zA-Z0-9+.-]*://[^\s/:@]+:[^\s/@]{4,}@",
    ),
];

/// Quoted credential assignment, e.g. `password = "hunter2hunter2"`.
/// The value is captured so redaction placeholders can be exempted.
const QUOTED_ASSIGNMENT: &str = r#"(?i)\b(?:password|passwd|secret|api[_-]?key|token|access[_-]?key)\s*[=:]\s*['"]([^'"]{8,})['"]"#;

/// Bare assignment, e.g. `export API_KEY=AbC123...`. Prose like
/// "token: see the docs" must not match, so the value has to look like
/// a credential: long, unbroken, and mixing letters with digits.
const BARE_ASSIGNMENT: &str = r"(?i)\b(?:password|passwd|secret|api[_-]?key|token|access[_-]?key)\s*[=:]\s*([A-Za-z0-9_\-./+]{12,})";

/// A download whose output is fed to an interpreter, with or without a
/// privilege-raising prefix before that interpreter.
const FETCH_EXEC: &str =
    r"(?:curl|wget)[^|;\n]*\|\s*(?:sudo\s+(?:-\S+\s+)*)?(?:sh|bash|zsh|python[0-9.]*)\b";

pub(super) struct Patterns {
    secrets: Vec<(&'static str, Regex)>,
    quoted: Regex,
    bare: Regex,
    pub(super) fetch_exec: Regex,
    pub(super) injection: Injection,
}

impl Patterns {
    pub(super) fn new() -> Result<Self> {
        let mut secrets = Vec::with_capacity(SECRET_CLASSES.len());
        for &(class, pattern) in SECRET_CLASSES {
            secrets.push((class, Regex::new(pattern)?));
        }
        Ok(Self {
            secrets,
            quoted: Regex::new(QUOTED_ASSIGNMENT)?,
            bare: Regex::new(BARE_ASSIGNMENT)?,
            fetch_exec: Regex::new(FETCH_EXEC)?,
            injection: Injection::new()?,
        })
    }

    /// The class and truncated snippet of the first secret in `text`.
    pub(super) fn find_secret(&self, text: &str) -> Option<(&'static str, String)> {
        for (class, regex) in &self.secrets {
            if let Some(found) = regex.find(text) {
                return Some((class, truncate(found.as_str())));
            }
        }
        for regex in [&self.quoted, &self.bare] {
            let hit = regex
                .captures_iter(text)
                .find(|caps| !is_placeholder(&caps[1]) && looks_secret(&caps[1]));
            if let Some(caps) = hit {
                return Some(("credential assignment", truncate(&caps[0])));
            }
        }
        None
    }
}

/// `<REDACTED-…>`-style placeholders are the *fix* for a flagged
/// secret and must never themselves be flagged.
fn is_placeholder(value: &str) -> bool {
    let trimmed = value.trim();
    (trimmed.starts_with('<') && trimmed.ends_with('>'))
        || (trimmed.starts_with("${") && trimmed.ends_with('}'))
        || trimmed.contains("REDACTED")
}

/// A quoted value is taken at face value; a bare one must mix letters
/// and digits before it is called a credential, so that documentation
/// like `api_key: your_api_key_here` compiles.
fn looks_secret(value: &str) -> bool {
    let has_digit = value.chars().any(|c| c.is_ascii_digit());
    let has_alpha = value.chars().any(|c| c.is_ascii_alphabetic());
    has_digit && has_alpha || value.len() >= 8 && !value.contains('_') && !has_alpha
}

/// First six characters of a match plus an ellipsis: enough to locate
/// the offending text without echoing the secret back in full.
pub(super) fn truncate(matched: &str) -> String {
    let head: String = matched.chars().take(6).collect();
    if head.len() < matched.len() {
        format!("{head}…")
    } else {
        head
    }
}
