# ADR 0006: clang and ld.lld on NONOS, the image bound and starting what they build

**Status:** proposed, 2026-12-12, for security review before any
implementation: a change to the trust path (spawn, capabilities). Nothing
here is built. The recipe of
[`userland/nonos_llvm`](../userland/nonos_llvm/README.md) is written and
its proof has run (configured, LLVMSupport and the driver objects
compiled); clang, ld.lld and cc-test have not been linked yet.

## Context

[`userland/nonos_llvm/build.sh`](../userland/nonos_llvm/build.sh) is the
recipe that cross builds clang and ld.lld of LLVM 21.1.8 for the x86_64
NONOS user target, each a static PIE on the NONOS C library and libc++,
with the X86 and AArch64 back ends. Two limits of the kernel meet them.

**The image bound.** Every call that takes an image from user memory
refuses one over `ELF_MAX`, 16 777 216 bytes
([`bounds.rs:27`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")):
`MkCapsuleLoad`, every form of `MkProcSpawn` and `MkCapsuleVerify`, as
[ADR 0004](0004-spawn-image-staged-in-frames.md) lists. No full NONOS build
of clang ran here, so its size is not measured yet (`build.sh` writes it to
`sizes.txt`; the build runner measures it). What stands in for it is an
estimate, not a bound: the clang front end the build machine carries, of
LLVM 18 as a stripped shared object with its dynamic symbol table
(`libclang-cpp.so.18.1`), is 64 796 088 bytes, and
the LLVM beside it (`libLLVM.so.18.1`, every back end) 123 215 144. A
static, MinSizeRel, stripped clang 21 with two back ends can come out
smaller or larger than that, but the front end alone, which holds no back
end, is about four times the bound, so clang is expected over it whatever
the targets. ld.lld is not measured; it links the code generators of both
back ends for LTO, so it is expected over the bound too.

**Starting what was built.** A program clang and ld.lld link on NONOS has
no signature. The C library starts a program only from its four signed
files with `MkProcSpawn`, and only for a caller holding ProcessSpawn
([`spawn.c`](../userland/nonos_musl/overlay/src/nonos/spawn.c)); no file
is executable by path (`access` with `X_OK` is EACCES,
[`fd.c:1746`](../userland/nonos_musl/overlay/src/nonos/fd.c#L1746 "do_access")).
A build of this machine starts only through the local form, with a tag of
`MkLocalSign` ([`local.rs:33`](../src/syscall/microkernel/proc_spawn/local.rs#L33 "local")),
as the Terminal starts one
([`start.rs:59`](../userland/capsule_terminal/src/command/builtin/dev/start.rs#L59 "proc_spawn")).
The test tools of a development image hold `SANDBOX_CAPS`
([`spec.rs:74`](../src/userspace/tool_capsules/spec.rs#L74 "SANDBOX_CAPS")):
neither ProcessSpawn nor LocalSign.

## What is decided without a kernel change

cc-test (`userland/capsule_cc_test`) is clang and ld.lld in one program,
as libraries ([`drive.cpp`](../userland/nonos_llvm/cc/drive.cpp)): a
compile job runs as `clang -cc1` in the same process and a link job is
`lld::lldMain`, so it starts no child to compile or link. It is a tool
the kernel starts from the pieces linked into a development kernel
([`spec.rs:86`](../src/userspace/tool_capsules/spec.rs#L86 "spawn_with_args")),
which never pass through `read_blob`, so `ELF_MAX` does not bound it. What
bounds it is the span of its segments, at most `IMAGE_PAGES_MAX` pages
(256 MiB, [`image_pages.rs:27`](../src/elf/loader/core/image_pages.rs#L27 "IMAGE_PAGES_MAX")),
and the kernel file a boot slot reads, at most 256 MiB
([`read.rs:37`](../src/security/boot/slots/read.rs#L37 "MAX_KERNEL_FILE")).
The build runner measures both for cc-test before a booted run.

## Options weighed for clang and ld.lld as programs of the store

**A fixed larger bound.** Rejected, for the reasons of ADR 0004: the image
is copied into the kernel heap, of 96 to 320 MiB, and two calls at a bound
of 128 MiB would hold most of it.

**Loading in parts.** A clang split into processes below the bound has no
seam that fits: the front end alone is estimated at four times the
bound, and `-cc1` holds the front end and the code generator together. Parts loaded at run
time need a loader in user space that maps pages executable after writing
them, which NONOS refuses (no page writable and executable,
[`README.md`](../userland/nonos_musl/README.md)), or a dynamic loader NONOS
does not have. Rejected.

**The image staged in frames (ADR 0004).** The image is copied into frames
the kernel owns, measured in the same pass, and admitted up to the loader
span for a caller that may start children. clang and ld.lld are started by
such a caller (a shell or the Terminal with ProcessSpawn). Chosen: this
record asks nothing more of the kernel for the size of an image, and
depends on ADR 0004 being accepted and built.

## Proposed for starting what was built

cc-test asks, among the optional capabilities of a development image alone
(`CAPSULE_DEV_OPTIONAL_CAPS`, never the release catalogue), for
ProcessSpawn and LocalSign, and the C library gains a local form of
`posix_spawn`: the program is tagged with `MkLocalSign` for no more than
what cc-test itself holds, and started with the local form of
`MkProcSpawn` and the work directory as its file root. Until that is
reviewed and built, the three run steps of cc-test record the errno
`posix_spawn` gives (EPERM, from the capability check of `spawn.c`), and
the Linux reference records them passing, so the comparison shows them as
lost and nothing is hidden.

The review has to answer: whether a test tool may hold LocalSign at all,
even on a development image; whether the tag may bind more than the
caller holds (`LOCAL_CEILING`,
[`local.rs:31`](../userland/nonos_dev/src/local.rs#L31 "LOCAL_CEILING"));
and how a local tag made by a tool is told apart from one the person made
with `nonos dev build`.

## Consequences

clang and ld.lld are to be built, measured and checked by the build
runner, from the recipe whose proof ran here, and cc-test can run on a
development image once its span is measured under the loader bound. clang and ld.lld as programs of the store wait on ADR 0004, and the
run steps of cc-test on the review above. Nothing here changes a release
image.
