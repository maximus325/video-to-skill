//! Vocabulary bias for the local Whisper decoder.
//!
//! This module builds a glossary hint: the media title and, later, words
//! seen on screen. Whisper reads that hint as prior transcript tokens so
//! it can pick up spellings and names. It is not an instruction to a
//! language model and it is never sent to one.

/// Whisper's initial hint holds at most 224 tokens, and `n_max_text_ctx`
/// in `whisper.rs` keeps 64 of context; at GPT-2 BPE's ~4 characters per
/// English token this is ~40, so the glossary survives whole.
pub const MAX_PROMPT_CHARS: usize = 160;

/// Decoder vocabulary bias. The text is prior-transcript tokens for
/// Whisper, not a prompt for an LLM.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GlossaryHint {
    text: String,
}

impl GlossaryHint {
    /// The bytes Whisper's decoder should treat as prior transcript.
    #[must_use]
    pub fn as_decoder_bias(&self) -> &str {
        &self.text
    }
}

impl std::ops::Deref for GlossaryHint {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

/// The glossary hint for media called `title`, followed by `terms` worth
/// spelling right (none yet; on-screen text is to come): tidied of
/// control characters and stray whitespace, cut between words under
/// [`MAX_PROMPT_CHARS`], and punctuated as the transcript should be.
/// `None` when there is nothing to say.
#[must_use]
pub fn glossary(title: Option<&str>, terms: &[&str]) -> Option<GlossaryHint> {
    let mut text = String::new();
    if let Some(title) = title.map(clean).filter(|t| !t.is_empty()) {
        text.push_str(&title);
        if !title.ends_with(['.', '!', '?']) {
            text.push('.');
        }
    }
    let terms: Vec<String> = terms
        .iter()
        .map(|t| clean(t))
        .filter(|t| !t.is_empty())
        .collect();
    if !terms.is_empty() {
        if !text.is_empty() {
            text.push(' ');
        }
        text.push_str(&terms.join(", "));
        text.push('.');
    }
    if text.is_empty() {
        None
    } else {
        Some(GlossaryHint {
            text: limit_hint(&text),
        })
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

/// `text` cut to [`MAX_PROMPT_CHARS`] with its closing period, at the
/// last space before the cap when there is one.
fn limit_hint(text: &str) -> String {
    if text.chars().count() <= MAX_PROMPT_CHARS {
        return text.to_owned();
    }
    let head: String = text.chars().take(MAX_PROMPT_CHARS - 1).collect();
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
    fn nothing_to_say_is_no_hint() {
        assert_eq!(glossary(None, &[]), None);
        assert_eq!(glossary(Some(""), &[]), None);
        assert_eq!(glossary(Some(" \n\t "), &["", "  "]), None);
    }

    #[test]
    fn the_title_reads_as_a_sentence() {
        assert_eq!(
            glossary(Some("Learn Mac Terminal Basics"), &[]).as_deref(),
            Some("Learn Mac Terminal Basics.")
        );
        assert_eq!(
            glossary(Some("What is Rust?"), &[]).as_deref(),
            Some("What is Rust?"),
            "a title already punctuated keeps its own"
        );
    }

    #[test]
    fn terms_follow_the_title_as_a_list() {
        assert_eq!(
            glossary(Some("Bash in 100 Seconds"), &["grep", "awk"]).as_deref(),
            Some("Bash in 100 Seconds. grep, awk.")
        );
        assert_eq!(
            glossary(None, &["Neovim"]).as_deref(),
            Some("Neovim."),
            "terms alone are a hint too"
        );
    }

    #[test]
    fn whitespace_and_control_characters_are_tidied() {
        let title = "  Rust\tfor\n\nBeginners\u{0} — Part 2: \"Ownership\"  ";

        let hint = glossary(Some(title), &[]).unwrap();

        assert_eq!(
            hint.as_decoder_bias(),
            "Rust for Beginners — Part 2: \"Ownership\"."
        );
        assert!(
            !hint.as_decoder_bias().contains('\u{0}'),
            "whisper-rs panics on a NUL byte"
        );
    }

    #[test]
    fn a_long_title_is_cut_at_a_word_boundary_under_the_cap() {
        let title = "Débuter avec Rust ".repeat(40);

        let hint = glossary(Some(&title), &[]).unwrap();
        let text = hint.as_decoder_bias();

        assert!(
            text.chars().count() <= MAX_PROMPT_CHARS,
            "{} chars: {text}",
            text.chars().count()
        );
        let kept = text.strip_suffix('.').unwrap();
        assert!(title.starts_with(kept), "{text}");
        assert!(
            title[kept.len()..].starts_with(' '),
            "cut between words: {text}"
        );
        assert!(text.chars().count() > MAX_PROMPT_CHARS / 2, "{text}");
    }

    #[test]
    fn a_single_overlong_word_is_cut_hard() {
        let title = "x".repeat(MAX_PROMPT_CHARS * 2);

        let hint = glossary(Some(&title), &[]).unwrap();

        assert_eq!(hint.as_decoder_bias().chars().count(), MAX_PROMPT_CHARS);
    }
}
