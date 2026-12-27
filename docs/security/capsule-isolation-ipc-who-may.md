# Capsule isolation: IPC: who may send to whom

Part of [Capsule isolation](capsule-isolation.md).

## IPC: who may send to whom

The kernel copies every message; capsules share no queue memory. A message is at
most `MAX_MESSAGE_SIZE`, 1 MiB ([`src/ipc/nonos_channel/limits.rs:26`](../../src/ipc/nonos_channel/limits.rs#L26 "MAX_MESSAGE_SIZE")), and the
size is checked against `MAX_MESSAGE_SIZE` before anything is allocated
([`src/ipc/nonos_channel/limits.rs:26`](../../src/ipc/nonos_channel/limits.rs#L26 "MAX_MESSAGE_SIZE")).

The `IPC` bit admits the IPC calls through `can_ipc`
(`src/syscall/contract/cap_table/mk_ipc.rs:38-46`). It does not admit any
particular destination. Each [endpoint](../overview/glossary-dma-pool.md#endpoint) states
the bits a sender must hold, and `caller_satisfies_endpoint` refuses a send
unless the sender holds all of them
([`src/syscall/microkernel/ipc/send_caps.rs:40-67`](../../src/syscall/microkernel/ipc/send_caps.rs#L40-L67 "caller_satisfies_endpoint")). It also refuses a name that
is not registered yet, so a capsule cannot win a race for a service that has not
started, and an endpoint whose requirement is zero, which was never finished
being set up. A refusal passes `[CAP-DENY] pid=<pid> ipc to <name> needs caps
<mask>, holds <mask>` to the same structured log, so in this release that line
is dropped too.

Some endpoints are held to named callers whatever bits a sender holds. `HELD`
lists the driver endpoints and the services that may reach each one
([`src/services/registry/held_table.rs:30-46`](../../src/services/registry/held_table.rs#L30-L46 "HELD")). A caller counts as one of the
named when the kernel registered that endpoint to it at spawn.

| Endpoint | Who may send |
|---|---|
| `driver.virtio_net0`, `driver.e1000_0`, `driver.rtl8169_0`, `driver.rtl8139_0` | `net.core`, `net.l2` |
| `driver.iwlwifi0`, `driver.rtl8821ce0` | `net.core`, Settings in any of its three windows, the setup wizard |
| `driver.xhci0` | `driver.usb_hid0`, `driver.usb_msc0` |
| `driver.i2c_pci0` | `driver.i2c_hid0`, `driver.i2c_hid1` |
| `driver.virtio_gpu0` | `compositor` |
| `driver.hda0` | `audio.server` |
| `driver.ps2_kbd0`, `driver.usb_hid0`, `driver.usb_msc0`, `driver.virtio_rng` | no capsule; only the sends of the kernel reach them |
| `driver.i2c_hid0`, `driver.i2c_hid1` | the setup wizard, told whether a keyboard is there and nothing more |

A [peer list](../overview/glossary-peer-list.md#peer-list) goes further. A capsule named
in `PEERS` may send only to the endpoints listed for it, whatever its bits; the
list has one entry, `shield_prover`, which may reach only `shield.core`
([`src/services/registry/peers.rs:30-34`](../../src/services/registry/peers.rs#L30-L34 "shield_prover")).

A send straight to a process [inbox](../overview/glossary-hardware-broker.md#inbox) by pid
(`MkIpcSendToPid`) must pass the gate of every endpoint that process serves,
because they are all read from that one inbox (`inbox_admits` in
[`src/services/registry/held_gate.rs:54-62`](../../src/services/registry/held_gate.rs#L54-L62 "inbox_admits")).

The kernel names the sender. `IpcMessage::new` is given `proc.<pid>` of the
calling process (`src/syscall/microkernel/ipc/send_to_pid.rs:72-74`), so a
service can trust the sender pid rather than a pid written in the payload. The
keyring relies on this; see [Device secrets and
keys](device-secrets-and-keys.md).

Keystrokes have their own rule. Posting to the input ring needs
`can_input_source`, which takes `InputSource` alone, held by the input drivers;
draining it, or blocking until it has events, needs `can_input_consumer`, which
takes `InputConsumer` alone, held by input_router. [Driver
capsules](../overview/glossary-dma-pool.md#driver-capsule) hold `Irq`, and neither `Irq`
nor `Admin` opens either gate
([`src/syscall/contract/cap_table/mk_surface.rs:38-44`](../../src/syscall/contract/cap_table/mk_surface.rs#L38-L44 "Admin")). A driver capsule cannot
read what is typed into another program.
