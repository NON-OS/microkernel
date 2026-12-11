# IPC services

A [capsule](../overview/glossary-boot-root-record.md#capsule) finds a system service by name, the kernel decides whether it may send there, and each service frames its messages in a fixed binary layout; all three are set out below.

## Finding a service and calling it

A service is a capsule that registered a name on a port, its service [endpoint](../overview/glossary-dma-pool.md#endpoint). A client never needs the port number in advance:

1. `mk_service_lookup` sends the name to the kernel and gets back the port and the pid that owns it ([`userland/libc/src/ipc/lookup.rs:25-36`](../../userland/libc/src/ipc/lookup.rs#L25-L36 "mk_service_lookup"), `mk_service_lookup`).
2. `mk_ipc_call` sends the request and waits for the reply ([`userland/libc/src/ipc/call.rs:20-44`](../../userland/libc/src/ipc/call.rs#L20-L44 "mk_ipc_call"), `mk_ipc_call_timeout`).
3. The service reads requests with `mk_ipc_recv`, or `mk_ipc_recv_from` when it wants the kernel-recorded sender pid, and answers with `mk_ipc_reply` or `mk_ipc_send_to_pid`.

```mermaid
sequenceDiagram
  participant C as client capsule
  participant K as kernel
  participant S as service capsule
  C->>K: mk_service_lookup
  K-->>C: port and pid
  C->>K: mk_ipc_call
  K->>S: request and sender pid
  S->>K: mk_ipc_reply
  K-->>C: reply
```

What the kernel does on a call ([`src/syscall/microkernel/ipc/call/sys_ipc_call.rs:33-79`](../../src/syscall/microkernel/ipc/call/sys_ipc_call.rs#L33-L79 "sys_ipc_call"), `sys_ipc_call`):

- The reply buffer must hold 1 byte to 1 MiB, the kernel `MAX_MESSAGE_SIZE` ([`src/ipc/nonos_channel/limits.rs:26`](../../src/ipc/nonos_channel/limits.rs#L26 "MAX_MESSAGE_SIZE"), `MAX_MESSAGE_SIZE`).
- Each call carries a fresh [correlation token](../overview/glossary-claim-epoch.md#correlation-token), never zero. Only a reply with that token completes the call, so a message forged with a plain send cannot pose as the answer ([`src/syscall/microkernel/ipc/call/sys_ipc_call.rs:30-42`](../../src/syscall/microkernel/ipc/call/sys_ipc_call.rs#L30-L42 "next_call_token"), `next_call_token`).
- A timeout of 0 means 5000 ms ([`src/syscall/microkernel/ipc/call/token.rs:31`](../../src/syscall/microkernel/ipc/call/token.rs#L31 "next_call_token"), `timeout_ms`).

A service should not trust a pid written inside a message. The kernel records who sent each message, and a receiver compares that with the pid `mk_service_lookup` reports for the service it expects ([`userland/nonos_service/src/lookup.rs:25-30`](../../userland/nonos_service/src/lookup.rs#L25-L30 "owner"), `raw`).

## Who may send

Every send is checked against the [capability word](../overview/glossary-boot-root-record.md#capability-word) of the caller. The caller must hold every bit the endpoint requires. A name nobody registered and an endpoint with no stated requirement are refused outright, and a caller short of a bit is refused ([`src/syscall/microkernel/ipc/send_caps.rs:40-67`](../../src/syscall/microkernel/ipc/send_caps.rs#L40-L67 "caller_satisfies_endpoint"), `caller_satisfies_endpoint`). The refusal also builds a `[CAP-DENY]` line naming the bits needed and the bits held, but it goes to the kernel structured log, whose log manager nothing installs in this release, so the line is dropped ([Logging](../kernel/logging.md#the-structured-log-and-the-debug-ring)). A service endpoint requires IPC. The eleven network services, `net.core`, `net.l2`, `net.ip`, `net.udp`, `net.tcp`, `net.dns`, `net.dhcp.client`, `net.sockets`, `net.nym`, `net.anon` and `net.socks5`, require Network as well ([`src/services/registry/policy.rs:26-45`](../../src/services/registry/policy.rs#L26-L45 "NETWORK_SERVICES"), `NETWORK_SERVICES`).

Two kernel lists go further, whatever bits a sender holds. A driver endpoint in `HELD` is a [held endpoint](../overview/glossary-hardware-broker.md#held-endpoint): it takes messages only from the services that drive it. `PEERS`, the [peer list](../overview/glossary-peer-list.md#peer-list), holds one capsule, `shield_prover`, and lets it send only to `shield.core` ([`src/services/registry/peers_check.rs:58-65`](../../src/services/registry/peers_check.rs#L58-L65 "caller_may_reach"), `caller_may_reach`). [IPC](../kernel/ipc.md#who-may-send-to-whom) lists both.

A service may add its own rules on top, and several do; the sections below say which.

## The common header

Most services frame each message with the same 20-byte header, all fields little-endian, followed by the payload. This is the `vfs_pool` decoder ([`userland/capsule_vfs/src/protocol/decode.rs:27-50`](../../userland/capsule_vfs/src/protocol/decode.rs#L27-L50 "decode_request"), `decode_request`):

| Bytes | Field |
|---|---|
| 0 to 3 | magic, one per service |
| 4 to 5 | version, 1 |
| 6 to 7 | operation |
| 8 to 9 | flags |
| 10 to 11 | reserved, zero |
| 12 to 15 | request id, echoed in the reply |
| 16 to 19 | payload length |

A reply carries the same header, and its payload starts with a signed 32-bit status, 0 or a negative errno ([`userland/capsule_vfs/src/protocol/encode.rs:21-33`](../../userland/capsule_vfs/src/protocol/encode.rs#L21-L33 "encode_response"), `encode_response`). The keyring and the [policy store](../overview/glossary-peer-list.md#policy-store) use shorter headers of their own, described below. The kernel side of the wire, the calls, the envelope and the limits, is in [ABI: IPC](../abi/ipc.md).

## The services

| Service name | Port | Capsule | Magic |
|---|---|---|---|
| `vfs_pool` | 4104 | `capsule_vfs` | `0x4E4F5646` |
| `keyring` | 4098 | `capsule_keyring` | none, 8-byte header |
| `policy` | 4108 | `capsule_policy` | none, 12-byte header |
| `audio.server` | 4872 | `capsule_audio` | `0x4E415544` |
| `clipboard` | 4414 | `capsule_clipboard` | `0x43424930` |
| `compositor` | 4310 | `compositor` | `0x4E434D50` |
| `wm` | 4330 | `capsule_wm` | `0x4E574D50` |
| `input_router` | 4320 | `capsule_input_router` | `0x4E495253` |
| `net.core` | 4480 | `capsule_net_core` | one per protocol family |
| `net.sockets` | 4460 | `capsule_net_sockets` | `0x4E534B54` |
| `toolkit` | 4610 | `toolkit` | `0x4E4F544B` |

The ports are the service endpoints in each capsule `Capsule.mk`, as collected in `tools/nix/capsules.json`. Each capsule also owns a [reply inbox](../overview/glossary-peer-list.md#reply-inbox) on the next port.

### vfs_pool

The [file store](../overview/glossary-dma-pool.md#file-store), which holds in its own memory every file the desktop and its apps see. Operations 1 to 26: open, close, read, write, stat, list, health check, mkdir, unlink, rename, rmdir, copy, truncate, usage, chmod, seek, persist, remove, status, install and uninstall on the [package store](../overview/glossary-linux-personality.md#package-store), directory stat, the touch of the journal and list, search, and a generation counter that moves on every attempt to change the file store, so a client reads eight bytes instead of listing a directory ([`userland/capsule_vfs/src/protocol/types.rs:47-74`](../../userland/capsule_vfs/src/protocol/types.rs#L47-L74 "OP_GENERATION"), `OP_GENERATION`). A path is at most 256 bytes and a payload at most 64 KiB ([`userland/capsule_vfs/src/protocol/types.rs:95-103`](../../userland/capsule_vfs/src/protocol/types.rs#L95-L103 "MAX_PAYLOAD_BYTES"), `MAX_PAYLOAD_BYTES`).

It answers only a sender the kernel says holds FileSystem, asking the kernel on every request, plus the client of the kernel itself, which arrives as sender 0; anything else gets `EACCES` ([`userland/capsule_vfs/src/server/fs_gate.rs:41-50`](../../userland/capsule_vfs/src/server/fs_gate.rs#L41-L50 "EACCES"), `refusal`; [`userland/capsule_vfs/src/server/fs_gate/rule.rs:28-30`](../../userland/capsule_vfs/src/server/fs_gate/rule.rs#L28-L30 "allows"), `allows`).

### keyring

Keys and wallets. The request header is 8 bytes: a 32-bit sequence number, a 16-bit operation and two bytes the decoder does not read ([`userland/capsule_keyring/src/protocol/decode.rs:19-26`](../../userland/capsule_keyring/src/protocol/decode.rs#L19-L26 "decode_request"), `decode_request`). The reply is the sequence number, a 32-bit status and the payload ([`userland/capsule_keyring/src/protocol/encode.rs:21-27`](../../userland/capsule_keyring/src/protocol/encode.rs#L21-L27 "encode_response"), `encode_response`). There are 29 operations, from store, retrieve and delete through wallet generation and transaction signing, and the build fails if two share a code ([`userland/capsule_keyring/src/protocol/ops.rs:29-74`](../../userland/capsule_keyring/src/protocol/ops.rs#L29-L74 "all_distinct"), `all_distinct`).

A key operation names the pid of the holder of the key in the payload, and the keyring accepts it only when it equals the pid the kernel attributes to the message; a kernel-internal message with sender 0 is refused ([`userland/capsule_keyring/src/server/caller.rs:22-30`](../../userland/capsule_keyring/src/server/caller.rs#L22-L30 "resolve_caller"), `resolve_caller`). Inside the kernel, its own keyring client also requires the Keyring capability of the calling process ([`src/security/keyring_capsule/capability.rs:35-39`](../../src/security/keyring_capsule/capability.rs#L35-L39 "CAP_KEYRING"), `CAP_KEYRING`).

### policy

The system settings store. The header is 12 bytes: a 16-bit operation, a 32-bit field number, a kind byte, a zero byte, a 16-bit status and a 16-bit payload length ([`userland/policy_proto/src/hdr.rs:17-49`](../../userland/policy_proto/src/hdr.rs#L17-L49 "HDR_LEN"), `HDR_LEN`). The service answers get 1 and set 2. The protocol also numbers status 3, a request for the kernel hardening record ([`userland/policy_proto/src/ops.rs:25`](../../userland/policy_proto/src/ops.rs#L25 "OP_STATUS"), `OP_STATUS`), but the policy capsule answers it as it answers any operation it does not serve, with `E_INVAL` (`userland/capsule_policy/src/server/serve.rs:43-47`, `handle_get`). The kind of a field is bool, u8, i8, string, bytes or a 64-bit set ([`userland/policy_proto/src/kind.rs:23-26`](../../userland/policy_proto/src/kind.rs#L23-L26 "KIND_U64"), `KIND_U64`).

Any sender with IPC may read. Until the service has put back what an earlier boot kept, a read of `Persistent` or of a kept field gets `E_NOT_READY` (94) instead of the default the store holds until then, and the caller asks again (`userland/capsule_policy/src/restore/awaits.rs`, `userland/capsule_policy/src/server/handle_get.rs`). Only the Settings app, its window instances `app.settings.1` and `app.settings.2`, and the first-boot setup wizard may write; any other sender gets `E_ACCES` ([`userland/capsule_policy/src/server/handle_set.rs:19-41`](../../userland/capsule_policy/src/server/handle_set.rs#L19-L41 "E_ACCES"), `SETTERS`). One field is the default network: Nym 0, Tor 1, Direct 2 ([`userland/policy_proto/src/route.rs:35-40`](../../userland/policy_proto/src/route.rs#L35-L40 "ROUTE_LABELS"), `ROUTE_LABELS`). The browser, the Terminal and the wallet read it. Downloads for an install, a Qwen model or a Linux package, do not: they take [Tor](../overview/glossary-stark-proof.md#tor-network) ([`userland/nonos_route_link/src/chosen.rs:46-49`](../../userland/nonos_route_link/src/chosen.rs#L46-L49 "for_installs"), `for_installs`). The comment at the top of `userland/policy_proto/src/route.rs`, which says the model fetcher reads the field and package installs cross the mixnet, is older than that code.

### audio.server

The mixer in front of the HD Audio driver. It uses the common header with magic `NAUD` ([`userland/audio_proto/src/header.rs:21-24`](../../userland/audio_proto/src/header.rs#L21-L24 "MAGIC"), `MAGIC`). Operations: play tone 1, play PCM 2, stop 3, stream open 4, feed PCM 5, pause 6, close 7, resume 8 ([`userland/audio_proto/src/ops.rs:26-30`](../../userland/audio_proto/src/ops.rs#L26-L30 "OP_RESUME"), `OP_RESUME`), output status 9 ([`userland/audio_proto/src/output.rs:28`](../../userland/audio_proto/src/output.rs#L28 "OP_OUTPUT_STATUS"), `OP_OUTPUT_STATUS`) and set volume 10 ([`userland/audio_proto/src/volume.rs:36`](../../userland/audio_proto/src/volume.rs#L36 "OP_SET_VOLUME"), `OP_SET_VOLUME`).

### clipboard

Operations: health check 1, copy 2, paste 3, clear 6, generation 8 and clear-if 9; history list 4, history get 5 and set idle timeout 7 are retired and answered `E_BAD_OP` ([`userland/capsule_clipboard/src/protocol/ops.rs:33-35`](../../userland/capsule_clipboard/src/protocol/ops.rs#L33-L35 "E_BAD_OP"), `RETIRED_OPS`). It keeps one entry of each content type, a copy replacing and wiping the earlier one, at most 16 entries and 256 KiB in all, 64 KiB per entry, and clears itself after 10 minutes idle ([`userland/capsule_clipboard/src/protocol/limits.rs:22`](../../userland/capsule_clipboard/src/protocol/limits.rs#L22 "DEFAULT_IDLE_TIMEOUT_MS"), `DEFAULT_IDLE_TIMEOUT_MS`). The capsule holds no Debug capability, so it cannot write to the kernel log ([`userland/capsule_clipboard/Capsule.mk:13-16`](../../userland/capsule_clipboard/Capsule.mk#L13-L16 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`).

### compositor, wm and input_router

The three desktop services share the common header.

- `compositor` (magic `NCMP`): health check, scene submit, damage commit, focus set, input subscribe, cursor update, scene remove and display info, 1 to 8, then the display, capture and accessibility ops to 23, and cursor shape, 24: the shape of the pointer over one of the surfaces of the caller itself, a resize arrow over a window edge, or its say withdrawn with code 255 (`CURSOR_WITHDRAW`) so the surface under it decides again. The pointer takes the shape of the topmost surface under it that has a say; the shell chrome asks for the arrow over its own pixels and withdraws over its transparent ones (`userland/compositor/src/protocol/ops.rs`, `OP_CURSOR_SHAPE`; `userland/capsule_desktop_shell/src/server/pointer_shape.rs`). Its receive buffer holds a payload of at most 256 bytes ([`userland/compositor/src/protocol/limits.rs:17`](../../userland/compositor/src/protocol/limits.rs#L17 "IPC_PAYLOAD_MAX"), `IPC_PAYLOAD_MAX`), and the frame length must match the header exactly ([`userland/compositor/src/protocol/decode.rs:48-55`](../../userland/compositor/src/protocol/decode.rs#L48-L55 "payload_len"), `payload_len`).
- `wm` (magic `NWMP`): window open, close, move, resize, focus, raise, minimize, restore and maximize, lifecycle subscribe, the topmost and focus queries, focus routing, and place (origin and size in one request, for a drag of the left or top edge), 1 to 15 (`userland/capsule_wm/src/protocol/ops.rs`, `OP_WINDOW_PLACE`). Lifecycle notices go out under a second magic, `NWMV` ([`userland/capsule_wm/src/protocol/notify.rs:21`](../../userland/capsule_wm/src/protocol/notify.rs#L21 "NOTIFY_MAGIC"), `NOTIFY_MAGIC`). The layout is pinned in `abi/wire.toml` as `[wm.notify_v1]`. Kinds 0 to 3 (opened, closed, full screen, focused) go to lifecycle subscribers. Kind 4 goes only to a window owner, when that window takes the keyboard (`x` 1) or loses it (`x` 0), so no app learns which other app is in front (`userland/capsule_wm/src/server/keys_notify.rs`, `tell_owners`). An app believes it only from the pid of the WM (`userland/app_skeleton/src/runner/inbox/keys.rs`).
- `input_router` (magic `NIRS`): health check, subscribe, grab request and grab release ([`userland/capsule_input_router/src/protocol/ops.rs:20-23`](../../userland/capsule_input_router/src/protocol/ops.rs#L20-L23 "OP_GRAB_RELEASE"), `OP_GRAB_RELEASE`), the idle inhibit any client may hold (`OP_IDLE_INHIBIT`, 0x0007), and two one-way notices it takes from the compositor alone: the holder of the trusted band (`OP_TRUSTED_HOLD`) and the display size (`OP_DISPLAY_SIZE`), on which it places the pointer. Input it delivers carries the magic `NINP` ([`userland/capsule_input_router/src/protocol/delivery.rs:23`](../../userland/capsule_input_router/src/protocol/delivery.rs#L23 "DELIVERY_MAGIC"), `DELIVERY_MAGIC`).

### toolkit

The theme and component service, built from `userland/toolkit` with magic `NOTK` ([`userland/toolkit/src/protocol/header.rs:19`](../../userland/toolkit/src/protocol/header.rs#L19 "MAGIC"), `MAGIC`). Operations: health check 0, theme apply 1, animation tick 2, component render 3 and theme get 4; anything else gets `E_BAD_OP` ([`userland/toolkit/src/server/dispatch.rs:24-26`](../../userland/toolkit/src/server/dispatch.rs#L24-L26 "E_BAD_OP"), `dispatch`). Theme get answers with the background, surface, accent, text and border colours and the revision of the theme, 24 bytes ([`userland/toolkit/src/server/dispatch.rs:24-26`](../../userland/toolkit/src/server/dispatch.rs#L24-L26 "E_BAD_OP"), `theme_get`).

No app calls it to draw or to learn the theme. Each app reads the chosen theme from the `policy` store itself, at most once a second, and works its colours out in its own process ([`userland/app_skeleton/src/runner/theme_follow.rs:45-65`](../../userland/app_skeleton/src/runner/theme_follow.rs#L45-L65 "follow"), `follow`); the desktop shell does the same in its own loop. An app built on `nonos_app_skeleton` still looks the service up at start and waits for it ([`userland/app_skeleton/src/discover/require.rs:24-28`](../../userland/app_skeleton/src/discover/require.rs#L24-L28 "require_peers"), `require_peers`).

### net.core

The network stack of the desktop image, whose `microkernel-desktop-base` feature set in `Cargo.toml` turns on `nonos-capsule-net-core`. With that feature the separate `net.l2`, `net.ip`, `net.udp`, `net.tcp`, `net.dns`, `net.dhcp.client` and `net.ntp.client` capsules are not started ([`src/userspace/init/spawn_plan/network/mod.rs:22-40`](../../src/userspace/init/spawn_plan/network/mod.rs#L22-L40 "spawn_core"), `spawn_tcp`). It routes each request by its magic, and operation 1 is a health check under any magic ([`userland/capsule_net_core/src/server/runner/dispatch.rs:30-44`](../../userland/capsule_net_core/src/server/runner/dispatch.rs#L30-L44 "dispatch"), `dispatch`):

| Family | Magic | Operations |
|---|---|---|
| TCP | `0x4E544350` | connect 3, send 5, recv 6, close 7, state 9, poll 10 |
| UDP | `0x4E554450` | bind 2, unbind 3, send 4, recv 5 |
| DNS | `0x4E444E53` | resolve A 2 |
| DHCP | `0x4E444843` | lease status 3 |
| IP | `0x4E495034` | send packet 4, poll packet 5 |

At start it also registers `net.tcp` on 4476, `net.udp` on 4472, `net.dhcp.client` on 4474, `net.dns` on 4478 and `net.ip` on 4479, so a client that looks up those names reaches it ([`userland/capsule_net_core/src/register.rs:28-38`](../../userland/capsule_net_core/src/register.rs#L28-L38 "PORT_TCP"), `PORT_TCP`). Every one of these names needs Network as well as IPC.

`net.sockets` offers a socket interface: health check 1, socket 2 through set option 11, connect by host name 12, readiness poll 13 and non-blocking connect 14 ([`userland/capsule_net_sockets/src/protocol/ops.rs:41-56`](../../userland/capsule_net_sockets/src/protocol/ops.rs#L41-L56 "OP_CONNECT_NB"), `OP_CONNECT_NB`). A socket is a plain stream (kind 1), a datagram socket (kind 2) or a mixnet socket (kind 3), chosen by the client when it opens it ([`userland/capsule_net_sockets/src/server/handlers/socket.rs:35-46`](../../userland/capsule_net_sockets/src/server/handlers/socket.rs#L35-L46 "Mixnet"), `Mixnet`). The `std` platform layer sends `TcpStream` and `UdpSocket` there. How traffic is routed to Nym, Tor or directly is on [Privacy networks](../using/privacy-network.md).

## Host tests

Proof crates mount these protocol modules on the host. On this commit the flake checks passed `fs_proofs` (367 tests), `compositor_proofs` (68), `wm_proofs` (58), `input_proofs` (96), `audio_proto_proofs` (38), `clipboard_proofs` (3), `policy_proofs` (2), `net_core_proofs` (31) and `service_header_proofs` (16).

## See also

- [ABI: IPC](../abi/ipc.md)
- [IPC in the kernel](../kernel/ipc.md)
- [libc and the Rust runtimes](libc.md)
- [Manifests and capabilities](manifests-and-capabilities.md)
- [Userland](README.md)
