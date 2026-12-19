# 4. Capabilities and consent

A capability is one bit in a 64-bit word that the kernel keeps for each
process. Each kernel system call names the bits it needs, and `dispatch`
checks them before the handler runs ([section 1.3](01-architecture-and-layers.md#13-the-one-entry)).
After spawn, the kernel widens a word in one way only: `MkCapGrant` from a
holder of `Admin`, inside the envelope of the target. A code typed by the
person at the machine widens other things: the bits the next start of a
program built here gets, the roots the machine runs, one send, or a
workbench. Removing bits needs neither.

## 4.1 The word

The bits are defined once, in [`src/capabilities/types/defs.rs:20`](../src/capabilities/types/defs.rs#L20 "CoreExec"),
and `scripts/gen_caps_abi.py` writes them to `abi/caps.toml`, which
`check_caps_abi.py` checks. `check_cap_parity.py` fails the checks if either
userland copy differs from the kernel. 52 bits are defined. The kernel checks 49 of
them; `IO`, `Hardware` and `Entropy` are defined but no call checks them
([`tools/nonos_cap_audit_checks.py:34`](../tools/nonos_cap_audit_checks.py#L34 "UNENFORCED")).

A new process inherits from its parent only `CoreExec`, `IPC` and `Memory`
([`src/process/core/table/ambient.rs:28`](../src/process/core/table/ambient.rs#L28 "AMBIENT_CAPS")),
and a compile-time assertion keeps hardware, `Admin`, `Debug` and the other
sensitive bits out of that set
([`src/process/core/table/ambient.rs:65`](../src/process/core/table/ambient.rs#L65 "assert")).
A spawned capsule then gets the word from its manifest, as
[section 0.2](00-what-nonos-is.md#02-the-guarantees) states. A boot profile
that runs no network removes `Network` from every other program
([`profile_gate.rs:52`](../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L52 "caps")).

## 4.2 Grant, revoke, check

| Call | Allowed when | Otherwise |
|---|---|---|
| `MkCapGrant(pid, mask)` | the caller holds `Admin` and every bit of `mask` ([`grant_rule.rs:25`](../src/syscall/microkernel/capability/grant_rule.rs#L25 "may_grant")), and `mask` lies inside the envelope of the target ([`grant_rule.rs:33`](../src/syscall/microkernel/capability/grant_rule.rs#L33 "within_envelope")) | EPERM |
| `MkCapRevoke(pid, mask)` | the caller is in the process of the target; or it holds `Admin` and is init or the parent; init alone for the compositor, input router, net stack and policy ([`grant_rule.rs:60`](../src/syscall/microkernel/capability/grant_rule.rs#L60 "revoke_decision")) | EPERM |
| `MkCapCheck(pid, mask)` | the caller asks about its own group, a process it took a message from, or holds `AttestRead` or `ProcessControl` ([`handlers.rs:98`](../src/syscall/microkernel/capability/handlers.rs#L98 "sys_cap_check")) | EPERM |

The envelope is the required and optional bits of the manifest under the
image ceiling, recorded at spawn, so no grant lifts a process above what its
manifest admitted. A revoke raises the revocation epoch of the target and
issues a new token without the bits
([`src/process/caps/calls.rs:52`](../src/process/caps/calls.rs#L52 "revoke")),
so a copy of the old token fails the epoch check
([`check_epoch.rs:25`](../src/syscall/contract/resolver/check_epoch.rs#L25 "check_revocation_epoch")).

## 4.3 Consent

Some steps need a person, not a capability. For these the kernel draws a
six-digit code and writes it where no capsule can read it: the serial
console, never the log tail `MkLogTail` returns, or the consent strip it
draws on the framebuffer. For a workbench the kernel takes the keys from the
keyboard drivers itself. On the other paths the person types the code into
the program that asked, which passes it on. A capsule can ask, but it cannot
learn the code.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    c["capsule<br/>asks for one named step"]:::ring3
    k["kernel<br/>draws a six-digit code"]:::ring0
    s["serial console or consent strip<br/>the code, not in the log tail"]:::trusted
    p["person at the machine"]:::trusted
    kb["keyboard driver (workbench)<br/>or the asking program (console codes)"]:::ring3
    a["approval<br/>spent once, on that step"]:::ring0
    x["wrong code: EPERM or EACCES<br/>the next ask waits"]:::refused
    c -->|"ask"| k
    k -->|"code"| s
    s --> p
    p -->|"types it"| kb
    kb -->|"answer"| k
    k -->|"right code"| a
    k -->|"wrong code"| x
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

| Step | Calls | Code on | Wrong code | Then |
|---|---|---|---|---|
| send one receipt off the machine | `MkSendConsentAsk`, `MkSendConsentRedeem`, `MkSendConsentTake` ([`console.rs:49`](../src/security/send_consent/console.rs#L49 "ask")) | console | EPERM | wait from 1 s doubling to 1 h; 64 asks a boot that end without a confirmation ([`consent_throttle.rs:41`](../src/security/consent_throttle.rs#L41 "FIRST_WAIT_MS")) |
| give a program built here one capability for its next starts | `MkDevGrant` ([`dev_grants/consent.rs:52`](../src/security/dev_grants/consent.rs#L52 "request")) | console | EACCES | the same, on its own count |
| enrol a signing root, or the build root of this machine | `MkDevRootRequest` or `MkDevRootLocal`, then `MkDevRootConfirm` ([`dev_roots/consent.rs:51`](../src/security/dev_roots/consent.rs#L51 "arm_challenge")) | console | EPERM | closed for the boot after 3 ([`misses.rs:25`](../src/security/dev_roots/misses.rs#L25 "MAX_MISSES")) |
| widen a workbench, sign a release, take a release root from another machine, give a forge credential | `MkWorkbenchConsent` ([`workbench/consent.rs:34`](../src/security/workbench/consent.rs#L34 "Consent")) | consent strip | EACCES | wait from 1 s doubling to 5 min, also after an ask left unanswered or withdrawn; no cap a boot ([`answer.rs:177`](../src/security/workbench/rule/answer.rs#L177 "wait_ms")) |

A send approval is taken once, by a capsule that holds `Network`, for the
digest it names. A workbench approval lapses ten seconds after the person
gives it.

## 4.4 Limits

- `IO`, `Hardware` and `Entropy` gate nothing yet.
- A revoke does not shrink the envelope, so an `Admin` holder that holds the
  bit can grant it back, and a grant, unlike a revoke, needs neither init nor
  the parent.
- `MkLocalConsent` enrols the build root of this machine on `EnrolDevRoot`
  alone, with no code; the setup capsule that holds that bit asks the person,
  so this path trusts it. Its token restores the enrolment on later boots; on
  a machine with no key to keep one, the enrolment lasts this boot
  ([`local_consent.rs:32`](../src/syscall/microkernel/local_consent.rs#L32 "sys_local_consent")).
- Console codes go to the serial port alone. Where that line leaves the
  machine, to a VM host, a management controller or a cable, whoever reads it
  can approve; on a machine with no serial port nobody sees the code. They
  also trust the input router, the compositor and the program the person
  types them into. On the `aarch64` and `riscv64` ports, keeping the console
  UART from capsule MMIO is not yet checked.
- Workbench consent trusts the kernel, the framebuffer it writes last and the
  keyboard drivers. Once a GPU driver takes the scanout, the kernel paints the
  strip into rows of its own and hands them to the process holding that claim
  alone
  ([`band.rs:42`](../src/syscall/microkernel/workbench_consent/band.rs#L42 "holds_scanout")),
  which then learns the code as the keyboard drivers learn each digit; an ask
  stands only once that driver has asked for the rows
  ([`driver_band.rs:56`](../src/security/workbench/ask/driver_band.rs#L56 "carries")).
  virtio-gpu and Bochs BGA ask for it; while the Intel or AMD driver holds
  the screen an ask is refused. It is unavailable from Bluetooth and
  Hyper-V synthetic keyboards.
- Each send or dev-grant ask is one guess at a six-digit code, at most 64
  unconfirmed a boot. A dev grant applies to every later start of that program this boot.
- Every bit and the call that checks it: [capabilities](kernel/capabilities.md).

## 4.5 Check it yourself

```
python3 tools/nonos-cap-audit         # 52 declared, 49 consulted, 3 known unenforced
python3 scripts/check_cap_parity.py   # kernel and 2 mirrors agree
```
