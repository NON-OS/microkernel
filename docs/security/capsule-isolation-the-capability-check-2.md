# Capsule isolation: The capability check on every NONOS system call, continued

Part of [Capsule isolation](capsule-isolation.md).

## The capability check on every NONOS system call, continued

A refusal is passed by `log_deny` to the kernel structured log as `[CAP-DENY]
pid=<pid> syscall=<name>(<number>)` ([`src/syscall/contract/dispatch.rs:51-54`](../../src/syscall/contract/dispatch.rs#L51-L54 "log_deny")).
That `log` keeps the line in the RAM ring of the log manager, which is
installed when the kernel image is loaded ([`src/log/manager/state.rs:31`](../../src/log/manager/state.rs#L31 "LOGGER"), [`src/log/manager/state.rs:80-86`](../../src/log/manager/state.rs#L80-L86 "ram_buffer")).
It reaches the [serial
console](../overview/glossary-rollback-index.md#serial-console) only on attack-suite and serial-debug
images, and never the screen ([`src/log/manager/lifecycle.rs:24-33`](../../src/log/manager/lifecycle.rs#L24-L33 "SerialBackend")). On other images the `log` of the Terminal
command, which reads back the serial console ([`userland/capsule_terminal/src/command/builtin/log.rs:17-18`](../../userland/capsule_terminal/src/command/builtin/log.rs#L17-L18 "serial console")), does not show refusals.

Revoking a bit through `revoke` mints a new token and raises the epoch, so the
older token fails at the next call ([`src/process/caps/calls.rs:52-75`](../../src/process/caps/calls.rs#L52-L75 "revoke"), [`src/process/caps/reissue.rs:34-53`](../../src/process/caps/reissue.rs#L34-L53 "revoke")). A process
receives its [manifest](../overview/glossary-linux-personality.md#manifest) bits once:
`install_spawn` refuses a second install ([`src/process/caps/calls.rs:100-113`](../../src/process/caps/calls.rs#L100-L113 "install_spawn")). After
that it gains bits only from an `Admin` holder: `sys_cap_grant` refuses a caller
without `Admin` and any bit the caller does not hold itself, while
`sys_cap_revoke` needs `Admin` alone
([`src/syscall/microkernel/capability/handlers.rs:33-66`](../../src/syscall/microkernel/capability/handlers.rs#L33-L66 "Admin")).

Two limits apply to the check itself:

- The token is bound to a pid, an address space and a boot, not to a code
  measurement. `mint`, which `new_token` calls, writes 32 zero bytes into
  `subject_measurement` ([`src/process/caps/mint.rs:48`](../../src/process/caps/mint.rs#L48 "subject_measurement")).
- `Admin` stands in for no broker bit at the gate: `can_driver`, `can_mmio`,
  `can_irq`, `can_dma` and `can_pio` each ask for their own bit alone
  ([`src/capabilities/token/types/authority_broker.rs:49-67`](../../src/capabilities/token/types/authority_broker.rs#L49-L67 "can_pio")). A capsule holding
  `Admin` cannot claim a device, map its registers, take DMA buffers or bind its
  interrupts. Four `Capsule.mk` files in this tree request `Admin` in
  `CAPSULE_REQUIRED_CAPS`: `capsule_install`, `tool_install`, `capsule_policy`
  and `capsule_power` ([`userland/capsule_install/Capsule.mk:25`](../../userland/capsule_install/Capsule.mk#L25 "CAPSULE_REQUIRED_CAPS"),
  `userland/tool_install/Capsule.mk:23`,
  `userland/capsule_policy/Capsule.mk:19`,
  `userland/capsule_power/Capsule.mk:13`). `Admin` does not imply the right to
  enrol a signing root (`can_enrol_dev_root` in
  [`src/capabilities/token/types/authority_admin.rs:52-60`](../../src/capabilities/token/types/authority_admin.rs#L52-L60 "can_enrol_dev_root")).
