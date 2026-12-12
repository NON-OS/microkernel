# nonos_rustc: rustc and cargo for NONOS

The recipe that cross builds rustc, cargo and rust-lld of the pinned
nightly (`tools/nonos_rustc/pins.py`: the source tarball of 2026-01-16,
commit `22c74ba9`, held to its sha256) to run on NONOS and build Rust
programs for `x86_64-nonos-user`, the target whose std is
`toolchain/nonos-std`. rustc-test (`userland/capsule_rustc_test`) carries
the result, compiles, links and runs hello world with it, and builds
ripgrep 15.2.0 from its sources and its `Cargo.lock` with cargo, offline.
So far the proof of the recipe has run here (below); the full build is a
job of the build runner, and nothing has run on NONOS yet.

| File | What it does |
|---|---|
| `build.sh` | the whole build, or with `NONOS_RUSTC_PROOF=1` the proof of the recipe |
| `carry.sh` | the layout carried on NONOS, each program checked native |
| `patches/0001-rustc-driver-rlib-for-a-static-host.patch` | rustc_driver as an rlib too |
| `drive/` | rustc-test: runner, steps, ELF check, rustc in the process, pack |
| `test/host.sh` | the Linux reference of rustc-test |
| `test/std_proof.sh` | std of NONOS checked, the host std linked on the NONOS C library, proc-macro refused |
| `test/` | inputs, expected outputs, `rustc-test.steps` |
| `tools/nonos_rustc` | pins, bootstrap.toml, target spec, vendoring, proc-macro check, pack |

## The route

rustc runs as the builtin triple `x86_64-unknown-linux-musl`, linked as
one static PIE with the NONOS C library (`userland/nonos_musl`) in place of
musl and with libc++ of `userland/nonos_libcxx`, the route clang takes
(`userland/nonos_llvm`). It builds for `x86_64-nonos-user`, the spec the
tree has (`userland/x86_64-nonos-user.json`, unchanged), carried as
`lib/rustlib/x86_64-nonos-user/target.json`, where rustc looks for the spec
of a target it was not built with. The bootstrap runs on the build machine
(`build = "x86_64-unknown-linux-gnu"`) with the `bootstrap.toml` of
`tools/nonos_rustc/bootstrap.py`: 75 lines, 57 keys, each one the
`bootstrap.example.toml` of the pinned source documents
(`tools/nonos_rustc/test_bootstrap.py`). Its stage 0 is the pinned
nightly, the commit of the source (`local-rebuild`), and LLVM is the one
of the source, so the bootstrap fetches nothing; the Nix build gives it
the source, the crate and the vendored crates as fixed outputs
(`tools/nix/capsules.nix`).

rustc is not hosted on the std of NONOS (a triple `x86_64-unknown-nonos`)
because LLVM, which rustc holds, is C++ on a C library, and the two cannot
share one thread pointer: std of NONOS sets the FS base of each of its
threads itself (`toolchain/nonos-std/sys/thread_local_key/nonos.rs:42`)
and so does the C library (`userland/nonos_musl/overlay/src/nonos/sys.c:640`),
and a thread std starts has no thread of the C library under it, so the
first `malloc` or `errno` of LLVM on it reads a stranger. On the musl
triple, std is the std of Linux on the NONOS C library and the C library
owns every thread. `test/std_proof.sh` links that std with nonos-c++ into
a program that runs Rust and C++ together; `tools/nonos-native-check` finds
a static PIE of 1 074 064 bytes, 2110 relative relocations and no other,
and 68 trapping functions, each the one of that name in the NONOS C library.

## What is static, and what cannot be

