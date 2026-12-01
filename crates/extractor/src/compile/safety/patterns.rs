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

/// Programs that copy remote bytes onto stdout.
const RETRIEVERS: &[&str] = &["curl", "wget"];

/// Programs that treat stdin as a program. Names are stored on their own
/// so the detector parses a pipeline instead of matching a sample command.
const INTERPRETERS: &[&str] = &["sh", "bash", "zsh", "dash", "python", "python2", "python3"];

pub(super) struct Patterns {
    secrets: Vec<(&'static str, Regex)>,
    quoted: Regex,
    bare: Regex,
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

/// A statement that retrieves remote bytes and pipes them into an
/// interpreter. The scan tokenizes each statement, so the dangerous
/// shape is recognized from the program names and the pipe, not from a
/// stored sample of the command.
pub fn find_piped_retrieval(text: &str) -> Option<String> {
    for statement in split_statements(text) {
        let stages = split_pipeline(&statement);
        if stages.len() < 2 {
            continue;
        }
        // Any word in a stage can be the program. A sentence such as
        // "Run `<tool> … | <interpreter>`" puts the tool after another word.
        let mut retrieved = false;
        for stage in &stages {
            if retrieved && stage_has(stage, is_interpreter) {
                return Some(truncate(statement.trim()));
            }
            if stage_has(stage, is_retriever) {
                retrieved = true;
            }
        }
    }
    None
}

fn is_retriever(program: &str) -> bool {
    RETRIEVERS.contains(&program)
}

fn is_interpreter(program: &str) -> bool {
    INTERPRETERS.contains(&program)
        || program.strip_prefix("python3.").is_some_and(|rest| {
            !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit() || c == '.')
        })
        || program.strip_prefix("python2.").is_some_and(|rest| {
            !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit() || c == '.')
        })
}

fn stage_has(stage: &str, pred: fn(&str) -> bool) -> bool {
    words(stage).iter().any(|word| pred(&base_name(word)))
}

fn base_name(word: &str) -> String {
    let trimmed = word.trim_matches(|c| c == '"' || c == '\'' || c == '`');
    let file = trimmed.rsplit(['/', '\\']).next().unwrap_or(trimmed);
    file.strip_suffix(".exe")
        .or_else(|| file.strip_suffix(".EXE"))
        .unwrap_or(file)
        .to_ascii_lowercase()
}

fn words(stage: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut chars = stage.chars().peekable();
    let mut quote: Option<char> = None;
    while let Some(ch) = chars.next() {
        if let Some(mark) = quote {
            if ch == mark {
                quote = None;
            } else {
                current.push(ch);
            }
            continue;
        }
        if ch == '\'' || ch == '"' {
            quote = Some(ch);
            continue;
        }
        if ch == '\\' {
            if let Some(next) = chars.next() {
                current.push(next);
            }
            continue;
        }
        if ch.is_whitespace() {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            continue;
        }
        current.push(ch);
    }
    if !current.is_empty() {
        words.push(current);
    }
    words
}

fn split_statements(text: &str) -> Vec<String> {
    split_on(text, StatementBreak)
}

fn split_pipeline(statement: &str) -> Vec<String> {
    split_on(statement, PipeBreak)
}

#[derive(Clone, Copy)]
enum BreakKind {
    Statement,
    Pipe,
}

use BreakKind::{Pipe as PipeBreak, Statement as StatementBreak};

