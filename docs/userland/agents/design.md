# Agent forge design

This page is for someone changing the forge. It describes how a run moves
each task from plan to merge, what each role is asked, and what ends a
task. The code is in `userland/agent_forge/src/forge` and
`userland/agent_graph/src`.

## A task life

Every move of a task is an event that `agent_graph` replay applies
before the recorder writes it (`forge/recorder.rs`), so the log of a run always
replays. A move the rules refuse is not an event.

```mermaid
stateDiagram-v2
    [*] --> pending
    pending --> ready: every dependency merged
    pending --> blocked: a dependency exhausted or blocked
    ready --> building: a coder takes attempt n
    building --> testing: files written inside the box
    building --> rewound: a write outside its folders
    testing --> reviewing: sealed and testers' tests green
    testing --> rewound: a test red
    reviewing --> merged: the reviewer approves the diff
    reviewing --> rewound: the reviewer rejects it
    rewound --> ready
    building --> exhausted: an allowance spent
    testing --> exhausted
    reviewing --> exhausted
    rewound --> exhausted: the loop guard
    merged --> [*]
```

The project is shipped when every task merged and every sealed test passes
on the final tree, and stopped when any task ended exhausted or blocked.

## The roles

| Role | Code | What it is asked | What is kept |
|---|---|---|---|
| Planner | `agents/planner.rs` | The prompt and the sealed tests: tasks, each with the folders it may write and the sealed tests that judge it | The graph, hashed |
| Coder | `agents/coder.rs`, `edits.rs`, `patch.rs` | Its task, the green tree, and what failed last time: edits to its folders | The diff, written only inside the box |
| Tester | `agents/tester.rs` | The task and its diff: tests of its own | Tests that run beside the sealed ones |
| Reviewer | `agents/reviewer.rs`, `verdict.rs` | The diff: approve, or reject with a reason | The verdict |

## What stops a task

- **Allowances** (`forge/limits.rs`, `allowances.rs`): attempts, tokens,
  wall time and spend each end a task when spent.
- **The loop guard** (`agent_graph` `rules/guard.rs`): an attempt whose
  diff hash equals an earlier failed attempt from the same base tree is
  a repeat, and so is a second attempt in a row that changes nothing,
  and an answer after a failure whose edits each ask for the lines they
  search, which offers the failed code again
  (`userland/agent_forge/src/forge/guard.rs`;
  `userland/agent_forge_proofs/src/tests/stuck_tests.rs`); a second repeat ends the task
  exhausted. After a repeat the coder is asked warmer, and on the 16 GB
  class the 14B coder is asked; so it is for a coder told that its failure
  is the one the attempt before failed with, which counts no repeat
  (`userland/agent_forge/src/forge/heat.rs`;
  `userland/agent_forge_proofs/src/tests/escalate_tests.rs`).
- **The box** (`jail/`): new user, mount, network and pid namespaces, a
  root of the system program folders read-only, and the worktree at
  `/tmp/wt` read-only but for the folders of the task. A refused write is a
  `refused` event.
- **The test runners** (`check/`): a shell or JavaScript test file runs
  as it is. A C, Rust or Python file is built in the box first (`cc
  -std=c11`, `rustc --test` from the first toolchain the run names,
  The Python `compile`) and then run. A file that does not build fails, and
  so does a Rust file with no test in it. Each build is a `build_done`
  record in `log.nevl`.

## What a failed attempt is told

A red attempt is rewound and the next one is told why (`forge/again.rs`,
`red`), in this order:

- what it wrote, and any file refused for being outside its folders;
- each file it wrote that does not parse, in the words of its own
  language, asked in the box (`check/syntax.rs`: `sh -n`, the Python
  `ast.parse`, `node --check`), since a script no shell can read fails
  every test with the same buried error;
- the report of the failed tests, without the times its runner printed
  (`check/quiet.rs`; `timeless_tests.rs`): a time differs from one run to
  the next, and told to a model it makes a run asked again ask another
  question;
- that the error is one it was already told of, when it is, an error
  line that quotes a traceback a tested process wrote being compared by
  the error the traceback ends with, not by the code it quotes, and a
  `0x` address of six hex digits or more compared without its digits,
  since an object is at another address on each run (`again_tests.rs`);
  when the
  report places the raise in a file the attempt wrote, that line is quoted
  as where the cause is, with the branch it is raised in and the `if` and
  `elif` lines before an `else`, or else the line before it
  (`userland/agent_forge/src/forge/raiser.rs`;
  `userland/agent_forge_proofs/src/tests/raiser_tests.rs`), not as a cause
  to look for somewhere else;
