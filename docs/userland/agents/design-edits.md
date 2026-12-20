# Agent forge design: put-back edits, the tester and engines

How the forge treats an edit of a file that was put back, when the tester speaks, and how roles reach an engine; part of [Agent forge design](design.md).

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
