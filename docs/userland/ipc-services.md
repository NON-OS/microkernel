# IPC services

A [capsule](../overview/glossary-boot-root-record.md#capsule) finds a system service by name, the kernel decides whether it may send there, and each service frames its messages in a fixed binary layout; all three are set out below.

## Finding a service and calling it

A service is a capsule that registered a name on a port, its service [endpoint](../overview/glossary-dma-pool.md#endpoint). A client never needs the port number in advance:

1. `mk_service_lookup` sends the name to the kernel and gets back the port and the pid that owns it ([`userland/libc/src/ipc/lookup.rs:25-36`](../../userland/libc/src/ipc/lookup.rs#L25-L36 "mk_service_lookup"), `mk_service_lookup`).
2. `mk_ipc_call` sends the request and waits for the reply ([`userland/libc/src/ipc/call.rs:20-44`](../../userland/libc/src/ipc/call.rs#L20-L44 "mk_ipc_call"), `mk_ipc_call_timeout`).
3. The service reads requests with `mk_ipc_recv`, or `mk_ipc_recv_from` when it wants the kernel-recorded sender pid, and answers with `mk_ipc_reply` or `mk_ipc_send_to_pid`.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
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
- A timeout of 0 means 5000 ms ([`src/syscall/microkernel/ipc/call/verdict.rs:27`](../../src/syscall/microkernel/ipc/call/verdict.rs#L27 "DEFAULT_MS"), `DEFAULT_MS`; [`verdict.rs:38-40`](../../src/syscall/microkernel/ipc/call/verdict.rs#L38-L40 "wait_ms"), `wait_ms`).

A service should not trust a pid written inside a message. The kernel records who sent each message, and a receiver compares that with the pid `mk_service_lookup` reports for the service it expects ([`userland/nonos_service/src/lookup.rs:25-30`](../../userland/nonos_service/src/lookup.rs#L25-L30 "owner"), `raw`).

## Who may send

Every send is checked against the [capability word](../overview/glossary-boot-root-record.md#capability-word) of the caller. The caller must hold every bit the endpoint requires. A name nobody registered and an endpoint with no stated requirement are refused outright, and a caller short of a bit is refused ([`src/syscall/microkernel/ipc/send_caps.rs:40-67`](../../src/syscall/microkernel/ipc/send_caps.rs#L40-L67 "caller_satisfies_endpoint"), `caller_satisfies_endpoint`). The refusal also builds a `[CAP-DENY]` line naming the bits needed and the bits held, but it goes to the kernel structured log, whose log manager nothing installs in this release, so the line is dropped ([Logging](../kernel/logging.md#the-structured-log-and-the-debug-ring)). A service endpoint requires IPC. The eleven network services, `net.core`, `net.l2`, `net.ip`, `net.udp`, `net.tcp`, `net.dns`, `net.dhcp.client`, `net.sockets`, `net.nym`, `net.anon` and `net.socks5`, require Network as well ([`src/services/registry/policy.rs:26-45`](../../src/services/registry/policy.rs#L26-L45 "NETWORK_SERVICES"), `NETWORK_SERVICES`).

Two kernel lists go further, whatever bits a sender holds. A driver endpoint in `HELD` is a [held endpoint](../overview/glossary-hardware-broker.md#held-endpoint): it takes messages only from the services that drive it. `PEERS`, the [peer list](../overview/glossary-peer-list.md#peer-list), holds one capsule, `shield_prover`, and lets it send only to `shield.core` ([`src/services/registry/peers.rs:30`](../../src/services/registry/peers.rs#L30 "shield_prover"), `PEERS`). A program this machine built is held to `LOCAL_PEERS`, which names `vfs_pool` alone, whatever it is called ([`src/services/registry/peers.rs:36`](../../src/services/registry/peers.rs#L36 "LOCAL_PEERS"), [`src/services/registry/peers_local.rs:37-38`](../../src/services/registry/peers_local.rs#L37-L38 "held_from"), `held_from`); the check is in [`peers_check.rs:58-61`](../../src/services/registry/peers_check.rs#L58-L61 "caller_may_reach"). [IPC](../kernel/ipc.md#who-may-send-to-whom) lists both.

A service may add its own rules on top, and several do; [each service](ipc-services-by-service.md) says which.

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

## Parts

- [Each service: vfs_pool, keyring, policy, audio, clipboard, the window stack, toolkit and net.core](ipc-services-by-service.md)

## Host tests

Proof crates mount these protocol modules on the host. On this commit the flake checks passed `fs_proofs` (367 tests), `compositor_proofs` (68), `wm_proofs` (58), `input_proofs` (96), `audio_proto_proofs` (38), `clipboard_proofs` (3), `policy_proofs` (2), `net_core_proofs` (31) and `service_header_proofs` (16).

## See also

- [ABI: IPC](../abi/ipc.md)
- [IPC in the kernel](../kernel/ipc.md)
- [libc and the Rust runtimes](libc.md)
- [Manifests and capabilities](manifests-and-capabilities.md)
- [Userland](README.md)
