# Verification checklist

Verification reports results. It does not install a skill.
Published 0.5.0 writes the report as soon as you run:

```
vts-extract verify --skill <package-dir> --report <report.json>
```

That binary has no `--yes` flag. A source build from this checkout
prints the same outcome and writes nothing until the user approves it:

```
vts-extract verify --skill <package-dir> --report <report.json> --yes
```

Installation is a separate command and has its own plan and approval
on every binary; a verification record is not permission to install.

## Execution

- For each remaining step, establish its **preconditions**, perform the
  **actions** and check the **success criteria** as written. The
  criteria are the contract — a repair may fix actions, caveats, or
  evidence, but must never weaken a success criterion.
- A step with a **postcondition** names a check you can run or
  observe; run it after the actions and cite its result as the signal
  (`exit code …`, `file: …`, `state: …`). A step with **parameters**
  is exercised with a value of your own for each `{name}` (the example
  is a value, not the only one); say which values in the detail.
- A step with **Checkable:** lines under its success criteria carries
  read-only checks of state the video showed. After the actions, run
  each line's JSON, unchanged, through `vts-extract observe --workspace
  <throwaway-dir> --check '<json>'` — the directory you gave `sandbox` —
  within the boundary of the GUI-observed tier below, and record what
  it printed (see **Record**).
- Record one outcome per step: `pass` | `fail` | `skipped` |
  `unverifiable`, each with a one-line detail.


## Record

Write the report (schema v1) and stamp it:

```json
{
  "schema_version": 1,
  "verified": true,            // see "Choosing the verified flag" below
  "attempts": 1,               // 1 + number of repairs
  "summary": "one line",
  "steps": [
    { "id": "01-...", "outcome": "pass", "detail": "..." },
    { "id": "02-...", "outcome": "pass",
      "detail": "GUI-observed via macOS AXUIElement: … Not proved: …",
      "substrate": "macOS AXUIElement (read-only)",   // optional
      "observations": [ /* observe's "checks" entries, as printed */ ] }
  ]
}
```

A step whose outcome rests on `observe` records what it printed:
`substrate` names the substrate (the entries' `substrate`, e.g.
`macOS AXUIElement (read-only)`, `Windows UI Automation (read-only)`,
`Linux AT-SPI (read-only)` or `filesystem`), and `observations`
holds the entries of the report's `checks` array copied as printed —
`check`, `substrate`, `passed`, `observed`, `not_proved` — so the outcome
can be re-derived from the report alone and a repair can cite an
observed value as its signal (`state: …`). The detail still names the
substrate and copies `not_proved`, per rule (a). `vts-extract verify`
refuses a `pass` that cites an observation with `passed: false`: that
step is a `fail`, quoting `observed`. A `fail` may cite any
observation; exit 2 prints no report, so an `unverifiable` step has
none and gives the stderr reason in its detail. Fields a record carries
that this build does not know (a newer `observe`'s) are ignored, but
its `check` must be one this build parses. Both fields are optional: a
sandbox-only step leaves them out, and `verification.json` omits them.

```
vts-extract verify --skill <package-dir> --report <report.json>
```

When the command writes, it validates step ids against the package,
fills each step's `repairs` with the signals its caveats cite, writes
the report, and stamps a badge into the generated SKILL.md. On a
source build from this checkout, add `--yes` before that write. The
badge is: ✅ Verified by execution,
🟡 Partially verified, or ⚠ NOT verified — "after N repairs" when
`attempts` is above 1, and "N passed (M GUI-observed)" when M passes
cite an observation from a GUI substrate (a `filesystem` observation
alone is a scriptable check, not the GUI-observed tier). It also
updates the frontmatter's `video-to-skill/verified-steps` to
`passed/total`, and writes each step's verdict into `provenance.json`
(`steps[].verdict`: outcome, detail, repairs), adds one to
`usage_count` for every step that ran (`pass` or `fail`), and appends
`Unsolved: <detail>` to the `failure_notes` of every `fail`. A later
fold clears the verdicts and keeps the counts.

## Choosing the verified flag

Set `verified: true` only when every EXECUTED step passed AND nothing
was `skipped` or `unverifiable` — the whole skill was exercised and
held up. Set `verified: false` in every other case; the badge then
automatically distinguishes the two sub-cases from the outcomes:

- no `fail` outcome → 🟡 Partially verified (nothing that ran
  diverged; some steps were skipped or unverifiable), with pass /
  skipped / unverifiable counts and the summary;
- at least one `fail` outcome → ⚠ NOT verified, with the summary.

A skill whose executable steps are all `skipped`/`unverifiable` is
therefore badged partially verified, with a summary explaining it is
unverifiable-by-execution, not failed.
