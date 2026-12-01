# Isolation

Part of the [verification protocol](verification-protocol.md).

## Isolation

Two separate things are being isolated, and both are required:

**Context isolation - so the badge measures the artifact.**

- Spawn a **sub-agent whose entire context is the generated package**  - 
  it must never see the video, bundle, timeline, or your analysis. Its
  success measures the artifact, not leaked knowledge.

**Execution isolation - so an untrusted video cannot reach the machine.**

Every step's commands were transcribed from a video the user did not
write. A convention that says "work in a temp directory" is not a
boundary; the kernel is. Run **every** command through:

```
vts-extract sandbox --workspace <throwaway-dir> -- <command>
```

which enforces, per OS policy (Windows LPAC/AppContainer plus a Job
Object, macOS Seatbelt, or Linux bubblewrap):

| Guarantee | Why it matters here |
| --- | --- |
| No network, at all | A malicious step cannot exfiltrate what it reads, or pull a second stage |
| Only `<throwaway-dir>` and a private temp directory are writable | Output stays in those two trees. Windows may also use an ephemeral private AppContainer profile that is removed afterwards |
| The user's home directory is not visible | The command can read the work trees and the operating-system directories a program needs in order to start |

The command's exit code is passed straight through, so `pass`/`fail`
is read exactly as before. Inspect the policy with
`vts-extract sandbox --workspace <dir> --print-policy`.

If no sandbox mechanism exists on the machine, `sandbox` **refuses to
run the command** rather than silently running it unconfined. That is
not a failure of the step: mark such steps `unverifiable` with the
reason "no sandbox mechanism available", and the badge reads
🟡 partially verified. A green badge is never worth an unconfined
execution.

The workspace is deleted afterwards. On Windows, profile creation, ACL
changes, process attributes, or cleanup failures are fatal: the command is
never retried outside AppContainer confinement.

Some hardened Windows hosts deny a confined program's attempt to create a
child process (`ERROR_ACCESS_DENIED`). This is a fail-closed host policy, not a
reason to weaken confinement: mark a step that needs such a child
`unverifiable`. When the host permits descendants, the kill-on-close Job Object
keeps the complete process tree bounded to the sandbox lifetime.

