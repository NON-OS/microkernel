# The NONOS 0.9.4 kernel: the boot chain

This page follows the boot chain of 0.9.4 from the UEFI entry of the bootloader to the kernel.

## The boot chain

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
  A["efi_main<br/>nonos-bootloader/src/main.rs"] --> B["run_verified_boot<br/>entry/pipeline.rs"]
  B --> C["verify_kernel_crypto<br/>kernel_verify/verify.rs"]
  C --> D["verify_hybrid_signature<br/>Ed25519 and ML-DSA-65"]
  C --> E["attests_under<br/>kernel_verify/self_attest_check.rs"]
  E --> F["attest_kernel<br/>boot/attestation/kernel_gate.rs"]
  F -- refused --> R["fatal_reset"]
  F -- admitted --> G["jump_to_kernel<br/>handoff/jump/entry.rs"]
  G --> H["kernel_entry<br/>src/nonos_main.rs"]
  H --> I["init_handoff<br/>src/boot/handoff/api/init.rs"]
  I --> J["microkernel_main<br/>check_bootloader"]
  J --> K["run_init<br/>src/userspace/init/entry.rs"]
  K --> L["spawn_ramfs_capsule<br/>the first capsule"]
```

*Figure 1. From firmware to the first capsule. Sources: the files named in each box.*

1. The firmware calls `efi_main`, which hands over to the verified boot
   sequence: load, crypto check, attestation, ELF parse, rollback commit,
   handoff ([`nonos-bootloader/src/main.rs:27`](../../nonos-bootloader/src/main.rs#L27 "efi_main"), [`nonos-bootloader/src/entry/pipeline.rs:28`](../../nonos-bootloader/src/entry/pipeline.rs#L28 "run_verified_boot")).
2. `verify_kernel_crypto` checks the size and footer, hashes the kernel,
   checks the signature and then the attestation trailer
   ([`nonos-bootloader/src/kernel_verify/verify.rs:32`](../../nonos-bootloader/src/kernel_verify/verify.rs#L32 "verify_kernel_crypto")).
   A hybrid signature is valid only when both halves are
   ([`nonos-bootloader/src/kernel_verify/signature_hybrid.rs:41`](../../nonos-bootloader/src/kernel_verify/signature_hybrid.rs#L41 "signature_valid")).
3. `attests_under` refuses a zero root, parses the v4 trailer, folds the
   depth-8 path and checks the STARK proof of the same slot
   ([`nonos-bootloader/src/kernel_verify/self_attest_check.rs:20`](../../nonos-bootloader/src/kernel_verify/self_attest_check.rs#L20 "attests_under"), [`nonos-bootloader/src/kernel_verify/self_attest.rs:20`](../../nonos-bootloader/src/kernel_verify/self_attest.rs#L20 "DEPTH")).
4. `attest_kernel` resets the machine when the trailer is missing or
   refused, in every build mode
   ([`nonos-bootloader/src/boot/attestation/kernel_gate.rs:34`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L34 "attest_kernel"), [`nonos-bootloader/src/boot/attestation/kernel_gate.rs:62`](../../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L62 "fatal_reset")).
5. `jump_to_kernel` enters `kernel_entry`, which checks the handoff block:
   pointer, magic, version, size and security fields
   ([`nonos-bootloader/src/handoff/jump/entry.rs:30`](../../nonos-bootloader/src/handoff/jump/entry.rs#L30 "jump_to_kernel"), [`src/nonos_main.rs:56`](../../src/nonos_main.rs#L56 "kernel_entry"), [`src/boot/handoff/api/init.rs:51`](../../src/boot/handoff/api/init.rs#L51 "init_handoff")).
6. `microkernel_main` checks the loader that started it and refuses an
   unchecked one before init runs
   ([`src/kernel_core/init/entry/microkernel_main.rs:32`](../../src/kernel_core/init/entry/microkernel_main.rs#L32 "refuse_unchecked_loader"), [`src/security/boot/loader_check/run.rs:28`](../../src/security/boot/loader_check/run.rs#L28 "check_bootloader")).
7. `run_init` starts the system capsules in order, ramfs first
   ([`src/userspace/init/entry.rs:21`](../../src/userspace/init/entry.rs#L21 "run_init"), [`src/fs/ramfs_capsule/spawn.rs:42`](../../src/fs/ramfs_capsule/spawn.rs#L42 "spawn_ramfs_capsule")).

The kernel does not check its own trailer again: `src/security/kernel_attest.rs`
says that nothing in the kernel calls it
([`src/security/kernel_attest.rs:23`](../../src/security/kernel_attest.rs#L23)).

The verified-boot ledger is the loader screen for these checks: five lines,
one per check, in the order the loader runs them, that only show what the
loader found and decide nothing
([`nonos-bootloader/src/display/boot/ledger/model.rs:51`](../../nonos-bootloader/src/display/boot/ledger/model.rs#L51 "LINES")). On this
commit the loader does not fill it (`tools/nonos-media/README.md`, open
items).
