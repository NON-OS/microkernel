# Syscall and usercopy

`src/syscall/` is the kernel boundary with userland: the syscall numbers, the one dispatch path, the capability check that every call passes, and the handlers. `src/usercopy/` is the checked way those handlers read and write user memory. The guarantee: no handler runs unless `Capability::resolve` succeeded for the calling process and that number, and `dispatch` is the only function that calls it ([`src/syscall/contract/dispatch.rs:30-35`](../../src/syscall/contract/dispatch.rs#L30-L35 "dispatch")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    cap3["capsule, syscall"]:::ring3
    shim["syscall_handler<br/>kernel_entry, kernel_exit"]:::ring0
    num["from_u64"]:::ring0
    redir["foreign::redirect<br/>or ENOSYS"]:::refused
    seal["foreign seal<br/>native number"]:::refused
    disp["dispatch"]:::ring0
    res["Capability::resolve"]:::ring0
    deny["EPERM, or SIGSYS<br/>outside manifest"]:::refused
    route["handle_syscall_dispatch"]:::ring0
    uc["usercopy"]:::ring0
    cap3 -->|SYSCALL| shim
    shim -->|raw number| num
    num -->|unknown| redir
    num -->|known| seal
    seal -->|guest names native| deny
    seal -->|not a guest| disp
    disp -->|check| res
    res -->|none| deny
    res -->|ok| route
    route -->|user buffers| uc
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## One call, one check

The x86_64 shim `syscall_handler` runs the speculation barrier on entry and clears CPU buffers on exit ([`src/arch/x86_64/syscall/manager/entry.rs:34-41`](../../src/arch/x86_64/syscall/manager/entry.rs#L34-L41 "kernel_entry")). `handle` decodes the number; an unknown one goes to `process::foreign::redirect`, which parks it for the supervisor of a Linux guest, or returns `ENOSYS` ([`src/arch/x86_64/syscall/manager/entry.rs:46-60`](../../src/arch/x86_64/syscall/manager/entry.rs#L46-L60 "redirect")). A guest naming a native number is refused `EPERM` before the capability table ([`src/arch/x86_64/syscall/manager/entry.rs:67-70`](../../src/arch/x86_64/syscall/manager/entry.rs#L67-L70 "native")). The aarch64 handler counts the call with `count_syscall` ([`src/arch/aarch64/exceptions/handlers/svc.rs:35`](../../src/arch/aarch64/exceptions/handlers/svc.rs#L35 "count_syscall")) and then calls `contract::dispatch` ([`src/arch/aarch64/exceptions/handlers/svc.rs:38`](../../src/arch/aarch64/exceptions/handlers/svc.rs#L38 "contract_dispatch")); the riscv64 one calls it without a count ([`src/arch/riscv64/interrupts/handlers/syscall.rs:42`](../../src/arch/riscv64/interrupts/handlers/syscall.rs#L42 "contract_dispatch")).

[`src/syscall/contract/dispatch.rs:42-47`](../../src/syscall/contract/dispatch.rs#L42-L47 "resolve")
```rust
    if Capability::resolve(number, &args).is_none() {
        log_deny(number);
        end_if_undeclared(number);
        return SyscallResult::error(errnos::EPERM);
    }
    invoke(number, args)
```

`Capability::resolve` reads the authority of the current process. A workbench member may make only the calls its table names ([`src/syscall/contract/capability.rs:43-46`](../../src/syscall/contract/capability.rs#L43-L46 "member_may_call")). The resolver then runs five checks in order: the token, the boot session binding, the ASID binding, the revocation epoch, and the syscall allowlist derived from the token ([`src/syscall/contract/resolver/resolve.rs:40-44`](../../src/syscall/contract/resolver/resolve.rs#L40-L44 "check_token")). The allowlist is a bit test over a list written under the token write lock, so a reader holding the token read lock sees the matching list ([`src/process/core/pcb.rs:58-63`](../../src/process/core/pcb.rs#L58-L63 "syscall_allowlist")).

On refusal, `end_if_undeclared` ends a native capsule with `SIGSYS` when the call is outside its signed manifest; a process without a manifest, the Linux personality and `MkDebug` are refused `EPERM` and run on ([`src/syscall/contract/deny/verdict.rs:44-56`](../../src/syscall/contract/deny/verdict.rs#L44-L56 "verdict")).

## Interfaces

| Item | Where | What it does |
|---|---|---|
| `dispatch` | [`src/syscall/contract/dispatch.rs:35`](../../src/syscall/contract/dispatch.rs#L35 "dispatch") | The one entry from the arch shims; resolve, then invoke. |
| `struct Capability` / `resolve` | [`src/syscall/contract/capability.rs:36`](../../src/syscall/contract/capability.rs#L36 "Capability") / [`:41`](../../src/syscall/contract/capability.rs#L41 "resolve") | The witness that the check ran; its only constructor is `resolve`. |
| `enum SyscallNumber` | [`src/syscall/numbers/defs_last.rs:10`](../../src/syscall/numbers/defs_last.rs#L10 "SyscallNumber") | 234 variants, FourCC tags, split over `defs.rs`, `defs_more.rs`, `defs_last.rs`. |
| `from_u64` | [`src/syscall/numbers/convert.rs:24`](../../src/syscall/numbers/convert.rs#L24 "from_u64") | A raw id to a number through the ABI table, or none. |
| `struct SyscallArgs` | [`src/syscall/contract/args.rs:21`](../../src/syscall/contract/args.rs#L21 "SyscallArgs") | The six argument registers. |
| `struct SyscallResult` | [`src/syscall/types/result.rs:19`](../../src/syscall/types/result.rs#L19 "SyscallResult") | `value` and `capability_consumed`. |
| `handle_syscall_dispatch` | [`src/syscall/dispatch/router/entry.rs:25`](../../src/syscall/dispatch/router/entry.rs#L25 "handle_syscall_dispatch") | Fan a resolved call out to its handler. |
| `handle_syscall` | [`src/syscall/entry.rs:29`](../../src/syscall/entry.rs#L29 "handle_syscall") | An entry that returns `ENOSYS` for an unknown number; re-exported, no caller in `src/`. |

The handlers live in `src/syscall/microkernel/`: 357 Rust files, 78 at its top level and 27 subdirectories (counted with `find` on 2026-12-14).

## usercopy

A copy never dereferences the user address. `copy_from_user` and `copy_to_user` run with interrupts off, validate the range and access, then move bytes through the direct map ([`src/usercopy/copy.rs:27-39`](../../src/usercopy/copy.rs#L27-L39 "copy_from_user")). Validation walks the page tables of the current process (`src/usercopy/walk/`).

| Item | Where | What it does |
|---|---|---|
| `copy_from_user` / `copy_to_user` | [`src/usercopy/copy.rs:27`](../../src/usercopy/copy.rs#L27 "copy_from_user") / [`:34`](../../src/usercopy/copy.rs#L34 "copy_to_user") | Slice copies. |
| `read_user_bytes` / `write_user_bytes` | [`src/usercopy/bytes.rs:27`](../../src/usercopy/bytes.rs#L27 "read_user_bytes") / [`:55`](../../src/usercopy/bytes.rs#L55 "write_user_bytes") | A user buffer into a `Vec<u8>`, and back. |
| `read_user_value` / `write_user_value` | [`src/usercopy/value.rs:25`](../../src/usercopy/value.rs#L25 "read_user_value") / [`:49`](../../src/usercopy/value.rs#L49 "write_user_value") | Typed copies of a `Plain` value. |
| `validate_user_read` / `validate_user_write` | [`src/usercopy/validate.rs:26`](../../src/usercopy/validate.rs#L26 "validate_user_read") / [`:30`](../../src/usercopy/validate.rs#L30 "validate_user_write") | Range and access checks. |
| `enum UsercopyError` | [`src/usercopy/error.rs:20`](../../src/usercopy/error.rs#L20 "UsercopyError") | Null, overflow, unmapped, not user, not writable, too large, not terminated and the rest. |

## Limits

- A kernel-mode fault inside a copy is fatal: no fixup table exists yet for the user-copy paths ([`src/arch/trap/contract/policy.rs:35-40`](../../src/arch/trap/contract/policy.rs#L35-L40 "LIMIT")).
- O-K3 (syscall latency published against Linux and a verified microkernel), O-K7 (the call surface reduced to the target table) and O-K9 (a fuzz target for every syscall) are open ([OS rows](../release/0.9.4/os.md)).

## Check it yourself

```
cargo test --manifest-path userland/kernel_proofs/Cargo.toml syscall::contract
cargo test --manifest-path userland/kernel_proofs/Cargo.toml usercopy
cargo test --manifest-path userland/kernel_proofs/Cargo.toml syscall_tests
```

## See also

- [System calls](../kernel/syscalls.md), the [syscall ABI](../abi/syscalls.md) and [Capabilities](../abi/capabilities.md).
- [capabilities](capabilities.md): the token `resolve` checks; [ipc](ipc.md): the message handlers.