- a Python attribute that hides a method of its class (`forge/shadow.rs`);
- in Python, a `return` from the `with` block of a resource a thread it
  started still serves; a port that defaults to 0 bound and returned
  unread; a name a test imports that the module defines only inside a
  class or function, with its line; and a name a written file uses that
  another written file defines and the first does not import, with the import
  (`userland/agent_forge/src/forge/closed.rs`, `userland/agent_forge/src/forge/port.rs`,
  `userland/agent_forge/src/forge/nested.rs`, `userland/agent_forge/src/forge/unimported.rs`,
  each with its tests in `userland/agent_forge_proofs/src/tests/`);
- each form of bash in a shell script, with its line and the POSIX form
  to write in its place (`forge/posix.rs`, the forms in
  `forge/posix_rules.rs`): the box runs a strict POSIX `sh`, whose error
  for `for ((`, `[[` or `${var:i:1}` names no remedy. Two forms a POSIX
  `sh` takes and that lose text are named the same way: a `while read`
  loop that drops a last line or changes it, and an `echo` of one
  variable, which reads a backslash in the text as an escape.

An attempt that changes nothing (no file, or an edit that applies to
nothing) is told so, and what the attempt before it was told is passed on
beneath, once (`forge/guard.rs`, `standing`; `standing_tests.rs`): the
failure it was to fix is still the one to fix. A second such attempt in
a row is told to write the files of the failure whole.

An attempt that fails more tests than an earlier attempt of its task did
is put aside: the next attempt is told of the earlier one, the nearest so
far, under a line that says so (`forge/nearest.rs`; `nearest_tests.rs`).
The count is the lines of the report that open with `FAIL`, `ERROR` (a
pytest test whose setup failed) or `not ok`;
a report that names no test changes nothing, and so do a report of a
file that does not parse and one whose tests never reached the code (an
import that failed, a file the runner could not load: `check/outcome.rs`,
`unreached`): no test ran that code, so it is told of its own error and
never becomes the nearest. The nearest is kept in
`told/<task>.near` in the folder of the run, so a resumed run goes on
from the same one.

A shell suite names a failed check and what it expected; what the check
ran is in the sealed test, shown whole far above. The report of a failed
attempt ends with those lines for up to three checks named `FAIL -
<name>`: the line of the sealed test that holds the name between quotes
and the lines right above it (`forge/focus.rs`; `focus_tests.rs`).
A pytest `raises` block that saw no error is reported at its `with`
line, not at the call inside it; the report ends with the block and the
asserts right after it, so the input that should have raised is told
(`forge/unraised.rs`; `unraised_tests.rs`).
A JavaScript report names the failed line of the sealed test only as a
place in a stack, so the line is quoted; a line inside a test opened by
`test(` or `it(` up to fifteen lines above is quoted with the lines of
that test that lead to it, numbered, since the steps before an assert
often decide it (`forge/raised.rs`; `raised_tests.rs`).
A test that runs a tool as a process and asserts on what it returned
shows the stderr of the process as one quoted string with its line
breaks written `\n`. When that string holds a Python traceback, the
report ends with its last twelve lines unquoted, the frames nearest the
error and the error, once (`forge/stderr.rs`; `stderr_tests.rs`).

The proofs are `posix_tests.rs`, `posix_clean_tests.rs` and
`syntax_tests.rs` in `userland/agent_forge_proofs/src/tests`.

## An edit of a file that was put back

A failed attempt is put back to the last green tree and the next one is
asked for its files whole (`agents/close.rs`, `WHOLE`). A model that
answers with an `EDIT:` of the file it last wrote, which the worktree no
longer has, means that file with the edit. Where the hunks do not apply
to the worktree and do apply to the file as an earlier attempt of the
task left it, that file with the edit is what is written
(`forge/apply_last.rs`): of the attempts they apply to, the one whose
file the coder was shown, else the latest. It is the same bytes as if the
model had sent the file whole, and held to the same folders, and it takes
the place of the empty folder the worktree holds at a file the task
names as what it writes, as a whole file does (`forge/apply.rs`). An edit
that applies to no attempt is no edit, and the coder is told so
(`edit_last_tests.rs`).

