# ADR 0006, extended: the third security review of the proc macro record

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page,
status proposed.

The third review checked the record, as revised after the
[second](0006-clang-lld-image-bound-proc-macro-review-2.md), against the
kernel and the pinned source. It found the core sound: a process of its
own, only bytes crossing, the tool form, a fresh empty root and caps
`0x19`; and the insert and list of the children page ordered right. It
rejected the record as written, on the ending of the children against
the finalize, on metadata read from an image the crate links, and on
bounds rustc-test could not observe, and set four conditions.

## Findings

| Finding | Response |
|---|---|
| 1, major: the finalize, run from the timer of any CPU, gives the children to pid 1, so a list taken after the queue finds none | the list is taken between the zombie store and the queue; `reparent_orphans` ends a local child of a marked parent as a backstop; the race model has a drain on another CPU ([children](0006-clang-lld-image-bound-tool-children.md), C1) |
| 2, major: metadata read from the program, whose `.rustc` section the crate can fill, is decoded as trusted | no metadata is linked into the program; rustc-test records the sha256 of the rmeta and the program it compiled and decodes the rmeta alone (main page, items 1 and 3; C2) |
| 3, major: rustc-test cannot read the caps of a start or the run ticks of a child, and a request every 59 s stalls an expansion for years | a start word that takes no console grant, so the kernel sets `0x19`; run ticks are dropped for a total time of 600 s per expansion beside the 60 s idle (children page; [bounds](0006-clang-lld-image-bound-proc-macro-bounds.md), Budgets; C3) |
| 4, medium: the answer cap is checked after the answer is built; serving is not charged; symbols live for the session; the premise that nothing ends rustc-test is false | printing into a writer that stops at the cap, with a printed length per handle; 1 GiB answered and 256 MiB of symbols per compile; every panic of a compile is its exit code; the goal restated (bounds page; C4) |
| 5, medium: a filter on the streams of rustc-test cannot tell its newlines from those of a macro | the output of rustc goes to `out/cargo.log`; only a reason of one line reaches a stream, escaped of C0, C1 and ESC (bounds page, Output; C4) |
| 6, medium: answers by `MkProcInput` take 1 MiB a call into 8 MiB a sender, and a macro can queue requests without reading | answers in pieces of 1 MiB; half duplex, each request naming the last answer; time spent on a full queue counts against the macro (bounds page, Frames; C4) |
| 7, minor: fd 2 is the frame pipe, so `eprintln!` and a panic would write into it | `serve` points fd 2 at null and writes frames itself in calls of 256 bytes (main page, item 4) |
| 8, minor: ends that skip the teardown, a pid used again, kept output, the lock order, the start in flight, a proof that proves nothing | the backstop; each end checks the record is still the one listed; kept output released; the lock order of `child_limits.rs`; the install check stated as required; the proof of `ends_with` dropped for the race model (children page) |
| 9, minor: citations | corrected: `symbol.rs:96-122`, `server.rs:392` as the patch to be, `runs.rs:53`, `start_rule.rs:83`; the host.sh test is a new check of a file that exists |
| 10, minor: `#[link]` narrower than T3; a denylist of requests; frames allocated from their length; an answer type from the macro | `#[link]` held to T3; an allowlist; bytes kept as they arrive; an answer type ends the macro (bounds page) |

## Conditions

| Condition | Met by |
|---|---|
| C1 | finding 1 |
| C2 | finding 2 |
| C3 | finding 3: the start word is a kernel change on the children page; run ticks are not claimed |
| C4 | findings 4, 5 and 6 |
