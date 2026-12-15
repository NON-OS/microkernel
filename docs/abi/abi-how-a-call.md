# The NONOS ABI: How a call travels

Part of [The NONOS ABI](README.md).

## How a call travels

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    A[capsule] --> B[syscall, svc or ecall]
    B --> C[from_u64]
    C -->|unknown number| D[ENOSYS]
    C --> E[Capability::resolve]
    E -->|refused| F[EPERM]
    E --> G[handle_syscall_dispatch]
    G --> H[handler]
    H --> I[Return register]
```

A capsule traps with `syscall`, `svc` or `ecall`, depending on the architecture.
The kernel resolves the raw number with `from_u64`, which searches `REGISTRY`
through `lookup_id` ([`src/syscall/numbers/convert.rs:25-26`](../../src/syscall/numbers/convert.rs#L25-L26 "lookup_id"),
[`src/syscall/abi/mod.rs:35-41`](../../src/syscall/abi/mod.rs#L35-L41 "lookup_id")). A number the registry does not hold is answered
with `ENOSYS`, -38, except one from a [foreign
process](../overview/glossary-dma-pool.md#foreign-process) on x86_64, which its
supervisor answers (see [Calling convention](abi-calling-convention.md#calling-convention)). A known
number goes to the contract `dispatch`, which runs `Capability::resolve` and
answers `EPERM`, -1, when the [capability
token](../overview/glossary-boot-root-record.md#capability-token) of the caller does not admit the call
([`src/syscall/contract/dispatch.rs:35-41`](../../src/syscall/contract/dispatch.rs#L35-L41 "dispatch")). Otherwise `handle_syscall_dispatch`
reaches the handler, and the result of the handler goes back in the return register.
The checks `Capability::resolve` makes are listed in
[Syscalls](syscalls-the-capability-check.md#the-capability-check).
