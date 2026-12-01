# Execution

Part of the [verification protocol](verification-protocol.md).

## Execution

- For each remaining step, establish its **preconditions**, perform the
  **actions** and check the **success criteria** as written. The
  criteria are the contract - a repair may fix actions, caveats, or
  evidence, but must never weaken a success criterion to make it pass.
- A step with a **postcondition** names a check you can run or
  observe; run it after the actions and cite its result as the signal
  (`exit code …`, `file: …`, `state: …`). A step with **parameters**
  is exercised with a value of your own for each `{name}` (the example
  is a value, not the only one); say which values in the detail.
- A step with **Checkable:** lines under its success criteria carries
  read-only checks of state the video showed. After the actions, run
  each line's JSON, unchanged, through `vts-extract observe --workspace
  <throwaway-dir> --check '<json>'` - the directory you gave `sandbox`  - 
  within the boundary of the GUI-observed tier below, and record what
  it printed (see **Record**).
- Record one outcome per step: `pass` | `fail` | `skipped` |
  `unverifiable`, each with a one-line detail.

## Equivalence substrates

GUI-genre steps (Excel, browsers, desktop apps) often *look* unverifiable
in a sandbox while their **semantics** are checkable on a scriptable
substrate. Before marking a step `unverifiable`, ask: can an
equivalent, scriptable substrate exercise what the step actually
claims - or can the step's **postcondition** be observed read-only?

| Step genre           | Equivalence substrate                                                                          |
| -------------------- | ---------------------------------------------------------------------------------------------- |
| Spreadsheet formulas | Scriptable spreadsheet evaluation - e.g. Python with a formula-evaluating library, or LibreOffice headless when present |
| Web UI flows         | Headless browser                                                                               |
| Terminal apps        | The terminal itself (already the standard path)                                                |
| Desktop GUI state    | **GUI-observed**: `vts-extract observe --check '<json>'` reads the running application's accessibility tree (see below) |

Rules:

- **(a) Substrate passes are named and scoped.** A substrate pass
  records outcome `pass` with the substrate NAMED in the step's
  detail, plus an explicit sentence stating what the substrate did
  NOT prove (e.g. GUI placement, formula-bar display).
- **(b) `unverifiable` is reserved.** Use it only for claims with no
  observable postcondition on any available substrate (e.g. "the
  ribbon icon is highlighted"), or when an observation was attempted
  and could not be made (`observe` exit 2 - say why).
- **(c) Substrates never weaken success criteria.** The criteria stay
  the contract as written; a substrate is a different *place* to check
  the same claim, never a license to check a lesser one. If the
  substrate can only check part of a criterion, the unproved remainder
  must be stated in the detail per rule (a).
- **(d) The accessibility substrate reads, it never acts.** A
  GUI-observed outcome rests on what the application's accessibility
  tree *reports* - a title, a value, a toggle, an enabled flag - read
  with getters only. It is the step's postcondition observed, not the
  step executed: the badge counts such passes separately ("3 passed (1
  GUI-observed)"), the observations are recorded with the step (see
  **Record**), and a tree that does not report the state (an attribute
  missing, a menu that lists nothing while closed, a truncated tree that
  may hide the element) is `unverifiable` or a `fail` quoting
  `observed`, never a pass inferred from what the screen probably
  shows.

### GUI-observed tier

A third tier between "executed in the sandbox" and `unverifiable`: the
step's **postcondition** is read from the application's accessibility
tree - macOS `AXUIElement`, Windows UI Automation (where a
`menu_item_enabled` path below the menu bar exits 2: a closed menu's
entries are not readable) and Linux AT-SPI - with a small read-only
vocabulary:

| Check                  | Holds when                                                                 |
| ---------------------- | -------------------------------------------------------------------------- |
| `window_title_contains`| some window of the app has a title containing `text`                       |
| `element_exists`       | an element with `role` and the given `title` and/or `identifier` exists    |
| `element_value_equals` | that element's accessibility value equals `value` (same JSON type)         |
| `checkbox_state`       | the checkbox located by `title`/`identifier` is `checked` (mixed is neither) |
| `file_exists`          | `path` exists (already scriptable; listed so one report carries every postcondition) |
| `menu_item_enabled`    | the item at `menu` (e.g. `["File","Save"]`) reports `enabled` (default true) |

```
vts-extract observe --check '{"check":"window_title_contains","app":"TextEdit","text":"Untitled"}' \
                    --check '{"check":"menu_item_enabled","app":"TextEdit","menu":["File","Save"]}'
