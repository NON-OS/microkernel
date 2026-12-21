# Agent forge design: put-back edits, the tester and engines

How the forge treats an edit of a file that was put back, when the tester speaks, and how roles reach an engine; part of [Agent forge design](design.md).

## An edit of a file that was put back

A failed attempt is put back to the last green tree and the next one is
asked for its files whole. [`agents/close.rs:30`](../../../userland/agent_forge/src/agents/close.rs#L30 "WHOLE") A model that
answers with an `EDIT:` of the file it last wrote, which the worktree no
longer has, means that file with the edit. Where the hunks do not apply
to the worktree and do apply to the file as an earlier attempt of the
task left it, that file with the edit is what is written: of the attempts
they apply to, the one whose file the coder was shown, else the latest.
It is the same bytes as if the model had sent the file whole.
[`forge/apply_last.rs:35`](../../../userland/agent_forge/src/forge/apply_last.rs#L35 "on_last") [`forge/apply_last.rs:51`](../../../userland/agent_forge/src/forge/apply_last.rs#L51 "seen") It is held to the same folders as a whole file. [`forge/apply.rs:96`](../../../userland/agent_forge/src/forge/apply.rs#L96 "allowed") An edit
that applies to no attempt is no edit, and the coder is told so. [`tests/edit_last_tests.rs:36`](../../../userland/agent_forge_proofs/src/tests/edit_last_tests.rs#L36 "rewinds")

A hunk applies where its search lines occur once as whole lines. A model
often drops the indent of the lines it searches for, or adds to it:
where they occur nowhere as they are, but once as a block moved left or
right, the hunk applies there and its replace lines are moved by the
same amount. [`agents/shift.rs:32`](../../../userland/agent_forge/src/agents/shift.rs#L32 "place") [`tests/patch_shift_tests.rs:27`](../../../userland/agent_forge_proofs/src/tests/patch_shift_tests.rs#L27 "h") Pasted as it
came, the first replace line keeps the indent of the line it replaced
and the rest keep none, and a Python file stops parsing.
A hunk whose `>>>>>>> REPLACE` line the model left out ends where the
next hunk opens or its fence closes, and one with no `=======` line
splits at its `>>>>>>> REPLACE` line when lines follow it. [`agents/patch.rs:33`](../../../userland/agent_forge/src/agents/patch.rs#L33 "REPLACE") [`tests/patch_tests.rs:24`](../../../userland/agent_forge_proofs/src/tests/patch_tests.rs#L24 "hunk")
An `EDIT:` block with no such hunk is read as a unified diff, the form
of `diff -u`: each `@@` hunk searches for its context and `-` lines and
puts its context and `+` lines in their place, its line numbers unused,
so it lands only where its lines occur once. [`agents/unified.rs:29`](../../../userland/agent_forge/src/agents/unified.rs#L29 "unified") [`tests/unified_tests.rs:40`](../../../userland/agent_forge_proofs/src/tests/unified_tests.rs#L40 "a_unified_diff_is_its_hunks_and_lands_where_its_lines_are") A block with
no hunk is the whole file where the worktree has none, else is named. [`tests/hunkless_tests.rs:33`](../../../userland/agent_forge_proofs/src/tests/hunkless_tests.rs#L33 "rewinds")
A fenced block whose first line names its file in a comment
(`# FILE: <path>`, `// FILE: <path>`) is that file whole, the line of the
name left out. [`agents/edits.rs:17`](../../../userland/agent_forge/src/agents/edits.rs#L17 "FILE") [`tests/edit_tests.rs:25`](../../../userland/agent_forge_proofs/src/tests/edit_tests.rs#L25 "a_file_after_an_edit_block_is_read_whole")

After an attempt that came close, the edit is what is asked for. Close
is a report that names at least three checks passed and one or two
failed: a small model that writes such a file again whole tends to lose a
part that was right while it mends the part that was wrong.
[`agents/close.rs:76`](../../../userland/agent_forge/src/agents/close.rs#L76 "close") [`tests/close_tests.rs:42`](../../../userland/agent_forge_proofs/src/tests/close_tests.rs#L42 "close_is_some_checks_failed_and_most_passed") The one exception is a coder told to write the files whole after
two answers in a row that changed nothing: it is asked for the files and
not for an edit as well. [`agents/close.rs:68`](../../../userland/agent_forge/src/agents/close.rs#L68 "mends") [`agents/close.rs:62`](../../../userland/agent_forge/src/agents/close.rs#L62 "AGAIN") A coder of the tier-2 run on the
8 GB class, asked both ways at once, sent an edit of a sealed test.

## The tester speaks once

A tester writes extra tests only for a change that already passes its
sealed tests, and its failing test is evidence for the reviewer, never a
veto. [`forge/verify.rs:18`](../../../userland/agent_forge/src/forge/verify.rs#L18 "tester") [`forge/review.rs:17`](../../../userland/agent_forge/src/forge/review.rs#L17 "evidence") The tester is asked once for
a task; its file is kept in `added/<task>/` and run again on every later
change the sealed tests pass, so the coder is held to one set of extra
tests. [`forge/extra.rs:56`](../../../userland/agent_forge/src/forge/extra.rs#L56 "added") A kept file that failed a change the reviewer then rejected, and that
fails the next change the sealed tests pass too, is set aside for that
change, and the reviewer reads the diff alone. [`forge/extra.rs:49`](../../../userland/agent_forge/src/forge/extra.rs#L49 "aside")
The sealed tests are the specification. A file that judges nothing (it
does not parse, or never reaches the code) is not kept, and the tester is
asked again. [`forge/extra.rs:103`](../../../userland/agent_forge/src/forge/extra.rs#L103 "judges") The proofs are [`tests/tester_tests.rs:30`](../../../userland/agent_forge_proofs/src/tests/tester_tests.rs#L30 "tested") and [`tests/tester_kept_tests.rs:38`](../../../userland/agent_forge_proofs/src/tests/tester_kept_tests.rs#L38 "engine").

A small reviewer can still take such a test for a fault, one the project
contradicts, and reject a change that passes every sealed test. A
rejection of a change whose sealed tests pass is so asked again of the
larger model `coder_up` names, shown the first reason, and its verdict
stands; with no larger model the first stands. [`forge/review.rs:74`](../../../userland/agent_forge/src/forge/review.rs#L74 "coder_up") [`tests/review_second_tests.rs:29`](../../../userland/agent_forge_proofs/src/tests/review_second_tests.rs#L29 "engine")

## Engines

Roles ask through one trait, `engine::Engine::ask`. [`engine/abi.rs:104`](../../../userland/agent_forge/src/engine/abi.rs#L104 "Engine")
Behind it, Tide in process: each question is a deterministic session
whose receipt digest the run keeps in `talk/` [`engine/tide.rs:115`](../../../userland/agent_forge/src/engine/tide.rs#L115 "receipt") [`forge/talk.rs:19`](../../../userland/agent_forge/src/forge/talk.rs#L19 "receipt"), its text turned into
tokens by `agent_tokens` [`engine/tide.rs:25`](../../../userland/agent_forge/src/engine/tide.rs#L25 "agent_tokens"). Or the server of llama.cpp on the loopback. [`engine/llama.rs:18`](../../../userland/agent_forge/src/engine/llama.rs#L18 "loopback") A models
line `<name> tide <gguf>` puts a model on Tide. [`cli/run.rs:37`](../../../userland/agent_forge/src/cli/run.rs#L37 "tide")
