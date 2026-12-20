# NØNOS security bug bounty: scope

Sections 2 and 3 of the [bug bounty](bug-bounty.md) draft: what is in scope
and what is out of scope.

## 2. In scope

The same components as the audit scope (`security-scope.md`, section 4):

- **UEFI bootloader and its kernel gate:** `nonos-bootloader/`.
- **Attestation path and trailer parsers:** `nonos-attest-path/`.
- **Boot measurement** (TCG log, Authenticode, boot-root record): `nonos-boot-measure/`,
 `src/security/boot/loader_check/`.
- **Use of the STARK verifier at each gate:** the `nox_verify` call sites in
 `src/security/capsule_attest/`, `src/security/kernel_attest.rs`,
 `nonos-bootloader/src/kernel_verify/self_attest.rs` and `nonos-boot-measure/src/gate/`.
- **Enrollment and signing tools:** `nonos-stark-enroll/`, `nonos-sign/`,
 `tools/nonos-policy-approve`.
- **Capsule spawn gate and identity:** `src/security/capsule_attest/`,
 `src/kernel_core/process_spawn/`, `src/security/nonos_id_cert/`,
 `src/security/capsule_manifest/`, `src/security/nonos_trust_anchor/`,
 `src/security/attest_registry/`.
- **LocalSign:** `src/security/local_build/`, `src/security/dev_roots/`.
- **TPM and anti-rollback:** `src/security/tpm/`, `nonos-bootloader/src/security/tpm_nv/`,
 `nonos-bootloader/src/security/anti_rollback/`, `nonos-bootloader/src/boot/crypto/rollback/`.
- **Capabilities:** `src/capabilities/`, `src/syscall/caps/`, `src/syscall/contract/`,
 `abi/caps.toml`.
- **Syscall boundary:** `src/syscall/`, `src/usercopy/`, `abi/syscalls.toml`.
- **IPC and hardware broker:** `src/ipc/`, `src/syscall/microkernel/ipc/`,
 `src/hardware/broker/`.
- **Linux personality:** `userland/capsule_linux/`.

**Proposed, at the maintainers' choice:** the STARK verifier itself (`NON-OS/STARKs`, the `nox_verify` crate
at the pinned rev `1b4b5a321f49af3dfe3b1b9f109e6c7032e0196b`), if the STARK project agrees. A
soundness break there would be critical ([section 4](bug-bounty-severity.md#4-severity)).

Test against the latest `main`, on QEMU or your own hardware. Build with scratch keys
(`bash nonos-ci/scratch-trust-bootstrap.sh`). Never test against keys you do not own.

## 3. Out of scope

- **The project stated assumptions** (`verification/ASSUMPTIONS.md`). Examples:
 - `stated:physical`: bus, JTAG or cold-boot access;
 - `stated:firmware`: firmware that is dishonest before ExitBootServices;
 - `stated:dma-no-iommu`: DMA reach by a driver capsule on a machine without an IOMMU;
 - `stated:hash-collision`: a break of BLAKE3, SHA-2, SHA-3 or Poseidon, unless the break is new
 and practical. That is research, and the maintainers decide case by case.
- **Physical attacks below the TPM boundary**, fault injection, analog side channels, and timing
 channels in code not marked constant-time.
- **Stolen keys.** Attacks that need a compromised trust anchor, release key, publisher key or
 Secure Boot key.
- **Known gaps.** These are open work, listed in and :
 - the bootloader is not signed for Secure Boot;
 - the production `boot_root.approval` is unsigned;
 - CI cannot fetch the STARK dependency.

 A report that turns a known gap into a concrete attack the gap does not obviously imply is in
 scope.
- **The loader `dev-mode`.** It accepts an unsigned kernel on purpose; the STARK of the kernel is
 still required. Showing that a production build can reach it is in scope and critical. The
 kernel has no such mode: the STARK of every capsule is checked in every build.
- **Denial of service** through a capability the operator explicitly granted.
- Applications outside the trust path: browser rendering, wallet UI, desktop, media players,
 market front end, the local model. A capability or isolation break reached through one of them
 is in scope.
- Documentation errors, unless the error would lead a user or integrator to an insecure setup.
- `NON-OS/microkernel` (the public repository), the website, and third-party services.
- Findings from automated scanners without a working proof of concept.
- Social engineering, and attacks on project members, infrastructure or accounts.
