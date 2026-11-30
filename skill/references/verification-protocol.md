# Verification protocol (verify-by-execution)

A generated skill earns its badge only when a fresh agent actually
followed it, inside the sandbox, and a person approved recording the
result. Read these in order. Each file is short enough to analyze on
its own.

1. [sandbox-rules.md](sandbox-rules.md) — allowlist, home-directory
   denial, and what must not run.
2. [verification-allowlist.md](verification-allowlist.md) — the
   per-step executable allowlist derived from the package.
3. [verification-equivalence.md](verification-equivalence.md) —
   scriptable substrates and the read-only GUI-observed tier.
4. [verification-repair.md](verification-repair.md) — the bounded
   repair loop and the external-signal rule.
5. [verification-checklist.md](verification-checklist.md) — how to
   execute, how to record, and the human approval before anything is
   written.

Published 0.5.0 `verify` writes the report immediately and has no
`--yes` flag. A source build from this checkout prints the outcome and
writes nothing until `--yes`. `vts-extract install` prints a plan and
writes nothing until `--yes` on every binary. A verification record is
not permission to install.

Context isolation: the verifying sub-agent sees only the generated
package. It must not see the video, the bundle, the timeline, or the
authoring analysis. Its success measures the artifact.
