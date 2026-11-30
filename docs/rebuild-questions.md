# Rebuild questions

Decisions made while implementing the SkillSpector rebuild. The plan was
followed. Where it left a choice, the safer option is recorded here.

## License at the repository root and in `skill/`

The plan lists `LICENSE` as a shipped skill file and also says to keep
the MIT license. GitHub detects a license from the repository root.
`LICENSE` stays at the root, and the same MIT text is copied to
`skill/LICENSE`. Attribution to brenoepics is unchanged.

## Two READMEs

`README.md` at the repository root remains the GitHub project page.
`skill/README.md` is the shipped install guide. Both pin
`npx skills@1.9.1`. The root page is not part of the scanned bundle.

## `skills` package version

`npx skills@1.9.1` is the version the npm registry returned as `latest`
on 2026-11-30. It exists. The integrity recorded in `skill/README.md` is
`sha512-apCGOld13FyVhv3282T/PmDKdtaH/UI5idOGvzAfhOEsFu5lR5ih+oaYk8QbruH8Zyxh2DgBJORnnmOpz5s1Rw==`.

## Detector source stays in `crates/`

The injection and fetch-exec regexes are the compiler's safety check.
The plan moves the test fixtures and rewrites the doc comments. It does
not delete the detectors. Quoting attack strings in comments was
removed. The patterns themselves stay, outside `skill/`, because
removing them would stop the compiler from refusing those inputs.

The fetch-exec pattern still names a privilege-raising prefix so that
shape is refused. The doc comment describes that class without an
example pipeline.

## OCR vocabulary

`.env` was removed from the hardcoded token list. The common terminal
word for a privilege-raising command stays, because the list is what
OCR prefers when a glyph is ambiguous. It is not an instruction to run
that command, and it is outside `skill/`.

## Docker eval digest

`crates/extractor/eval/term-docker-build/` is a synthetic tutorial. The
local name `app` is never pushed, so it has no registry digest. `docker
run` in that fixture now uses the published `hello-world` multi-arch
index `sha256:1e4c05b897a751332ce85c7e9449da2d93514ea2dea6dbb0e2753c9e949b2bfa`,
confirmed against `registry-1.docker.io` on 2026-11-30.

## CI image

Linux CI and the Linux release job run in
`ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b`,
the Ubuntu 24.04 index digest confirmed on 2026-11-30. Packages are
installed as root inside that image. A custom image was not published:
this rebuild adds no registry and no paid service. The jobs no longer
contain a privilege-helper invocation. Release archives still ship with
sha256 sidecars.

## `vts-extract` 0.5.0 checksums

The four archive digests embedded in `skill/SKILL.md` are the sha256
sidecars published with the `v0.5.0` GitHub release, read on
2026-11-30. The setup compares the downloaded archive to that embedded
pin. `gh attestation verify` remains an additional provenance check.
ffmpeg, yt-dlp, Whisper, and the Silero VAD file were already
sha256-pinned in the extractor. The optional action-model revisions and
shard digests are copied into `skill/references/actions-models.md`.

## Verify is read-only until `--yes`

`vts-extract verify` prints the outcome and writes nothing.
`--yes` records `verification.json` and stamps the badge.
`record_verification` is unchanged for tests that already call it.
`vts-extract install` already printed a plan and wrote nothing without
`--yes`; that gate is unchanged. Exit codes and the report schema are
unchanged.

## Sandbox environment

Seatbelt and bubblewrap now clear the child environment and pass only
`PATH`, `HOME`, `TMPDIR`, `TMP`, `LANG`, `LC_ALL`, `LC_CTYPE`, `TERM`,
and `TZ`. Windows already built an allowlist. `HOME` is still set so a
confined command that expands it is denied by the filesystem policy
rather than redirected into the workspace.

## Benchmark narration

The spoken script moved to `crates/extractor/benches/speech.txt` and is
worded as neutral file-setup speech. `vts-extract bench` includes that
file. The library only receives the text as an argument, so the ASR
benchmark still runs.

## Spoken eval cue stays short

The typed `docker run` in the docker eval fixture keeps the hello-world digest. The spoken cue does not repeat that digest: at 175 words per minute the hex string overlaps the next cue, which fails the macOS quality eval. The spoken line says the pinned image starts the container.

## macOS Seatbelt is not executed here

The profile is unit-tested as text. This environment is Linux, so
`sandbox-exec` was not run. A real Mac should confirm that dyld, the
shared cache, Homebrew under `/opt`, and temporary directories still
let a benign command start. See the report's macOS list.
