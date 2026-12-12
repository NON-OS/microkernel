# ADR 0006: clang and ld.lld on NONOS, the image bound and starting what they build

**Status:** proposed, 2026-12-12; revised after security review,
2026-12-12, for a second review. A change to the trust path (spawn,
capabilities). Nothing here is built. The recipe of
[`userland/nonos_llvm`](../userland/nonos_llvm/README.md) is written and
its proof has run (configured, LLVMSupport and the driver objects
compiled); clang, ld.lld and cc-test have not been linked yet.

| Page | What it holds |
|---|---|
| this page | the context, the image bound, the decision for starting what cc-test builds |
| [start](0006-clang-lld-image-bound-start.md) | the kernel start made for a tool, its file root, its registry entry, its serial line, the holders of LocalSign, and the tests |
| [routes](0006-clang-lld-image-bound-routes.md) | every other start route refused to a rooted caller, the tool mark, its threads, and the tests |
| [rustc](0006-clang-lld-image-bound-rustc.md) | rustc and cargo: cargo, the rustc probes and the link in the process of rustc-test, which starts every build script itself |
| [cargo](0006-clang-lld-image-bound-cargo.md) | the options weighed for cargo, and every process cargo and rustc start, each routed or refused |
| [review](0006-clang-lld-image-bound-review.md) | each finding of the security review, the response and the test that proves it |
| [second review](0006-clang-lld-image-bound-review-2.md) | each finding of the review of the revision and the response |

## Context

[`userland/nonos_llvm/build.sh`](../userland/nonos_llvm/build.sh) is the
recipe that cross builds clang and ld.lld of LLVM 21.1.8 for the x86_64
NONOS user target, each a static PIE on the NONOS C library and libc++,
with the X86 and AArch64 back ends.

**The image bound.** Every call that takes an image from user memory
refuses one over `ELF_MAX`, 16 777 216 bytes
([`bounds.rs:27`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")),
as [ADR 0004](0004-spawn-image-staged-in-frames.md) lists. No full NONOS
build of clang ran here, so its size is not measured (`build.sh` writes it
to `sizes.txt`). The estimate: the clang front end of LLVM 18 the build
machine carries, a stripped shared object (`libclang-cpp.so.18.1`), is
64 796 088 bytes, about four times the bound with no back end, so clang
is expected over it. ld.lld links the code generators of both back ends
for LTO and is expected over it too.

**Starting what was built.** A program clang and ld.lld link on NONOS has
no signature. The C library starts a program only for a caller holding
ProcessSpawn
([`spawn.c:327`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L327 "CAP_PROCESS_SPAWN"));
no file is executable by path
([`fd.c:1746`](../userland/nonos_musl/overlay/src/nonos/fd.c#L1746 "do_access")).
A build of this machine starts only through the local form, with a tag of
`MkLocalSign` ([`local.rs:33`](../src/syscall/microkernel/proc_spawn/local.rs#L33 "local")),
as the Terminal starts one
([`start.rs:59`](../userland/capsule_terminal/src/command/builtin/dev/start.rs#L59 "proc_spawn")).
The test tools hold `SANDBOX_CAPS`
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
([`image_pages.rs:27`](../src/elf/loader/core/image_pages.rs#L27 "IMAGE_PAGES_MAX")),
and the kernel file a boot slot reads, at most 256 MiB
([`read.rs:37`](../src/security/boot/slots/read.rs#L37 "MAX_KERNEL_FILE")).

## clang and ld.lld as programs of the store

A fixed larger bound and loading in parts are rejected, for the reasons
of ADR 0004 and because clang has no seam below the bound; parts loaded at
run time need pages mapped executable after writing, which NONOS refuses
([`README.md`](../userland/nonos_musl/README.md)). Chosen: the image staged
in frames of ADR 0004. As ADR 0004 is revised, an image over 16 MiB is
admitted for the installer (SpawnBroker) alone until a later record raises
the bound of ProcessSpawn, so clang and ld.lld as programs of the store
start through the installer until then.

## Decision for starting what cc-test builds

Of the two forms the review allows for a tag made by a tool, form (a) is
chosen: the kernel makes the tag inside the start and never returns it.

- A new form of `MkProcSpawn`, the tool form, takes an image, a file root
  and asked caps, and no trailer. The kernel stages and measures the
  image, makes the local tag over that digest and the asked caps in
  kernel memory, proves it at once by the path of the local form
  (enrolment, ceiling, caller), starts the child, and drops the tag. No
  trailer leaves the kernel.
- `MkLocalSign` refuses, EPERM, any rooted caller, which a tool and each
  of its threads is. A tool can start a program it built; it cannot mint
  a tag, and it starts nothing by any route but the tool form
  ([routes](0006-clang-lld-image-bound-routes.md)).
- cc-test holds ProcessSpawn and LocalSign on a development kernel alone,
  through a constant gated by `nonos-dev-attest`, and runs held to a file
  root, `/tmp/cc`, set by the kernel with the tool mark on every start of
  the tool.
- Before every tool start the kernel prints a line naming the tool, its
  pid, the measurement and the root.
- The C library, in a tool, starts a file with no certificate through the
  tool form, so `posix_spawn` and std `Command` reach it unchanged.

**Why (a) and not (b).** Form (b), a tool tag under a domain of its own
with a key made at random each boot and the tagging pid in what it
covers, still hands a tag to user space, and every place a tag is
accepted then has to be shown to refuse it: `nonos dev run`, another pid,
a later boot. It adds a second key, a second domain and a pid check in
`verify`. Form (a) adds none of these: there is no tool tag to replay,
copy or keep, so the oracle the review describes has nothing to give out,
and the admission rules are those of the local form unchanged. Its cost
is one more form word and the refusal in `MkLocalSign`. The details and
tests are on the [start](0006-clang-lld-image-bound-start.md) page.

## Consequences

clang and ld.lld are to be built, measured and checked by the build
runner, from the recipe whose proof ran here. The three run steps of
cc-test record the errno `posix_spawn` gives (EPERM, from the capability
check of the C library) until the start page is built, and the Linux
reference records them passing, so the comparison shows them as lost.
Nothing here changes a release image: the tool form needs LocalSign, which
no release tool holds, and the release catalogue check fails on any tool
that does.