| Piece | On NONOS |
|---|---|
| rustc | `rustc_driver` and LLVM linked into rustc-test as rlibs and archives; the codegen backend is built in (`rust.codegen-backends = ["llvm"]`), never loaded |
| `librustc_driver.so` | cannot be: a static host has no shared objects, and the crate built only as a dylib is dropped under `crt-static` musl, so the patch adds `rlib` |
| proc-macro crates | cannot be: the target has no dynamic linking, and rustc drops the crate type (`dropping unsupported crate type proc-macro`, `test/std_proof.sh` step 3) |
| codegen backends as plugins, `-Zcodegen-backend=path` | cannot be: NONOS has no dlopen |
| cargo, rust-lld | static PIEs on the NONOS C library and libc++, checked by `tools/nonos-native-check` |
| zlib, zstd, libxml2 in LLVM | left out (`tools/nonos_rustc/bootstrap.py`): the NONOS sysroot has none |
| libgit2, libcurl, libssh2, OpenSSL in cargo | built in from their vendored C sources with nonos-cc (`cargo-native-static`); never used, as cargo runs `--offline --locked` |

The proc-macro decision is tested: `tools/nonos_rustc/procmacro.py` walks
the resolve of ripgrep for `x86_64-nonos-user` and refuses the build if any
package it takes is a proc-macro. ripgrep 15.2.0 for NONOS takes 38 nodes,
33 packages built, none a proc-macro; with its dev dependencies the walk
finds `serde_derive` and refuses (`tools/nonos_rustc/test_procmacro.py`).

## ripgrep, vendored

The crate is held to the sha256 of crates.io, its `Cargo.lock` is the one
kept at `tools/nix/locks/ripgrep-15.2.0.Cargo.lock`, and `cargo vendor` of
the pinned nightly writes 53 packages whose tarball is held to
`VENDOR_SHA256` in `tools/nonos_rustc/pins.py` (the same bytes from four
fresh unpacks). rustc-test checks each vendored package against the
checksum of the lock again on NONOS (step `rg.vendor`). Nothing on NONOS
reaches a network: the build has no fetch step and the capsule holds no
network capability.

## Starting what was built

Nine of the packages ripgrep takes have build scripts (anyhow, the three
crossbeam crates, serde, serde_core, serde_json, zmij, ripgrep), which
cargo starts; rustc starts rust-lld to link; the run steps start hello and
rg. rustc-test runs rustc in its own process (`drive/compile.rs`) and is
the `RUSTC_WRAPPER` of cargo, but cargo, the linker and what they build
are children. A test tool holds neither ProcessSpawn nor LocalSign, so
these steps record the refusal until the review of
`adr/0006-clang-lld-image-bound-rustc.md`.

The pack holds no mode. The runner gives the two programs it carries,
`rust/bin/cargo` and `rust/lib/rustlib/x86_64-unknown-linux-musl/bin/rust-lld`,
mode 0755 when it writes them (`drive/mode.rs`), and fails if that call
fails. Both are named by path, and cargo takes a path as given: it checks
neither the mode nor `access` with `X_OK`, which the NONOS C library
answers EACCES for any file that is not a directory
([`fd.c:1746`](../nonos_musl/overlay/src/nonos/fd.c#L1746 "do_access")).

## Proved here

- the source tarball, the ripgrep crate and the vendored tarball each at
  its pinned sha256; rustc-dev is the rustup component of the same
  nightly, not pinned here (`test/host.sh`, `RUSTC_DEV_LIB`); the patch
  applies with no fuzz
- `test/std_proof.sh`: `cargo check -Zbuild-std` of std, panic_abort,
  panic_unwind, proc_macro and test for `x86_64-nonos-user` on the pinned
  source with std of NONOS applied; the host std linked as above;
  proc-macro refused
- `test/host.sh`, the Linux reference: SUMMARY total 9 pass 9, in about
  45 s, hello 2063 relocations and rg 21994, relative or IRELATIVE
- `python3 -m unittest discover -s nonos_rustc -t . -p 'test_*.py'` in
  `tools`: 34 tests

Not run here: the bootstrap (about 30 GB of disk), so no size of rustc on
NONOS is measured yet; `build.sh` writes it to `sizes.txt`.
