# ADR 0004: the spawn image staged in frames, outside the kernel heap

**Status:** proposed, 2026-12-11; revised after security review,
2026-12-12, for a second review. A change to the trust path (spawn).
Nothing here is built.

| Page | What it holds |
|---|---|
| this page | the context, the spawn path today, the decision, why this one, the consequences |
| [options](0004-spawn-image-staged-in-frames-options.md) | the options weighed and why each other one is rejected |
| [bounds](0004-spawn-image-staged-in-frames-bounds.md) | the bounds, the three reserved shares, the entries of the books and the rate of open callers |
| [checks](0004-spawn-image-staged-in-frames-checks.md) | the checks in the order the kernel makes them, with the errno of each refusal, and where the digest comes from |
| [teardown](0004-spawn-image-staged-in-frames-teardown.md) | who owns a staged run, the token of an entry and a pid used again, how a killed thread gives it back, the zeroing |
| [alloc](0004-spawn-image-staged-in-frames-alloc.md) | the reserve taken with the allocation, the free counter, the bounded scan and its masked time, the free result and the quarantine |
| [cost](0004-spawn-image-staged-in-frames-cost.md) | the memory and CPU a spawn commits, what a hostile image can do, what is left open |
| [tests](0004-spawn-image-staged-in-frames-tests.md) | the proofs and tests that change, and the new ones, by file |
| [review](0004-spawn-image-staged-in-frames-review.md) | each finding of the security review, the response and the test that proves it |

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
rustc, clang and lld, whose sizes are not measured yet.

## The spawn path today

| Step | Code | What the kernel holds | Refusal |
|---|---|---|---|
| 1. request | `read_user_value` in each handler | the request | EFAULT |
| 2. reservation | [`hold.rs:36`](../src/syscall/microkernel/capsule_load/hold.rs#L36 "hold") | the lengths of all five blobs against [`IN_FLIGHT_MAX`](../src/syscall/microkernel/capsule_load/bounds.rs#L78 "IN_FLIGHT_MAX") and the heap floor, given back by [`Drop`](../src/syscall/microkernel/capsule_load/hold.rs#L52 "Drop") | ENOMEM |
| 3. copy | [`copy.rs:82`](../src/syscall/microkernel/capsule_load/copy.rs#L82 "take_buffer") | the image in the kernel heap, read in pieces of 256 KiB, yielding between pieces ([`copy.rs:85`](../src/syscall/microkernel/capsule_load/copy.rs#L85 "yield_now")) | EINVAL, EFAULT, ENOMEM |
| 4. measure | [`measure.rs:26`](../src/security/capsule_attest/measure.rs#L26 "measure") | BLAKE3 over the kernel copy, at each check site | none |
| 5. check | [`preflight.rs:54`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L54 "measure"), [`local_proof.rs:41`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L41 "measure"), [`release_child.rs:53`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L53 "measure"), [`copy_child.rs:53`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L53 "measure"); for `MkCapsuleVerify` through [`publisher.rs:51`](../src/security/capsule_manifest/verify/publisher.rs#L51 "measure") and [`gate.rs:33`](../src/syscall/microkernel/capsule_verify/gate.rs#L33 "verify_capsule_attestation") | certificate, manifest, attestation, local tag, release fold or admitted copy | EACCES, EPERM, EINVAL, EAGAIN |
| 6. map | [`install.rs:112`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L112 "load_elf_into_pid") | a fresh frame per page of the span, filled from the kernel copy | ENOEXEC |
| 7. return | `Held` dropped | nothing of the call | none |

A thread killed while it yields in step 3 never comes back to the call:
the yield parks it
([`perform.rs:63`](../src/process/scheduler/preemption/yield_body/perform.rs#L63 "park_dead"),
[`park.rs:34`](../src/process/exit/park.rs#L34 "park")), so no `Drop` on its
kernel stack runs, and the heap copy and the reservation of the call stay
taken until the machine restarts. This leak is on main today.

**Cost per byte.** Each image byte costs one byte of kernel heap for the
whole call. The heap is 96 to 320 MiB
([`constants.rs:30`](../src/memory/heap/constants.rs#L30 "BOOTSTRAP_HEAP_SIZE"),
[`sizing.rs:22`](../src/memory/heap/manager/sizing.rs#L22 "second_region_size")),
shared with every allocation of the kernel. One call at its bound holds
`CALL_MAX` = 17 178 624 bytes
([`bounds.rs:74`](../src/syscall/microkernel/capsule_load/bounds.rs#L74 "CALL_MAX")).

## Decision

The image is staged in one run of physical frames the kernel owns, taken
from the frame allocator and not the kernel heap, and measured in the same
pass that copies it. Five rules hold the design:

1. **Books, not `Drop`.** Every resource a call takes (the records, the
   run, the loader promise) is recorded in an entry of the stage books,
   keyed by a token never reused in a boot. The return path of the call gives it back, and if the
   thread dies first, process finalize gives it back. Nothing depends on a
   kernel stack unwinding ([teardown](0004-spawn-image-staged-in-frames-teardown.md)).
2. **Reserve with the claim.** The run is claimed in one hold of the
   allocator lock that also checks the free count against
   `FRAME_RESERVE`, and the free count is a counter, not a scan
   ([alloc](0004-spawn-image-staged-in-frames-alloc.md)).
3. **Reserved shares.** The installer (SpawnBroker), callers that start
   children (ProcessSpawn) and open callers each draw from a share carved
   out of the total, with entries reserved per class
   ([bounds](0004-spawn-image-staged-in-frames-bounds.md)).
4. **Pairing by type.** Every check that reads a digest takes a
   `MeasuredImage`; no public entry takes a bare digest a spawn could
   pair with other bytes ([checks](0004-spawn-image-staged-in-frames-checks.md)).
5. **Stage last.** The frames are claimed only after every refusal that
   needs no digest.

Until the tests of rules 1 to 3 pass on a booted SMP guest, the bound of
256 MiB is for SpawnBroker alone, and a caller that holds ProcessSpawn
keeps `OPEN_BYTES_MAX`, 16 MiB, as the security review recommends. Raising
it for ProcessSpawn is a later record, written after those runs.

## Why this one

The order of the trust path stays copy, measure, check, map, all from one
copy the kernel owns, and the type that carries the copy carries its
digest. The heap a call holds falls from about 17 440 768 bytes at its
peak to about 663 552, an application that starts nothing keeps the bound
and the cost of today, and a killed thread no longer leaks anything.

## Consequences

Spawn stops using the kernel heap for images. A large image competes with
user memory inside a share of its class and not with the kernel. The price
is a contiguous run per spawn, which a fragmented machine can refuse with
ENOMEM, one unsafe slice, changes to the frame allocator (a counter, a
word scan, a reported free), a new type through the check sites, and the
loader taking its frames under a promise instead of a snapshot.
