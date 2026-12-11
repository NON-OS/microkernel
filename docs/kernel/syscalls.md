# System calls

How a system call travels from a [capsule](../overview/glossary-boot-root-record.md#capsule) into the NONOS kernel and back: the numbers, the registers, how many calls there are, the entry code, and the dispatch with its [capability](../overview/glossary-boot-root-record.md#capability) check.

## Numbers are tags

A system call number is four ASCII letters packed into a `u64` by `tag4`, first letter in the lowest byte (`src/syscall/abi/tag.rs:20-25`). These are the [syscall tags](../overview/glossary-stark-proof.md#syscall-tag). `MkIpcSend` is `MISD`, which is `0x4453494D` (`abi/syscalls.toml:150`), and a memory dump of the number reads `MISD`.

`SyscallNumber::from_u64` calls `lookup_id`, which searches the registry (`src/syscall/abi/mod.rs:34-43`). A number that is not there gets `ENOSYS`, -38, unless the caller is a Linux guest, described below.

## Calling convention

The `[wire]` table of [abi/syscalls.toml](../../abi/syscalls.toml) states it: the `syscall` instruction, the number in `rax`, up to six arguments in `rdi`, `rsi`, `rdx`, `r10`, `r8` and `r9`, and the result in `rax`, under the key `reg_abi` (`abi/syscalls.toml:9-15`). A result from -4095 to -1 is a negative errno, as `errno_range` says (`abi/syscalls.toml:17-19`); anything else is success.

The CPU itself overwrites `rcx` and `r11`. The entry code saves the caller `rdi`, `rsi` and `rdx` and writes them back on return, so a caller may keep values there across a call (`src/arch/x86_64/asm/syscall.S:36-41`). It also saves `rbx` and `r12` to `r15` and returns them unchanged (`src/arch/x86_64/asm/syscall.S:42-54`).

## How many there are

The kernel registers and dispatches 196 system calls, and publishes all 196. The count is the same three ways at this commit:

- `abi/syscalls.toml` has 196 `[desc.TAG]` blocks, one per call.
- The kernel enum `SyscallNumber` has 196 variants (`src/syscall/numbers/defs.rs`).
- The kernel `REGISTRY` joins four tables: 180 microkernel, 12 crypto, 3 admin and 1 graphics entry, 196 in all (`src/syscall/abi/registry/mod.rs`).

`scripts/check_syscall_abi.py` checks that every published call reaches a handler, and that no call is dispatched without being published:

```
$ python3 scripts/check_syscall_abi.py
syscall-abi: 196 published syscalls reach a handler
```

| Family | Calls | Tags | Routed to |
|---|---:|---|---|
| Microkernel | 180 | four letters starting with `M` | `microkernel_ops`, `surface_ops`, `input_ops` |
| Crypto | 12 | `CRND` to `CMKY` | the crypto router |
| Admin | 3 | `ARBT`, `ASDN`, `APPS` | the admin router |
| Graphics | 1 | `GDIM` | `graphics_backend` |

The full list, with each call arguments and the capability it needs, is on [Syscall ABI](../abi/syscalls.md).

## The entry path on x86_64

```mermaid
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

1. At boot each CPU runs `program_this_cpu`, which writes `STAR`, points `LSTAR` at `syscall_entry_asm`, sets the flag mask, enables `EFER.SCE`, and reads `STAR` back to confirm the selectors (`src/arch/x86_64/syscall/manager/program.rs:23-47`). `init_ap` refuses to program an [application processor](../overview/glossary-amnesic-boot.md#application-processor) before the boot CPU has passed those checks (`src/arch/x86_64/syscall/manager/init.rs:40-49`).
2. `setup_fmask` makes the CPU clear `IF`, `TF`, `DF` and `AC` on every entry, so the kernel starts with interrupts off (`src/arch/x86_64/syscall/msr.rs:108-111`).
3. `syscall_entry_asm` swaps to the kernel `GS` base, clears the direction flag, moves to the kernel stack the per CPU block records for the running process and saves the registers of the caller; it refuses to assemble if the count differs from `SYSCALL_FRAME_WORDS` (`src/arch/x86_64/asm/syscall.S:29-69`). That count is 17 words, set in `SYSCALL_FRAME_WORDS` (`src/arch/x86_64/asm/syscall_frame.inc:4`).
4. `syscall_handler` first runs `kernel_entry`, which fills the return stack buffer and sets IBRS where the CPU has it (`kernel_entry_mitigations`, `src/security/hardening/spectre_mitigations/hooks.rs:25-29`), then decodes the number with `SyscallNumber::from_u64`, counts the call and hands it to the contract dispatch (`src/arch/x86_64/syscall/manager/entry.rs:23-73`). When the call returns, `syscall_handler` runs `kernel_exit`, which clears the CPU store and fill buffers with VERW where the CPU reports MD_CLEAR (`kernel_exit_mitigations`, `src/security/hardening/spectre_mitigations/hooks.rs:32-34`; `entry.rs:41`), before the stub restores the caller registers and returns by `sysret`.
5. An unknown number goes to `redirect` (`src/arch/x86_64/syscall/manager/entry.rs:47-61`). For a process hosted under the [Linux personality](../overview/glossary-linux-personality.md#linux-personality), `redirect` parks the call and wakes the supervising capsule, which answers it; for any other process it returns nothing and the call gets `ENOSYS` (`src/process/foreign/trap.rs:28-41`).
6. On the way out the entry code restores every register it saved, from the frame, in reverse, with nothing called in between, and sets `IF` in the returned flags (`src/arch/x86_64/asm/syscall.S:98-133`; `userland/kernel_proofs/src/syscall_frame_tests.rs` holds the order). It returns with `sysretq` only when bits 63 to 47 of the return address are clear, and with `iretq` otherwise, because `sysretq` faults in ring 0 on a non-canonical address (`src/arch/x86_64/asm/syscall.S:135-158`).

## Dispatch and the capability check

`dispatch` is the single way into the handlers: it runs `Capability::resolve` and returns `EPERM` when the caller token does not admit the call (`src/syscall/contract/dispatch.rs:29-44`). The five checks inside `resolve` are on [Capabilities](capabilities.md).

`handle_syscall_dispatch` counts every call, successes and failures, and writes an audit record when the handler asks for one (`src/syscall/dispatch/router/entry.rs:33-56`). `dispatch_syscall` then picks the family: the 12 crypto calls, the admin calls, the 154 calls `microkernel_ops` matches, the graphics query, the 6 surface calls and the 3 input calls (`src/syscall/dispatch/router/dispatch_fn.rs:26-63`). The 154 are listed in `matches`, in four parts (`src/syscall/dispatch/router/microkernel_ops.rs:28-30`, `src/syscall/dispatch/router/microkernel_ops/`).

A microkernel call goes to `dispatch_microkernel_syscall`, whose `route` offers it to the IPC, process, capability, device and IRQ handlers, then to MMIO, DMA, PIO, debug and data, and returns -1 when none takes it (`src/syscall/microkernel/dispatch/route.rs:37-73`). Each handler group matches on the `SYS_*` constants, which repeat the tags, for example `SYS_IPC_SEND` (`src/syscall/microkernel/numbers/ipc_process.rs:21`).

## Results

A handler returns a non-negative value on success and a negative errno on failure. The values are on [Errors](../abi/errors.md). A few calls return a positive status that is not an error; `MkIrqWait` returns 1 when it slept out its whole timeout ([Hardware broker](hardware-broker.md#interrupts)), and `MkCapCheck` answers 1 or 0 ([Capabilities](capabilities-granting-and-revoking.md#granting-and-revoking)).

Every entry in the registry is marked `Routed`. The status `Unavailable` exists in `AbiStatus` but no entry uses it (`src/syscall/abi/status.rs:20-24`).

## Adding a system call

A call is reachable only when all of these agree, which is why `scripts/check_syscall_abi.py` checks each one, starting from `from_u64` (`scripts/check_syscall_abi.py:23-36`):

1. The tag in `[numbers]` and a `[desc.TAG]` block with its gate in [abi/syscalls.toml](../../abi/syscalls.toml).
2. The variant in `src/syscall/numbers/defs.rs`.
3. A row in the family table under `src/syscall/abi/registry`.
4. The gate in the cap table under `src/syscall/contract/cap_table`. A call no table claims is refused for everyone.
5. The route in `src/syscall/dispatch/router`, and for a microkernel call its `SYS_*` constant in one of the parts under `src/syscall/microkernel/numbers/` and an arm under `src/syscall/microkernel/dispatch`.

Then run `scripts/check_syscall_abi.py` and `scripts/check_syscall_caps.py`; [Contributing: tests and proofs](../contributing/tests-and-proofs.md) lists the other checks.

## Other architectures

The aarch64 `svc` handler and the riscv64 `syscall` handler decode the number the same way and call the same `dispatch` (`src/syscall/contract/mod.rs:17-24`). Each first refuses the native number of a guest with EPERM, as x86_64 does (`process::foreign::seal::native`). Both architectures need the `nonos-arch-preview` feature; without it `compile_error` stops the build (`src/lib.rs:28-35`). Even with it, only aarch64 boots to Core ready: riscv64 builds, and boots under QEMU only as far as its unported VM layer (`make nonos-mk-riscv-boot-check`). See [aarch64](../architectures/aarch64.md) and [riscv64](../architectures/riscv64.md).

## See also

- [Syscall ABI](../abi/syscalls.md): every call with its arguments and gate.
- [Capabilities](capabilities.md): the check in front of every handler.
- [IPC](ipc.md): the eight IPC calls.
- [Hardware broker](hardware-broker.md): the device calls.
- [Linux personality](../userland/linux-personality.md): what the system of a Linux program calls become.
- [x86_64](../architectures/x86_64.md): the release architecture.
