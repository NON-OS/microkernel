# ADR 0004: where the verdicts of the first release differ

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md). The
[checks](0004-spawn-image-staged-in-frames-checks.md) page states rule 4,
verdicts bound to the image; this page states where the first release,
which still copies every image to the heap, builds it otherwise, and why.

- `spawn_verified` keeps `CapsuleSpecVerified`, with `elf`, as its input,
  for the 155 spawn sites that build one. Before any check it splits it
  into the image and a
  [`CapsuleSpecImageless`](../src/kernel_core/process_spawn/capsule_spawn/spec.rs#L61 "CapsuleSpecImageless")
  ([`verified.rs:83`](../src/kernel_core/process_spawn/capsule_spawn/runner/verified.rs#L83 "imageless")), the only spec the checks
  and the start read.
- The refusal is one comparison,
  [`mapped`](../src/security/capsule_attest/bound.rs#L23 "mapped"), asked
  through [`bound`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/measured_bytes.rs#L26 "bound")
  at the top of each start, before its reply name or its process
  ([`install.rs:36`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs#L36 "bound"),
  [`local.rs:53`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local.rs#L53 "bound"),
  [`copy.rs:61`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/copy.rs#L61 "bound")), and again by the load
  every start goes through, which maps only the bytes it gives back
  ([`load_elf_into_pid.rs:31`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/load_elf_into_pid.rs#L31 "bound")).
  None is ENOEXEC (`SpawnError::ElfLoad`). The local and release forms
  start through `local::run` and the copy through `copy::run`, each taking
  the image and its `Admitted`; `spawn_measured` is the signed start.
- The publisher check makes no verdict: every tier runs only on a trailer
  that verifies ([`attest_gate.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/runner/attest_gate.rs#L38 "verify_measured")),
  so the signed start is bound by the `Proved` of the attestation.
- `tag_admits` ([`sign.rs:88`](../src/security/local_build/sign.rs#L88 "tag_admits")) and
  `granted_digest` ([`table.rs:40`](../src/security/dev_grants/table.rs#L40 "granted_digest")) take a bare
  digest. They answer the attestation over a digest, the console grant
  request and `MkDevGrant`; none starts anything.
- `copies::find` is a lookup of the admission. The verdict of a copy is
  `Admitted::of_parent(image, parent_pid)`, which reads the attested record
  of the parent from the registry, once, inside `security`, and returns it
  for the copy rule with the verdict, made under the authority of that
  record and only when the record is of this image. The tool form of a
  development kernel admits its caller by the start rule, so its verdict is
  [`developer_verdict`](../src/security/local_build/sign.rs#L68 "developer_verdict"),
  made under the slot its second step checked and refused, before its
  `[TOOL-START]` line, when the local root enrolled now is no longer that slot.
- `Proved` keeps its fields `pub(super)` and its constructor is in
  `image/measured.rs`: an extraction crate mounts `proved.rs` alone. Outside
  `capsule_attest` the compiler refuses to fill or touch the fields, and
  `Proved::of` and `Admitted::of` are `pub(in crate::security)`. Over every
  kernel source, read with its comments dropped and `r#name` read as
  `name`, whatever the spacing, `verdict_makers_tests.rs` refuses: a
  `Proved {` outside `proved.rs` and `image/measured.rs`, an `Admitted {` outside
  `admitted.rs`; `Proved::of` (or `Proved>::of`) outside
  `capsule_attest/verify.rs`, `Admitted::of` outside `sign.rs` and
  `release.rs`, `Admitted::of_parent` outside `copy_child.rs`; an `as`
  rename or a `type` alias of `Proved`, `Admitted`, `MeasuredImage` or
  `of_parent`, or any of them inside a macro call; and in any other file
  of `capsule_attest`, a `.measurement` or `.authority` not followed at once
  by `(`.
