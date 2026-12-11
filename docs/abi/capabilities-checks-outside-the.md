# Capabilities: Checks outside the syscall table

Part of [Capabilities](capabilities.md).

## Checks outside the syscall table

Several bits are checked somewhere other than the syscall table, or nowhere that
runs:

- `Network`: an [endpoint](../overview/glossary-dma-pool.md#endpoint) in
  `NETWORK_SERVICES` requires it on top of `IPC`, through `required_caps`
  ([`src/services/registry/policy.rs:26-44`](../../src/services/registry/policy.rs#L26-L44 "NETWORK_SERVICES")). See [IPC](ipc.md).
- `RegisterService`: `caller_has_register_right` accepts it, or `Admin`, before
  a capsule may claim a runtime-registrable name
  (`src/services/registry/auth/caller_has_register_right.rs:20-23`).
- `SpawnBroker`: `attest` honours the `on_behalf_of` pid of a capsule load only for a
  caller holding it
  ([`src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs:40-49`](../../src/kernel_core/process_spawn/capsule_spawn/attested_parent.rs#L40-L49 "attest")).
- `ProcessControl`: `sys_kill` lets a holder, or an `Admin` holder, end a
  process it does not parent or supervise
  ([`src/syscall/microkernel/procstat_redact.rs:30-39`](../../src/syscall/microkernel/procstat_redact.rs#L30-L39 "sees_all")), and `sees_all` shows it the full
  process table ([`src/syscall/microkernel/procstat_redact.rs:30-35`](../../src/syscall/microkernel/procstat_redact.rs#L30-L35 "sees_all")).
- `Keyring`: `gate_caller` refuses every operation of the keyring
  client of the kernel to a caller without it
  ([`src/security/keyring_capsule/capability.rs:30-39`](../../src/security/keyring_capsule/capability.rs#L30-L39 "gate_caller")). The only users of the client
  are `mount_volume` and `format_volume`, and nothing calls either
  ([`src/fs/blockfs_volume/mount_volume.rs:29-30`](../../src/fs/blockfs_volume/mount_volume.rs#L29-L30 "mount_volume"),
  [`src/fs/blockfs_volume/format_volume.rs:25-28`](../../src/fs/blockfs_volume/format_volume.rs#L25-L28 "format_volume")), so the check never runs in
  0.9.2.
- `Entropy`: no kernel code asks for it. The kernel client `get_stats` and
  `healthcheck`, the only code that did, had no callers and are deleted; the
  asks of the kernel itself for random bytes need no capability.
- Neither bit gates a capsule that sends to the `keyring` or `entropy_pool`
  endpoint itself. Both endpoints ask for `IPC` alone, as every service endpoint
  outside `NETWORK_SERVICES` does. The keyring capsule ties each request to the
  pid of the sender with `resolve_caller`
  ([`userland/capsule_keyring/src/server/caller.rs:22-29`](../../userland/capsule_keyring/src/server/caller.rs#L22-L29 "resolve_caller")). [Randomness and
  cryptography](../security/randomness-and-cryptography.md#who-may-call-them)
  describes the same direct path to the entropy and crypto services.
- `IO` and `Hardware` are marked "Enforces nothing" in the table itself
  ([`src/capabilities/types/defs.rs:27-35`](../../src/capabilities/types/defs.rs#L27-L35 "Hardware")).

## Rules the predicates add

- `Admin` stands in for `ProcessControl` in `sys_kill`, which reads the
  bits of the caller itself ([`src/syscall/microkernel/kill.rs:53-59`](../../src/syscall/microkernel/kill.rs#L53-L59 "ProcessControl")). It stands in
  for neither `DeviceEnum` nor `SpawnWindow`: `can_device_enum` and
  `can_spawn_window` ask for their own bit alone
  ([`src/capabilities/token/types/authority_admin.rs:42-57`](../../src/capabilities/token/types/authority_admin.rs#L42-L57 "can_spawn_window")). It stands in for
  no broker or input bit: each predicate from `can_driver` to
  `can_input_consumer` asks for its own
  ([`src/capabilities/token/types/authority_broker.rs:64-67`](../../src/capabilities/token/types/authority_broker.rs#L64-L67 "can_input_consumer")).
- `Admin` does not imply `EnrolDevRoot`: `can_enrol_dev_root` asks for that bit
  alone ([`src/capabilities/token/types/authority_admin.rs:52-60`](../../src/capabilities/token/types/authority_admin.rs#L52-L60 "can_enrol_dev_root")). It does not
  stand in for `DeviceEnum` on `MISR`, since `can_install_source` asks for
  `DeviceEnum` alone ([`src/syscall/caps/checks/hardware.rs:30-32`](../../src/syscall/caps/checks/hardware.rs#L30-L32 "DeviceEnum")). It does not
  open the full process table, since `sees_all` asks for `AttestRead` or
  `ProcessControl` ([`src/syscall/microkernel/procstat_redact.rs:33-37`](../../src/syscall/microkernel/procstat_redact.rs#L33-L37 "ProcessControl")).
  `sys_pci_config_read` and `sys_pci_config_write` ask for `Driver` once more
  themselves ([`src/syscall/microkernel/pci/config.rs:32-39`](../../src/syscall/microkernel/pci/config.rs#L32-L39 "Driver")).
- The input ring has two rights: `can_input_source` takes `InputSource` to post,
  and `can_input_consumer` takes `InputConsumer` to drain and wait; `Irq`, which
  every driver holds, opens neither
  (`src/capabilities/token/types/authority_broker.rs:52-66`).
- `can_attest_doc` refuses a caller that holds `Network`, whatever else it
  holds, because a TPM quote names the machine for good
  (`src/syscall/caps/checks/system.rs:59-69`).
