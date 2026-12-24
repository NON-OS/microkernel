# System calls

How a system call travels from a [capsule](../overview/glossary-boot-root-record.md#capsule) into the NONOS kernel and back: the numbers, the registers, how many calls there are, the entry code, and the dispatch with its [capability](../overview/glossary-boot-root-record.md#capability) check.

## Numbers are tags

A system call number is four ASCII letters packed into a `u64` by `tag4`, first letter in the lowest byte (`src/syscall/abi/tag.rs:20-25`). These are the [syscall tags](../overview/glossary-stark-proof.md#syscall-tag). `MkIpcSend` is `MISD`, which is `0x4453494D` ([`abi/syscalls.toml:163`](../../abi/syscalls.toml#L163 "MPVW")), and a memory dump of the number reads `MISD`.

`SyscallNumber::from_u64` calls `lookup_id`, which searches the registry ([`src/syscall/abi/mod.rs:35-41`](../../src/syscall/abi/mod.rs#L35-L41 "lookup_id")). A number that is not there gets `ENOSYS`, -38, unless the caller is a Linux guest, described below.

## Calling convention

The `[wire]` table of [abi/syscalls.toml](../../abi/syscalls.toml) states it: the `syscall` instruction, the number in `rax`, up to six arguments in `rdi`, `rsi`, `rdx`, `r10`, `r8` and `r9`, and the result in `rax`, under the key `reg_abi` ([`abi/syscalls.toml:11-17`](../../abi/syscalls.toml#L11-L17 "reg_abi")). A result from -4095 to -1 is a negative errno, as `errno_range` says ([`abi/syscalls.toml:17-19`](../../abi/syscalls.toml#L17-L19 "errno_range")); anything else is success.

The CPU itself overwrites `rcx` and `r11`. The entry code saves the `rdi` of the caller, `rsi` and `rdx` and writes them back on return, so a caller may keep values there across a call (`src/arch/x86_64/asm/syscall.S:36-41`). It also saves `rbx` and `r12` to `r15` and returns them unchanged (`src/arch/x86_64/asm/syscall.S:42-54`).

## How many there are

The kernel registers and dispatches 236 system calls, and publishes all 236. The count is the same three ways on 2026-12-24:

- `abi/syscalls.toml` has 236 `[desc.TAG]` blocks, one per call.
- The kernel enum `SyscallNumber` has 236 variants (`src/syscall/numbers/defs.rs` and the lists it includes, `defs_more.rs` and `defs_last.rs`).
- `REGISTRY` in the kernel joins four tables: 220 microkernel, 12 crypto, 3 admin and 1 graphics entry, 236 in all (`src/syscall/abi/registry/mod.rs`).

`scripts/check_syscall_abi.py` checks that every published call reaches a handler, and that no call is dispatched without being published:

```
$ python3 scripts/check_syscall_abi.py
syscall-abi: 236 published syscalls reach a handler
```

| Family | Calls | Tags | Routed to |
|---|---:|---|---|
| Microkernel | 207 | four letters starting with `M` | `microkernel_ops`, `surface_ops`, `input_ops` |
| Capability objects | 13 | four letters starting with `K` | `microkernel_ops` |
| Crypto | 12 | `CRND` to `CMKY` | the crypto router |
| Admin | 3 | `ARBT`, `ASDN`, `APPS` | the admin router |
| Graphics | 1 | `GDIM` | `graphics_backend` |

The full list, with the arguments of each call and the capability it needs, is on [Syscall ABI](../abi/syscalls.md).

## The entry path on x86_64

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    C[capsule] -->|syscall| A[syscall_entry_asm]
    A --> H[syscall_handler]
    H -->|unknown number| R[redirect]
    H --> D[dispatch]
    D --> V{"Capability::resolve"}
    V -->|refused| P[EPERM]
    V -->|admitted| S[dispatch_syscall]
    S --> M[dispatch_microkernel_syscall]
    S --> X[crypto, admin, graphics, surface and input routers]
```

1. At boot each CPU runs `program_this_cpu`, which writes `STAR`, points `LSTAR` at `syscall_entry_asm`, sets the flag mask, enables `EFER.SCE`, and reads `STAR` back to confirm the selectors ([`src/arch/x86_64/syscall/manager/program.rs:26-48`](../../src/arch/x86_64/syscall/manager/program.rs#L26-L48 "syscall_entry_asm")). `init_ap` refuses to program an [application processor](../overview/glossary-amnesic-boot.md#application-processor) before the boot CPU has passed those checks ([`src/arch/x86_64/syscall/manager/init.rs:44-49`](../../src/arch/x86_64/syscall/manager/init.rs#L44-L49 "init_ap")).
2. `setup_fmask` makes the CPU clear `IF`, `TF`, `DF` and `AC` on every entry, so the kernel starts with interrupts off ([`src/arch/x86_64/syscall/msr.rs:65-68`](../../src/arch/x86_64/syscall/msr.rs#L65-L68 "setup_fmask")).
3. `syscall_entry_asm` swaps to the kernel `GS` base, clears the direction flag, moves to the kernel stack the per CPU block records for the running process and saves the registers of the caller; it refuses to assemble if the count differs from `SYSCALL_FRAME_WORDS` ([`src/arch/x86_64/asm/syscall.S:67-107`](../../src/arch/x86_64/asm/syscall.S#L67-L107 "SYSCALL_FRAME_WORDS")). That count is 17 words, set in `SYSCALL_FRAME_WORDS` ([`src/arch/x86_64/asm/syscall_frame.inc:4`](../../src/arch/x86_64/asm/syscall_frame.inc#L4 "SYSCALL_FRAME_WORDS")).
4. `syscall_handler` first runs `kernel_entry`, which fills the return stack buffer and sets IBRS where the CPU has it (`kernel_entry_mitigations`, [`src/security/hardening/spectre_mitigations/hooks.rs:25-28`](../../src/security/hardening/spectre_mitigations/hooks.rs#L25-L28 "kernel_entry_mitigations")), then decodes the number with `SyscallNumber::from_u64`, counts the call and hands it to the contract dispatch ([`src/arch/x86_64/syscall/manager/entry.rs:47-73`](../../src/arch/x86_64/syscall/manager/entry.rs#L47-L73 "from_u64")). When the call returns, `syscall_handler` runs `kernel_exit`, which clears the CPU store and fill buffers with VERW where the CPU reports MD_CLEAR (`kernel_exit_mitigations`, [`src/security/hardening/spectre_mitigations/hooks.rs:31-33`](../../src/security/hardening/spectre_mitigations/hooks.rs#L31-L33 "kernel_exit_mitigations"); `entry.rs:41`), before the stub restores the registers of the caller and returns by `sysret`.
5. An unknown number goes to `redirect` ([`src/arch/x86_64/syscall/manager/entry.rs:57-71`](../../src/arch/x86_64/syscall/manager/entry.rs#L57-L71 "redirect")). For a process hosted under the [Linux personality](../overview/glossary-linux-personality.md#linux-personality), `redirect` parks the call and wakes the supervising capsule, which answers it; for any other process it returns nothing and the call gets `ENOSYS` ([`src/process/foreign/trap.rs:31-44`](../../src/process/foreign/trap.rs#L31-L44 "ENOSYS")).
6. On the way out the entry code restores every register it saved, from the frame, in reverse, with nothing called in between, and sets `IF` in the returned flags (`src/arch/x86_64/asm/syscall.S:98-133`; `userland/kernel_proofs/src/syscall_frame_tests.rs` holds the order). It returns with `sysretq` only when bits 63 to 47 of the return address are clear, and with `iretq` otherwise, because `sysretq` faults in ring 0 on a non-canonical address ([`src/arch/x86_64/asm/syscall.S:149-160`](../../src/arch/x86_64/asm/syscall.S#L149-L160 "sysretq")).

## Dispatch and the capability check

`dispatch` is the single way into the handlers: it runs `Capability::resolve` and returns `EPERM` when the token of the caller does not admit the call ([`src/syscall/contract/dispatch.rs:32-47`](../../src/syscall/contract/dispatch.rs#L32-L47 "EPERM")). The five checks inside `resolve` are on [Capabilities](capabilities.md).

`handle_syscall_dispatch` hands the call to `dispatch_syscall` ([`src/syscall/dispatch/router/entry.rs:23-33`](../../src/syscall/dispatch/router/entry.rs#L23-L33 "dispatch_syscall")), which picks the family: the 12 crypto calls, the admin calls, the 154 calls `microkernel_ops` matches, the graphics query, the 6 surface calls and the 3 input calls ([`src/syscall/dispatch/router/dispatch_fn.rs:24-61`](../../src/syscall/dispatch/router/dispatch_fn.rs#L24-L61 "microkernel_ops")). No record of the arguments of a call is kept. The 154 are listed in `matches`, in four parts ([`src/syscall/dispatch/router/microkernel_ops.rs:28-30`](../../src/syscall/dispatch/router/microkernel_ops.rs#L28-L30 "matches"), `src/syscall/dispatch/router/microkernel_ops/`).

A microkernel call goes to `dispatch_microkernel_syscall`, whose `route` offers it to the IPC, process, capability, device and IRQ handlers, then to MMIO, DMA, PIO, debug and data, and returns -1 when none takes it ([`src/syscall/microkernel/dispatch/route.rs:37-73`](../../src/syscall/microkernel/dispatch/route.rs#L37-L73 "route")). Each handler group matches on the `SYS_*` constants, which repeat the tags, for example `SYS_IPC_SEND` ([`src/syscall/microkernel/numbers/ipc_process.rs:21`](../../src/syscall/microkernel/numbers/ipc_process.rs#L21 "SYS_IPC_SEND")).

## Results

A handler returns a non-negative value on success and a negative errno on failure. The values are on [Errors](../abi/errors.md). A few calls return a positive status that is not an error; `MkIrqWait` returns 1 when it slept out its whole timeout ([Hardware broker](hardware-broker.md#interrupts)), and `MkCapCheck` answers 1 or 0 ([Capabilities](capabilities-granting-and-revoking.md#granting-and-revoking)).

Every entry in the registry is marked `Routed`. The status `Unavailable` exists in `AbiStatus` but no entry uses it ([`src/syscall/abi/status.rs:21-24`](../../src/syscall/abi/status.rs#L21-L24 "AbiStatus")).

## Adding a system call

A call is reachable only when all of these agree, which is why `scripts/check_syscall_abi.py` checks each one, starting from `from_u64` ([`scripts/check_syscall_abi.py:27-40`](../../scripts/check_syscall_abi.py#L27-L40 "from_u64")):

1. The tag in `[numbers]` and a `[desc.TAG]` block with its gate in [abi/syscalls.toml](../../abi/syscalls.toml).
2. The variant in a list of `src/syscall/numbers/defs.rs`, `defs_more.rs` or `defs_last.rs`.
3. A row in the family table under `src/syscall/abi/registry`.
4. The gate in the cap table under `src/syscall/contract/cap_table`. A call no table claims is refused for everyone.
5. The route in `src/syscall/dispatch/router`, and for a microkernel call its `SYS_*` constant in one of the parts under `src/syscall/microkernel/numbers/` and an arm under `src/syscall/microkernel/dispatch`.

Then run `scripts/check_syscall_abi.py` and `scripts/check_syscall_caps.py`; [Contributing: tests and proofs](../contributing/tests-and-proofs.md) lists the other checks.

## Other architectures

The aarch64 `svc` handler and the riscv64 `syscall` handler decode the number the same way and call the same `dispatch` ([`src/syscall/contract/mod.rs:30-36`](../../src/syscall/contract/mod.rs#L30-L36 "dispatch")). Each first refuses a guest native number with EPERM, as x86_64 does (`process::foreign::seal::native`). Both architectures need the `nonos-arch-preview` feature; without it `compile_error` stops the build ([`src/lib.rs:33-40`](../../src/lib.rs#L33-L40 "compile_error")). Even with it, only aarch64 boots to Core ready: riscv64 builds, and boots under QEMU only as far as its unported VM layer (`make nonos-mk-riscv-boot-check`). See [aarch64](../architectures/aarch64.md) and [riscv64](../architectures/riscv64.md).

## See also

- [Syscall ABI](../abi/syscalls.md): every call with its arguments and gate.
- [Capabilities](capabilities.md): the check in front of every handler.
- [IPC](ipc.md): the eight IPC calls.
- [Hardware broker](hardware-broker.md): the device calls.
- [Linux personality](../userland/linux-personality.md): what the system calls of a Linux program become.
- [x86_64](../architectures/x86_64.md): the release architecture.
