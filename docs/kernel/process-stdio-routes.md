# Process stdio routes

This page covers where the stdout and stderr of a process go, where its stdin comes from, and what a write to a full stream answers; part of [The kernel](README.md), next to [Processes and capsule spawn](processes-and-spawn.md).

## What it is for

Every process owns a `stdout.<pid>` inbox. Nothing drains most capsules, so a full one drops the write and the writer is told it went through. A child started with `MkProcSpawn` has a parent that reads it, and for that child a lost line is lost data, so the parent names the routes at spawn ([`src/process/stdio_route/mod.rs:22-28`](../../src/process/stdio_route/mod.rs#L22-L28 "MkProcSpawn")). `src/process/stdio_route` holds the rules alone, with no kernel state, so a proof crate can run them on the host; the syscall layer applies them ([`src/process/stdio_route/mod.rs:17-20`](../../src/process/stdio_route/mod.rs#L17-L20 "stdout_write")).

## The route byte

The three routes fit in one byte the process block keeps and one word the spawn request carries ([`src/process/stdio_route/word.rs:22-30`](../../src/process/stdio_route/word.rs#L22-L30 "Routes")):

| Bits | Stream | Values | Cite |
|---|---|---|---|
| 0-1 | stdout, `Route` | 0 `Own`, 1 `Pipe`, 2 `Parent`, 3 `Null` | [`src/process/stdio_route/types.rs:20-30`](../../src/process/stdio_route/types.rs#L20-L30 "Route") |
| 2-3 | stderr, `ErrRoute` | 0 `Stdout`, 1 `Pipe`, 2 `Parent`, 3 `Null` | [`src/process/stdio_route/types.rs:31-49`](../../src/process/stdio_route/types.rs#L31-L49 "ErrRoute") |
| 4-5 | stdin, `StdinRoute` | 0 `Own`, 1 `Parent`; 2 and 3 kept, and refused | [`src/process/stdio_route/types.rs:34-56`](../../src/process/stdio_route/types.rs#L34-L56 "StdinRoute") |

What each value means ([`src/process/stdio_route/mod.rs:29-54`](../../src/process/stdio_route/mod.rs#L29-L54 "Own")):

- stdout `Own`: its own inbox, a write to a full one dropped. `Pipe`: its own inbox, which its parent reads; full, the writer waits while the parent lives and gets a broken pipe once it has gone. `Parent`: wherever the stdout of the parent goes, by the parent route in turn. `Null`: nowhere, and the write succeeds.
- stderr `Stdout`: wherever its stdout goes, one stream. `Pipe`: its own `stderr.<pid>` inbox, which its parent reads with `MkProcError`. `Parent`: the stderr of its parent, in turn. `Null`: nowhere.
- stdin `Own`: its own `stdin.<pid>` inbox, which its parent feeds with `MkProcInput` and closes with an empty message. `Parent`: what its parent reads, by the parent stdin route.

`Routes::DEFAULT` is stdout `Own`, stderr `Stdout`, stdin `Own`: what every start but `MkProcSpawn` gets, and what a request word of zero gives ([`src/process/stdio_route/word.rs:33-35`](../../src/process/stdio_route/word.rs#L33-L35 "DEFAULT")).

## Reading and writing the byte

| Function | Behaviour |
|---|---|
| `Routes::from_request(reserved)` | `None` when a bit outside bits 0-5 is set, or stdin holds 2 or 3 ([`src/process/stdio_route/word.rs:40-54`](../../src/process/stdio_route/word.rs#L40-L54 "from_request")) |
| `Routes::from_bits(bits)` | total: any stdin value but 1 reads `Own` ([`src/process/stdio_route/word.rs:57-64`](../../src/process/stdio_route/word.rs#L57-L64 "from_bits")) |
| `Routes::bits` | packs the three fields back ([`src/process/stdio_route/word.rs:66-72`](../../src/process/stdio_route/word.rs#L66-L72 "bits")) |
| `Route::from_bits`, `ErrRoute::from_bits` | total over their two bits ([`src/process/stdio_route/types.rs:83-90`](../../src/process/stdio_route/types.rs#L83-L90 "from_bits"), [`src/process/stdio_route/types.rs:60-67`](../../src/process/stdio_route/types.rs#L60-L67 "from_bits")) |

`MkProcSpawn` strips its form bits with `routes_word` and refuses a word `from_request` rejects with `ERRNO_INVAL` ([`src/syscall/microkernel/proc_spawn/form.rs:73-79`](../../src/syscall/microkernel/proc_spawn/form.rs#L73-L79 "routes_word"), [`src/syscall/microkernel/proc_spawn/call.rs:55-57`](../../src/syscall/microkernel/proc_spawn/call.rs#L55-L57 "from_request")). The install path stores the byte with `set_stdio_routes`, a release store into the `stdio_route` field of the process block, before the process is queued ([`src/process/core/api.rs:74-81`](../../src/process/core/api.rs#L74-L81 "set_stdio_routes"), [`src/kernel_core/process_spawn/capsule_spawn/runner/install/admit.rs:30`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/admit.rs#L30 "set_stdio_routes")). `stdout_route`, `stderr_route` and `stdin_route` read it back with an acquire load; a pid with no block reads 0, the default ([`src/process/core/api.rs:51-72`](../../src/process/core/api.rs#L51-L72 "stdout_route")).

At install, `register` makes the `proc.<pid>`, `stdout.<pid>` and `stdin.<pid>` inboxes of every capsule, the last with room for `STDIN_CAPACITY`, 64 messages, and a `stderr.<pid>` inbox only when stderr is `Pipe` ([`src/kernel_core/process_spawn/capsule_spawn/runner/install/own_inboxes.rs:29-50`](../../src/kernel_core/process_spawn/capsule_spawn/runner/install/own_inboxes.rs#L29-L50 "register")).

## What a write does at each hop

`step` maps a stdout route to `Inbox(route)` for `Own` and `Pipe`, `ToParent` and `Discard` ([`src/process/stdio_route/steps.rs:23-39`](../../src/process/stdio_route/steps.rs#L23-L39 "step")). `err_step` maps a stderr route to `AsStdout`, `Inbox`, `ToParent` or `Discard` ([`src/process/stdio_route/steps.rs:42-61`](../../src/process/stdio_route/steps.rs#L42-L61 "err_step")). `when_full(route, reader_alive)` answers `Wait` for a `Pipe` whose reader lives, `Broken` for a `Pipe` whose reader has gone, and `Drop` for any other route ([`src/process/stdio_route/steps.rs:78-95`](../../src/process/stdio_route/steps.rs#L78-L95 "when_full")).

`MAX_HOPS`, 32, bounds how many parent links one write may follow; spawn depth is bounded well below it ([`src/process/stdio_route/types.rs:38-40`](../../src/process/stdio_route/types.rs#L38-L40 "MAX_HOPS")).

## Order of operations in one write

`MkStdoutWrite` and `MkStderrWrite` refuse a null pointer, a length of 0 or one over `MAX_LEN`, 256 bytes, with `EINVAL`, and a bad buffer with `EFAULT`, then copy the bytes in ([`src/syscall/microkernel/stdout_write.rs:41`](../../src/syscall/microkernel/stdout_write.rs#L41 "MAX_LEN"), [`src/syscall/microkernel/stdout_write.rs:58-75`](../../src/syscall/microkernel/stdout_write.rs#L58-L75 "with_user_bytes")).

1. `deliver` starts at the process of the writer and, for at most `MAX_HOPS` hops, follows `step`: `Discard` answers the full length, `Inbox` hands the bytes to `into_inbox`, and `ToParent` moves to the parent when it is alive, or answers `EPIPE` ([`src/syscall/microkernel/stdout_deliver.rs:32-52`](../../src/syscall/microkernel/stdout_deliver.rs#L32-L52 "deliver")).
2. `deliver_err` climbs by `err_step` the same way; `AsStdout` hands the write to `deliver` from that process, and `Inbox` writes `stderr.<pid>` as a pipe ([`src/syscall/microkernel/stdout_deliver.rs:60-81`](../../src/syscall/microkernel/stdout_deliver.rs#L60-L81 "deliver_err")).
3. `into_inbox` asks `when_full` when the inbox is full or a strict enqueue reports `QueueFull`: `Wait` is `EAGAIN`, `Broken` is `EPIPE`, `Drop` answers the full length ([`src/syscall/microkernel/stdout_deliver.rs:89-116`](../../src/syscall/microkernel/stdout_deliver.rs#L89-L116 "into_inbox")).

A chain still unresolved after `MAX_HOPS` hops answers `EPIPE` ([`src/syscall/microkernel/stdout_deliver.rs:51`](../../src/syscall/microkernel/stdout_deliver.rs#L51 "ERRNO_PIPE")).

Stdin follows the same shape on the read side: `source_of` follows `StdinRoute::Parent` up through living parents, for at most `MAX_HOPS` hops, to the process whose `stdin.<pid>` inbox the read takes from ([`src/syscall/microkernel/proc_stdin/read.rs:76-87`](../../src/syscall/microkernel/proc_stdin/read.rs#L76-L87 "source_of")).

## Who may drain a child

`may_drain(caller, parent)` allows only the recorded parent, and never pid 0; a pid with no living or retained record has `None` as parent, and nobody may read it ([`src/process/stdio_route/steps.rs:67-76`](../../src/process/stdio_route/steps.rs#L67-L76 "may_drain")). `MkProcOutput` and `MkProcError` answer `EPERM` when it refuses ([`src/syscall/microkernel/proc_output.rs:75-77`](../../src/syscall/microkernel/proc_output.rs#L75-L77 "may_drain")).

## Tests

`userland/kernel_proofs/src/stdio_route` mounts the whole module by `#[path]` as `route` ([`userland/kernel_proofs/src/stdio_route/mod.rs:21-23`](../../userland/kernel_proofs/src/stdio_route/mod.rs#L21-L23 "route")). Its `tests.rs` holds: zero is the default, each set of routes reads back from its bits, every bit outside the three fields is refused, stdin values 2 and 3 are refused, the three routes are independent, a pipe waits for a living reader and breaks without one, only a pipe ever waits, a chain of inherited streams ends within the hop bound, and only the parent may drain the output of a child ([`userland/kernel_proofs/src/stdio_route/tests.rs:23`](../../userland/kernel_proofs/src/stdio_route/tests.rs#L23 "zero_is_what_every_start_had_before"), [`userland/kernel_proofs/src/stdio_route/tests.rs:124`](../../userland/kernel_proofs/src/stdio_route/tests.rs#L124 "only_the_parent_may_drain_a_childs_output")). The local build form tests of the same crate read spawn request words through `Routes` ([`userland/kernel_proofs/src/process/local_build/form_word_tests.rs:29`](../../userland/kernel_proofs/src/process/local_build/form_word_tests.rs#L29 "Routes")).
