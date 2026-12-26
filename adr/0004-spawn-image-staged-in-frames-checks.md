# ADR 0004: the checks of a staged spawn, in order

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review. Bounds and
classes are on the [bounds](0004-spawn-image-staged-in-frames-bounds.md) page.

## The checks, in the order the kernel makes them

1. The request is read: EFAULT.
2. The form word: EINVAL. `MkCapsuleLoad` asks SpawnBroker or
   ProcessSpawn: EPERM. A broker names its attested parent, bound by
   rule 4 of the [installer](0004-spawn-image-staged-in-frames-installer.md)
   page: EPERM.
3. Every length against its bound, the image not 0 and at most the bound
   of the class of the parent: EINVAL, before anything is reserved.
4. An entry of the books for the class and the account: ENOMEM, or EPERM
   once the account is gone. From here on the entry holds every resource.
5. The records (certificate, manifest or root, trailer, arguments) are
   copied each in one piece with no yield, at most 260 KiB, into a buffer
   moved into the entry before the call next yields: EINVAL, EFAULT,
   ENOMEM. The records of a call are at most 430 080 bytes of heap.
6. Every refusal that needs no digest. On every child form of
   `MkProcSpawn`, signed, local, release and copy, first the process of
   the caller, gone
   ([`child.rs:42`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L42 "own_process")):
   EPERM. On all forms the limits of the
   parent, `child_limits::check`: EAGAIN. On the signed form and
   `MkCapsuleLoad`, the manifest decode, the endpoint slot, the names,
   the asked caps against the manifest and the bound against the parent,
   with the errnos of
   [`src/syscall/microkernel/proc_spawn/errno.rs:33`](../src/syscall/microkernel/proc_spawn/errno.rs#L33 "Manifest"):
   EINVAL, EBUSY, EPERM. On the local and release forms, ProcessSpawn
   held, the asked caps within `LOCAL_CEILING` and the caller, and the
   asked file root inside that of the caller: EPERM, EINVAL.
7. The rate of the class in the account, then the search gate: EAGAIN.
8. The run: `pages = ceil(elf_len / 4096)`, the share of the class and
   the account checked and charged under the lock of the books, then the
   run claimed with the reserve in one hold of the allocator lock
   ([alloc](0004-spawn-image-staged-in-frames-alloc.md)): ENOMEM, the
   charge given back, nothing copied.
9. The image is staged, one
   [`SERVE_UNIT`](../src/smp/serve.rs#L48 "SERVE_UNIT") (64 KiB) at a
   time: `copy_from_user` of the unit into the run, a fault giving EFAULT;
   the unit hashed as it now lies in the run; shootdowns served; the CPU
   yielded after every unit.
10. The stage yields a `MeasuredImage`: the staged bytes and their digest.
11. The checks of step 6 that read state another call can change are made
    again: step 6 spares the stage, and this step is the authority. A
    broker call runs `attest` again with the checks of rule 4: the parent
    live and not torn down, started no later than the stamp, its entry
    not given up: EPERM (C2 of the
    [fourth review](0004-spawn-image-staged-in-frames-review-4.md)). Then
    the trust checks run on the image and return a verdict.
12. `spawn_measured` takes the image and the verdict, refuses ENOEXEC
    unless the measurement of the verdict is `image.digest()`, and loads
    `image.bytes()`, its frames taken under a promise. Before the child is
    first runnable it ends it, ENOEXEC, if the quarantine holds a frame
    of the run ([alloc](0004-spawn-image-staged-in-frames-alloc.md)).
    Every load error stays ENOEXEC
    ([`src/syscall/microkernel/proc_spawn/errno.rs:28`](../src/syscall/microkernel/proc_spawn/errno.rs#L28 "ERRNO_NOEXEC")),
    EACCES for `MkCapsuleLoad` ([books](0004-spawn-image-staged-in-frames-books.md)).
13. On return, spawned or refused, `finish` gives the entry back
    ([teardown](0004-spawn-image-staged-in-frames-teardown.md)).

Today the image is copied before the limits of the parent are read
([`child.rs:43`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child.rs#L43 "child_limits"),
[`local_child.rs:45`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L45 "child_limits"))
and before the manifest is decoded
([`spawn.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/spawn.rs#L38 "decode_manifest")).
Under this order a call refused anyway costs the records, never the image.

The parent can still die between step 11 and the link of the child.
Today [`create_flagged`](../src/process/core/table/create.rs#L67 "create_flagged")
takes the pid of the override with no check that it is live
([`create.rs:80`](../src/process/core/table/create.rs#L80 "parent_override")),
and finalize reparents only the children that exist at that moment
([`finalize.rs:59`](../src/process/exit/finalize.rs#L59 "reparent_orphans")).
So `create_flagged` reads the state and the workbench of the parent and
adds the child in one hold of the process table, and refuses a parent
that is missing, a zombie or terminated: the load is EPERM. A child is
then either refused or present when finalize reparents (C2).

## Verdicts bound to the image

[`MeasuredImage`](../src/security/capsule_attest/image/measured.rs#L31 "MeasuredImage")
has private fields. The stage of step 9 makes it over the run, and
[`MeasuredImage::of(bytes)`](../src/security/capsule_attest/image/measured.rs#L39 "of")
over a copy the kernel owns: the image linked in for `spawn_verified` and,
in the first release, the heap copy of a call left on the path of today.
[`measure`](../src/security/capsule_attest/image/measured.rs#L72 "measure") is
private to `image/measured.rs`. Rust restricts a visibility only to an ancestor
module, so the pairing is held by types:

| Entry | Before | Now |
|---|---|---|
| attestation | `verify_capsule_digest`, `verify_capsule_attestation`, bare digest or bytes | [`src/security/capsule_attest/verify.rs:42`](../src/security/capsule_attest/verify.rs#L42 "verify_measured") returns `Proved` |
| answer only | the same, from `local_verify.rs` | [`src/security/capsule_attest/verify.rs:57`](../src/security/capsule_attest/verify.rs#L57 "answer_digest"), no verdict |
| publisher | `verify_with_publisher_measured`, bare digest | [takes `&MeasuredImage`](../src/security/capsule_manifest/verify/publisher.rs#L34 "verify_with_publisher_measured"); no verdict (differs, below) |
| local tag | `local_build::verify`, bare digest | [takes `&MeasuredImage`](../src/security/local_build/sign.rs#L53 "verify"), returns `Admitted` of the developer slot of the root it checked |
| release fold | `release_for`, bare digest | [takes `&MeasuredImage`](../src/security/dev_roots/release.rs#L67 "release_for"), returns `Admitted` |
| admitted copy | `copies::find`, bare digest | a lookup over [`&MeasuredImage`](../src/kernel_core/process_spawn/capsule_spawn/admitted_copies/mod.rs#L68 "find"); the verdict is [`Admitted::of_parent`](../src/security/capsule_attest/admitted.rs#L49 "of_parent") (differs, below) |
| console grants | `dev_grants::granted`, bare digest | [takes `&MeasuredImage`](../src/security/dev_grants/table.rs#L34 "granted"); a count of caps, no verdict |
| verdicts | `Proved` with `pub` fields; `Admitted` built by each handler | fields closed to the callers ([`proved.rs:26`](../src/security/capsule_attest/proved.rs#L26 "measurement"), [`admitted.rs:29`](../src/security/capsule_attest/admitted.rs#L29 "measurement")); `of` is `pub(in crate::security)`, called only by the checks above, from the image they read |
| runner | `CapsuleSpecVerified` with `elf`, read by the install and the loader | [`spawn_measured(&MeasuredImage, &Proved, ..)`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L30 "spawn_measured"), with no `elf` in what it reads |

A handler can no longer build `Admitted { measurement }` apart from the
bytes it passes on: the only `Admitted` it holds was made from the image
the start maps, and a verdict of another image is refused there.

Where the first release differs from this section is on the
[verdicts](0004-spawn-image-staged-in-frames-verdicts.md) page.

| Caller before | Now |
|---|---|
| `measure` in `preflight.rs`, `local_proof.rs`, `release_child.rs`, `copy_child.rs` | the image of the call: [`verified.rs:83`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L83 "MeasuredImage::of"), [`local_child.rs:50`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L50 "MeasuredImage::of"), [`release_child.rs:55`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/release_child.rs#L55 "MeasuredImage::of"), [`copy_child.rs:55`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L55 "MeasuredImage::of") |
| `verify_capsule_digest` in `attest_gate.rs` | `verify_measured` with the image ([`attest_gate.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L38 "verify_measured")) |
| `measure` in `identity.rs` | `MeasuredImage::of(elf).digest()` ([`identity.rs:60`](../src/userspace/capsule_install/identity.rs#L60 "MeasuredImage::of")) |
| `verify_capsule_attestation` in `attack_line.rs` | `verify_measured(.., &MeasuredImage::of(elf), ..)` ([`attack_line.rs:47`](../src/userspace/attest_refusal/attack_line.rs#L47 "verify_measured")) |
| `verify_capsule_attestation` in `gate.rs`, `verify_with_publisher` in `capsule_verify/verify.rs` | both with the image of `MkCapsuleVerify`, one hash ([`verify.rs:69`](../src/syscall/microkernel/capsule_verify/verify.rs#L69 "MeasuredImage::of"), [`gate.rs:37`](../src/syscall/microkernel/capsule_verify/gate.rs#L37 "verify_measured")) |
| `measure` in `publisher.rs` and in `capsule_attest/verify.rs` | removed with the two forms they served |
| `verify_capsule_digest` in `local_verify.rs` | `answer_digest`, over a digest of user memory ([`local_image.rs:29`](../src/syscall/microkernel/local_image.rs#L29 "digest_in")); it starts nothing ([`local_verify.rs:51`](../src/syscall/microkernel/local_verify.rs#L51 "answer_digest")) |

`measured_tests.rs` lists the callers of `MeasuredImage::of`, each over a
copy the kernel owns; the stage joins them when built.
`verdict_makers_tests.rs` lists who may make a verdict.
