# 4. Capabilities and consent: consent and limits

This page covers sections 4.3 and 4.4: the six-digit codes the kernel draws
for steps that need a person, and the limits of the capability model.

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
| send one receipt off the machine | `MkSendConsentAsk`, `MkSendConsentRedeem`, `MkSendConsentTake` ([`src/security/send_consent/console.rs:50`](../src/security/send_consent/console.rs#L50 "ask")) | console | EPERM | wait from 1 s doubling to 1 h; 64 asks a boot that end without a confirmation ([`consent_throttle.rs:41`](../src/security/consent_throttle.rs#L41 "FIRST_WAIT_MS")) |
| give a program built here one capability for its next starts | `MkDevGrant` ([`dev_grants/consent.rs:52`](../src/security/dev_grants/consent.rs#L52 "request")) | console, answered in the Terminal alone ([`answer_rule.rs:31`](../src/security/dev_grants/answer_rule.rs#L31 "from_terminal")) | EACCES | the same, on its own count |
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
