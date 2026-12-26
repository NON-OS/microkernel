# ADR 0004: the spawn image staged in frames, outside the kernel heap

**Status:** accepted with conditions after the third security review,
2026-12-12; a trust path change (spawn). Built, none of it met before a
booted run ([books](0004-spawn-image-staged-in-frames-books.md)).

| Page | What it holds |
|---|---|
| this page | the context, the spawn path today, the decision, the first release, why this one, the consequences |
| [options](0004-spawn-image-staged-in-frames-options.md) | the options weighed and why each other one is rejected |
| [bounds](0004-spawn-image-staged-in-frames-bounds.md) | the class of a call, the bounds, the shares, the account of a group, the entries, the rates and the search gate |
| [installer](0004-spawn-image-staged-in-frames-installer.md) | the installer as a deputy: who may make it stage what, and the class a broker call is charged to |
| [checks](0004-spawn-image-staged-in-frames-checks.md) | the checks in the order the kernel makes them, with the errno of each refusal, and the verdict types, built in the first release as the [verdicts](0004-spawn-image-staged-in-frames-verdicts.md) page states |
| [teardown](0004-spawn-image-staged-in-frames-teardown.md) | the entry, the records, how every path gives a run back, the drain across CPUs, a pid used again; where the books as built differ: [books](0004-spawn-image-staged-in-frames-books.md), [second part](0004-spawn-image-staged-in-frames-books-run.md) |
| [alloc](0004-spawn-image-staged-in-frames-alloc.md) | the reserve taken with the claim, the promise, the bounded scan and its masked time, the free result and the quarantine |
| [cost](0004-spawn-image-staged-in-frames-cost.md) | the memory and CPU a spawn commits, what a hostile caller can do, what is left open |
| [tests](0004-spawn-image-staged-in-frames-tests.md) | the proofs and tests that change, and the new ones, by file; the [booted tests](0004-spawn-image-staged-in-frames-tests-booted.md) as built |
| [environment](0004-spawn-image-staged-in-frames-environment.md) | what a start hands a program: the header that carries it, the bounds, the routes, inheritance, no secrets by default, its tests |
| [review](0004-spawn-image-staged-in-frames-review.md) | the first security review and the review of the revision, each finding and the response |
| [third review](0004-spawn-image-staged-in-frames-review-3.md) | each finding and condition of the second security review, the response, where it is met and its test |
| [fourth review](0004-spawn-image-staged-in-frames-review-4.md) | the third security review: each finding, the response, the implementation conditions C0 to C4 and the test of each |

## Context

