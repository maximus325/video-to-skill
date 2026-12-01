# Recording the result

Part of the [verification protocol](verification-protocol.md).

## Repair loop (bounded: max 2 repairs)

On `fail`: diagnose the divergence, fix the Procedure IR (not the
rendered files), recompile with `vts-extract compile`, and re-verify
the failed steps. After 2 repairs, stop and report honestly.

A repair is motivated by an **external signal** - something the
environment said - never by your own reading of what the step ought
to do. Self-correction without an oracle makes results worse (Huang
et al. 2023); Reflexion and Self-Refine only help when the
environment talks back. The signal is one of:

| Signal | Cite as |
| --- | --- |
| the command's exit status | `exit code 1` |
| what it printed, against what the criteria expected | `stderr: "E492: Not an editor command: Q"`, `stdout: …`, or `output diff: expected …, got …` |
| a file or state check | `file: notes.txt missing`, `state: buffer still modified` |

Record each repair as its own line in the step's `caveats`, in the
form the compiler checks:

```
Repair 1: `:Q` replaced by `:q`. Signal: exit code 1 - E492: Not an editor command: Q
```

`vts-extract compile` refuses a step whose caveats record a repair
without a `Signal:` naming one of those kinds, so an unmotivated
change cannot be compiled in. `vts-extract verify` copies each step's
cited signals into `verification.json` (`steps[].repairs`) and refuses
a report whose `attempts` claim repairs that no step records.

If the only reason to change a step is that it "looks wrong", it is
not a repair: leave the step as written and record `fail` with what
you observed.

**Backward construction.** Once a repaired step passes, rewrite its
`actions` from what actually executed - the commands you ran, in the
order they ran, with the parameters abstracted back out - not from
the transcript; the Repair line carries the divergence. Put what
failed on the way and what fixed it into `failure_notes` unless the
Repair line already says it; a failure you could not fix stays there
as `Unsolved: …` (`vts-extract verify` adds one for every `fail`).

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
holds the entries of the report's `checks` array copied as printed  - 
`check`, `substrate`, `passed`, `observed`, `not_proved` - so the outcome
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

The tool validates step ids against the package, fills each step's
`repairs` with the signals its caveats cite, writes the report, and
stamps a badge into the generated SKILL.md: ✅ Verified by execution,
🟡 Partially verified, or ⚠ NOT verified - "after N repairs" when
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
was `skipped` or `unverifiable` - the whole skill was exercised and
held up. Set `verified: false` in every other case; the badge then
automatically distinguishes the two sub-cases from the outcomes:

- no `fail` outcome → 🟡 Partially verified (nothing that ran
  diverged; some steps were skipped or unverifiable), with pass /
  skipped / unverifiable counts and the summary;
- at least one `fail` outcome → ⚠ NOT verified, with the summary.

A skill whose executable steps are all `skipped`/`unverifiable` is
therefore badged partially verified, with a summary explaining it is
unverifiable-by-execution, not failed.
