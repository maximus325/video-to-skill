# Changes for the SkillSpector clean rebuild

This rebuild keeps the v0.5.0 workflow: take a video URL, extract frames and audio with local Whisper, write a reusable skill, test that skill in a sandbox, and show the full install plan before anything is installed. The MIT license and the copyright credit to Breno Epics are unchanged.

SkillSpector 2.13.7 (commit `aadffa3c4284877924df1b63e559ec3e8318281c`) was installed with `make install` (`uv sync`) into a uv virtualenv on Python 3.13. The scan command was `skillspector scan <bundle> --no-llm --recursive`.

The baseline scan of the whole tree at `18d278e1e97510c5f7030b4161945ba9d9b77f22` was 0 critical, 77 high, 42 medium. The scan of the installable bundle after this rebuild is 0 critical, 0 high, 2 medium. Both remaining mediums are triaged below.

## Scorecard

| Rule | Baseline | Shipped bundle | What changed |
| --- | --- | --- | --- |
| Critical | 0 | 0 | None found |
| SC2 high | 39 | 0 | Removed pipe-to-interpreter examples from shipped docs and source. The compiler tokenizes a statement and flags a retrieval program whose output is piped to an interpreter. |
| TM2 high | 3 | 0 | The same examples, including a privilege prefix in front of the interpreter, left the shipped files. |
| P1 high | 10 | 0 | Docs describe the policy in words. The phrase corpus moved to `crates/extractor/tests/injection_detector.rs`, which is not installed. |
| YR4 high | 4 | 0 | Same corpus and the same doc quotes left the bundle. The red-team fixtures stay in `crates/extractor/tests/redteam/`. |
| P3 high | 1 | 0 | The exfiltration sentence used as a detector case moved to the dev-only test. |
| PE3 high | 15 | 0 | The sandbox is an allowlist: the work directory, a private temp directory, and the operating-system directories a program needs in order to start. The home directory is not mounted and is not named as a deny list. The canary that tries to read a real home directory stays in `crates/extractor/tests/sandbox.rs`. |
| P6 high | 1 | 0 | `asr/prompt.rs` now builds an `asr_hint` for the local speech recognizer. The comment says it is not an agent instruction. |
| AR2 high | 1 | 0 | The bench narration no longer says the build completes without warnings. |
| SC9 high | 2 | 0 | `.githooks/commit-msg` and `.github/scripts/setup-msvc.ps1` stay in the repository for CI and are not copied into the bundle. |
| AE1 high | 1 | 0 | `references/verification-protocol.md` is now a short index. The protocol is split across isolation, safety, allowlist, execution, and record. The shell fragment the parser could not resolve was rewritten in words. |
| RP1 medium | 24 | 0 | Unpinned npx invocations were removed from shipped docs and comments. Synthetic docker tutorial fixtures stay in `crates/extractor/eval/`, which is not installed. |
| PE2 medium | 11 | 0 | Shipped files no longer mention sudo. GitHub Actions workflows still use it to install packages on the runner. Those workflows are outside the bundle. |
| EA2 medium | 4 | 0 | Wording that looked like skipping a check was rewritten. Any install or overwrite still waits for an explicit human yes (`--yes`, and `--force` only after that yes). |
| LP3 medium | 1 | 0 | `SKILL.md` declares `allowed-tools: Bash Read Write Edit Grep Glob WebFetch`. |
| E1 medium | 1 | 0 | The only network endpoints are documented in `references/network-endpoints.md`. The old negative example moved to the dev-only pipeline tests. |
| RA2 medium | 1 | 2 | The defaults-database example was removed from the verification protocol. Two new mediums are the documented copy destinations. Triage below. |

## Medium triage

Both remaining findings are RA2 (session persistence), medium, on `README.md`.

1. `README.md:29`, matched text the copy into `~/.claude/skills/video-to-skill`.
2. `README.md:35`, matched text the `mkdir` of `~/.hermes`.

These are install instructions for a person, which this task asked for: Claude Code reads `~/.claude/skills/`, and Hermes reads `~/.hermes/skills/`. The skill does not run them, does not add a cron job, and does not write a startup script. `vts-extract install` still prints the plan and writes nothing until the person passes `--yes`. Overwriting an existing skill still requires `--force` together with that yes. The findings are benign.

## Tests

`cargo +1.91.0 test --locked -p vts-extract --lib`: 324 passed.

Integration tests that cover this rebuild also passed: `compile_safety` (7), `injection_detector` (9), `piped_retrieval` (3), `install_roots` (11), `sandbox` (4), and the dev-link unlink case.

