# ADR 0006, extended: the fourth security review of the proc macro record

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page,
status proposed.

The fourth review checked the record, as revised after the
[third](0006-clang-lld-image-bound-proc-macro-review-3.md), against the
kernel and the pinned source. It found C3 met: the start word only
narrows, `local_admit` still holds the caps to the ceiling and to the
caller. It rejected the record on C1 and C2, found C4 met in part, and
found the named tests unable to catch the dangerous case in three places.

## Findings

| Finding | Response |
|---|---|
| N1, major: cargo names the program by an exact path, and the locator reads and prefers its `.rustc` section before any hook runs; a section linked by `.incbin` under the real SVH is decoded | a patch to the locator records such a candidate with no metadata read; the metadata comes only from the hashed rmeta; the test forges the section under the real SVH (main page, item 3; C2) |
| N2, major: a child mid-install has no mark yet, so the list skips it, and the backstop gives it to pid 1 | the rule ends every child of a tool, whatever its mark; the install flag holds its pid until the install lets go, and a dead pid is never switched to; the race model has the mark and run queue events ([children](0006-clang-lld-image-bound-tool-children.md); C1) |
| N3, major: diagnostic text is not bounded, and the streams of a compile are read whole | 64 KiB a message, 1 MiB an expansion, 16 MiB a compile; the streams read with a cap of 16 MiB ([bounds](0006-clang-lld-image-bound-proc-macro-bounds.md); C4) |
| N4, medium: `mark_failed` calls no teardown, so no finalize and no backstop runs for it | for a marked record it queues the pid for the list and the ending alone, run by the drain (children page; C1) |
| N5, medium: answer numbers are predictable, so a macro can write requests ahead and never read | a random nonce per answer, echoed by the next request; any other number ends the macro; the count starts again per expansion (bounds page, Frames; C4) |
| N6, medium: `Span::local_file` answers the unremapped path | patched to answer none for a remapped file (bounds page) |
| N7, medium: the output of a run step and the errors of cargo reach the records unescaped | every record escaped as written, by code point: C0, C1, DEL, U+2028, U+2029 (bounds page, Output; C4) |
| N8, minor: `from_str` keeps the whole string as a source file | the whole string counts, with symbols interned at decode and by `track_env_var` (bounds page, Budgets) |
| N9, minor: a child ended pushes out kept output before its release | a child the teardown of a dead tool ends is not retained (children page) |
| N10, minor: ending by pid leaves a window for a pid used again | the teardown takes the record listed (children page) |
| N11, minor: `into_trees` handles, indentation, and the patch scope | real depth on such handles; the capped writer the one bound; the scope names `rustc_metadata`, `rustc_ast_pretty` and `rustc_span` |
| N12, minor: live macros between expansions are not bounded | rustc-test drains their stderr and ends one that wrote (main page, item 6) |
| N13, minor: starts per compile are not bounded | at most 64 (main page, item 6) |
| N14, minor: `injected_env_var`, the bit of the start word, `PENDING`, memory | `injected_env_var` refused; bit 11, stripped by `routes_word`, EINVAL beside another form; the two `PENDING` told apart; memory bounded by the kernel alone, as for a build script |

## The tests it named

The tests that could not catch the dangerous case now can: the forged
section under the real SVH, the macro that writes requests ahead, and the
race model with the mark and run queue events. `run.kill-mid-start` waits
at a pause of a debug feature and `run.kill-idle` forces a drain, so
neither hits its window by chance; the tests of large diagnostics and of
run step output are new ([tests](0006-clang-lld-image-bound-proc-macro-tests.md)).
