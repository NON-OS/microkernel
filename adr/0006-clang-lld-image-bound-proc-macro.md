# ADR 0006, extended: a proc macro in a process of its own

**Status:** accepted, 2026-12-17, after eight security reviews
([1](0006-clang-lld-image-bound-proc-macro-review.md), [2](0006-clang-lld-image-bound-proc-macro-review-2.md), [3](0006-clang-lld-image-bound-proc-macro-review-3.md),
[4](0006-clang-lld-image-bound-proc-macro-review-4.md), [5](0006-clang-lld-image-bound-proc-macro-review-5.md), [6](0006-clang-lld-image-bound-proc-macro-review-6.md),
[7](0006-clang-lld-image-bound-proc-macro-review-7.md), [8](0006-clang-lld-image-bound-proc-macro-review-8.md)); it lands one part at a time, each with its tests.
A trust path change (spawn, the end of the children of a tool): nothing
here is built before it is accepted. Part of
[ADR 0006](0006-clang-lld-image-bound.md), extending the
[rustc](0006-clang-lld-image-bound-rustc.md) page, which keeps proc macros
refused. The [bounds](0006-clang-lld-image-bound-proc-macro-bounds.md),
[children](0006-clang-lld-image-bound-tool-children.md) and
[tests](0006-clang-lld-image-bound-proc-macro-tests.md) pages hold the
limits of the compiler side, the kernel changes, and the tests.

Paths under `rustc-nightly-src/` are in the pinned source (`tools/nonos_rustc/pins.py`).

## Context

rustc loads a proc-macro crate as a shared object and reads one symbol,
the list of its macros
(`rustc-nightly-src/compiler/rustc_metadata/src/creader.rs:907-917`).
They are built for the host, `x86_64-unknown-linux-musl` on the NONOS C
library, which has no loader for a shared object. So rustc-test refuses
any graph with a proc macro ([`procmacro.py`](../tools/nonos_rustc/procmacro.py)),
and with it serde_derive, thiserror, the derive of clap and tokio.

The bridge between rustc and a macro is a byte protocol: each request is
encoded into a buffer and answered with another
(`rustc-nightly-src/library/proc_macro/src/bridge/mod.rs:153-163`);
streams and spans cross as numbers the compiler keeps, symbols as strings
(`bridge/symbol.rs:96-122`), and the compiler decodes in safe Rust
(`bridge/mod.rs:130-140`). Across processes only the bytes of a buffer
may cross, never the buffer, which holds a pointer and two function
pointers (`bridge/buffer.rs:8-15`).

## Decision

On a host that cannot load a shared object, a proc macro runs as a
program of its own, which speaks the bridge as bytes to rustc-test.

1. **Built as a program.** rustc builds a proc-macro crate for such a host
   as a static executable, under the `lib*.so` name the locator asks for
   (`rustc-nightly-src/compiler/rustc_metadata/src/locator.rs:783-786`):
   the list of the harness
   (`rustc-nightly-src/compiler/rustc_builtin_macros/src/proc_macro_harness.rs:283`)
   and a `main` handing it to a new `proc_macro::bridge::client::serve`.
   No metadata is linked into it: rustc writes the metadata of the crate
   as an rmeta beside it. The check of a command (`cargo.md`) takes the
   `-C prefer-dynamic` cargo gives such a crate, and no other crate.
2. **Loaded as a program.** In place of `dlsym_proc_macros`, the loader
   hands the path to a hook set by the program holding rustc. Each macro
   is an expander whose strategy sends frames to the process. The remote
   `Client` has an entry that, if ever called, answers a failed expansion.
   With the hook unset, rustc loads a shared object as before.
