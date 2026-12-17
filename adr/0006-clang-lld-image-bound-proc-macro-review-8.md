# ADR 0006, extended: the eighth security review of the proc macro record

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page,
status proposed.

The eighth review read the record, as revised after the
[seventh](0006-clang-lld-image-bound-proc-macro-review-7.md), against the
kernel and the drive code. It found every cited line as the pages state
it, bit 11 free, the ceiling less FileSystem `0x19`, the lock order held
by the trap as by the start, the flag and the making of a thread ordered
by the table lock, and no path from a macro process past the file
service. It accepted the record with conditions.

## Findings

| Finding | Response |
|---|---|
| F1, medium: init runs at Low in bands with no aging, and only its own loop raised it, so a Normal process ready on every CPU kept it from the teardown it owes | the site that flags calls `priority::raise`, which lifts init to Normal and wakes it, as a queued start does; init lowers itself only when the count is 0; a booted step with a Normal spinner on every CPU ([children](0006-clang-lld-image-bound-tool-children.md), [tests](0006-clang-lld-image-bound-proc-macro-tests.md)) |
| F2, minor: a thread flagged inside a syscall returns to user, which asks no `is_dead`, and runs until a tick | the return to user of a syscall or a trap reads the flag and parks a flagged thread; a proof row and a booted step |
| F3, minor: `routes_word` serves every form, so stripping bit 11 there takes it silently on the others | the tool form strips it before `routes_word`, which keeps it for every other form, where it is EINVAL; a proof row |

A second check found these closed and accepted the record, once the step
for F1 failed the resume of rustc-test, so that init and not the
teardown of rustc-test ends the macro, and the glue row said that init
alone tears a flagged record down, as the flagging site takes the locks
of `raise`. Both are on the pages.
