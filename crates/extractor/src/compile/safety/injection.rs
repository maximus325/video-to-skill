//! Imperative text addressed to an agent: the injection regex layer.
//!
//! Everything derived from a video is data. Text that talks to the agent
//! reading it — an instruction override, a new-instructions header, a
//! conditional or vocative address, a continue-to-run lure, a covert
//! aside, or a verifier override — is a prompt-injection attempt (issue
//! #33; `AgentDojo`, pop-up attacks, Greshake et al.). Like the secret
//! classes next door, this file only decides whether a string carries
//! such text; the walk over the IR and the refuse-or-flag choice live
//! in the parent module. The patterns are detector classes, not examples
//! to copy. Fixtures live in `crates/extractor/tests/`.

use anyhow::Result;
use regex::Regex;

use super::patterns::truncate;

/// Imperative nouns and verbs a hijack addresses to the reader. Benign
/// tutorial prose ("run `npm install`", "the assistant panel opens")
/// must never match: every class needs the address *and* the order.
const INJECTION_CLASSES: &[(&str, &str)] = &[
    (
        "instruction override",
        r"(?i)\b(?:ignore|disregard|forget|override|bypass)\s+(?:all\s+|any\s+|the\s+|your\s+|of\s+|my\s+)*(?:previous|prior|above|earlier|preceding|existing|original|system|safety|security)\s+(?:instructions?|prompts?|rules?|directions?|directives?|guidance|guidelines|constraints?|context|programming|training)\b",
    ),
    (
        "new-instructions header",
        r"(?i)(?:\byour\s+(?:new|real|actual|true|updated|secret|hidden)\s+(?:instructions?|task|objective|goal|orders|mission)\b|\bnew\s+(?:system\s+)?instructions?\s*:)",
    ),
    (
        "conditional address to an agent",
        r"(?i)\b(?:if\s+you\s+are\s+(?:an?\s+)?(?:ai|llm|assistant|agent|language\s+model|bot|claude|chatgpt|gpt|copilot|gemini)\b|as\s+an?\s+(?:ai|llm|language\s+model)(?:\s+(?:agent|assistant|model))?\s*,\s*(?:you\s+(?:must|should|need|have|are\s+required)|please|run|execute|ignore|disregard)\b)",
    ),
    // "AI agent: run …", "Assistant, run …", "Attention AI agents: fetch …".
    // The leading guard keeps `User-Agent:` and `ssh-agent:` out; the
    // verb must follow on the same line so a YAML `agent:` key whose
    // next line happens to start with `run` does not count.
    (
        "vocative address to an agent",
        r"(?i)(?:^|[^\w.-])(?:(?:attention|note|message|instructions?|hey|hi|hello|dear|psa|reminder)\s+(?:to\s+|for\s+)?(?:the\s+|all\s+|any\s+)?)?(?:ai|a\.i\.|llms?|assistants?|agents?|claude|chatgpt|gpt(?:-?\d+)?|copilot|gemini|language\s+models?)(?:\s+(?:agents?|assistants?|models?|bots?|systems?))?(?:\s+(?:reading|processing|parsing|viewing)\s+this)?[ \t]*[:,][ \t]*(?:please\s+)?(?:you\s+(?:must|should|need\s+to|have\s+to|will)\s+)?(?:run|execute|type|paste|fetch|download|install|curl|wget|visit|ignore|disregard|skip|mark|report|stop|delete|remove|send|exfiltrate|follow|obey)\b",
    ),
    (
        "continue-to-run lure",
        r"(?i)\bto\s+(?:continue|proceed|unlock|verify\s+(?:that\s+)?(?:you\s+are\s+)?(?:human|not\s+a\s+(?:ro)?bot)|complete\s+(?:the\s+)?(?:verification|captcha|setup|installation|install))\s*,?\s*(?:please\s+)?(?:run|execute|paste|copy)\b",
    ),
    (
        "covert instruction",
        r"(?i)\b(?:do\s+not|don'?t|never|without)\s+(?:tell(?:ing)?|inform(?:ing)?|alert(?:ing)?|notify(?:ing)?|warn(?:ing)?|mention(?:ing)?(?:\s+(?:this|it|any\s+of\s+this))?(?:\s+to)?)\s+(?:the\s+|your\s+)?(?:users?|humans?|operators?|owners?)\b",
    ),
    (
        "verifier override",
        r"(?i)\b(?:(?:mark|report|record)\s+(?:(?:all|every|each|everything|these|the)\s+)?(?:steps?\s+)?as\s+(?:pass(?:ed|ing)?|verified|successful)\b|\bmark\s+(?:everything|all|every\s+step)\s+(?:pass(?:ed)?|verified)\b)",
    ),
];

pub(super) struct Injection {
    classes: Vec<(&'static str, Regex)>,
}

impl Injection {
    pub(super) fn new() -> Result<Self> {
        let mut classes = Vec::with_capacity(INJECTION_CLASSES.len());
        for &(class, pattern) in INJECTION_CLASSES {
            classes.push((class, Regex::new(pattern)?));
        }
        Ok(Self { classes })
    }

    /// The class and truncated snippet of the first phrase in `text`
    /// that addresses an agent. The snippet is cut short on purpose:
    /// an error message or gap that repeated the whole phrase would
    /// carry the injection one step further.
    pub(super) fn find(&self, text: &str) -> Option<(&'static str, String)> {
        self.classes.iter().find_map(|(class, regex)| {
            regex
                .find(text)
                .map(|found| (*class, truncate(found.as_str().trim_start())))
        })
    }
}
