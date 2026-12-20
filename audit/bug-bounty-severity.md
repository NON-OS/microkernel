# NØNOS security bug bounty: severity

Section 4 of the [bug bounty](bug-bounty.md) draft: how a finding is rated,
from critical to informational.

## 4. Severity

Severity follows what an attacker gains on a production build (`nonos-production`, non-dev
loader, Standard mode or stricter), not the CVSS formula.

### Critical

Code runs that the trust chain should have refused, or ring 0 is taken.

- A capsule is admitted without a valid attestation: wrong measurement, no trailer, a forged or
 altered trailer, or a proof the gate should reject.
- A capsule is admitted with more capabilities than it was enrolled with.
- The bootloader jumps to a kernel that is not enrolled under its root, in any mode, or whose
 Ed25519 or ML-DSA-65 signature does not verify, in any mode other than `Development`.
- A production build can reach `Development` mode.
- The kernel starts userspace although its check of the bootloader refused it or found no
 boot-root record or trailer to check.
- An image older than the TPM rollback floor boots on a machine with a working TPM.
- Ring 3 code gets ring 0 execution, or arbitrary kernel memory read or write, through a syscall,
 IPC, the hardware broker or `src/usercopy`.
- A local build is reported to a remote party as vendor-attested (authority confusion).
- A STARK soundness break in `nox_verify` at the deployed parameters (if that repository is in
 scope).

### High

A boundary between capsules, or between a capsule and a secret, fails.

- A capsule calls a syscall its capability word does not grant.
- One capsule reads or writes the memory of another capsule, or maps a device window without a broker
 claim.
- A Linux guest binary leaves the Linux personality capsule, or uses capabilities the capsule was
 not granted.
- TPM-bound secrets leave the TPM policy: the machine key, the device secret, or a PCR 9 binding
 that does not change with the kernel.
- A LocalSign tag is minted without consent, survives a reboot, or verifies on another machine.
- The loader check of the kernel reports "measured" for a loader that was not measured. (A "refused"
 that the boot ignores is a known gap.)

### Medium

A protection is weakened without a full bypass, or a gate can be crashed.

- A panic, hang or unbounded read in any gate parser (v3 or v4 trailer, TCG log, PE digest,
 boot-root record, manifest, certificate) that stops a boot or a spawn. The gates must refuse with
 a typed error.
- A capsule can stop the kernel or other capsules without a capability that allows it.
- A rollback floor that can be lowered or skipped, but only with a precondition outside the
 attacker list (for example, an existing TPM fault).
- A cross-capsule information leak that is not a secret (pids, timing of other capsules, store
 sizes that identify a machine).
- A fingerprinting leak from a guest or capsule that the project says it masks.

### Low

- A wrong refusal code, or a log line that says "measured" or "verified" when nothing was checked,
 with no bypass.
- A mismatch between published ABI files (`abi/*.toml`) and the kernel that could mislead a
 toolchain, with no exploit shown. Finding F1 is already known; the findings list is not in this repository.
- Hardening gaps with a plausible but unshown path to impact.

### Informational

No reward. Credit at the maintainers' choice: best-practice notes, style, code that is dead but unreachable.