3. **Taken only as rustc-test wrote it.** rustc-test runs the compile of
   the macro crate itself (cargo in its process,
   [`cargo.md`](../userland/nonos_rustc/cargo.md)) and records, as the
   compile returns, the sha256 of the program and of the rmeta under the
   path. The locator reads the `.rustc` section of a dylib candidate, and
   prefers it, and an rmeta candidate through its own read, before any
   hook runs (`locator.rs:530-536`, `:551-553`, `:879-906`). A patch
   serves both files of a crate in the record, whatever flavor or route
   found them, from the one read the hook hashed, and the metadata from
   the rmeta alone: name, kind and helper attributes
   (`encoder.rs:2013-2047`) among it. It refuses a dylib candidate not in
   the record. So a `.rustc` section a crate links in by `.incbin`,
   outside the file loader and the SVH, is never decoded, and the image
   started is the bytes hashed. A command reaches no file outside the
   build by `--extern` or a `-Z` key (`cargo.md`), and rustc-test refuses
   a manifest naming `cargo-features` and a configuration with
   `[unstable]`.
4. **Started as a build script is, and held tighter.** The tool form of
   the [start](0006-clang-lld-image-bound-start.md) page under
   `Authority::Developer`, no tag, and the word that takes no console
   grant (children page), so its caps are CoreExec, IPC and Memory
   (`0x19`), bit 11 taking FileSystem out in the kernel. Its root is a
   fresh empty `<run>/child/pm.<k>`.
   Its routes: stdin its own, for the answers; stdout to null; stderr a
   pipe to rustc-test for the frames. `serve` points fd 2 of the C library
   at null before the first frame and writes frames with `MkStderrWrite`
   itself, at most 256 bytes a call (`stdout_write.rs:41`), so `eprintln!`,
   the panic hook and an abort message never reach the pipe.
5. **Its environment.** `CARGO_PKG_NAME`, the `CARGO_PKG_VERSION`
   variables, `CARGO_CRATE_NAME` and `CARGO_MANIFEST_DIR` as remapped
   (bounds page), within the 4096 bytes of a start
   ([`src/process/core/argv_bound.rs:31`](../src/process/core/argv_bound.rs#L31 "ARGV_BYTES_MAX")); a start over it fails the
   expansion naming the variable.
6. **Lifetime.** Started at its first expansion. At most 4 live, the 4
   children of the [root](0006-clang-lld-image-bound-root.md) page, as no
   build script runs during a compile with jobs 1; the least recently used
   ends first, and a compile starts at most 64. Between expansions
   rustc-test drains the stderr of every live macro and ends one that wrote
   there. Each ends with its compile, and the kernel ends it with
   rustc-test ([children](0006-clang-lld-image-bound-tool-children.md)).

**Not chosen:** dlopen, which maps code a process did not start with; macros
linked into rustc-test, a fixed list; WebAssembly, an interpreter more.

## What a proc macro can reach, and what it loses

CoreExec, IPC and Memory: no file, no network, no start, no mint. By IPC
it reaches the file service alone, the one peer of a local build
([`peers.rs:36`](../src/services/registry/peers.rs#L36 "LOCAL_PEERS")),
whose gate refuses it. The kernel refuses a local build `MkDevGrant`,
which asks only a valid token today
([`mk_trust.rs:69`](../src/syscall/contract/cap_table/mk_trust.rs#L69 "MkDevGrant")),
and answers its `MkProcStat` for its own group alone. Its crash or abort
ends its own process; its memory is bounded by the kernel alone. Macros
that read files fail with the file service refusing them: pest_derive grammars, askama
templates, rust-embed, include_dir, the offline data of sqlx, and
proc-macro-crate reading `Cargo.toml` (borsh, num_enum and others). A macro
that keeps state between expansions loses it when the least recently used
rule ends it. Probes for nightly that build scripts run on Linux are
refused on both systems (`cargo.md`), so thiserror, proc-macro2 and
anyhow take the cfgs of a compiler they could not probe.

## Consequences

A compile with a proc macro pays one start per crate and a round trip per
request. The build runner measures each macro program against the 16 MiB
of [ADR 0004](0004-spawn-image-staged-in-frames-bounds.md). The patches touch `library/proc_macro`,
`rustc_expand`, the locator of `rustc_metadata`, the printer of
`rustc_ast_pretty` and `Span::local_file` of `rustc_span`, so std of NONOS
and the Linux reference build from the same patched source.
