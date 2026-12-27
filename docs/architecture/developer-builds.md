# Developer builds: design decisions

Decisions behind `nonos dev build`, the installers and the toolchain it
runs. Each section says what was chosen, why, and where the code or test
that holds it lives.

## What `nonos dev build` makes

`nonos dev build` makes a native NØNOS capsule. The app is tagged by this
machine with MkLocalSign twice: a start tag over what it requires, and a
ceiling tag over what it requires and may ask for. The tags go under the
app `out/`, as `userland/nonos_dev/src/layout.rs` names them ([`userland/nonos_dev/src/layout.rs:35`](../../userland/nonos_dev/src/layout.rs#L35 "start_tag"), [`userland/nonos_dev/src/layout.rs:41`](../../userland/nonos_dev/src/layout.rs#L41 "ceiling_tag")). The kernel
starts the app from the start tag, adding what a person granted at the console
(`nonos dev grant`, [`src/security/mod.rs:32`](../../src/security/mod.rs#L32 "dev_grants")), all within LOCAL_CEILING ([`src/security/local_build/rules_admit.rs:39`](../../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")).
The recipe digest the build link carries is `nonos_dev::Recipe` ([`userland/nonos_dev/src/recipe.rs:39`](../../userland/nonos_dev/src/recipe.rs#L39 "Recipe")), laid out in
`abi/receipt_chain.md`. The toolchain images of the market build Linux programs,
which the Linux personality runs. A personality app holds no kernel
capability and takes no grant, so it is not what the gate kind-3 network app
or the editor round trip need. `nonos dev build` therefore builds a native
program: the Terminal tars the app sources to an offline Linux run that calls
cargo for the NØNOS target with the toolchain on the packages drive at `/pkg`
([`userland/capsule_terminal/src/command/builtin/dev/mod.rs:34`](../../userland/capsule_terminal/src/command/builtin/dev/mod.rs#L34 "build")), keeps what it
wrote under `out/` and tags it (`built.rs` beside it). Grant, confirm and the
start of a tagged build follow it; [Build an app on this machine](../using/build-an-app.md)
walks through all four.

## `capsule_nonos_install`

It stays. The rule for retiring it is that `capsule_install` must cover every
path it serves, and one path is not covered. Before anything is written, it
checks each capsule of the install set with MkCapsuleVerify (its `step_prove`,
`proveset_one.S`). `capsule_install` shows what the kernel checked when each
capsule started, and copies the signed programs the stick carries, but calls
no MkCapsuleVerify itself. [installer_cover_tests.rs](../../userland/arch_reach_proofs/src/lib.rs#L19 "installer_cover_tests")
holds this and fails once `capsule_install` checks each capsule. When it fails,
the older installer goes, one commit each for its arch-reach row, its entry in
[apps.rs](../../src/userspace/init/spawn_plan/apps.rs#L67 "capsule_nonos_install"), its line in [`mk/20-build.mk:736`](../../mk/20-build.mk#L736 "capsule_nonos_install") and the
docs. Its aarch64 and riscv64 row stays meanwhile, as a port is a rewrite of
its x86_64 assembly.

## The kernel x86_64 ledgers

`nonos-ci/arch-reach/cfg-x86_64.txt` and `arch-x86_64-uses.txt` are edited
only in a commit whose message names each row it changes, and each file
header says so ([cfg-x86_64.txt](../../nonos-ci/arch-reach/cfg-x86_64.txt#L7 "commit"), [arch-x86_64-uses.txt](../../nonos-ci/arch-reach/arch-x86_64-uses.txt#L6 "commit")). A row moves when the code it describes moves, so a refactor
that takes a file out of a ledger is the change of that file, not a ledger tidy-up.

## The compiler `nonos dev build` runs (A2.2)

0.9.4 carries Stage 2, so `nonos dev build`
compiles on the machine. The compiler is the pinned nightly: rustc
and cargo of `nightly-2026-01-16` ([rust-toolchain.toml](../../rust-toolchain.toml#L2 "channel")), the build Rust publishes for
`x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`, run under the
Linux personality. Beside them goes a sysroot for `x86_64-nonos-user` built
ahead of time from this tree std (`toolchain/nonos-std`) by the same
nightly, so rustc on the machine finds `std` for the NØNOS target without
`-Zbuild-std`, and rust-lld links. `tools/nonos_rust_sysroot` makes it:
std and the crates under it with their bitcode kept, the std startup object
`nonos_rt.o`, and the spec of the target naming that object as a post-link
object ([sysroot.py](../../tools/nonos_rust_sysroot/sysroot.py#L44 "post-link-objects")), under `lib/rustlib/x86_64-nonos-user/` of the toolchain tree. rustc
reads a target spec from its sysroot only with `-Zunstable-options`, so the
build passes it ([RUSTFLAGS](../../tools/nonos_rust_sysroot/sysroot.py#L35 "RUSTFLAGS")). A sysroot is usable only by the rustc
that built it, which rules out the Rust image of the market (Alpine 1.100.1, [linux.nonos-image-rust.json](../../nonos-data/market/images/linux.nonos-image-rust.json#L5 "version")):
its std would be that of another version, with no NØNOS layer. What the build
writes is a native NØNOS program; the terminal tags it with MkLocalSign and
starts it as `nonos dev grant` already does. Clang and lld for C and C++
follow the same shape: LLVM musl-hosted programs under the personality,
with the NØNOS C library (`userland/nonos_musl`) as their sysroot.

## How `nonos dev build` reaches the toolchain (A4.2)

The toolchain runs under the Linux personality, and a guest sees none of the
the files of the person: its `/` is the tree of the family, its `/home`, `/tmp` and the
rest are private to the run and wiped at its end, and a box only narrows
those (`docs/using/linux-box.md`). That is kept. So the build is a sealed
run, not a guest given the folder of the app: the terminal sends the app
sources on the stdin of the run as a tar stream, and the run, in an `offline`
box, unpacks them under `/tmp`, runs cargo there with no network, and writes
the program to stdout. The terminal writes those bytes to `out/NAME`, tags
them with MkLocalSign over the ceiling the manifest asks for, and records
the recipe digest (`nonos_dev::Recipe`) beside them. Nothing the run does can
reach a file outside its own folders, and nothing it writes lands anywhere
but the one output the terminal reads. The toolchain sits in the image
store under the Linux tree, and each program it runs or maps executable
(rustc, cargo, rust-lld, librustc_driver) carries a trailer the personality
proves before its first instruction, as every store program does.

`nonos dev build NAME` does this in the Terminal: `userland/nonos_dev` holds
the archive (`tar/mod.rs`: ustar, mode 0644, owner and date 0, [tar/mod.rs](../../userland/nonos_dev/src/tar/mod.rs#L61 "octal"), so the same
sources make the same bytes), which files go into it (every one but `out/`
and `target/`, [`userland/nonos_dev/src/build.rs:42`](../../userland/nonos_dev/src/build.rs#L42 "is_source")), and the script of the run (`build.rs`: the sources unpacked under
`/tmp/build` ([`userland/nonos_dev/src/build.rs:34`](../../userland/nonos_dev/src/build.rs#L34 "WORK")), the recipe with `/pkg/bin` ([`userland/nonos_dev/src/build.rs:36`](../../userland/nonos_dev/src/build.rs#L36 "TOOLCHAIN_BIN")) first on the path and its messages
on stderr, then the program alone on stdout). The Terminal runs it as a job
([jobs/dev_build.rs](../../userland/capsule_terminal/src/jobs/dev_build.rs#L35 "job")) and keeps the program only when the run ends with 0
and wrote an ELF image. It makes both tags before it writes anything, so a
failed build leaves `out/` as it was ([command/builtin/dev/built.rs](../../userland/capsule_terminal/src/command/builtin/dev/built.rs#L49 "judge")). The
Rust template carries `.cargo/config.toml`, naming the target and
`-Zunstable-options` ([cargo-config.toml](../../userland/nonos_dev/templates/rust/cargo-config.toml#L8 "rustflags")). Rust builds today; the other languages say they are
not built on the machine yet. A development image Terminal holds
LocalSign, ProcessSpawn and Keyring, which only a development seal grants
(`CAPSULE_DEV_OPTIONAL_CAPS`, [`src/userspace/capsule_terminal/spawn.rs:61`](../../src/userspace/capsule_terminal/spawn.rs#L61 "dev_build_caps")), so it tags what it built and starts it:
`nonos dev run NAME` starts `out/NAME` in the local form of MkProcSpawn, its start
tag the trailer, exactly the caps its manifest needs, the app folder its
file root, on the screen of the Terminal. A release Terminal holds neither: there
the build keeps nothing and the run is refused, each saying so
([nonos_dev::judge](../../userland/nonos_dev/src/kept.rs#L59 "judge"), [`userland/nonos_dev/src/start.rs:71`](../../userland/nonos_dev/src/start.rs#L71 "run_refused")). A program the ELF loader cannot map is
refused with ENOEXEC, its reason on the boot log, and is not sent back to
`nonos dev build`; a start the kernel does not admit, most often a tag of
another build, is EACCES and is. The release shape, a small signer capsule holding
LocalSign that tags only within the local ceiling and logs each tag, is
open.
