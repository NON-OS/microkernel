# Spawn gate: target design and interfaces

What the kernel keeps, what the verifier decides, and the verdict, endpoint and pinned table between them.

## Target design

### What the kernel enforces itself

1. **The ceiling as a monotone bound.** `class_mask(child) = verdict.class_set ∩ class_mask(creator) ∩ CEILING`, and no capability of a class outside the mask of a process is ever transferred into it ([07-target-object-model.md](../07-target-object-model.md)). `CEILING` is a required constant of the kernel image: there is no unrestricted fallback in any build that sets `nonos-production` or `nonos-release`, and a missing, short or zero ceiling file is a build error there.
2. **Verdict authenticity.** A verdict is a kernel object created only through the `VerdictAuthority` capability. The kernel grants that capability once, to the process started from the verifier pinned entry, whose measured `D_load` equals the digest built into the kernel image.
3. **The measurement.** At `process_start` the kernel measures the image span and refuses a mismatch with `verdict.d_load`, then records it ([09-target-spawn-and-boot-trust.md](../09-target-spawn-and-boot-trust.md)).
4. **Single use.** `process_create` consumes the verdict.

### What the verifier decides

Everything in the table above except the ceiling: certificate, manifest, signatures, endpoint declarations, tier and reserved names, attestation under vendor and enrolled roots, keyed tags of locally built capsules, the acceptance cache, the refusals of the boot profile (as data in the verdict request). The verifier is a userland capsule holding one endpoint and the `VerdictAuthority` capability; the verification code is that of today, moved into a `no_std` crate so the same source runs in the kernel during the migration and in the verifier afterwards.

### How the kernel trusts the verifier answer

It trusts it exactly as far as the ceiling and the measurement allow:

| A compromised verifier could | The kernel still guarantees |
|---|---|
| Approve an image whose proof does not verify | The image gets no class outside the ceiling, and the measurement table records its true `D_load` and `D_file` |
| Approve a larger class set than the manifest allows | Not above the ceiling, nor above the mask of the creator |
| Approve a different image than the one being started | Refused: `D_load` must match what is mapped |
| Approve the same verdict twice | Refused: verdicts are single-use |
| Be replaced by a development verifier in a release image | Refused: verdict authority goes only to the pinned digest |

The last row is what removes the class of NKA-2026-026 from the kernel: no admission policy is compiled into ring 0, and a release kernel pins a release verifier.

### The measured-boot verdict

Moves to the attest service, which reads the handed-over TCG log and asks tpm for PCR 4 and the floor. The fix is the nsh rule the audit names (every application event before the last must be an enrolled boot application or boot manager), applied in `nonos-boot-measure` ([nonos-boot-measure/src/lib.rs](../../../nonos-boot-measure/src/lib.rs#L34 "gate")), which the attest service links. Init refuses to start the boot set and powers off on `Refused` or `NoEvidence`.

## Interface specification

### The verdict

```rust
/// Fields of a Verdict object; written by verdict_create, read by process_create
/// and by cap_identify (so attest can read them).
#[repr(C)]
pub struct VerdictFields {
    pub version: u32,            // 1
    pub authority: u32,          // 1 vendor, 2 enrolled, 3 local, 4 pinned
    pub d_file: [u8; 32],        // BLAKE3 of the image file
    pub d_load: [u8; 32],        // load digest, 09-target-spawn-and-boot-trust.md
    pub span_pages: u32,         // the measured image span
    pub entry_offset: u64,
    pub class_set: u64,          // approved classes: required ∪ requested optional, within the manifest
    pub proved_classes: u64,     // the subset the attestation statement covers (today: required)
    pub namespace_hash: [u8; 32],// BLAKE3 of the manifest namespace, as the current record_namespace
}
```

`namespace_hash` follows the current [`src/security/attest_registry/namespace.rs:39`](../../../src/security/attest_registry/namespace.rs#L39 "record_namespace").

System calls (target numbering, [08-target-syscall-surface.md](../08-target-syscall-surface.md)):

- `verdict_create(auth: H, fields: *const VerdictFields) -> H`: needs `VerdictAuthority`; returns a Verdict handle the verifier transfers in its reply.
- `process_create(as: H, quota: H, request: *const CreateRequest) -> H`, with

```rust
#[repr(C)]
pub struct CreateRequest {
    pub verdict: CapHandle,      // a Verdict, or 0 with pinned_index set
    pub pinned_index: u32,       // index into the pinned table of the kernel image, or u32::MAX
    pub requested_classes: u64,  // further narrowing by the creator
}
```

### The verifier endpoint

```rust
enum VerifyRequest {
    /// The image is a sealed MemoryObject transferred with the message.
    Capsule { image: CapHandle, cert: Bytes, manifest: Bytes, trailer: Bytes,
              requested_optional: u64, target_triple: Bytes, boot_profile: u8 },
    /// A Linux guest program: no manifest; a policy and a trailer.
    GuestProgram { image: CapHandle, trailer: Bytes, cert: Option<Bytes>, manifest: Option<Bytes>,
                   policy: Bytes },
    LocalSign { image: CapHandle },        // the current MkLocalSign
    EnrolRoot { root: [u8; 32], kind: u8 },// the current MkDevRootRequest, MkDevRootConfirm and MkDevRootLocal, behind consent
}
enum VerifyReply {
    Verdict { verdict: CapHandle },
    Refused { reason: AdmitError },        // the current SpawnError and AttestError codes
}
```

The current calls and codes named there: [MkLocalSign](../../../src/syscall/abi/registry/mk3.rs#L54 "MkLocalSign"), [sys_dev_root_request](../../../src/syscall/microkernel/enrol_dev_root.rs#L36 "sys_dev_root_request"), [sys_dev_root_confirm](../../../src/syscall/microkernel/enrol_dev_root.rs#L58 "sys_dev_root_confirm"), [MkDevRootLocal](../../../src/syscall/microkernel/enrol_local_root.rs#L17 "MkDevRootLocal"), [`src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs:25`](../../../src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs#L25 "SpawnError") and [`src/security/capsule_attest/error.rs:21`](../../../src/security/capsule_attest/error.rs#L21 "AttestError").

### The pinned table and the ceiling in the kernel image

```rust
/// In a read-only section of the kernel image, produced by the build.
#[repr(C)]
pub struct Pinned { pub d_load: [u8; 32], pub class_set: u64, pub role: u32 } // role 1 verifier, 2 devmgr, 3 names
pub static PINNED: [Pinned; N];
pub static CEILING: u64;   // generated from the catalogue; no fallback in production or release builds
```