The kernel refuses an image over 16 MiB on every call that takes one:
[`bounds.rs:27`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX"),
checked by [`copy.rs:72`](../src/syscall/microkernel/capsule_load/copy.rs#L72 "read_blob")
with EINVAL before anything is allocated. The calls are `MkCapsuleLoad`
([`handle.rs:70`](../src/syscall/microkernel/capsule_load/handle.rs#L70 "read_blob")),
the signed form of `MkProcSpawn`
([`call.rs:98`](../src/syscall/microkernel/proc_spawn/call.rs#L98 "read_blob")),
its local and release forms
([`local.rs:57`](../src/syscall/microkernel/proc_spawn/local.rs#L57 "read_blob")),
its copy form ([`copy.rs:34`](../src/syscall/microkernel/proc_spawn/copy.rs#L34 "read_blob"))
and `MkCapsuleVerify`
([`handle.rs:58`](../src/syscall/microkernel/capsule_verify/handle.rs#L58 "read_blob")).

The Go compiler `compile.elf` is 29 815 076 bytes for nonos/amd64 and
27 984 164 for nonos/arm64, and `go.elf` for amd64 is 17 428 772
([`userland/nonos_go/README.md`](../userland/nonos_go/README.md)). Rows
O-R9 to O-R12 of [`os-apps.md`](../docs/release/0.9.4/os-apps.md) add
rustc, clang and lld, whose sizes are not measured yet.

## The spawn path today

| Step | Code | What the kernel holds | Refusal |
|---|---|---|---|
| 1. request | `read_user_value` in each handler | the request | EFAULT |
| 2. reservation | [`hold.rs:39`](../src/syscall/microkernel/capsule_load/hold.rs#L39 "hold") | the lengths of all five blobs against [`IN_FLIGHT_MAX`](../src/syscall/microkernel/capsule_load/bounds.rs#L78 "IN_FLIGHT_MAX") and the heap floor, given back by [`src/syscall/microkernel/capsule_load/held_bytes.rs:83`](../src/syscall/microkernel/capsule_load/held_bytes.rs#L83 "Drop") or by the teardown of its thread | ENOMEM |
| 3. copy | [`copy.rs:82`](../src/syscall/microkernel/capsule_load/copy.rs#L82 "take_buffer") | each blob in the kernel heap, read in pieces of 256 KiB, yielding between pieces ([`copy.rs:86`](../src/syscall/microkernel/capsule_load/copy.rs#L86 "yield_now")) | EINVAL, EFAULT, ENOMEM |
| 4. measure | [`measured.rs:72`](../src/security/capsule_attest/image/measured.rs#L72 "measure") | BLAKE3 over the kernel copy, at each check site | none |
| 5. check | [`verified.rs:83`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L83 "MeasuredImage::of"), [`local_child.rs:50`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L50 "MeasuredImage::of"), [`release_child.rs:55`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L55 "MeasuredImage::of"), [`copy_child.rs:55`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L55 "MeasuredImage::of"); for `MkCapsuleVerify` through [`verify.rs:69`](../src/syscall/microkernel/capsule_verify/verify.rs#L69 "MeasuredImage::of") and [`gate.rs:37`](../src/syscall/microkernel/capsule_verify/gate.rs#L37 "verify_measured") | certificate, manifest, attestation, local tag, release fold or admitted copy | EACCES, EPERM, EINVAL, EAGAIN |
| 6. map | [`install.rs:110`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L110 "load_elf_into_pid") | a fresh frame per page of the span, filled from the kernel copy | ENOEXEC |
| 7. return | `Held` dropped | nothing of the call | none |

A thread killed while it yields in step 3 never comes back to the call:
the yield parks it
([`perform.rs:63`](../src/process/scheduler/preemption/yield_body/perform.rs#L63 "park_dead"),
[`park.rs:34`](../src/process/exit/park.rs#L34 "park")), so no `Drop` on its
kernel stack runs. Its teardown gives back the reservation and frees each
copy, moved off the stack and never shared ([`copied.rs:112`](../src/syscall/microkernel/capsule_load/copied.rs#L112 "forget")). Each image
byte costs one byte of a kernel heap of 96 to 320 MiB
([`constants.rs:30`](../src/memory/heap/constants.rs#L30 "BOOTSTRAP_HEAP_SIZE"),
[`sizing.rs:22`](../src/memory/heap/manager/sizing.rs#L22 "second_region_size")):
one call at its bound holds `CALL_MAX` = 17 178 624 bytes
([`bounds.rs:74`](../src/syscall/microkernel/capsule_load/bounds.rs#L74 "CALL_MAX")).

## Decision

The image is staged in one run of physical frames the kernel owns, taken
from the frame allocator and not the kernel heap, and measured in the same
pass that copies it. Five rules hold the design:

1. **Books, not `Drop`.** Every resource a staged call takes (the
   records, the run, the loader promise) is in an entry of the stage
   books from the moment it is taken, and is charged to the account of a
   thread group, which carries a token never reused in a boot and is
   never looked up by pid or tgid. The return path gives it back; if the
   thread dies first, process finalize hands it to the drain
   ([teardown](0004-spawn-image-staged-in-frames-teardown.md)).
2. **Reserve with the claim.** The run is claimed in one hold of the
   allocator lock that checks the reserve with saturating sums, and the
   free count is a counter ([alloc](0004-spawn-image-staged-in-frames-alloc.md)).
3. **Shares, accounts and rates.** Each class draws from a share carved
   out of the total; a dying run counts against its account until it is
   freed; every class is rated, and searches pass a gate
   ([bounds](0004-spawn-image-staged-in-frames-bounds.md)).
4. **Verdicts bound to the image.** Every check whose verdict can start a
   program takes a `MeasuredImage`, and the start refuses a verdict whose
   measurement is not the digest of the image it maps. A check that only
   answers takes a digest and returns nothing a start accepts ([checks](0004-spawn-image-staged-in-frames-checks.md)).
5. **Stage last.** The frames are claimed only after every refusal that
   needs no digest; the installer refuses a large image to a sender that
   is no launcher, and a load past one shared budget, before it reads
   ([installer](0004-spawn-image-staged-in-frames-installer.md)).

## The first release: the installer alone

The first release stages in frames only the `MkCapsuleLoad` calls of a
holder of SpawnBroker, the installer, as the first review recommends.
Every other call (`MkProcSpawn` in each form, `MkCapsuleVerify`,
`MkCapsuleLoad` from a caller without SpawnBroker) keeps the path of
today, its heap copy, `Held` and the 16 MiB bound, and gains only the
verdict types of rule 4. A broker call is charged to the class and the
account of the program the installer serves, bound by the kernel
([installer](0004-spawn-image-staged-in-frames-installer.md)), so the
shares, rates and entries of all three classes are built and proved in
the first release. Moving the other calls into the books is a later
record, after the booted SMP kill tests of the [third](0004-spawn-image-staged-in-frames-review-3.md)
and [fourth](0004-spawn-image-staged-in-frames-review-4.md) reviews pass.

## Why this one

The order of the trust path stays copy, measure, check, map, all from one
copy the kernel owns, and the type that carries the copy carries its
digest. The heap a staged call holds falls from about 17 440 768 bytes at
its peak to at most 430 080. A thread killed in a staged call leaves
nothing the books do not take back. The calls left on the path of today
keep the bound and the cost of today until the later record.

**Consequences.** Large images stop using the kernel heap. The price is a
contiguous run per staged spawn, which a fragmented machine can refuse with
ENOMEM; an unsafe slice over the run in the kernel, zeroed through the write
of the allocator, and two in the installer over its image mapping; allocator
changes; an account per process; new types at the checks; a loader promise.
