# cargo in the process of rustc-test

For someone changing or checking rustc-test (`userland/nonos_rustc`): what it starts, what cargo in it sees,
what a command cargo hands it meets before rustc runs, and how the program it carries gets its mode. The
confinement is condition T3 of the rustc page of ADR 0006
([fourth review page](../../adr/0006-clang-lld-image-bound-review-4.md)).

## Starting what was built

Nine of the packages ripgrep takes have build scripts (anyhow, the three
crossbeam crates, serde, serde_core, serde_json, zmij, ripgrep), which
cargo starts; the run steps start hello and rg. Nothing else starts:
cargo runs in rustc-test as a library (`drive/cargo_lib.rs`), each of its
compile commands through its `Executor` and each probe of rustc through
the hook of patch 0005 (`drive/cargo_exec.rs`), rustc with
`rustc_driver` (`drive/compile.rs`) and each link with ld.lld linked in
(`drive/link.rs`). A test tool holds neither ProcessSpawn nor LocalSign,
so the build scripts and run steps record the refusal until the review of
`adr/0006-clang-lld-image-bound-rustc.md`.

cargo starts a build script by posix_spawn, as the run steps start
theirs. It would hand the script its jobserver, whose pre_exec hook turns
std to fork and exec, and the first call of that route, a
`SOCK_SEQPACKET` socket pair, fails ESOCKTNOSUPPORT on the NONOS C
library ([`unix.c:36`](../nonos_musl/overlay/src/nonos/unix.c#L36 "ESOCKTNOSUPPORT")),
which has no fork. So rustc-test sets the flag of patch 0009 ([`cargo_lib.rs:79`](drive/cargo_lib.rs#L79 "SPAWN_WITHOUT_FORK")) and
the script gets no jobserver; with one job it needs none. The flag and the two hooks are the same for every
build; the rustc of a build is held by it alone and let go at its end, however it ends ([`slot.rs:27`](drive/slot.rs#L27 "hold")),
so one process runs any number of builds in turn, one at a time. Each build goes into `<run>/child/cargo/<name>`, and the hook of
patch 0010 roots each script at its unit directory there, with a copy `pkg/` of its sources ([`unit_root.rs:21`](drive/unit_root.rs#L21 "root")).

## What cargo sees

cargo is given four variables of its own
([`cargo_lib.rs:104`](drive/cargo_lib.rs#L104 "set_env")): `RUSTC` and
`CARGO`, rustc-test itself, the program each command must name (on NONOS,
with no `/proc/self/exe`, the image of argv[0], `drive/program.rs`);
`CARGO_HOME` under `out/`; and the rustflags. A build script still inherits the variables of the process,
and rustc and rust-lld run in it and read them, so the build is refused
before cargo starts when the process holds a variable step 2 refuses,
`__CARGO_TEST_ROOT`, which moves the search stop, or `RUSTC_ICE`,
`RUSTC_OVERRIDE_VERSION_STRING` or `RUSTC_LOG`, which the rustc here reads
([`cargo_lib.rs:54`](drive/cargo_lib.rs#L54 "check")), and when it hands
down a jobserver, which would run more than one job, or the crate asks
for build-std, whose probe is a child
([`cargo_lib.rs:108`](drive/cargo_lib.rs#L108 "jobserver")).

A build script that starts `$RUSTC` or `$CARGO` is refused EPERM on NONOS.
On Linux rustc-test answers `--version` alone, as rustc would, and gives
anything else started under cargo a refusal
([`main.rs:71`](drive/main.rs#L71 "CARGO_PKG_NAME")), so the probe anyhow
compiles fails on both and the version serde, serde_core and zmij read
sets none of their cfgs. cargo reads no configuration above the crate,
runs offline and locked with one job, and writes what it prints to
`out/cargo.log` ([`cargo_lib.rs:50`](drive/cargo_lib.rs#L50 "build")),
the diagnostics of rustc among it. A failed `rg.build` records the last
32 lines of that log that are not blank, each cut to 160 characters, so
the error of rustc and the lines of the linker under it reach the serial
console in one bounded line
([`steps.rs:89`](drive/steps.rs#L89 "LOG_LINES")).

## What a command meets before rustc runs

In this order ([`cargo_rustc.rs:53`](drive/cargo_rustc.rs#L53 "line")):

1. A program other than that `RUSTC` is refused, EPERM; a probe is held to
   `-vV` or a `--print` of the crate `___` read from `-`
   ([`confine.rs:46`](drive/confine.rs#L46 "probe")).
2. A variable cargo sets that names a sysroot, a target spec or an output
   of rust-lld is refused, EPERM: `RUSTC_TEST_SYSROOT`, `RUST_TARGET_PATH`
   and every `LLD_*`. The loader variables (`LD_*`), `RUSTC_ICE` and those
   of the runner (`RUSTC_TEST_*`) are dropped. The rest go to rustc as
   `--env-set`, read only by `env!` and `option_env!`; none is set on the
   process
   ([`confine_env.rs:46`](drive/confine_env.rs#L46 "env_set")).
3. A command with no `--target`, a build script, takes the linker of the
   sysroot as its host flags.
4. The command, the host flags and the `--env-set` of step 2 included,
   is refused, EPERM, when it carries `-o`, `--sysroot`, an `--emit` or
   `--print` naming a path, a link argument rustc-test did not set, a `-L` other than `dependency=` naming a deps directory of this
   build, a `-l` named by a path or `+verbatim` or of a kind other than
   `static`, `dylib` or `framework` (`link-arg` hands its value to the
   linker once `-Zunstable-options` is on), an `@` argument file, a flag
   of no argument grouped before others (getopts reads `-gl x` as
   `-l x`), a linker, linker flavor or self-contained link other than the
   host flags, a feature list or crate attribute, a `-C` or `-Z` key
   other than those cargo passes on its own (so no `llvm-args`,
   `incremental` or profile file), or an `--extern` file outside the deps
   directories of this build. The arguments of rustc-test go before those
   of cargo, so none can be taken as the value of a flag of cargo. A
   profile with `lto`, `rpath`, `split-debuginfo` or `incremental` on, and
   a proc-macro crate (`-C prefer-dynamic`), are refused with the flag
   ([`confine.rs:60`](drive/confine.rs#L60 "check"),
   [`confine_flags.rs:107`](drive/confine_flags.rs#L107 "steer")).
5. `-Zallow-features=` goes on the command after the check, so a crate that names
   `#![feature(link_arg_attribute)]` to put link arguments in its source
   fails with E0725
   ([`confine_flags.rs:100`](drive/confine_flags.rs#L100 "NO_FEATURES")).
6. A command naming `x86_64-nonos-user` takes `-Zunstable-options`, as
   rustc refuses a target spec read from a file without it; the checks
   above already hold every `-Z` key and library kind as with it on
   ([`config.rs:70`](drive/config.rs#L70 "spec_flag")).

rustc then runs in the directory cargo set, with stdin an empty file and stdout and stderr on
files that go back to cargo line by line, as from a child ([`streams.rs:93`](drive/streams.rs#L93 "captured")), each read
back to at most 16 MiB, a call past that failing
([`streams.rs:34`](drive/streams.rs#L34 "KEPT")), one call at a time
([`cargo_rustc.rs:82`](drive/cargo_rustc.rs#L82 "ONE_CALL")). A
panic of the compiler is its exit code 101
([`compile.rs:44`](drive/compile.rs#L44 "driver")); an exit or abort
inside rustc ends rustc-test with it, and no later step runs. rustc-test
refuses to start with fd 0, 1 or 2 closed, as the next file it opened
would take that number
([`streams.rs:75`](drive/streams.rs#L75 "standard_open")).

The confinement holds what the link writes and where it is steered, not
what the compile reads under the run directory: `include_bytes!`,
`#[path]`, `.incbin` in `global_asm!` and a static library a `#[link]`
attribute names still read files there (the fourth review page).

## The linker the build names

No program is carried. rust-lld stays out of the pack: a link runs in
rustc-test, which answers a linker command by its name alone
([`link_args.rs:23`](drive/link_args.rs#L23 "rust-lld")). rustc takes
the path of `-Clinker` as given, under the carried sysroot: it checks
neither that the file is there nor `access` with `X_OK`, which the NONOS
C library answers EACCES for any file that is not a directory
([`fd.c:1626`](../nonos_musl/overlay/src/nonos/fd.c#L1626 "do_access")).

A build script links as a static PIE of the musl triple, with the start
files of the carried sysroot. Its `rcrt1.o` is the `crt1.o` of the NONOS
C library, as nonos-cc links: the `rcrt1.o` musl builds relocates the
program itself, which the loader of NONOS has done, and defines none of
the start state `libc.a` reads, so the link failed on an undefined
`__nonos_start_cwd`
([`startfile.py:35`](../../tools/nonos_rustc/startfile.py#L35 "place")).
