# ADR 0006, extended: the first security review of the proc macro record

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page,
status proposed.

The review read the record against the pinned source and the start,
root, routes and fourth review pages. It found the bridge a byte
protocol decoded in safe Rust and the route sound, and the first draft
wrong in seven major places: what a hostile macro can do to rustc-test,
what it can read through it, and how its process is started and held.
Its verdict was accept with conditions. Each finding and the change it
made follow; the second review checks them.

## Findings

| Finding | Response |
|---|---|
| F1, major: a vector length, a nested `Diagnostic` or nested delimiters abort rustc-test or overflow its stack, beyond a panic | decoding bounded before it runs, and a guard page under the rustc thread, tested ([bounds](0006-clang-lld-image-bound-proc-macro-bounds.md), Decoding) |
| F2, major: handles, symbols and streams grow without limit, and a silent macro stalls the compile | per expansion: a wall time, request, handle, byte and diagnostic budgets, non-blocking I/O, the process ended on a breach (bounds, Budgets) |
| F3, major: `expand_expr` reads any file and variable rustc-test can reach and hands it back | `expand_expr`, `track_path` and `save_span` refused; a file loader confines every compile; spans remapped (bounds, Refused requests, What a compile reads) |
| F4, major: the draft tagged the process with LocalSign, which the start page and `local_sign.rs:28-30` refuse a rooted tool | the tool form under `Authority::Developer`, no tag (main page, item 4) |
| F5, major: a buffer is a pointer and two function pointers, and the draft said the same bytes cross | only the bytes of a buffer cross, with a type byte and a length checked before allocation; the remote client entry aborts if called (main page, items 2 and 7) |
| F6, major: stdout and stderr are one stream on NONOS, so a `println!` of a macro breaks the frames | `serve` keeps the output for its frames and points descriptors 1 and 2 at null first (main page, item 6) |
| F7, major: root, caps, environment, lifetime and count unstated; five macro crates meet the 4 children; a process can outlive rustc-test | a fresh empty root, CoreExec, IPC and Memory only, the cargo variables of the unit, at most 2 live by LRU, ended with the compile, and the kernel ends the children of a tool with it (main page, items 4 and 5) |
| F8, minor: the frame checks named were of the own first message of the compiler | restated from the side of the compiler (bounds page) |
| F9, minor: the handle counters were the static of the client, shared by every expansion | counters per expansion from 1, given by the strategy (bounds, Budgets) |
| F10, minor: some bad frames are internal errors; `ErrWithGuar`, idents and diagnostic text are trusted | decoded inside the guard; `ErrWithGuar` refused, idents checked, literals lexed again, diagnostics capped and stripped (bounds, Checked values) |
| F11, minor: the metadata route needs the `lib*.so` name, the section kept, one read and a start only from a deps directory | all four in the main page, items 1 to 3 |
| F12, minor: a `track_path` with a newline writes lines into dep-info | `track_path` refused (bounds) |
| F13, note: the 16 MiB size was asserted | measured by the build runner, with a test of the refusal and its errno (main page, Consequences) |
| F14, note: WebAssembly was rejected for a wrong reason | restated: it builds, and does not remove the limits the compiler side needs (main page) |

## Corrections of fact

- The refusal of a proc macro today is no loader on NONOS, not the
  output check of `rustc_session`: the host triple has dynamic linking.
- `dlsym_proc_macros` gives the name, kind and helper attributes too,
  which the metadata carries; `load_proc_macro` is patched to take them.
- A bad handle inside the arguments of a request is caught and answered
  to the macro as its own panic (`bridge/server.rs:188-193`), not a
  failed compile; only the method tag and the result were not, and are
  now.
