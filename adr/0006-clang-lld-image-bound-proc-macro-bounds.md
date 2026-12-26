# ADR 0006, extended: what the compiler refuses and bounds for a macro process

Part of the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page, accepted,
tested on the [tests](0006-clang-lld-image-bound-proc-macro-tests.md) page. Paths under `rustc-nightly-src/` are in the pinned source tarball;
the patches are to `library/proc_macro`, `rustc_expand`, the printer of
`rustc_ast_pretty` and `Span::local_file` of `rustc_span`.

A crate can already stall a compile with no macro, by `macro_rules!` under
a raised recursion limit or a long constant evaluation. So the goal is
that a macro process reaches nothing through rustc-test, which holds
LocalSign and ProcessSpawn, holds no more of it than these bounds, and
ends with it (children page), with the kernel up.

## Frames

One type byte, a 4-byte little-endian length, a 4-byte sequence number,
then the bytes. A macro sends requests and its result; rustc-test sends
answers, and an answer type from the macro ends it. A frame over 64 MiB
ends it before any byte is kept, and the bytes are kept as they arrive,
never allocated from the length. The protocol is half duplex: each
answer carries a fresh 64-bit nonce from the random bytes of the kernel
(getrandom), the input that starts an expansion being answer 1, and the
next request or the result must echo it and name the number of that
answer, counted from 1 in each expansion. Any other number or nonce, an
earlier one or one ahead, ends the macro, so it cannot write requests
ahead of answers it has not read. Answers go by `MkProcInput` in pieces
of at most 1 MiB ([`src/ipc/nonos_channel/limits.rs:26`](../src/ipc/nonos_channel/limits.rs#L26 "MAX_MESSAGE_SIZE")) into the share of
one inbox, at most 8 MiB
([`src/ipc/nonos_inbox/budget/limits.rs:22`](../src/ipc/nonos_inbox/budget/limits.rs#L22 "SHARE_BYTES_MAX")); a full queue is asked again,
on the time of the macro (Budgets). Frames from the macro go by
`MkStderrWrite` in calls of at most 256 bytes, asked again on EAGAIN, as a full pipe answers
([`src/syscall/microkernel/stdout_deliver.rs:91-95`](../src/syscall/microkernel/stdout_deliver.rs#L91-L95 "into_inbox")).

## Decoding

Some inputs abort or exhaust the stack rather than panic. Each is bounded
before it is decoded:

- a vector length is held to the bytes left in the frame divided by the
  smallest encoding of one element (`bridge/rpc.rs:226-235`);
- a `Diagnostic` nests at most 2 levels of `children` (`bridge/mod.rs:492-497`);
- a string for `from_str` or `literal_from_str` nests delimiters at most
  256 deep, counted before the lexer sees it
  (`rustc-nightly-src/compiler/rustc_parse/src/lexer/tokentrees.rs:14,54`);
- each stream handle carries its depth, a handle made by `into_trees` the
  real depth of its subtree, and a `from_token_tree` or `concat_*` whose
  result would nest past 256 is refused
  (`rustc-nightly-src/compiler/rustc_expand/src/proc_macro_server.rs:376-382`);
- the method tag and the result are decoded inside the guard of the
  strategy: a bad one is a failed expansion, not an internal error
  (`bridge/server.rs:177,377`).

The rustc thread, one per compile, has a guard page below its stack, and
every panic of a compile is its exit code.

## Budgets

A patch gives each expansion handle counters of its own from 1, where
`HandleStore::new` takes the static ones of the `Client` today
(`bridge/server.rs:392`). A limit reached ends the process and fails the
expansion, or the compile for one of a compile:

| Limit | Value |
|---|---|
| requests, per expansion | 1 048 576 |
| live handles, per expansion | 1 048 576 |
| token trees held by the streams of an expansion, counted as made (`concat_streams` copies, `proc_macro_server.rs:666-676`) | 16 777 216 |
| an answer | 64 MiB, counted as it is printed, indentation included: `to_string` writes into a writer that stops at the cap, the one bound; the printed length a handle carries only refuses early |
| bytes answered, per compile | 1 GiB |
| bytes from macros that live for the session, per compile: each whole string given to `from_str` or `literal_from_str`, which adds a source file (`proc_macro_server.rs:486-494, 565-572`), each symbol interned at decode (`bridge/symbol.rs:102-106`) and by `track_env_var` | 256 MiB |
| diagnostics, per expansion | 256 |
| text of diagnostics: one message, one expansion with every message and child, one compile | 64 KiB, 1 MiB, 16 MiB |
| spans: one diagnostic, one expansion | 256, 65 536 |
| diagnostics of a compile, those rustc emits for the items of macros counted | 65 536 |
| bytes rustc writes to its stdout and its stderr, per compile: each is a pipe drained by a thread of rustc-test that keeps the cap, discards the rest and fails the compile past it, so no file is read whole | 16 MiB each |
| token trees decoded from macros and expansions, per compile; time of every expansion of a compile | 67 108 864 and 262 144; 3600 s |
| time waiting on the macro with no frame from it | 60 s |
| time of one expansion, waiting and serving | 600 s, four times the booted run under emulation (TCG) of serde_derive on a struct of 300 fields and an enum of 500 variants |

## Requests

The server answers only the methods of the stable `proc_macro` API, an
allowlist in the patch; any other fails the expansion before it reaches
the compiler: `expand_expr`, which would expand `include_bytes!` and
`env!` with the reach of rustc-test (`proc_macro_server.rs:578-640`);
`track_path`, written into dep-info escaped for spaces alone
(`rustc-nightly-src/compiler/rustc_interface/src/passes.rs:555-558`);
`save_span`, `recover_proc_macro_span`; and `injected_env_var`, which
would answer `OUT_DIR` and the real `CARGO_MANIFEST_DIR`. `track_env_var`
stays, as dep-info escapes the newlines of what it records.

## Checked values

A literal of kind `ErrWithGuar` is refused (`proc_macro_server.rs:91-99`);
an ident must be one (`proc_macro_server.rs:384-387`); a literal is lexed
again. rustc-test passes `--remap-path-prefix` for the run directory, so
`Span::file` and the debug form of a span answer the remapped path, and
`CARGO_MANIFEST_DIR` is remapped the same way. `Span::local_file` answers
the unremapped name (`proc_macro_server.rs:699-711`), so a patch has it
answer none for a remapped file.

## Output

Text a macro chooses reaches the output of rustc through its diagnostics,
`compile_error!`, notes and its panic message, and the output of a program
built with its expansion. With cargo in rustc-test
(`userland/nonos_rustc/cargo.md`) the output of rustc goes to
`out/cargo.log`; rustc writes at most 16 MiB a stream (Budgets), so the
disk and the read back are bounded. rustc-test writes only its records,
a line each, and escapes every record as it writes it, the reasons of a
failed build and of a failed run step among them: each C0 and C1
control, DEL, U+2028 and U+2029 by code point, every byte not in a valid
UTF-8 sequence, and the escape character itself. So no text of a macro
starts a line of the serial log, however a reader splits it.

## What a compile reads

rustc-test runs each compile with a file loader that reads only the
sources of the unit, its OUT_DIR, the deps directories and the sysroot,
which covers modules and `#[path]`, `include_str!` and `include_bytes!`
and `#[debugger_visualizer]`. A patch holds a `#[link]` name to the rule
T3 holds a `-l` to: no `/`, no `..`, no `+verbatim`
([fourth review](0006-clang-lld-image-bound-review-4.md)). Bounded only
by the root of rustc-test: `.incbin` and `.include` in `asm!` and
`global_asm!`, read by LLVM; crate metadata and rlibs; reads of lld.