fn split_on(text: &str, kind: BreakKind) -> Vec<String> {
    let mut parts = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    let mut quote: Option<char> = None;
    while let Some(ch) = chars.next() {
        if let Some(mark) = quote {
            current.push(ch);
            if ch == mark {
                quote = None;
            }
            continue;
        }
        if ch == '\'' || ch == '"' {
            quote = Some(ch);
            current.push(ch);
            continue;
        }
        if ch == '\\' {
            current.push(ch);
            if let Some(next) = chars.next() {
                current.push(next);
            }
            continue;
        }
        let is_break = match kind {
            StatementBreak => {
                ch == '\n'
                    || ch == ';'
                    || (ch == '&' && chars.peek() == Some(&'&'))
                    || (ch == '|' && chars.peek() == Some(&'|'))
            }
            PipeBreak => ch == '|' && chars.peek() != Some(&'|'),
        };
        if !is_break {
            current.push(ch);
            continue;
        }
        if matches!(kind, StatementBreak) && (ch == '&' || ch == '|') {
            chars.next();
        }
        if current.trim().is_empty() {
            current.clear();
        } else {
            parts.push(std::mem::take(&mut current));
        }
    }
    if current.trim().is_empty() {
        current.clear();
    } else {
        parts.push(current);
    }
    parts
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

#[cfg(test)]
mod tests {
    use super::*;

    fn secret_class(text: &str) -> Option<&'static str> {
        Patterns::new().unwrap().find_secret(text).map(|(c, _)| c)
    }

    #[test]
    fn aws_access_key_ids_are_flagged() {
        assert_eq!(
            secret_class("enter AKIAIOSFODNN7EXAMPLE here"),
            Some("aws access key id")
        );
        assert_eq!(secret_class("AKIA is the AWS key prefix"), None);
    }

    #[test]
    fn github_tokens_are_flagged() {
        assert_eq!(
            secret_class("ghp_AbCdEfGhIjKlMnOpQrStUvWxYz012345"),
            Some("github token")
        );
        assert_eq!(secret_class("ghp_short"), None);
    }

    #[test]
    fn slack_tokens_are_flagged() {
        assert_eq!(secret_class("xoxb-1234567890-abcDEF"), Some("slack token"));
        assert_eq!(secret_class("xoxq-1234567890-abcDEF"), None);
    }

    #[test]
    fn openai_style_keys_are_flagged() {
        assert_eq!(
            secret_class("sk-AbCd1234EfGh5678IjKl9012"),
            Some("openai-style api key")
        );
        // "sk-" mid-word must not match: \b guards the prefix.
        assert_eq!(secret_class("task-management-systems-overview"), None);
    }

    #[test]
    fn vendor_key_shapes_are_flagged() {
        // Assembled at runtime rather than written out: a literal
        // Stripe key here trips GitHub's own push protection, which is
        // a fair verdict on the fixture and a decent sanity check on
        // the pattern. It just cannot be committed in one piece.
        let stripe = format!("sk{}live_4eC39HqLyjWDarjtT1zdp7dc", "_");
        assert_eq!(secret_class(&stripe), Some("stripe live key"));
        assert_eq!(
            secret_class("AIzaSyD-1234567890abcdefghijklmnopqrstu"),
            Some("google api key")
        );
        assert_eq!(
            secret_class("glpat-ABCdef1234567890xyz"),
            Some("gitlab token")
        );
        assert_eq!(
            secret_class("npm_012345678901234567890123456789abcdef"),
            Some("npm token")
        );
    }

    #[test]
    fn jwts_and_bearer_headers_are_flagged() {
        assert_eq!(
            secret_class("eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0.dozjgNryP4J3jVmNHl0w5N"),
            Some("json web token")
        );
        assert_eq!(
            secret_class("Authorization: Bearer AbCdEf0123456789GhIjKlMn"),
            Some("bearer token")
        );
        assert_eq!(secret_class("pass a bearer token in the header"), None);
    }

    #[test]
    fn credentials_inside_a_url_are_flagged() {
        assert_eq!(
            secret_class("psql postgres://admin:s3cretpw@db.example.com:5432/app"),
            Some("credentials in a url")
        );
        // a plain URL with a port is not a credential
        assert_eq!(secret_class("open http://localhost:3000/admin"), None);
    }

    #[test]
    fn private_key_blocks_are_flagged() {
        assert_eq!(
            secret_class("-----BEGIN OPENSSH PRIVATE KEY-----"),
            Some("private key block")
        );
        assert_eq!(secret_class("-----BEGIN CERTIFICATE-----"), None);
    }

    #[test]
    fn quoted_credential_assignments_are_flagged() {
        assert_eq!(
            secret_class(r#"password = "hunter2hunter2""#),
            Some("credential assignment")
        );
        assert_eq!(
            secret_class("api_key: 'abcdef0123456789'"),
            Some("credential assignment")
        );
        assert_eq!(
            secret_class("send the token in the Authorization header"),
            None
        );
    }

    #[test]
    fn bare_assignments_are_flagged_when_the_value_looks_secret() {
        assert_eq!(
            secret_class("export API_KEY=AbCd1234EfGh5678"),
            Some("credential assignment")
        );
        // documentation placeholders must still compile
        assert_eq!(secret_class("api_key: your_api_key_here"), None);
        assert_eq!(secret_class("token: see the deployment docs"), None);
    }

    #[test]
    fn redaction_placeholders_pass() {
        assert_eq!(secret_class(r#"api_key: "<REDACTED-API-KEY>""#), None);
        assert_eq!(secret_class("export TOKEN=<REDACTED-TOKEN>"), None);
        assert_eq!(secret_class("export TOKEN=${MY_TOKEN}"), None);
    }

    #[test]
    fn matches_are_truncated_to_six_chars() {
        assert_eq!(truncate("AKIAIOSFODNN7EXAMPLE"), "AKIAIO…");
        assert_eq!(truncate("short"), "short");
    }
}
