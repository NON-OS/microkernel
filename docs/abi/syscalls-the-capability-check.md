# Syscalls: The capability check

Part of [Syscalls](syscalls.md).

## The capability check

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    A[Capability::resolve] --> B[check_token]
    B --> C[check_session_binding]
    C --> D[check_asid_binding]
    D --> E[check_revocation_epoch]
    E --> F[check_syscall_allowed]
    F --> G[handler]
    B & C & D & E & F -->|fails| H[EPERM]
```

Before any handler runs, `Capability::resolve` takes the [capability
token](../overview/glossary-boot-root-record.md#capability-token) of the caller and runs five checks in order
([`src/syscall/contract/resolver/resolve.rs:30-42`](../../src/syscall/contract/resolver/resolve.rs#L30-L42 "check_token")). `check_token` verifies the
signature of the token, its expiry and that it is not revoked
([`src/syscall/contract/resolver/check_session.rs:26-35`](../../src/syscall/contract/resolver/check_session.rs#L26-L35 "check_session_binding")). `check_session_binding`
compares the boot session nonce of the token with the live one
([`src/syscall/contract/resolver/check_session.rs:26-35`](../../src/syscall/contract/resolver/check_session.rs#L26-L35 "check_session_binding")). `check_asid_binding`
requires the token to name the address space of the caller
([`src/syscall/contract/resolver/check_asid.rs:25-33`](../../src/syscall/contract/resolver/check_asid.rs#L25-L33 "check_asid_binding")). `check_revocation_epoch`
refuses a token whose revocation epoch is below the current one of the process, which
every revoke raises ([`src/syscall/contract/resolver/check_epoch.rs:25-33`](../../src/syscall/contract/resolver/check_epoch.rs#L25-L33 "check_revocation_epoch")).
`check_syscall_allowed` asks the cap table
([`src/syscall/contract/resolver/check_syscall.rs:31-39`](../../src/syscall/contract/resolver/check_syscall.rs#L31-L39 "check_syscall_allowed")). Any failure is
`EPERM`, and the handler never runs. The `[CAP-DENY]` line `log_deny` builds
goes to the structured log, which this release never starts, so it is dropped
([Logging](../kernel/logging.md#the-structured-log-and-the-debug-ring)). The
table is total: `is_allowed` refuses a number no family claims
([`src/syscall/contract/cap_table/mod.rs:38-44`](../../src/syscall/contract/cap_table/mod.rs#L38-L44 "is_allowed")).

Read the Capability column this way:

- A single name means the token must grant that capability.
- "A or B" means either is enough. No [broker](../overview/glossary-hardware-broker.md#broker)
  or input gate accepts `Admin` in place of the capability of the call itself:
  predicates such as `can_driver` ask for their bit alone
  ([`src/capabilities/token/types/authority_broker.rs:29-31`](../../src/capabilities/token/types/authority_broker.rs#L29-L31 "can_driver")).
- "A and B" means both.
- "valid token" means `is_valid`: the token has not expired and grants at least
  one capability ([`src/capabilities/token/types/query.rs:36-39`](../../src/capabilities/token/types/query.rs#L36-L39 "is_valid")). The tokens
  `new_token` mints carry no expiry ([`src/process/caps/locked.rs:54-62`](../../src/process/caps/locked.rs#L54-L62 "new_token")).
- "none" is `MTTQ` alone, whose arm is `true`
  (`src/syscall/contract/cap_table/mk_surface.rs:51`). The five checks above
  still run.
- `MADC` needs AttestRead and is refused to a caller holding Network, because
  `can_attest_doc` excludes it ([`src/syscall/caps/checks/system.rs:42-47`](../../src/syscall/caps/checks/system.rs#L42-L47 "can_power_control")).

The Gate column is the predicate and the line in the cap table. Some handlers
ask again. `sys_cap_grant` also needs every bit it grants
([`src/syscall/microkernel/capability/handlers.rs:36-41`](../../src/syscall/microkernel/capability/handlers.rs#L36-L41 "sys_cap_grant")), and
`sys_pci_config_read` and `sys_pci_config_write` ask for `Driver` themselves, so
`Admin` alone is refused there ([`src/syscall/microkernel/pci/config.rs:32-39`](../../src/syscall/microkernel/pci/config.rs#L32-L39 "Driver"),
[`src/syscall/microkernel/pci/config.rs:42-49`](../../src/syscall/microkernel/pci/config.rs#L42-L49 "sys_pci_config_write")).

## The calls
