# Capabilities: The check on every NONOS system call

Part of [Capabilities](capabilities.md).

## The check on every NONOS system call

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    N[syscall number] --> T{check_token}
    T --> S{check_session_binding}
    S --> A{check_asid_binding}
    A --> E{check_revocation_epoch}
    E --> C{check_syscall_allowed}
    C --> H[handler]
    T -->|fails| P[EPERM]
    S -->|fails| P
    A -->|fails| P
    E -->|fails| P
    C -->|fails| P
```

The syscall entry of every architecture hands each number the kernel knows to the
same `dispatch`, which runs `Capability::resolve` and returns `EPERM` when it
fails ([`src/syscall/contract/dispatch.rs:32-47`](../../src/syscall/contract/dispatch.rs#L32-L47 "EPERM")). A number it does not know
never reaches `dispatch`: it gets `ENOSYS`, or on x86_64 goes to the supervisor
of a Linux guest, as [System calls](syscalls.md) describes. A refusal is also passed
to the structured log as a `[CAP-DENY]` line with the pid and the call, from
`log_deny` ([`src/syscall/contract/dispatch.rs:51-55`](../../src/syscall/contract/dispatch.rs#L51-L55 "log_deny")). No log manager is
installed in this release, so that line is dropped; see
[Logging](logging.md#the-structured-log-and-the-debug-ring).

`resolve` reads the token of the calling process and builds the context from its
address space id, the boot session nonce and its revocation epoch
(`src/syscall/contract/capability.rs:39-50`). It then runs five checks, in the
order `resolve` lists them ([`src/syscall/contract/resolver/resolve.rs:34-46`](../../src/syscall/contract/resolver/resolve.rs#L34-L46 "resolve")):

1. `check_token`: the signature verifies, the token has not expired, and its
   module id and nonce are not on the revocation list
   (`src/syscall/contract/resolver/check_token.rs:24-35`).
2. `check_session_binding`: the boot session nonce is set and equals the one in
   the token, compared in constant time
   ([`src/syscall/contract/resolver/check_session.rs:26-35`](../../src/syscall/contract/resolver/check_session.rs#L26-L35 "check_session_binding")).
3. `check_asid_binding`: the token names the address space the caller runs in
   ([`src/syscall/contract/resolver/check_asid.rs:25-33`](../../src/syscall/contract/resolver/check_asid.rs#L25-L33 "check_asid_binding")).
4. `check_revocation_epoch`: the token is not older than the
   revocation epoch of the process ([`src/syscall/contract/resolver/check_epoch.rs:25-33`](../../src/syscall/contract/resolver/check_epoch.rs#L25-L33 "check_revocation_epoch")).
5. `check_syscall_allowed`: the cap table admits this call for this token
   ([`src/syscall/contract/resolver/check_syscall.rs:31-39`](../../src/syscall/contract/resolver/check_syscall.rs#L31-L39 "check_syscall_allowed")).

The cap table is total. `is_allowed` asks the crypto, admin, microkernel and
graphics tables in turn and refuses any call none of them claims
([`src/syscall/contract/cap_table/mod.rs:28-35`](../../src/syscall/contract/cap_table/mod.rs#L28-L35 "mk_trust")). Only `resolve` can build the
witness type `Capability` ([`src/syscall/contract/capability.rs:36-45`](../../src/syscall/contract/capability.rs#L36-L45 "Capability")), and
`dispatch` calls the handler only once it holds one; it does not pass the
witness on to the handler at this commit
([`src/syscall/contract/dispatch.rs:35-44`](../../src/syscall/contract/dispatch.rs#L35-L44 "dispatch")).

Some handlers check again. `sys_cap_grant` asks for `Admin` once more and for
every bit it hands on ([`src/syscall/microkernel/capability/handlers.rs:33-38`](../../src/syscall/microkernel/capability/handlers.rs#L33-L38 "Admin")).
`sys_pci_config_read` and `sys_pci_config_write` ask for `Driver` itself, so
`Admin` alone is refused there ([`src/syscall/microkernel/pci/config.rs:32-39`](../../src/syscall/microkernel/pci/config.rs#L32-L39 "Driver")).
