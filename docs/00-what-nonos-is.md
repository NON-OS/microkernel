# 0. What NØNOS is and what it guarantees

NØNOS is an operating system for x86_64 computers, built on a capability
microkernel in Rust. The kernel runs in ring 0 and holds, among other parts,
the page tables, the scheduler, IPC, the system call boundary with its
capability check, the spawn gate and the hardware broker. Drivers, services
and programs run in ring 3 as capsules. A capsule spawned from a signed
manifest holds a capability word, at most what that manifest declares; a
local build or a copy of a running program holds what its admission granted.
Every system call that needs a capability is checked against the word.

## 0.1 The parts

Counted at commit `06824676c`.

| Part | Where | Size |
|---|---|---|
| kernel | `src/` | 7,505 Rust files, 406,582 lines |
| loader | `nonos-bootloader/` | UEFI application; checks the kernel before the jump |
| capsules | `userland/`, one `Capsule.mk` each | 190 |
| ABI | `abi/` | 52 capability bits in `abi/caps.toml` |
| proofs | `verification/`, `formal/`, `*_proofs` crates | listed in [the proof suites](security/checking-the-claims.md) |

## 0.2 The guarantees

| Guarantee | Held by |
|---|---|
| A system call is refused with EPERM when the caller does not hold its capability; a native capsule that calls outside its signed manifest is ended with SIGSYS | [`src/syscall/contract/dispatch.rs:35`](../src/syscall/contract/dispatch.rs#L35 "dispatch"); [`src/syscall/contract/deny/verdict.rs:44`](../src/syscall/contract/deny/verdict.rs#L44 "verdict") |
| A capsule spawned from a manifest starts with at most its required capabilities plus the optional ones its grant names; the sign mask, the workbench rule and the boot profile can remove bits, and a request over the image ceiling refuses the spawn | [`src/security/capsule_manifest/verify/caps_bits.rs:45`](../src/security/capsule_manifest/verify/caps_bits.rs#L45 "install_caps"); [`src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs:58`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs#L58 "words"); [`src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs:71`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L71 "image_ceiling::gate") |
| A later grant stays inside the envelope the manifest declares | [`src/syscall/microkernel/capability/grant_rule.rs:48`](../src/syscall/microkernel/capability/grant_rule.rs#L48 "within_envelope") |
| The loader resets the machine rather than start a kernel whose measurement is not enrolled under the boot root; a release build checks its STARK proof, a development build (`dev-attest`) the path alone | [`nonos-bootloader/src/boot/attestation/kernel_gate.rs:62`](../nonos-bootloader/src/boot/attestation/kernel_gate.rs#L62 "fatal_reset"); [`nonos-bootloader/src/kernel_verify/trailer.rs:31`](../nonos-bootloader/src/kernel_verify/trailer.rs#L31 "dev-attest") |
| A capsule spawned from a manifest runs only when its trailer verifies for its own measurement, its required capabilities and the policy epoch; a copy of an admitted program runs under that admission, with no trailer of its own | [`src/security/capsule_attest/verify.rs:44`](../src/security/capsule_attest/verify.rs#L44 "verify_capsule_digest"); [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs:18`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L18 "no certificate, manifest or trailer") |
| A Linux program that opens an internet socket or calls `execve` without the grant gets EACCES and a logged line from the Linux personality, a ring 3 capsule | [`userland/capsule_linux/src/linux/net/socket.rs:38`](../userland/capsule_linux/src/linux/net/socket.rs#L38 "refuse"); [`userland/capsule_linux/src/linux/call/spawn/exec.rs:41`](../userland/capsule_linux/src/linux/call/spawn/exec.rs#L41 "refuse") |

## 0.3 The path from power on to a checked call

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    fw["UEFI firmware"]:::untrusted
    ld["nonos-bootloader<br/>reads kernel.bin and trailer<br/>attest_kernel"]:::trusted
    k["kernel, ring 0<br/>src/"]:::ring0
    sp["spawn gate<br/>verify_capsule_digest"]:::ring0
    c["capsule, ring 3<br/>its capability word"]:::ring3
    sc["system call<br/>contract::dispatch, Capability::resolve"]:::ring0
    fw -->|"starts the loader"| ld
    ld -->|"enrolled: jump; else fatal_reset"| k
    k -->|"ELF, trailer, required caps"| sp
    sp -->|"verified: install_caps"| c
    c -->|"syscall number and arguments"| sc
    sc -->|"not held: EPERM; undeclared: SIGSYS"| c
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef untrusted fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

Each step and its code: [STARK attestation](security/stark-attestation.md),
[capabilities](kernel/capabilities.md) and
[processes and capsule spawn](kernel/processes-and-spawn.md).

## 0.4 Limits

- Three capabilities gate nothing: `IO`, `Hardware` and `Entropy`
  ([`tools/nonos_cap_audit_checks.py:34`](../tools/nonos_cap_audit_checks.py#L34 "UNENFORCED")).
  A manifest that declares them gains no call by it.
- A development build (`dev-attest`) checks the kernel path alone, with no
  STARK proof
  ([`nonos-bootloader/src/kernel_verify/trailer.rs:31`](../nonos-bootloader/src/kernel_verify/trailer.rs#L31 "dev-attest")).
  `make dev-image` builds such an image.
- A v5 capsule trailer is a path to the root; no proof is checked for it
  ([`src/security/capsule_attest/path.rs:23`](../src/security/capsule_attest/path.rs#L23 "proof is checked")).
- What the design leaves out: [the threat model](overview/threat-model.md) and
  [protections and limits](security/protections-and-limits.md).
- Most 0.9.4 release rows are open: [the release table](release/0.9.4/README.md).

## 0.5 Check it yourself

```
python3 tools/nonos-cap-audit
python3 scripts/check_unenforced.py
python3 scripts/check_cap_parity.py
```

At commit `06824676c` they print, and exit 0:

```
capabilities: 52 declared, 49 consulted, 3 known unenforced
syscalls: 214 Mk numbers, all gated and named
unenforced: 15 sites, 68 closed since the baseline, 0 new
cap-parity: 52 capabilities, kernel and 2 mirrors agree
```

`make selftest` boots three times and tries what an attacker would at boot
([self-test](security/self-test.md)).
