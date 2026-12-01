//! The initial-context hint for the local speech recognizer.
//!
//! Whisper reads this text as the transcript so far, so a short hint
//! carrying the media title (and, later, words seen on screen) helps it
//! spell names. This builds that recognizer hint. It is not an agent
//! instruction, and it is not shown to the user.

/// The recognizer keeps a small initial-context window. 224 tokens is
/// the model limit, and `n_max_text_ctx` in `whisper.rs` keeps 64 of
/// context; at GPT-2 BPE's ~4 characters per English token this is ~40,
/// so the hint survives whole.
pub const MAX_ASR_HINT_CHARS: usize = 160;

/// The recognizer hint for media called `title`, followed by `terms`
/// worth spelling right (none yet; on-screen text is to come). Control
/// characters and stray whitespace are removed, the hint is cut between
/// words under [`MAX_ASR_HINT_CHARS`], and it is punctuated the way the
/// transcript should be. `None` when there is nothing to say.
#[must_use]
pub fn asr_hint(title: Option<&str>, terms: &[&str]) -> Option<String> {
    let mut hint = String::new();
    if let Some(title) = title.map(clean).filter(|t| !t.is_empty()) {
        hint.push_str(&title);
        if !title.ends_with(['.', '!', '?']) {
            hint.push('.');
        }
    }
    let terms: Vec<String> = terms
        .iter()
        .map(|t| clean(t))
        .filter(|t| !t.is_empty())
        .collect();
    if !terms.is_empty() {
        if !hint.is_empty() {
            hint.push(' ');
        }
        hint.push_str(&terms.join(", "));
        hint.push('.');
    }
    if hint.is_empty() {
        None
    } else {
        Some(limit_asr_hint(&hint))
    }
}

/// Control characters dropped (a NUL would make whisper-rs panic),
/// whitespace runs collapsed to one space.
fn clean(text: &str) -> String {
    let printable: String = text
        .chars()
        .filter(|c| c.is_whitespace() || !c.is_control())
        .collect();
    printable.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Cut `hint` to [`MAX_ASR_HINT_CHARS`] on a word boundary, keeping the
/// closing period the recognizer expects.
fn limit_asr_hint(hint: &str) -> String {
    if hint.chars().count() <= MAX_ASR_HINT_CHARS {
        return hint.to_string();
    }
    let head: String = hint.chars().take(MAX_ASR_HINT_CHARS - 1).collect();
    let mut cut = match head.rfind(' ') {
        Some(space) => head[..space].to_string(),
        None => head,
    };
    while cut.ends_with([',', '.', ' ']) {
        cut.pop();
    }
    cut.push('.');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_to_say_is_no_prompt() {
        assert_eq!(asr_hint(None, &[]), None);
        assert_eq!(asr_hint(Some(""), &[]), None);
        assert_eq!(asr_hint(Some(" \n\t "), &["", "  "]), None);
    }

    #[test]
    fn the_title_reads_as_a_sentence() {
        assert_eq!(
            asr_hint(Some("Learn Mac Terminal Basics"), &[]).as_deref(),
            Some("Learn Mac Terminal Basics.")
        );
        assert_eq!(
            asr_hint(Some("What is Rust?"), &[]).as_deref(),
            Some("What is Rust?"),
            "a title already punctuated keeps its own"
        );
    }

    #[test]
    fn terms_follow_the_title_as_a_list() {
        assert_eq!(
            asr_hint(Some("Bash in 100 Seconds"), &["grep", "awk"]).as_deref(),
            Some("Bash in 100 Seconds. grep, awk.")
        );
        assert_eq!(
            asr_hint(None, &["Neovim"]).as_deref(),
            Some("Neovim."),
            "terms alone are a prompt too"
        );
    }

    #[test]
    fn whitespace_and_control_characters_are_tidied() {
        let title = "  Rust\tfor\n\nBeginners\u{0} — Part 2: \"Ownership\"  ";

        let prompt = asr_hint(Some(title), &[]).unwrap();

        assert_eq!(prompt, "Rust for Beginners — Part 2: \"Ownership\".");
        assert!(!prompt.contains('\u{0}'), "whisper-rs panics on a NUL byte");
    }

    #[test]
    fn a_long_title_is_cut_at_a_word_boundary_under_the_cap() {
        let title = "Débuter avec Rust ".repeat(40);

        let prompt = asr_hint(Some(&title), &[]).unwrap();

        assert!(
            prompt.chars().count() <= MAX_ASR_HINT_CHARS,
            "{} chars: {prompt}",
            prompt.chars().count()
        );
        let kept = prompt.strip_suffix('.').unwrap();
        assert!(title.starts_with(kept), "{prompt}");
        assert!(
            title[kept.len()..].starts_with(' '),
            "cut between words: {prompt}"
        );
        assert!(prompt.chars().count() > MAX_ASR_HINT_CHARS / 2, "{prompt}");
    }

    #[test]
    fn a_single_overlong_word_is_cut_hard() {
        let title = "x".repeat(MAX_ASR_HINT_CHARS * 2);

        let prompt = asr_hint(Some(&title), &[]).unwrap();

        assert_eq!(prompt.chars().count(), MAX_ASR_HINT_CHARS);
    }
}