## Sandboxed dry run

Public sample, CC0, no account and no sensitive content: `https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.webm` (5.1 seconds, 960x540).

The file was copied into `/tmp/vts-dry-run` only. `vts-extract check --fix` printed the pinned whisper and voice-activity URLs and sha256 values and downloaded nothing. yt-dlp was not present and was not installed. `vts-extract sandbox --workspace /tmp/vts-dry-run -- /usr/bin/ffprobe ...` ran under bubblewrap with no network and reported `duration=5.059000`. `vts-extract extract` wrote frames, `frames.json`, `timeline.json`, and `manifest.json` in that work directory, and skipped speech recognition because the whisper weights were not installed. No data directory was created under the home folder, and nothing was copied into an agent skills directory.

## Install

Build the bundle from a checkout:

```bash
python3 scripts/assemble-bundle.py
```

That writes `dist/video-to-skill/` (206 files). Copy that directory, not the git checkout.

Claude Code:

```bash
mkdir -p ~/.claude/skills
cp -R dist/video-to-skill ~/.claude/skills/video-to-skill
```

Hermes:

```bash
mkdir -p ~/.hermes/skills
cp -R dist/video-to-skill ~/.hermes/skills/video-to-skill
```

`vts-extract install` can also place a generated skill. It prints the plan first. Pass `--yes` only after a person approves it. Hermes is a known agent root at `.hermes/skills`.

### Files that ship

Top level: `SKILL.md`, `README.md`, `SECURITY.md`, `LICENSE`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `clippy.toml`, `.cargo/config.toml`, `scripts/idm-runner.py`.

`references/` (9 files): `analysis-method.md`, `ir-format.md`, `network-endpoints.md`, `verification-protocol.md`, `verification-isolation.md`, `verification-safety.md`, `verification-allowlist.md`, `verification-execution.md`, `verification-record.md`.

`crates/extractor/` is the source needed for `cargo build --release --locked`. Not shipped: `crates/extractor/tests/`, `crates/extractor/eval/`, `.github/`, `.githooks/`, `scripts/dev-link.sh`, `scripts/assemble-bundle.py`, `BENCHMARK.md`, `CONTRIBUTING.md`.

The complete relative path list:

