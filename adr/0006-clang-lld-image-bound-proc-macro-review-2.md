# ADR 0006, extended: the second security review of the proc macro record

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page,
status proposed.

The second review checked the response to the
[first](0006-clang-lld-image-bound-proc-macro-review.md) against the
pinned source and the kernel. It found the core sound: a process of its
own, only bytes crossing, the tool form, and caps below those of a build
script. It found four findings of the first review open, a channel that
could lose frames, a kernel change named in one sentence, and a time bound
too tight for an emulated machine. Its verdict was accept with conditions;
the third review checks the changes below.

## Findings

| Finding | Response |
|---|---|
| M1, major: a group nested a level per request through stream handles outgrows the stack that drops or prints it, and the guard page then ends rustc-test | each stream handle carries its depth, and a result past 256 is refused ([bounds](0006-clang-lld-image-bound-proc-macro-bounds.md), Decoding) |
| M2, major: `concat_streams` copies trees, so a stream doubles per request, and answers of any size are built | a budget of token trees held per expansion, counted as made, and a cap on an answer before it is encoded (bounds, Budgets) |
| M3, major: the file loader covers sources, `#[path]`, `include_*` and `#[debugger_visualizer]`, not `.incbin`, `#[link]` static libraries with `+verbatim`, metadata or lld | a patch refuses a `#[link]` name with `/` or `..` under `+verbatim`; `.incbin`, metadata, rlibs and lld are named as bounded only by the root of rustc-test (bounds, What a compile reads) |
| M4, major: text a macro chooses reaches output through diagnostics, and also through `compile_error!`, notes and its panic message | control characters escaped where output leaves rustc-test, on every byte it writes (bounds, Output) |
| M5, major: a full pipe answers EAGAIN and the C library turns it into EIO, so a large answer breaks | frames on the stderr pipe, stdout to null, written with `MkStderrWrite` and asked again on EAGAIN; a 4 MiB test against a slow reader (main page, item 4; bounds, Frames) |
| M6, major: ending the children of a tool is new kernel behaviour, unspecified | a page of its own: the rule, where it runs, the race with a start in flight, the lock order, output, the other tools, proofs and booted steps ([children](0006-clang-lld-image-bound-tool-children.md)) |
| M7, major: a 60 s wall time per expansion fails large derives under emulation and charges the macro for the time of the compiler | 60 s only of waiting on the macro with no frame from it, and a run tick bound set from a measured run of large derives under TCG (bounds, Budgets) |
| m1, minor: `Span::local_file` and `CARGO_MANIFEST_DIR` give paths of the run | both remapped (bounds, Checked values; main page, item 5) |
| m2, minor: console grants could widen the caps | no grants; rustc-test refuses a start whose caps are not `0x19` (main page, item 4) |
| m3, minor: an entry that aborts aborts rustc-test | it answers a failed expansion (main page, item 2) |
| m4, minor: the place no child root reaches was not named | `<run>/tool/target`, with a test that a build script cannot write there (main page, item 3) |
| m5, minor: a start carries at most 4096 bytes | a short list of variables, and a start over it fails naming the variable (main page, item 5) |
| m6, minor: an LRU of 2 loses state and can thrash | at most 4, as no build script runs during a compile with jobs 1; the loss of state is listed (main page, items 6 and the losses) |
| m7, minor: cfgs differ from Linux | the Linux comparison compares output, not cfgs (main page, Tests) |

## Answers to its questions

- The tool form admits the caps asked for, so CoreExec, IPC and Memory
  are admissible; the console grants are what had to be dropped (m2).
- A std program on the NONOS C library starts with no FileSystem: nothing
  at its start reaches the file service, and `/dev/null` is answered in
  the library. Macros that read files lose that, listed on the main page.
- `expand_expr`, `track_path` and `save_span` are unstable, and no stable
  macro crate of those checked calls them; refusing them breaks none.