A hunk applies where its search lines occur once as whole lines. A model
often drops the indent of the lines it searches for, or adds to it:
where they occur nowhere as they are, but once as a block moved left or
right, the hunk applies there and its replace lines are moved by the
same amount (`agents/shift.rs`; `patch_shift_tests.rs`). Pasted as it
came, the first replace line keeps the indent of the line it replaced
and the rest keep none, and a Python file stops parsing.
A hunk whose `>>>>>>> REPLACE` line the model left out ends where the
next hunk opens or its fence closes, its blank lines at the end dropped,
and one with no `=======` line splits at its `>>>>>>> REPLACE` line when
lines follow it (`agents/patch.rs`; `patch_tests.rs`): read as no edit,
the attempt was spent on the missing line. A hunk with neither is passed
by, and the hunks after it are still read.
An `EDIT:` block with no such hunk is read as a unified diff, the form
of `diff -u`: each `@@` hunk searches for its context and `-` lines and
puts its context and `+` lines in their place, its line numbers unused,
so it lands only where its lines occur once
(`userland/agent_forge/src/agents/unified.rs`;
`userland/agent_forge_proofs/src/tests/unified_tests.rs`). A block with
no hunk is the whole file where the worktree has none, else is named
(`userland/agent_forge_proofs/src/tests/hunkless_tests.rs`).
A fenced block whose first line names its file in a comment
(`# FILE: <path>`, `// FILE: <path>`) is that file whole, the line of the
name left out (`agents/edits.rs`; `edit_tests.rs`).

After an attempt that came close, the edit is what is asked for. Close
is a report that names at least three checks passed and one or two
failed (`agents/close.rs`, `close`): a small model that writes such a
file again whole tends to lose a part that was right while it mends the
part that was wrong (`close_tests.rs`). The one exception is a coder
told to write the files whole after two answers in a row that changed
nothing: it is asked for the files and not for an edit as well
(`agents/coder.rs`; `stuck_tests.rs`). A coder of the tier-2 run on the
8 GB class, asked both ways at once, sent an edit of a sealed test.

## The tester speaks once

A tester writes extra tests only for a change that already passes its
sealed tests, and its failing test is evidence for the reviewer, never a
veto (`forge/verify.rs`, `forge/review.rs`). The tester is asked once for
a task; its file is kept in `added/<task>/` and run again on every later
change the sealed tests pass (`forge/extra.rs`). The coder is so held to
one set of extra tests, where a tester asked afresh each attempt may ask
for a different thing each time; how often a tester fails a change the
sealed tests pass is in `benchmarks/autonomy/README.md`. A kept file whose failure the coder was told of, and that
fails the next such change too, is set aside for that change: it is run
and counted in the `tested` event, and the reviewer reads the diff alone.
The sealed tests are the specification; a tester costs a task at most one
attempt. A file that judges nothing (it does not parse, or never reaches
the code) is not kept, and the tester is asked again. The proofs are
`tester_tests.rs` and `tester_kept_tests.rs`.

A small reviewer can still take such a test for a fault, one the project
contradicts, and reject a change that passes every sealed test on the
last attempt of its task. A rejection of a change whose sealed tests pass is so asked
again of the larger model `coder_up` names, shown the first reason, and
its verdict stands; with no larger model the first stands
(`forge/review.rs`; `review_second_tests.rs`).

## Engines

Roles ask through one trait, `engine::Engine::ask` (`engine/abi.rs`).
Behind it, Tide in process: each question is a deterministic session
whose receipt digest the run keeps in `talk/`, its text turned into
tokens by `agent_tokens`. Or the server of llama.cpp on the loopback. A models
line `<name> tide <gguf>` puts a model on Tide.

## Why

- **Sealed tests first.** An agent that can edit the tests can pass them
  without doing the work; sealing them and boxing every write removes
  that path.
- **Every move replayed before it is written.** A log that replays is one
  a jury can check without trusting the run.
- **Deterministic sessions on Tide.** The answer of a question is fixed by the
  model, the prompt and the seed, so a receipt names it and a second
  machine re-runs it ([docs/userland/tide/records.md](../tide/records.md)).
