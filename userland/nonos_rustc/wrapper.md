# rustc-test as the wrapper of cargo

For someone changing or checking rustc-test (`userland/nonos_rustc`): what
it starts, what its wrapper refuses before rustc runs, and how the
programs it carries get their mode. The confinement is condition T3 of
the rustc page of ADR 0006
([fourth review page](../../adr/0006-clang-lld-image-bound-review-4.md)).

## Starting what was built

Nine of the packages ripgrep takes have build scripts (anyhow, the three
crossbeam crates, serde, serde_core, serde_json, zmij, ripgrep), which
cargo starts; the run steps start hello and rg. rustc-test runs rustc in
its own process (`drive/compile.rs`), and each link of it with ld.lld
linked in (`drive/link.rs`), and is the `RUSTC_WRAPPER` of cargo, but
cargo and what it builds are children. A test tool holds neither
ProcessSpawn nor LocalSign, so these steps record the refusal until the
review of `adr/0006-clang-lld-image-bound-rustc.md`.

## What the wrapper refuses

cargo starts the wrapper with the `RUSTC` the runner set as argv[1]:
`SYSROOT/bin/rustc`, an absolute path, when a toolchain is carried
([`steps.rs:87`](drive/steps.rs#L87 "absolute")), else `rustc`. A build
script sets no argument of that command, but any variable of the compile
of its own package (`cargo::rustc-env`). So, in this order
([`wrapper.rs:23`](drive/wrapper.rs#L23 "run")):

1. A variable that names a sysroot, a target spec or an output of
   rust-lld is refused, EPERM: `RUSTC_TEST_SYSROOT`, `RUST_TARGET_PATH`
   and every `LLD_*`
   ([`confine_env.rs:34`](drive/confine_env.rs#L34 "refused")).
2. The loader variables (`LD_*`, which cargo sets itself), `RUSTC_ICE`
   and the variables of the runner (`RUSTC_TEST_*`) are removed, before
   any thread starts
   ([`confine_env.rs:41`](drive/confine_env.rs#L41 "removed")).
3. The sysroot is argv[1] minus `/bin/rustc`, and the runtime object and
   the linker of a build script come from it alone; no variable is read
   ([`config.rs:41`](drive/config.rs#L41 "for_wrapper"),
   [`confine_env.rs:20`](drive/confine_env.rs#L20 "sysroot")).
4. The command, the linker flags of a build script included, is refused,
   EPERM, when it carries a link argument the wrapper did not set, a `-L`
   other than `dependency=` naming a deps directory of this build, a `-l`
   named by a path or `+verbatim`, an `@` argument file, a linker, linker
   flavor or self-contained link other than the host flags, or a feature
   list or crate attribute
   ([`confine.rs:38`](drive/confine.rs#L38 "check"),
   [`confine_flags.rs:24`](drive/confine_flags.rs#L24 "steer")).
5. `-Zallow-features=` goes on the command, so a crate that names
   `#![feature(link_arg_attribute)]` to put link arguments in its source
   fails with E0725
   ([`confine_flags.rs:17`](drive/confine_flags.rs#L17 "NO_FEATURES")).

The wrapper confines what the link writes and where it is steered, not
what the compile reads under the run directory: `include_bytes!`,
`#[path]`, `.incbin` in `global_asm!` and a static library a `#[link]`
attribute names still read files there (the fourth review page).

## Modes of the carried programs

The pack holds no mode. The runner gives the two programs it carries,
`rust/bin/cargo` and `rust/lib/rustlib/x86_64-unknown-linux-musl/bin/rust-lld`,
mode 0755 when it writes them (`drive/mode.rs`), and fails if that call
fails. Both are named by path, and cargo takes a path as given: it checks
neither the mode nor `access` with `X_OK`, which the NONOS C library
answers EACCES for any file that is not a directory
([`fd.c:1746`](../nonos_musl/overlay/src/nonos/fd.c#L1746 "do_access")).
