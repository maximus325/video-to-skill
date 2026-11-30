## Repair loop (bounded: max 2 repairs)

On `fail`: diagnose the divergence, fix the Procedure IR (not the
rendered files), recompile with `vts-extract compile`, and re-verify
the failed steps. After 2 repairs, stop and report honestly.

A repair is motivated by an **external signal** — something the
environment said — never by your own reading of what the step ought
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
Repair 1: `:Q` replaced by `:q`. Signal: exit code 1 — E492: Not an editor command: Q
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
`actions` from what actually executed — the commands you ran, in the
order they ran, with the parameters abstracted back out — not from
the transcript; the Repair line carries the divergence. Put what
failed on the way and what fixed it into `failure_notes` unless the
Repair line already says it; a failure you could not fix stays there
as `Unsolved: …` (`vts-extract verify` adds one for every `fail`).

