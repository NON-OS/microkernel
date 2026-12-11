# ADR 0004: the spawn image staged in frames, outside the kernel heap

**Status:** proposed, 2026-12-11, for security review before any
implementation: a change to the trust path (spawn). Nothing here is built.


| Page | What it holds |
|---|---|
| this page | the context, the spawn path today, the options weighed, the decision, why this one, the consequences |
| [checks](0004-spawn-image-staged-in-frames-checks.md) | the bounds, the checks in the order the kernel makes them with the errno of each refusal, and where the digest comes from |
| [cost](0004-spawn-image-staged-in-frames-cost.md) | the memory and the masked CPU a spawn commits, what a hostile or corrupt image can do, and what is left to the review |
| [tests](0004-spawn-image-staged-in-frames-tests.md) | the proofs and tests that change, and the new ones |

## Context

The kernel refuses an image over 16 MiB on every call that takes one:
[`bounds.rs:27`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX"),
checked by [`copy.rs:72`](../src/syscall/microkernel/capsule_load/copy.rs#L72 "read_blob")
with EINVAL before anything is allocated. The calls are `MkCapsuleLoad`
([`handle.rs:64`](../src/syscall/microkernel/capsule_load/handle.rs#L64 "read_blob")),
the signed form of `MkProcSpawn`
([`mod.rs:89`](../src/syscall/microkernel/proc_spawn/mod.rs#L89 "read_blob")),
its local and release forms
([`local.rs:52`](../src/syscall/microkernel/proc_spawn/local.rs#L52 "read_blob")),
its copy form ([`copy.rs:34`](../src/syscall/microkernel/proc_spawn/copy.rs#L34 "read_blob"))
and `MkCapsuleVerify`
([`handle.rs:58`](../src/syscall/microkernel/capsule_verify/handle.rs#L58 "read_blob")).

The Go compiler `compile.elf` is 29 815 076 bytes for nonos/amd64 and
27 984 164 for nonos/arm64, and `go.elf` for amd64 is 17 428 772
([`userland/nonos_go/README.md`](../userland/nonos_go/README.md)). Rows
O-R9 to O-R12 of [`os-apps.md`](../docs/release/0.9.4/os-apps.md) add
rustc, clang and lld. No NONOS build of those three exists yet, so their
sizes are not known, and this record takes no bound from the Go compiler
alone.

## The spawn path today

| Step | Code | What the kernel holds | Refusal |
|---|---|---|---|
| 1. request | `read_user_value` in each handler | the request | EFAULT |
| 2. reservation | [`hold.rs:36`](../src/syscall/microkernel/capsule_load/hold.rs#L36 "hold") | the lengths of all five blobs, each at most its bound, against [`IN_FLIGHT_MAX`](../src/syscall/microkernel/capsule_load/bounds.rs#L78 "IN_FLIGHT_MAX") and the heap floor ([`bounds.rs:89`](../src/syscall/microkernel/capsule_load/bounds.rs#L89 "hold_admitted")) | ENOMEM |
| 3. copy | [`copy.rs:82`](../src/syscall/microkernel/capsule_load/copy.rs#L82 "take_buffer") | the image in the kernel heap, read in pieces of 256 KiB, each piece through a heap buffer of its own ([`bytes.rs:42`](../src/usercopy/bytes.rs#L42 "take_buffer")), yielding between pieces | EINVAL, EFAULT, ENOMEM |
| 4. measure | [`measure.rs:26`](../src/security/capsule_attest/measure.rs#L26 "measure") | BLAKE3 over the kernel copy, at each site of step 5, serving TLB shootdowns between units, never yielding | none |
| 5. check | [`preflight.rs:54`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L54 "measure"), [`local_proof.rs:41`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L41 "measure"), [`release_child.rs:53`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L53 "measure"), [`copy_child.rs:53`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L53 "measure"); for `MkCapsuleVerify` twice more, through [`publisher.rs:51`](../src/security/capsule_manifest/verify/publisher.rs#L51 "measure") from [`verify.rs:67`](../src/syscall/microkernel/capsule_verify/verify.rs#L67 "verify_with_publisher") and through [`capsule_attest/verify.rs:38`](../src/security/capsule_attest/verify.rs#L38 "measure") from [`gate.rs:33`](../src/syscall/microkernel/capsule_verify/gate.rs#L33 "verify_capsule_attestation") | certificate, manifest payload hash, attestation, local tag, release fold or admitted copy, each over that digest | EACCES, EPERM, EINVAL, EAGAIN |
| 6. map | [`install.rs:112`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L112 "load_elf_into_pid") | a fresh frame per page of the PT_LOAD span ([`populate_page.rs:45`](../src/elf/loader/core/load_segment/populate_page.rs#L45 "allocate_frame")), filled from the kernel copy; relocation reads the copy and writes only writable segments ([`relocate.rs:54`](../src/elf/loader/core/relocate.rs#L54 "apply_relative_relocations")) | ENOEXEC |
| 7. return | `Held` dropped | nothing of the call | none |

The check runs before the process exists and the map runs after
([`verified.rs:53`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L53 "preflight"),
[`verified.rs:66`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L66 "install")),
and both read the one copy the kernel made, which the caller cannot write.

**Cost per byte.** Each image byte costs one byte of kernel heap for the
whole call, then the child takes one frame per page of its span. The heap
is the 64 MiB bootstrap region
([`constants.rs:30`](../src/memory/heap/constants.rs#L30 "BOOTSTRAP_HEAP_SIZE"))
and an eighth of RAM held between 32 and 256 MiB
([`sizing.rs:22`](../src/memory/heap/manager/sizing.rs#L22 "second_region_size")):
96 to 320 MiB, shared with every allocation of the kernel itself. One call
at its bound holds `CALL_MAX` = 17 178 624 bytes
([`bounds.rs:74`](../src/syscall/microkernel/capsule_load/bounds.rs#L74 "CALL_MAX")),
and all calls together at most twice that. The piece buffer of step 3
comes on top, up to 262 144 bytes while it lives, and is not reserved.

**What a hostile or corrupt image can do today.** A length of 0 or over the
bound: EINVAL, with nothing copied. Any image up to the bound, unsigned or
corrupt: 16 MiB of heap and one hash for the length of the call, then
EACCES; through `MkCapsuleVerify`, which any application may call, two
hashes. The loader takes no frame before the trust checks pass. A signed image the loader refuses: no frame past
[`IMAGE_PAGES_MAX`](../src/elf/loader/core/image_pages.rs#L27 "IMAGE_PAGES_MAX")
pages, none below [`FRAME_RESERVE`](../src/elf/loader/core/image_pages.rs#L29 "FRAME_RESERVE")
free frames, then ENOEXEC.

## Options weighed

**A larger fixed bound.** At 32 MiB the Go compiler fits. `CALL_MAX`
becomes 33 955 840 bytes and two calls 67 911 680: over two thirds of the
96 MiB heap of the smallest machine, where the heap floor then admits one
spawn at the bound at a time. The next toolchain moves it again, and a
heap copy can never reach the span the loader already allows (256 MiB):
one allocation is at most
[`MAX_ALLOCATION_SIZE`](../src/memory/heap/constants.rs#L51 "MAX_ALLOCATION_SIZE"),
256 MiB, of a heap of at most 320 MiB. Rejected.

**A bound per capsule in its signed manifest.** The manifest carries no
length ([`manifest.rs:41`](../src/security/capsule_manifest/schema/manifest.rs#L41 "payload_hash")
is the only field about the image), so this is a new schema version. The
local, release and copy forms carry no manifest at all, and a toolchain
built on the machine starts through the local form. A hostile caller can
pair any signed manifest in the store with its own image, so the declared
length bounds nothing it cannot choose. The cost per byte stays the same.
Rejected.

**Streaming measurement, with no whole copy.** Measuring user memory and
then mapping user memory lets the caller, another thread of it or a process
sharing the pages rewrite the bytes between the two: the child runs bytes
that were never measured. Measuring as each page is copied into the child
needs the process to exist before the check, the reverse of the order
above, and the loader reads headers, the dynamic table and relocations
from anywhere in the file. Rejected for the image as a whole; the one part
kept is that the digest is taken in the same pass as the copy.

**Mapping file-backed segments from the store.** The store is a userland
service (`userland/capsule_vfs`) whose pages it owns and may write, and the
kernel has no page cache of its own. Mapping those pages into a child would
let a service change verified text after the check. The kernel needs a
copy it owns and nobody else writes, which is what the decision builds.
Rejected.

## Decision

The image is staged in one run of physical frames the kernel owns, taken
from the frame allocator and not the kernel heap, and measured in the same
pass that copies it. The loader reads the run through the directmap as the
`&[u8]` it reads today. An image over 16 MiB is admitted only for a caller
that may start children, and the frames staged at once are bounded per
thread group and in all, relative to the RAM of the machine.

The bounds and the twelve checks are on the [checks](0004-spawn-image-staged-in-frames-checks.md)
page; the cost on the [cost](0004-spawn-image-staged-in-frames-cost.md) page.

## Why this one

The order of the trust path stays copy, measure, check, map, all from one
copy the kernel owns, and the type that carries the copy carries its
digest. The loader and every file `elf_loader_proofs` mounts
([`mod.rs:13`](../userland/elf_loader_proofs/src/elf/loader/core/mod.rs#L13 "map_image"))
stay as they are. The bound reaches the span the loader already admits for
callers that may start children, an application that starts nothing keeps
the bound and the cost of today, and the kernel heap a call holds falls
from about 17 440 768 bytes at its peak to about 663 552.

## Consequences

Spawn stops using the kernel heap for images: a large image competes with
user memory, bounded per thread group, for callers that start nothing, and
in all at an eighth of RAM, and not with the kernel. The bound follows the
loader span for callers that may start children. The price is a
contiguous run per spawn, which a fragmented machine can refuse with
ENOMEM, one unsafe slice, and a new type through the four check sites and
`MkCapsuleVerify`.
