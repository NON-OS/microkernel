# Capabilities: What each bit admits, continued

Part of [Capabilities](capabilities.md).

## What each bit admits, continued

Some calls need only a valid token: `MkExit`, `MkExitGroup`, `MkPidAlive`, `MkYield`, the futex
and time reads, `MkBatteryStatus`, `MkProcStat`, `MkAttestStatus`,
`MkAttestPolicy`, `MkBootAttest` and `MkCapCheck`, listed together under
`is_valid` ([`src/syscall/contract/cap_table/mk.rs:40-55`](../../src/syscall/contract/cap_table/mk.rs#L40-L55 "MkBootAttest")). A valid token is one
that has not expired and grants at least one capability, as `is_valid` reads
([`src/capabilities/token/types/query.rs:36-39`](../../src/capabilities/token/types/query.rs#L36-L39 "is_valid")). `MkSetTls` needs the same,
since it changes nothing outside the caller
(`src/syscall/contract/cap_table/mk_ipc.rs:27-31`). `MkThreadName` needs it too: a thread sets only its own label, and reads one only in its own process, as its supervisor, or holding `AttestRead` or `ProcessControl` (`src/process/core/thread_label.rs`, `may_read`), so a label is never a channel between processes ([`src/syscall/contract/cap_table/mk_ipc.rs:85`](../../src/syscall/contract/cap_table/mk_ipc.rs#L85 "MkThreadName")). `MkTtyQuery` admits every
caller whose token passed the resolver
(`src/syscall/contract/cap_table/mk_surface.rs:51`). `MkProcStat` shows a caller
without `AttestRead` or `ProcessControl` only the identity and state of other
processes, as `sees_all` decides
([`src/syscall/microkernel/procstat_redact.rs:30-35`](../../src/syscall/microkernel/procstat_redact.rs#L30-L35 "sees_all")),
and a program this machine built only the processes of its own thread group
([`src/syscall/microkernel/procstat.rs:43`](../../src/syscall/microkernel/procstat.rs#L43 "shown")).

Two refusals are written into the predicates themselves. `can_attest_doc`
refuses a caller that holds `Network`, because a TPM quote names the machine for
good ([`src/syscall/caps/checks/system.rs:60-65`](../../src/syscall/caps/checks/system.rs#L60-L65 "Network")). `can_input_consumer` takes
`InputConsumer` alone, so neither a device driver, which holds `Irq`, nor a
holder of `Admin` reads the keystroke stream
([`src/capabilities/token/types/authority_broker.rs:64-66`](../../src/capabilities/token/types/authority_broker.rs#L64-L66 "can_input_consumer")).
