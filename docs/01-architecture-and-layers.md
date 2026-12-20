# 1. Architecture and layers

NØNOS has two layers. The kernel in ring 0 holds, among other parts, address
spaces, the scheduler, IPC, capabilities, the system call boundary, spawn and
the hardware broker. Drivers, services and programs are capsules in ring 3
and reach the kernel through one checked entry; section 1.5 lists what else
stays in ring 0. Counts on this page are at commit `06824676c`.

## 1.1 Ring 0

| Part | Where |
|---|---|
| address spaces, page tables, frames | `src/memory/` |
| scheduler, other CPUs | `src/process/scheduler/`, `src/smp/` |
| IPC inboxes | `src/ipc/` |
| capabilities and tokens | `src/capabilities/` |
| system call boundary | `src/syscall/`, `src/arch/x86_64/syscall/` |
| process creation and capsule spawn | `src/kernel_core/process_spawn/` |
| init, which starts the capsules | `src/userspace/init/` |
| hardware broker | `src/hardware/broker/` |
| TPM driver, encrypted data volume | `src/security/tpm/`, `src/fs/` |

The kernel starts every CPU the firmware enables, up to 256
([`src/smp/constants.rs:20`](../src/smp/constants.rs#L20 "MAX_CPUS")), on
every image built from the shipped `nonos.toml`, which sets `smp = true`
([`nonos.toml:23`](../nonos.toml#L23 "smp")).

## 1.2 Ring 3

191 capsules (2026-12-20), each a directory with a `Capsule.mk`: 67 driver capsules
(`userland/capsule_driver_*`), 12 network capsules (`userland/capsule_net_*`),
the file system (`capsule_vfs`), the window manager and desktop shell
(`capsule_wm`, `capsule_desktop_shell`), the keyring, the installer, the
browser, the terminal, and the Linux personality (`capsule_linux`), which
runs Linux programs in boxes. 260 proof crates (`userland/*_proofs`, 2026-12-19) test the
shipped source of the kernel, the loader and these capsules.

## 1.3 The one entry

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    c["capsule, ring 3<br/>number and six arguments"]:::ring3
    h["syscall_handler, entry.rs<br/>kernel_entry first, kernel_exit last"]:::ring0
    u["foreign::redirect<br/>to the supervisor"]:::ring0
    d["dispatch<br/>contract/dispatch.rs"]:::ring0
    v["verdict<br/>against the declared envelope"]:::ring0
    r["handler"]:::ring0
    e1["ENOSYS"]:::refused
    e2["EPERM"]:::refused
    e3["SIGSYS, process ends"]:::refused
    ok["result to the caller"]:::ring3
    c --> h
    h -->|"unknown number"| u
    u -->|"no supervisor"| e1
    u -->|"supervisor answers"| ok
    h -->|"guest names a native number"| e2
    h -->|"known number"| d
    d -->|"Capability::resolve fails"| v
    v -->|"inside the envelope"| e2
    v -->|"outside it"| e3
    d -->|"resolved"| r
    r --> ok
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

- `syscall_handler` runs `kernel_entry` before anything else and
  `kernel_exit`, which clears CPU buffers with VERW where the CPU reports
  MD_CLEAR, last
  ([`src/arch/x86_64/syscall/manager/entry.rs:24`](../src/arch/x86_64/syscall/manager/entry.rs#L24 "syscall_handler")).
- A number the kernel does not know goes to the supervisor of the caller,
  as for a Linux program, or returns ENOSYS; a guest naming a native number
  gets EPERM (`handle`, same file).
- `dispatch` is the only caller of `Capability::resolve`
  ([`src/syscall/contract/dispatch.rs:35`](../src/syscall/contract/dispatch.rs#L35 "dispatch")).
  A call that fails it returns EPERM. When the call is also outside what the
  process declared, it ends with SIGSYS. A process with no declared word (a
  Linux guest), the Linux personality and `MkDebug` only ever get EPERM;
  a local build or a copy is ended like a signed capsule
  ([`src/syscall/contract/deny/verdict.rs:44`](../src/syscall/contract/deny/verdict.rs#L44 "verdict")).

## 1.4 Between capsules

Capsules talk through kernel inboxes. All inboxes together hold at most
96 MiB, one inbox at most 16 MiB, one sender at most half of one inbox
([`src/ipc/nonos_inbox/budget/limits.rs:20`](../src/ipc/nonos_inbox/budget/limits.rs#L20 "TOTAL_BYTES_MAX")).
Who may send to whom: [IPC](kernel/ipc.md).

## 1.5 Limits

- The TPM driver, the data volume and PCI enumeration for the boot itself run
  in ring 0, not in a capsule.
- The kernel computes Keccak-256 and the TPM-bound machine key itself
  (`src/syscall/dispatch/crypto/`); the AEAD, HMAC, HKDF, ECDH and hash
  calls it checks and passes to the crypto capsule in ring 3.
- `x86_64` is the release target; `aarch64` and `riscv64` are ports
  ([architectures](architectures/README.md)).

## 1.6 Check it yourself

```
git ls-files '*/Capsule.mk' | wc -l                    # 190
git ls-files 'userland/capsule_driver_*/Capsule.mk' | wc -l   # 67
git ls-files 'src/*.rs' | wc -l                        # 7505
python3 tools/nonos-cap-audit                          # 214 Mk numbers, all gated
```
