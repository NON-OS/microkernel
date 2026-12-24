# nonos_rustc: rustc and cargo for NONOS

The recipe that cross builds rustc, cargo and rust-lld of the pinned nightly
(commit `22c74ba9`, `tools/nonos_rustc/pins.py`) to run on NONOS and build
Rust programs for `x86_64-nonos-user`, the target whose std is
`toolchain/nonos-std`. rustc-test (`userland/capsule_rustc_test`) carries
the result, compiles, links and runs hello world with it, and builds ripgrep
15.2.0 with cargo, offline. The proof of the recipe has run here (below); on
NONOS only the vendor check has passed so far.

| File | What it does |
|---|---|
| `build.sh` | the whole build, or with `NONOS_RUSTC_PROOF=1` the proof of the recipe |
| `carry.sh` | the layout carried on NONOS, each program checked native |
| `patches/0001-rustc-driver-rlib-for-a-static-host.patch` | rustc_driver as an rlib too |
| `patches/0002-rustc-llvm-libcxx-for-a-crossed-host.patch` | libc++ for the LLVM of the NONOS host, the C++ library of its own LLVM for the build machine |
| `patches/0003-no-dual-proc-macros-for-a-static-host.patch` | the compiler proc macros built for the build machine alone, as a static host cannot load one |
| `patches/0004-link-in-process-for-a-host-with-no-children.patch` | a hook that hands rustc each linker command in place of a child |
| `patches/0005-rustc-probes-in-process-for-a-host-with-no-children.patch` | a hook that hands cargo each probe of rustc in place of a child |
| `patches/0006-lld-against-the-llvm-of-the-source.patch` | LLD linked against the LLVM of the source, not one on the PATH of the build machine |
| `patches/0007-compiler-crates-apart-from-cargo-for-one-host.patch` | the crates of the compiler under a metadata apart from those of cargo, so both link into rustc-test |
| `patches/0008-sysroot-of-a-static-host-from-its-argument.patch` | the `--sysroot` given as the default sysroot too, as a static rustc has no dladdr to find one |
| `patches/0009-build-scripts-by-posix-spawn-for-a-host-with-no-fork.patch` | a flag that keeps the jobserver from a build script, so cargo starts it by posix_spawn on a host with no fork |
| `patches/0010-build-scripts-rooted-at-their-unit-for-a-rooted-host.patch` | a hook called last before a build script starts, which rustc-test uses to root it at its unit directory |
| `drive/` | rustc-test: runner, steps, ELF check, cargo, rustc and its links in the process, pack |
| `cargo.md` | what rustc-test starts and what a command cargo hands it meets |
| `test/std_proof.sh` | std of NONOS checked, the host std linked on the NONOS C library, proc-macro refused |
| `test/link_proof.sh` | the link in the process, `drive/link.rs` with ld.lld of LLVM 21 linked in, run on the build machine |
| `test/` | inputs, expected outputs, `rustc-test.steps`, `host.sh` the Linux reference of rustc-test |
| `tools/nonos_rustc` | pins, bootstrap.toml, target spec, vendoring, proc-macro check, pack |

## The route

rustc runs as the builtin triple `x86_64-unknown-linux-musl`, linked as one
static PIE with the NONOS C library (`userland/nonos_musl`) in place of musl
and with libc++ of `userland/nonos_libcxx`, the route clang takes
(`userland/nonos_llvm`). It builds for `x86_64-nonos-user`, the spec the tree
has (`userland/x86_64-nonos-user.json`, unchanged), carried as
`lib/rustlib/x86_64-nonos-user/target.json`, where rustc looks for the spec of
a target it was not built with. The bootstrap runs on the build machine
(`build = "x86_64-unknown-linux-gnu"`) with the `bootstrap.toml` of
`tools/nonos_rustc/bootstrap.py`: 180 lines, 57 keys, each one the
`bootstrap.example.toml` of the pinned source documents
(`tools/nonos_rustc/test_bootstrap.py`). Its stage 0 is the pinned nightly,
the commit of the source (`local-rebuild`), and LLVM is the one of the source,
so the bootstrap fetches nothing; the Nix build gives it the source, the crate
and the vendored crates as fixed outputs (`tools/nix/capsules.nix`).

rustc is not hosted on the std of NONOS (a triple `x86_64-unknown-nonos`)
because LLVM, which rustc holds, is C++ on a C library, and the two cannot
share one thread pointer: std of NONOS sets the FS base of each of its
threads itself ([`toolchain/nonos-std/sys/thread_local_key/nonos.rs:42`](../../toolchain/nonos-std/sys/thread_local_key/nonos.rs#L42 "set_tls_base"))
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
| cargo | linked into rustc-test as a library ([`cargo.md`](cargo.md)), not carried |
| rust-lld | a static PIE on the NONOS C library and libc++, checked by `tools/nonos-native-check` |
| zlib, zstd, libxml2 in LLVM | left out (`tools/nonos_rustc/bootstrap.py`): the NONOS sysroot has none |
| LLVM tools, utils, examples, tests, docs, libLTO, libRemarks, LLVMgold, libLLVM | not built (`tools/nonos_rustc/lean.py`): 111 cmake keys off in `llvm.build-config`, each tool of the source but llvm-config among them; LLVM gives only its static libraries, llvm-config and llvm-tblgen |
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
`VENDOR_SHA256` in `tools/nonos_rustc/pins.py`. The pack carries the 32 the
build for NONOS takes and the manifests of the rest
(`tools/nonos_rustc/prune.py`), under the names the store gives one owner.
rustc-test checks each vendored package against the lock on NONOS (step
`rg.vendor`). On NONOS no fetch runs and no network capability is held.

## Starting what was built

What rustc-test starts, what cargo in it sees and what a command meets before
rustc runs, and the mode of the carried program: [`cargo.md`](cargo.md).

## Proved here

- the source tarball, the ripgrep crate and the vendored tarball each at
  its pinned sha256; rustc-dev is the rustup component of the same
  nightly, not pinned here (`test/host.sh`, `RUSTC_DEV_LIB`); each patch
  applies with no fuzz
- `test/link_proof.sh`, with lld 21.1.8 of the build machine: a link
  answers 0, an undefined symbol answers 1 with the error of lld, a cut
  object is a fatal error of lld answered 1 with its message, and the
  process goes on and refuses the next link
- `test/std_proof.sh`: `cargo check -Zbuild-std` of std, panic_abort,
  panic_unwind, proc_macro and test for `x86_64-nonos-user` on the pinned
  source with std of NONOS applied; the host std linked as above;
  proc-macro refused
- `test/host.sh`, the Linux reference, with cargo, its probes and each
  compile in rustc-test, held as [`cargo.md`](cargo.md) says: SUMMARY
  total 9 pass 9 in 46 s once cargo is built, hello 2063 relocations and
  rg 21968, relative or IRELATIVE, and no mark of a rustc or cargo started
- `python3 -m unittest discover -s nonos_rustc -t . -p 'test_*.py'` in `tools`: 118 tests
- a cmake configure only (Ninja) of the pinned LLVM with the defines of
  the bootstrap and that build-config: for the NONOS host with nonos-cc
  and nonos-c++, 2201 steps to install against 2647 before, no shared or
  module library, three programs (llvm-config, llvm-tblgen,
  llvm-min-tblgen) and the same components for llvm-config; for the
  build machine, llvm-config and llvm-tblgen installed

Not run here: the bootstrap (about 30 GB of disk), so no size of rustc on
NONOS is measured yet; `build.sh` writes it to `sizes.txt`.
