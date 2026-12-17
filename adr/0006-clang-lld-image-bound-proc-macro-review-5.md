# ADR 0006, extended: the fifth security review of the proc macro record

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page,
status proposed.

The fifth review checked the record, as revised after the
[fourth](0006-clang-lld-image-bound-proc-macro-review-4.md), against the
kernel and the pinned source. It found the install flag, the deferred
finalize and the dead pid skip as the children page states them, bit 11
free, and the frame budgets sound. It rejected the record on the rule
ending threads of a tool, on the reach of IPC, on the output of rustc
itself, and on metadata found by a route outside the record.

## Findings

| Finding | Response |
|---|---|
| F1, major: threads inherit the tool mark and are children of the thread that made them, so the rule ended threads of a tool | the rule runs only at the end of the leader of the group, and lists only children outside the group; a child the tool starts has the group as its parent (children page; race model and a go-test step) |
| F2, major: IPC reaches every inbox, as a local build has no peer list | not so: a local build is held to `LOCAL_PEERS` by its mark, the file service alone (`peers_local.rs:27-31`, `peers.rs:36`); the main page says so |
| F3, major: spans and the diagnostics rustc emits are not bounded, and rustc writes its streams without a cap | spans per diagnostic and per expansion, diagnostics per compile counting those of rustc, and a writer on each stream of rustc that fails the compile at 16 MiB ([bounds](0006-clang-lld-image-bound-proc-macro-bounds.md)) |
| F4, major: an rmeta found by search is read before the hook, and a file outside the record is decoded as before | both files of a crate in the record are served from the hashed read by whatever route; a dylib not in the record is refused; `--extern` and `-Z` are held in rustc-test (`cargo.md`); `cargo-features` and `[unstable]` refused (main page, item 3) |
| F5, medium: the backstop and the queue of `mark_failed` would tear down from the timer trap | no teardown runs there: each flags the child, which ends in its own context at its next switch, before any user instruction ([children](0006-clang-lld-image-bound-tool-children.md)) |
| F6, medium: "none runs after the list" cannot be met | the property is "none is entered after its teardown returns", and a flagged child runs no user instruction |
| F7, minor: bytes outside valid UTF-8 | escaped, and the escape character too |
| F8, minor: the input of an expansion | it is answer 1, with a nonce from getrandom |
| F9, minor: macros ended by rustc-test are retained | a child started with bit 11 is not retained |
| F10, minor: citations | the install flag at `create.rs:65`; `mark_failed` on any failed entry of riscv64 or aarch64; the inbox share named as one inbox; the dead pid claim replaced by a queue under the state lock |