```

`app` is the process name; omit it to observe the frontmost
application. Roles are the platform's names compared without the `AX`
prefix and ignoring case (`button` matches `AXButton`); on Linux the
AT-SPI roles that have a macOS or UI Automation counterpart take its
spelling (`frame` and `dialog` are `Window`, `push button` is `Button`,
`check box` is `CheckBox`, `text` is `TextField`, a menu bar entry is
`MenuBarItem`), so one check reads the same everywhere; `--dump` prints
the tree that was read, which is how you discover roles, titles and
identifiers before writing a check. `--workspace <dir>` replaces
`{workspace}` at the start of a `file_exists` path, the form a
package's Checkable lines use; without it such a check exits 2, and
with it the report keeps the check as written and names the real path
in `observed`. The JSON report on stdout lists,
per check, the substrate, `passed`, what was `observed` and what the
pass does `not_proved`. Exit codes:

| Exit | Meaning                                             | Record as                          |
| ---- | --------------------------------------------------- | ---------------------------------- |
| 0    | every check holds                                   | `pass` (per rule (a), see below)   |
| 1    | a check was observed and does not hold              | `fail`, quoting `observed`         |
| 2    | nothing could be observed (no Accessibility permission, app not running, no session or accessibility bus, no backend on this OS, invalid check) | `unverifiable`, quoting the stderr reason |

A GUI-observed pass names the substrate and copies the tool's
`not_proved` sentence into the detail, for example:

> pass - GUI-observed via macOS AXUIElement: window titles
> ["Untitled 2"] contain "Untitled". Not proved: that the step's
> actions produced the window, or anything about its contents,
> position or rendering.

**Boundary - observe runs outside the sandbox, and that is the whole
of what it may do.** `observe` executes nothing from the video: it
reads an accessibility tree and the filesystem, and the sandbox policy
is not relaxed for it or for anything else. It is therefore *not* a way
to perform a tutorial's GUI actions on the host. Until VM-snapshot
isolation exists (issue #37), use the tier only where the postcondition
is reachable without executing a video-derived action unconfined:

- after a scriptable step that ran **inside the sandbox** (`file_exists`
  on the throwaway workspace, or UI state the sandboxed command changed);
- against an application the verifier opened itself to look at - never
  with a document, URL or argument taken from the video, never driven
  (no clicks, keystrokes or AppleScript), and never an application that
  installs, updates or phones home on launch (the safety policy still
  applies to the verifier's own actions).

A step whose only route to its postcondition is performing GUI actions
on the host stays `unverifiable`, with that reason, until the VM tier
lands. Accessibility permission is a host setting the user grants;
`observe` never prompts for it and never asks the agent to change
Privacy & Security settings - exit 2 is the honest answer.

**Per platform.**

| Backend | Substrate name | `app` matches | Exit 2 when |
| --- | --- | --- | --- |
| macOS | `macOS AXUIElement (read-only)` | the process name (`pgrep -x`) | the host has not granted Accessibility permission |
| Windows | `Windows UI Automation (read-only)` | the executable (`notepad`, `.exe` optional) | a submenu path is asked for; the app runs elevated |
| Linux | `Linux AT-SPI (read-only)` | the process name, `argv[0]`'s basename or the accessible name, case ignored | no session bus (run inside the desktop session); no accessibility bus running; the app is not registered |

On Linux `observe` talks to the AT-SPI accessibility bus that the
session's `org.a11y.Bus` reports (or `AT_SPI_BUS_ADDRESS` names), and
asks with `NO_AUTO_START`, so D-Bus never activates at-spi2-core's bus
launcher: a session without one is the exit-2 reason. (A launcher that
is already running but has not yet started its bus starts it when asked
for the address - the request every accessible application makes at
startup; `observe` itself starts no process.) A bus without the AT-SPI
registry is named as such. Only a reply from the application that was
asked counts, so another application cannot answer for it. GTK
applications register on their own; Qt and Chromium-based ones only
while desktop accessibility is enabled, which is a user setting
`observe` never changes - "not registered" is the honest answer. Without
`app`, the application with an active window is read. A password
field's text is never read.

