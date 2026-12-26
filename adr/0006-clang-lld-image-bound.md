# ADR 0006: clang and ld.lld on NONOS, the image bound and starting what they build

**Status:** accepted with conditions after the third security review,
2026-12-12; implementation lands one condition set at a time, each with
its tests. A change to the trust path (spawn, capabilities). Nothing here
is built. The recipe of [`userland/nonos_llvm`](../userland/nonos_llvm/README.md)
is written and its proof has run (configured, LLVMSupport and the driver
objects compiled); clang, ld.lld and cc-test have not been linked yet.

| Page | What it holds |
|---|---|
| this page | the context, the image bound, the decision for starting what cc-test builds |
| [start](0006-clang-lld-image-bound-start.md) | the form word, the kernel start made for a tool, its registry entry, its serial line, consent, the holders of LocalSign, and the tests |
| [root](0006-clang-lld-image-bound-root.md) | the private root of a tool, the roots of its children and their number; links inside a root are the [links](0006-clang-lld-image-bound-links.md) amendment, accepted with conditions; sender 0 held to the root of the pid it names: [sender 0](0006-clang-lld-image-bound-root-sender-zero.md) |
| [routes](0006-clang-lld-image-bound-routes.md) | the predicates, every other start route refused to a rooted caller, the tool mark, the mask, what each booted step records |
| [rustc](0006-clang-lld-image-bound-rustc.md) | rustc and cargo: cargo, the rustc probes and the link in the process of rustc-test, which starts every build script itself; the go tool, proposed, is on the [go](0006-clang-lld-image-bound-go.md) page, and proc macros, accepted, on the [proc macro](0006-clang-lld-image-bound-proc-macro.md) page |
| [cargo](0006-clang-lld-image-bound-cargo.md) | the options weighed for cargo, and every process cargo and rustc start, each routed or refused |
| [review](0006-clang-lld-image-bound-review.md) | each finding of the security review, the response and the test that proves it |
| [second review](0006-clang-lld-image-bound-review-2.md) | each finding of the review of the revision and the response |
| [third review](0006-clang-lld-image-bound-review-3.md) | each finding and condition of the second security review, the response, where it is met and its test |
| [fourth review](0006-clang-lld-image-bound-review-4.md) | the third security review: each finding, the response, the implementation conditions 1 to 6 and the test of each |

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
([`spawn.c:267`](../userland/nonos_musl/overlay/src/nonos/spawn.c#L267 "CAP_PROCESS_SPAWN"));
no file is executable by path
([`userland/nonos_musl/overlay/src/nonos/fd.c:1632`](../userland/nonos_musl/overlay/src/nonos/fd.c#L1632 "do_access")).
A build of this machine starts only through the local form, with a tag of
`MkLocalSign` ([`local.rs:31`](../src/syscall/microkernel/proc_spawn/local.rs#L31 "local")),
as the Terminal starts one
([`userland/capsule_terminal/src/command/builtin/dev/start.rs:92`](../userland/capsule_terminal/src/command/builtin/dev/start.rs#L92 "proc_spawn")).
The test tools hold `SANDBOX_CAPS`
([`src/userspace/tool_capsules/spec.rs:88`](../src/userspace/tool_capsules/spec.rs#L88 "SANDBOX_CAPS")):
neither ProcessSpawn nor LocalSign.

## What is decided without a kernel change

cc-test (`userland/capsule_cc_test`) is clang and ld.lld in one program,
as libraries ([`drive.cpp`](../userland/nonos_llvm/cc/drive.cpp)): a
compile job runs as `clang -cc1` in the same process and a link job is
`lld::lldMain`, so it starts no child to compile or link. It is a tool
the kernel starts from the pieces linked into a development kernel
([`src/userspace/tool_capsules/spec.rs:98`](../src/userspace/tool_capsules/spec.rs#L98 "spawn_with_args")),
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
chosen, and taken further: the kernel makes no tag at all for a tool.

- A new form of `MkProcSpawn`, the tool form, takes an image, a file root
  and asked caps, and no trailer. The kernel measures the image, admits
  it by the test of the local form with no tag (the enrolled local root,
  the ceiling, the caller), and starts the child.
- A tool runs in a root of its own per run, inside a tree of the store
  that only the tool and the children of that run can reach
  ([root](0006-clang-lld-image-bound-root.md)); each child is asked a root
  below it, away from the toolchain, and a tool has at most 4 live
  children.
- `MkLocalSign` refuses, EPERM, any rooted caller and any program of a
  tool namespace. A tool starts nothing by any route but the tool form
  ([routes](0006-clang-lld-image-bound-routes.md)).
- cc-test holds ProcessSpawn and LocalSign on a development kernel alone,
  through a constant gated by `nonos-dev-attest`; and with no feature
  flag at all, LocalSign is installed only in a registered tool start or
  a built-in holder, named by a token only the kernel spawn call makes.
- A tool the kernel starts, for the boot self-test, is refused the tool
  form: a local build starts only from a tool the person ran.
- Before every tool start the kernel prints a line naming the tool, its
  pid, the measurement and the root.
- The C library, in a tool, starts a file with no certificate through the
  tool form, and never resends a tool-form request.

**Why (a) and not (b).** Form (b), a tool tag under a domain of its own
with a key made at random each boot and the tagging pid in what it
covers, still hands a tag to user space, and every place a tag is
accepted then has to be shown to refuse it: `nonos dev run`, another pid,
a later boot. Form (a) adds none of these, and with no tag minted even in
kernel memory there is nothing to replay, copy, keep or leave behind
across a yield. The details are on the [start](0006-clang-lld-image-bound-start.md) page.

## Consequences

clang and ld.lld are to be built, measured and checked by the build runner, from
the recipe whose proof ran here. The three run steps of cc- test record EPERM
from the capability check of the C library until the start page is built, and
the Linux reference records them passing, so the comparison shows them as lost.
Nothing here changes a release image: the tool form needs LocalSign, which the
mask gives no release program of a tool namespace, and the new
`check_tool_start_caps.py` fails on a tool entry that reaches it outside `nonos-
dev-attest`.
