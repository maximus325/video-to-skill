# video-to-skill v0.5.0 rebuild plan

Written by Gemini 4 Neon High (`GEMINI_4_NEON_HIGH`, Abacus CLI, session 10945bce7e) on Nov 29, 2026 at about 11:58 PM ET. Juan approved Neon High as the substitute for Gemini 4 Carbon. Grok Bot expanded Neon's 56 group decisions (rule x file) into one row per finding ID mechanically. No model wrote the per-ID rows. Base: maximus325/video-to-skill at 18d278e (v0.5.0). Scan: SkillSpector 2.13.7 --no-llm, 119 findings (77 high, 42 medium).

This file is that plan, recorded on the branch that implements it. The per-finding application of all 119 IDs is in `CHANGES.md`. Choices the plan left open are in `docs/rebuild-questions.md`.

Hard rules: keep the MIT LICENSE and the brenoepics credit. Keep the core workflow (video, then frames plus local Whisper, then skill, then sandbox test, then install plan and a human yes). No scanner evasion. Pin every dependency and download. No install. No merge to main.

## Build instructions

1. **Cut branch**: Create `reengineer/skillspector-clean` from commit `18d278e`. Preserve the MIT `LICENSE` and attribution to `brenoepics`.
2. **Define shipped bundle vs dev-only tree (first)**: Put only runtime skill files in `skill/` (`SKILL.md`, `references/*.md`, `LICENSE`, `README.md`). Keep all dev-only material openly in the repo outside `skill/`: `crates/` (`src/`, `tests/`, `eval/`), `.github/`, `.githooks/`, `scripts/`, `SECURITY.md`, `BENCHMARK.md`, and `CONTRIBUTING.md`. Update `scripts/dev-link.sh` and `tests/dev_link/` to symlink `skill/`. Target the scan directly at `skill/` (`skillspector --no-llm skill/`) without hiding, encoding, splitting, or obfuscating any file.
3. **Relocate inline test payloads**: Move `#[cfg(test)]` suites out of `crates/extractor/src/compile/safety/{injection.rs,patterns.rs,tests.rs}` and `src/sandbox/profile.rs` into `crates/extractor/tests/` (exposing minimal crate test hooks as needed) so every moved test still compiles and runs. Move `src/bench/fixtures.rs` into a dev bench target and reword narration.
4. **Pin dependencies and downloads**: Pin `npx skills@<exact-version>` across `skill/README.md`, `scripts/dev-link.sh`, `BENCHMARK.md`, `CONTRIBUTING.md`, and `tests/dev_link/unlink.rs`. Pin Docker images by `@sha256:` digest in `crates/extractor/eval/term-docker-build/` and CI container jobs. Verify `vts-extract`, `ffmpeg`/`yt-dlp`, and optional `--actions` model downloads by sha256. Remove all `curl|sh`, env var harvesting, and shipped `sudo`.
5. **Apply code changes**:
   - `src/sandbox/profile.rs`: Replace secret-path deny lists with a default-deny `$HOME` allowlist granting only the throwaway workspace and minimal OS runtime paths.
   - `src/asr/prompt.rs`: Refactor into a Whisper glossary-hint builder with a comment noting it provides ASR decoder vocabulary, not an LLM prompt.
   - `src/ocr/vocabulary.rs`: Remove `.env` from the hardcoded OCR token list.
   - `src/commands/verify.rs`: Keep `verify` read-only and enforce that installation always prints the install plan and waits for explicit human `yes`.
   - `src/compile/safety/{injection.rs,patterns.rs}` and `src/install/{mod.rs,roots.rs}`: Clean doc comments of literal payloads and unpinned `npx skills` strings.
6. **Update shipped docs and repo security doc**: In `skill/SKILL.md`, add minimal `allowed-tools` frontmatter, document runtime network endpoints, rewrite the injection and remote-exec policy without literal injection or pipe-to-shell strings, and move optional 33.2 GB `--actions` setup to a separate opt-in reference. Split `skill/references/verification-protocol.md` into focused files (sandbox allowlist rules, verification checklist) without credential-path lists, `defaults write`, or quoted overrides. Clean `skill/references/ir-format.md` and repo `SECURITY.md` prose.
7. **Verify all gates**: Run `cargo check --locked --all-targets`, `cargo fmt --all -- --check`, `cargo clippy --all-targets --locked -- -D warnings`, and `cargo test --locked` (confirming relocated safety and sandbox tests run and pass). Then run NVIDIA SkillSpector 2.13.7 `--no-llm` on `skill/` and verify 0 critical, 0 high, and every medium triaged benign.

## Pins chosen

These versions were confirmed to exist on 2026-11-30 before they were written down.

| Pin | Value |
| --- | --- |
| `npx skills` | `1.9.1` |
| Ubuntu 24.04 index | `sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b` |
| hello-world index, used by the docker eval fixture | `sha256:1e4c05b897a751332ce85c7e9449da2d93514ea2dea6dbb0e2753c9e949b2bfa` |
| `vts-extract` 0.5.0 macOS arm64 | `8d78d4b823702ad76f7251186b5a20baba9e823983be0dedf70d5fbe0207a29d` |
| `vts-extract` 0.5.0 macOS x86_64 | `d1392a8982ba074683a71f86ac939959ef2fe113ac5420c94dd78d1b20187c98` |
| `vts-extract` 0.5.0 Linux x86_64 | `53add7472594693652efe91c5ffd579b7b06923f105c19a9257e253533dd1c0a` |
| `vts-extract` 0.5.0 Windows x86_64 | `a77ad93af84bbeada695b66c603788aba5b09fee7b3a73b00c74d80ad763f773` |

ffmpeg, yt-dlp, Whisper, and the Silero VAD file were already sha256-pinned in the extractor. The optional action-model revisions and shard digests are copied into `skill/references/actions-models.md`.

## Coverage

- Finding IDs in the scan: 119. Rows applied in `CHANGES.md`: 119.
- HIGH: FIX 26, MOVE 51, FALSE POSITIVE 0.
- MEDIUM: FIX 8, MOVE 31, FALSE POSITIVE 3.
