# capsule_net_core: contracts and authority

This page covers what the kernel grants the capsule, the interface it serves,
its authority and what it keeps.

## Microkernel contract

The capsule is an IPC network service. The kernel routes messages and enforces
capabilities; it does not hold TCP state, DNS cache state, DHCP lease state, or
application socket buffers.

- `MkIpcRecv` receives network service requests.
- `MkIpcSend` returns bounded replies.
- The service endpoint is `service:4480:net.core`, the reply endpoint
  `reply:4481:endpoint.net.core.reply`, and the kernel mirror
  `src/userspace/capsule_net_core`.
- At start it registers `net.tcp` (4476), `net.udp` (4472),
  `net.dhcp.client` (4474), `net.dns` (4478) and `net.ip` (4479) on its own
  ports (`userland/capsule_net_core/src/register.rs`), so callers that look up those names reach it.
  The kernel lets it claim them because it holds RegisterService.
- It is the network stack of the desktop image (`microkernel-desktop-base`)
  and of the `microkernel-net-core`, `microkernel-net-nym` and
  `microkernel-net-sockets` profiles.

## Interface contract

The capsule routes by the magic in each request header. Op 1 is a health
check under any magic.

| Family | Magic | Ops |
|---|---|---|
| TCP | `0x4E544350` | `OP_LISTEN` 2, `OP_CONNECT` 3, `OP_ACCEPT` 4, `OP_SEND` 5, `OP_RECV` 6, `OP_CLOSE` 7, `OP_STATE` 9, `OP_POLL` 10 |
| UDP | `0x4E554450` | `OP_BIND` 2, `OP_UNBIND` 3, `OP_SEND` 4, `OP_RECV` 5 |
| DNS | `0x4E444E53` | `OP_RESOLVE_A` 2 |
| DHCP | `0x4E444843` | `OP_LEASE_STATUS` 3 |
| IP | `0x4E495034` | `OP_SEND_PACKET` 4, `OP_POLL_PACKET` 5, ICMP only, sent only on the Direct route (`E_NOT_DIRECT` 12); `OP_LIST_SENT` 6, the sent ledger, to the Settings app alone (`E_PERM` 14 to anyone else) |

An unknown magic gets `E_BAD_MAGIC` and an unknown op `E_BAD_OP`. A request that
fails to parse is answered by `refuse`, which echoes the magic, op and request
id it could read, or answers under zeros when the frame is too short.

Every frame handed to the NIC (`userland/capsule_net_core/src/device/tx.rs`) is first counted in the
sent ledger (`nonos_sent_ledger`, `userland/capsule_net_core/src/sent.rs`): one entry per destination
(protocol, IPv4 address, port), with when it was first and last sent to since
boot, its frames and its bytes. It is held in memory only, at most 64
destinations, the one sent to longest ago dropped and counted past that.
`OP_LIST_SENT` answers a page of 32 from the index in its body to
`app.settings` and its two instance names.
## Authority

`CAPSULE_REQUIRED_CAPS := 0x0047d`: CoreExec (`0x001`), Network (`0x004`), IPC
(`0x008`), Memory (`0x010`), Crypto (`0x020`, the interface random seed),
FileSystem (`0x040`) and RegisterService (`0x400`, the five names above).
The capsule owns network stack state only. It does not own MMIO, IRQ, DMA, PIO,
device enumeration, raw PCI config, or admin authority. It holds `FileSystem`
only so autojoin can read the saved Wi-Fi networks through vfs
(`nonos_wifi_client::load`), since vfs serves only a holder of FileSystem.
`Debug` is optional (`0x100`): only a `capsule-serial-debug` build grants it.
Hardware access remains below the selected driver capsule and broker grants.

## Privacy and persistence

The capsule observes IP addresses, DNS names requested by callers, socket peer
addresses, transient packet payloads, and DHCP lease data. It keeps this state
in memory only and does not write packet captures, DNS history, socket history,
or lease history to persistent storage.
