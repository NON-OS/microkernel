# ADR 0004: the checks of a staged spawn, in order

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status proposed,
revised after security review, for a second review. Bounds and classes
are on the [bounds](0004-spawn-image-staged-in-frames-bounds.md) page.

## The checks, in the order the kernel makes them

1. The request is read: EFAULT.
2. The form word and, for the release form, no certificate: EINVAL.
   `MkCapsuleLoad` first asks SpawnBroker or ProcessSpawn: EPERM.
3. Every length against its bound, and the image not 0 and at most the
   bound of the class: EINVAL, before anything is reserved.
4. An entry of the books for the class and the group: ENOMEM. From here
   on every resource of the call is recorded in it.
5. The records (certificate, manifest or root, trailer, arguments) are
   copied as today, into buffers the entry owns: EINVAL, EFAULT, ENOMEM.
6. Every refusal that needs no digest. On all forms the limits of the
   parent, `child_limits::check`: EAGAIN. On the signed form and
   `MkCapsuleLoad`, the manifest decode, the endpoint slot, the names,
   the asked caps against the manifest and the bound against the parent,
   with the errnos of
   [`errno.rs:31`](../src/syscall/microkernel/proc_spawn/errno.rs#L31 "Manifest"):
   EINVAL, EBUSY, EPERM. On the local and release forms, ProcessSpawn
   held and the asked caps within `LOCAL_CEILING` and the caller, and the
   asked file root inside that of the caller: EPERM, EINVAL. On
   `MkCapsuleVerify`, the manifest decode: EINVAL.
7. For the open class, the rate: EAGAIN.
8. The run: `pages = ceil(elf_len / 4096)`, the share of the class and the
   group checked and charged under the lock of the books, then the run
   claimed with the reserve in one hold of the allocator lock
   ([alloc](0004-spawn-image-staged-in-frames-alloc.md)). Either fails:
   ENOMEM, the charge given back, nothing copied.
9. The image is staged, one
   [`SERVE_UNIT`](../src/smp/serve.rs#L48 "SERVE_UNIT") (64 KiB) at a
   time: `copy_from_user` of the unit into the run, a fault giving EFAULT;
   the unit hashed as it now lies in the run, never as it lies in user
   memory; shootdowns served; the CPU yielded after every unit.
10. The stage yields a `MeasuredImage`: the staged bytes and their digest.
11. The checks of step 6 that read state another call can change (the
    limits of the parent, the slot, the names) are made again: step 6 is
    a filter that spares the stage, and this step is the authority. Then
    the trust checks run on `image.digest()`, with the errnos of
    `proc_spawn/errno.rs` and `capsule_load/errno.rs`.
12. The loader runs on `image.bytes()`, its frames taken under a promise
    ([alloc](0004-spawn-image-staged-in-frames-alloc.md)). Every load
    error stays ENOEXEC
    ([`errno.rs:40`](../src/syscall/microkernel/proc_spawn/errno.rs#L40 "ERRNO_NOEXEC")).
13. On return, spawned or refused, the call gives its entry back
    ([teardown](0004-spawn-image-staged-in-frames-teardown.md)): the whole
    run zeroed, freed, the books released. The child keeps only its own
    frames.

Today the image is copied before the limits of the parent are read
([`child.rs:39`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L39 "child_limits"),
[`copy_child.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L49 "child_limits"),
[`release_child.rs:49`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L49 "child_limits"),
[`local_child.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L45 "child_limits"))
and before the manifest is decoded
([`child.rs:40`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L40 "decode_manifest"),
[`spawn.rs:39`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs#L39 "decode_manifest")).
Under this order a call that is refused anyway costs the records, never
the image.

## Where the digest comes from

`MeasuredImage` lives in `security::capsule_attest`, in a file of its own,
`image.rs`. Its fields are private and it has two constructors: the stage
of step 9, which takes the run and fills and hashes each unit of it
itself, so the bytes hashed are the bytes of the run, and
`MeasuredImage::of(bytes)`. `measure`
([`measure.rs:26`](../src/security/capsule_attest/measure.rs#L26 "measure"))
becomes private to `image.rs`. A visibility of
`pub(in crate::kernel_core::process_spawn)` on an item of
`crate::security` does not compile, since Rust restricts a visibility
only to an ancestor module; the pairing is held by types instead:

| Entry | Today | Revised |
|---|---|---|
| attestation | [`verify_capsule_digest`](../src/security/capsule_attest/verify.rs#L44 "verify_capsule_digest") and [`verify_capsule_attestation`](../src/security/capsule_attest/verify.rs#L33 "verify_capsule_attestation"), `pub`, bare digest or bytes | `verify_measured(trailer, &MeasuredImage, caps)`, the one form that returns `Proved` |
| answer only | the same `verify_capsule_digest`, from [`local_verify.rs:51`](../src/syscall/microkernel/local_verify.rs#L51 "verify_capsule_digest") | `answer_digest(trailer, &digest, caps)`, which returns no `Proved`, so no spawn can use it |
| publisher | [`verify_with_publisher_measured`](../src/security/capsule_manifest/verify/publisher.rs#L60 "verify_with_publisher_measured"), bare digest; [`verify_with_publisher`](../src/security/capsule_manifest/verify/publisher.rs#L32 "verify_with_publisher"), bytes | `verify_with_publisher_measured(.., &MeasuredImage, ..)` alone |
| proof | [`Proved`](../src/security/capsule_attest/proved.rs#L26 "measurement") with `pub` fields | private fields and readers, made only in `capsule_attest` |
| runner | `CapsuleSpecVerified` with `elf`, read at [`verified.rs:47`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L47 "spec.elf"), [`verified.rs:71`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L71 "spec.elf"), [`install.rs:30`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L30 "elf"), [`load_elf_into_pid.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs#L45 "elf") | `spawn_measured(&MeasuredImage, &CapsuleSpecImageless)`, a spec with no `elf`; install reads `image.bytes()` |

`spawn_verified` keeps its signature for the capsules baked into the
kernel: it makes `MeasuredImage::of(spec.elf)` once and calls
`spawn_measured`. Every current caller of `measure`, of the two bare
forms and of `verify_with_publisher` changes as follows, and the glue test
lists each:

| Caller | Becomes |
|---|---|
| [`preflight.rs:54`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L54 "measure"), [`local_proof.rs:41`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L41 "measure"), [`release_child.rs:53`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L53 "measure"), [`copy_child.rs:53`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L53 "measure") | `image.digest()` |
| [`attest_gate.rs:39`](../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L39 "verify_capsule_digest") | `verify_measured` with the image |
| [`identity.rs:60`](../src/userspace/capsule_install/identity.rs#L60 "measure") | `MeasuredImage::of(elf).digest()` |
| [`attack_line.rs:40`](../src/userspace/attest_refusal/attack_line.rs#L40 "verify_capsule_attestation") | `verify_measured(.., &MeasuredImage::of(elf), ..)` |
| [`gate.rs:33`](../src/syscall/microkernel/capsule_verify/gate.rs#L33 "verify_capsule_attestation"), [`verify.rs:67`](../src/syscall/microkernel/capsule_verify/verify.rs#L67 "verify_with_publisher") | both with the staged image of `MkCapsuleVerify`, one hash where today there are two |
| [`publisher.rs:51`](../src/security/capsule_manifest/verify/publisher.rs#L51 "measure"), [`capsule_attest/verify.rs:38`](../src/security/capsule_attest/verify.rs#L38 "measure") | removed with the two forms they serve |
| [`local_verify.rs:51`](../src/syscall/microkernel/local_verify.rs#L51 "verify_capsule_digest") | `answer_digest`; its digest is of user memory ([`local_image.rs:29`](../src/syscall/microkernel/local_image.rs#L29 "digest_in")) and starts nothing |