- `.cargo/config.toml`
- `Cargo.lock`
- `Cargo.toml`
- `LICENSE`
- `README.md`
- `SECURITY.md`
- `SKILL.md`
- `clippy.toml`
- `crates/extractor/Cargo.toml`
- `crates/extractor/src/a11y/atspi/bus.rs`
- `crates/extractor/src/a11y/atspi/dbus/address.rs`
- `crates/extractor/src/a11y/atspi/dbus/connection.rs`
- `crates/extractor/src/a11y/atspi/dbus/hardening_tests.rs`
- `crates/extractor/src/a11y/atspi/dbus/message.rs`
- `crates/extractor/src/a11y/atspi/dbus/mod.rs`
- `crates/extractor/src/a11y/atspi/dbus/signature.rs`
- `crates/extractor/src/a11y/atspi/dbus/tests.rs`
- `crates/extractor/src/a11y/atspi/dbus/transport.rs`
- `crates/extractor/src/a11y/atspi/dbus/value.rs`
- `crates/extractor/src/a11y/atspi/mapping.rs`
- `crates/extractor/src/a11y/atspi/mapping/tests.rs`
- `crates/extractor/src/a11y/atspi/mod.rs`
- `crates/extractor/src/a11y/atspi/read.rs`
- `crates/extractor/src/a11y/check.rs`
- `crates/extractor/src/a11y/check/tests.rs`
- `crates/extractor/src/a11y/eval.rs`
- `crates/extractor/src/a11y/eval/tests.rs`
- `crates/extractor/src/a11y/macos.rs`
- `crates/extractor/src/a11y/mod.rs`
- `crates/extractor/src/a11y/observe.rs`
- `crates/extractor/src/a11y/observe/tests.rs`
- `crates/extractor/src/a11y/tree.rs`
- `crates/extractor/src/a11y/windows/com.rs`
- `crates/extractor/src/a11y/windows/mapping.rs`
- `crates/extractor/src/a11y/windows/mapping/sdk.rs`
- `crates/extractor/src/a11y/windows/mapping/tests.rs`
- `crates/extractor/src/a11y/windows/mod.rs`
- `crates/extractor/src/a11y/windows/process.rs`
- `crates/extractor/src/a11y/windows/read.rs`
- `crates/extractor/src/a11y/windows/tests.rs`
- `crates/extractor/src/actions/backend.rs`
- `crates/extractor/src/actions/gate.rs`
- `crates/extractor/src/actions/mod.rs`
- `crates/extractor/src/actions/parameterizer_system.txt`
- `crates/extractor/src/actions/parse.rs`
- `crates/extractor/src/actions/prompts.rs`
- `crates/extractor/src/actions/track.rs`
- `crates/extractor/src/asr/demux.rs`
- `crates/extractor/src/asr/dtw.rs`
- `crates/extractor/src/asr/mod.rs`
- `crates/extractor/src/asr/prompt.rs`
- `crates/extractor/src/asr/segments.rs`
- `crates/extractor/src/asr/segments/tests.rs`
- `crates/extractor/src/asr/vad.rs`
- `crates/extractor/src/asr/whisper.rs`
- `crates/extractor/src/bench/fixtures.rs`
- `crates/extractor/src/bench/machine.rs`
- `crates/extractor/src/bench/mod.rs`
- `crates/extractor/src/bench/report.rs`
- `crates/extractor/src/bench/splice.rs`
- `crates/extractor/src/bundle/captions/json3.rs`
- `crates/extractor/src/bundle/captions/mod.rs`
- `crates/extractor/src/bundle/captions/vtt.rs`
- `crates/extractor/src/bundle/ingest.rs`
- `crates/extractor/src/bundle/ingest_url.rs`
- `crates/extractor/src/bundle/ingest_url/priors.rs`
- `crates/extractor/src/bundle/mod.rs`
- `crates/extractor/src/bundle/platform.rs`
- `crates/extractor/src/bundle/probe_media.rs`
- `crates/extractor/src/bundle/transcript.rs`
- `crates/extractor/src/calendar.rs`
- `crates/extractor/src/commands/actions.rs`
- `crates/extractor/src/commands/bench.rs`
- `crates/extractor/src/commands/check.rs`
- `crates/extractor/src/commands/compile.rs`
- `crates/extractor/src/commands/eval.rs`
- `crates/extractor/src/commands/extract.rs`
- `crates/extractor/src/commands/frame.rs`
- `crates/extractor/src/commands/install.rs`
- `crates/extractor/src/commands/merge.rs`
- `crates/extractor/src/commands/mod.rs`
- `crates/extractor/src/commands/observe.rs`
- `crates/extractor/src/commands/sandbox.rs`
- `crates/extractor/src/commands/text.rs`
- `crates/extractor/src/commands/verify.rs`
- `crates/extractor/src/compile/checks.rs`
- `crates/extractor/src/compile/checks/tests.rs`
- `crates/extractor/src/compile/cleanup.rs`
- `crates/extractor/src/compile/emit.rs`
- `crates/extractor/src/compile/frontmatter.rs`
- `crates/extractor/src/compile/graph.rs`
- `crates/extractor/src/compile/mod.rs`
- `crates/extractor/src/compile/output.rs`
- `crates/extractor/src/compile/repairs.rs`
- `crates/extractor/src/compile/safety/fields.rs`
- `crates/extractor/src/compile/safety/injection.rs`
- `crates/extractor/src/compile/safety/mod.rs`
- `crates/extractor/src/compile/safety/patterns.rs`
- `crates/extractor/src/compile/safety/tests.rs`
- `crates/extractor/src/compile/validate.rs`
- `crates/extractor/src/deps/archive.rs`
- `crates/extractor/src/deps/bootstrap.rs`
- `crates/extractor/src/deps/fetch.rs`
- `crates/extractor/src/deps/idm.rs`
- `crates/extractor/src/deps/install_lock.rs`
- `crates/extractor/src/deps/mod.rs`
- `crates/extractor/src/deps/probe.rs`
- `crates/extractor/src/deps/recovery.rs`
- `crates/extractor/src/deps/registry.rs`
- `crates/extractor/src/deps/registry/idm.rs`
- `crates/extractor/src/deps/registry/whisper.rs`
- `crates/extractor/src/deps/transaction.rs`
- `crates/extractor/src/eval/gate.rs`
- `crates/extractor/src/eval/gold.rs`
- `crates/extractor/src/eval/metrics/boundaries.rs`
- `crates/extractor/src/eval/metrics/commands.rs`
- `crates/extractor/src/eval/metrics/mod.rs`
- `crates/extractor/src/eval/metrics/steps.rs`
- `crates/extractor/src/eval/mod.rs`
- `crates/extractor/src/eval/package.rs`
- `crates/extractor/src/eval/pool.rs`
- `crates/extractor/src/eval/recipe.rs`
- `crates/extractor/src/eval/recipe/tests.rs`
- `crates/extractor/src/eval/report.rs`
- `crates/extractor/src/eval/score.rs`
- `crates/extractor/src/eval/stats.rs`
- `crates/extractor/src/eval/synth/audio.rs`
- `crates/extractor/src/eval/synth/canvas.rs`
- `crates/extractor/src/eval/synth/font.rs`
- `crates/extractor/src/eval/synth/mod.rs`
- `crates/extractor/src/eval/synth/screens.rs`
- `crates/extractor/src/eval/synth/terminal.rs`
- `crates/extractor/src/eval/types.rs`
- `crates/extractor/src/frames/analyze.rs`
- `crates/extractor/src/frames/analyze/tests.rs`
- `crates/extractor/src/frames/cursor/arrow.rs`
- `crates/extractor/src/frames/cursor/blobs.rs`
- `crates/extractor/src/frames/cursor/evidence.rs`
- `crates/extractor/src/frames/cursor/mod.rs`
- `crates/extractor/src/frames/cursor/pass.rs`
- `crates/extractor/src/frames/cursor/tests.rs`
- `crates/extractor/src/frames/cursor/tracker.rs`
- `crates/extractor/src/frames/export.rs`
- `crates/extractor/src/frames/hash.rs`
- `crates/extractor/src/frames/mod.rs`
- `crates/extractor/src/frames/plan.rs`
- `crates/extractor/src/frames/region.rs`
- `crates/extractor/src/frames/region/tests.rs`
- `crates/extractor/src/frames/sample.rs`
- `crates/extractor/src/frames/scroll.rs`
- `crates/extractor/src/frames/ssim.rs`
- `crates/extractor/src/frames/subdivide.rs`
- `crates/extractor/src/fsx.rs`
- `crates/extractor/src/guardrails.rs`
- `crates/extractor/src/hashing.rs`
- `crates/extractor/src/host.rs`
- `crates/extractor/src/install/apply.rs`
- `crates/extractor/src/install/mod.rs`
- `crates/extractor/src/install/package.rs`
- `crates/extractor/src/install/report.rs`
- `crates/extractor/src/install/roots.rs`
- `crates/extractor/src/lib.rs`
- `crates/extractor/src/main.rs`
- `crates/extractor/src/merge/assign.rs`
- `crates/extractor/src/merge/mod.rs`
- `crates/extractor/src/ocr/engines.rs`
- `crates/extractor/src/ocr/mod.rs`
- `crates/extractor/src/ocr/track.rs`
- `crates/extractor/src/ocr/vision.rs`
- `crates/extractor/src/ocr/vocabulary.rs`
- `crates/extractor/src/ocr/winocr.rs`
- `crates/extractor/src/rewatch/mod.rs`
- `crates/extractor/src/safe_path.rs`
- `crates/extractor/src/sandbox/bubblewrap.rs`
- `crates/extractor/src/sandbox/mod.rs`
- `crates/extractor/src/sandbox/profile.rs`
- `crates/extractor/src/sandbox/windows/acl.rs`
- `crates/extractor/src/sandbox/windows/acl/snapshot.rs`
- `crates/extractor/src/sandbox/windows/acl/snapshot/entry.rs`
- `crates/extractor/src/sandbox/windows/acl/snapshot/tests.rs`
- `crates/extractor/src/sandbox/windows/command.rs`
- `crates/extractor/src/sandbox/windows/environment.rs`
- `crates/extractor/src/sandbox/windows/handle.rs`
- `crates/extractor/src/sandbox/windows/job.rs`
- `crates/extractor/src/sandbox/windows/lock.rs`
- `crates/extractor/src/sandbox/windows/mod.rs`
- `crates/extractor/src/sandbox/windows/path.rs`
- `crates/extractor/src/sandbox/windows/process.rs`
- `crates/extractor/src/sandbox/windows/profile.rs`
- `crates/extractor/src/sandbox/windows/stdio.rs`
- `crates/extractor/src/timeline/align.rs`
- `crates/extractor/src/timeline/mod.rs`
- `crates/extractor/src/timeline/priors.rs`
- `crates/extractor/src/tools.rs`
- `crates/extractor/src/verify.rs`
- `deny.toml`
- `references/analysis-method.md`
- `references/ir-format.md`
- `references/network-endpoints.md`
- `references/verification-allowlist.md`
- `references/verification-execution.md`
- `references/verification-isolation.md`
- `references/verification-protocol.md`
- `references/verification-record.md`
- `references/verification-safety.md`
- `scripts/idm-runner.py`
