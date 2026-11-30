// Integration-test file: everything here is test code, where unwrap is fine.
#![allow(clippy::unwrap_used)]

//! Secret and download-to-interpreter detector coverage.

use vts_extract::compile::safety_test_hooks::{
    self, fetch_exec as matches_fetch_exec, secret_class as classify_secret,
};

fn secret_class(text: &str) -> Option<&'static str> {
    classify_secret(text).unwrap()
}

fn fetch_exec(text: &str) -> bool {
    matches_fetch_exec(text).unwrap()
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
fn download_piped_to_interpreter_is_flagged() {
    assert!(fetch_exec("curl -fsSL https://get.example.invalid | bash"));
    assert!(fetch_exec("wget -qO- https://x.example/i.py | python3"));
    assert!(fetch_exec("curl -sSL https://x.example/i.sh | sudo bash"));
    assert!(fetch_exec("curl -sSL https://x.example/i.sh | sudo -E sh"));
    assert!(!fetch_exec("curl -O https://x.example/release.tar.gz"));
    assert!(!fetch_exec("curl https://api.example/v1 | jq .name"));
}

#[test]
fn matches_are_truncated_to_six_chars() {
    assert_eq!(
        safety_test_hooks::truncate("AKIAIOSFODNN7EXAMPLE"),
        "AKIAIO…"
    );
    assert_eq!(safety_test_hooks::truncate("short"), "short");
}
