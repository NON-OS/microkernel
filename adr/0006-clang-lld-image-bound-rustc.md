# ADR 0006, extended: rustc and cargo on NONOS, the image bound and starting what they build

**Status:** proposed, 2026-12-12, for security review before any
implementation: a change to the trust path (spawn, capabilities). It
extends [ADR 0006](0006-clang-lld-image-bound.md) from clang and ld.lld to
rustc, cargo and rust-lld, and asks nothing of the kernel that record does
not already ask. Nothing here is built. The recipe of
[`userland/nonos_rustc`](../userland/nonos_rustc/README.md) is written and
its proof has run; rustc, cargo and rustc-test have not been linked for
NONOS yet.

## Context

[`userland/nonos_rustc/build.sh`](../userland/nonos_rustc/build.sh) cross
builds rustc, cargo and rust-lld of the pinned nightly as static PIEs on
the NONOS C library and libc++, running as `x86_64-unknown-linux-musl` and
building for `x86_64-nonos-user`. The two limits of ADR 0006 meet them
harder than they meet clang.

**The image bound.** `ELF_MAX` is 16 777 216 bytes
([`bounds.rs:27`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")).
No NONOS rustc is measured yet (`build.sh` writes `sizes.txt`). What stands
in is an estimate from the Linux build of the same commit, stripped shared
objects: `librustc_driver` 129 704 840 bytes, `libLLVM` (every back end)
162 461 256, cargo 32 604 984, rust-lld 7 519 704 (which links `libLLVM`
dynamically there, so its static form holds the code generators of LTO
and is larger). The front end alone is about eight times the bound, so rustc is
expected far over it whatever the back ends, and cargo at about twice. rustc-test, which links
`rustc_driver` and LLVM and embeds the pack of the carried toolchain
(cargo, rust-lld, the rlibs of std for both triples), is expected near or over
the span of the loader, `IMAGE_PAGES_MAX` pages, 256 MiB
([`image_pages.rs:27`](../src/elf/loader/core/image_pages.rs#L27 "IMAGE_PAGES_MAX")),
and the kernel file a boot slot reads, at most 256 MiB
([`read.rs:37`](../src/security/boot/slots/read.rs#L37 "MAX_KERNEL_FILE")),
and is likely over the second with the pack inside.

**Starting what was built.** Building ripgrep starts children: cargo
itself, rust-lld for each link, the nine build scripts of the packages it
takes, and the programs the run steps check. A program rustc links on
NONOS has no signature. rustc-test runs on the NONOS C library, which
starts a program only for a caller holding ProcessSpawn
([`spawn.c`](../userland/nonos_musl/overlay/src/nonos/spawn.c)); the test
tools of a development image hold `SANDBOX_CAPS`
([`spec.rs:74`](../src/userspace/tool_capsules/spec.rs#L74 "SANDBOX_CAPS")),
neither ProcessSpawn nor LocalSign. A build script or `rg` is a
`x86_64-nonos-user` program whose std starts its own children only
through `MkProcSpawn` and, for a program with no certificate, `MkLocalSign`
([`README.md`](../toolchain/nonos-std/README.md), `process::Command`).

## What is decided without a kernel change

rustc-test is rustc in one program, as a library: `rustc_driver` runs in
its process ([`compile.rs`](../userland/nonos_rustc/drive/compile.rs)),
and cargo is given rustc-test as its `RUSTC_WRAPPER`, so no compile starts
a rustc. The link, cargo, the build scripts and the run steps are
children, and each records the refusal it meets. rustc-test is a tool the
kernel starts from the pieces of a development kernel, so `ELF_MAX` does
not bound it; the span of the loader and the kernel file do. The build
runner measures both before a booted run, and `build.sh` exits 3 and says
so when a program is over the image bound.

Proc-macros are refused, not worked around: the target has no dynamic
linking, so rustc drops the crate type, and the recipe refuses a crate
whose build for NONOS takes one
([`procmacro.py`](../tools/nonos_rustc/procmacro.py)). ripgrep takes none.

## Options weighed

**A fixed larger bound, loading in parts.** Rejected, for the reasons of
ADR 0006 and ADR 0004: rustc has no seam below the bound, and parts loaded
at run time need pages mapped executable after writing or a dynamic
loader, which NONOS refuses.

**The image staged in frames (ADR 0004).** Chosen for rustc, cargo and
rust-lld as programs of the store, as for clang; it asks nothing more of
the kernel.

**The pack out of the image.** If rustc-test is over the loader span, the
pack is to move out of the program into a file of the development image
that rustc-test unpacks from, leaving rustc and LLVM alone in its span.
Open until the build runner measures it.

## Proposed for starting what was built

As ADR 0006 proposes for cc-test: rustc-test asks, among the optional
capabilities of a development image alone (`CAPSULE_DEV_OPTIONAL_CAPS`),
for ProcessSpawn and LocalSign; a program it starts is tagged with
`MkLocalSign` for no more than rustc-test holds and started in the local
form of `MkProcSpawn`, with the work directory as its file root. cargo
then starts build scripts the same way, through std of the musl triple on
the C library. No network capability is asked for: cargo runs
`--offline --locked` from vendored crates. Until that is reviewed and
built, the link, build and run steps record the refusal and the Linux
reference records them passing, so the comparison
(`python3 -m nonos_libc_compare LINUX SERIAL --suite rustc`) shows them
as lost and nothing is hidden.

The review has the questions of ADR 0006, and one more: whether a tag
made by a tool may be passed on, since cargo, holding ProcessSpawn and
LocalSign from rustc-test, tags the build scripts it starts.

## Consequences

rustc, cargo and rust-lld are to be built, measured and checked by the
build runner from the recipe whose proof ran here. rustc-test runs on a
development image once its span is measured under the loader bound; its
compile and vendor steps need nothing more, the rest wait on the review
above. Nothing here changes a release image.
