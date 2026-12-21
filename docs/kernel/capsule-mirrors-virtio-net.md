# Capsule mirrors: virtio-net

The virtio-net mirror, which besides embedding and spawning the driver carries a kernel client for its endpoint and the lab card driver; part of [Capsule mirrors](capsule-mirrors.md) in [The kernel](README.md).

The spawn, feature and requested capabilities are in [Driver mirrors](capsule-mirrors-drivers.md#network-drivers). The folder note states the scope: embed, spawn, and a thin IPC client for the endpoint of the capsule; the kernel does not touch the device and implements no network policy ([`src/hardware/virtio_net_capsule/mod.rs:17-22`](../../src/hardware/virtio_net_capsule/mod.rs#L17-L22 "verbatim transport")). The module exports `healthcheck`, `link_status`, `mac_address`, `rx_packet` and `tx_packet` ([`src/hardware/virtio_net_capsule/mod.rs:34`](../../src/hardware/virtio_net_capsule/mod.rs#L34 "healthcheck")).

## Files

| File | What it does |
|---|---|
| `state.rs` | The liveness record of the uplink driver; the transport reads it for each round trip ([`src/hardware/virtio_net_capsule/state.rs:21-29`](../../src/hardware/virtio_net_capsule/state.rs#L21-L29 "shared_state")). |
| `protocol/mod.rs` | Re-exports the codec, the frame limits and the op codes to the client ([`src/hardware/virtio_net_capsule/protocol/mod.rs:24-26`](../../src/hardware/virtio_net_capsule/protocol/mod.rs#L24-L26 "encode_request")). |
| `client/mod.rs` | Declares one file per call and re-exports the five calls and the reply inbox ([`src/hardware/virtio_net_capsule/client/mod.rs:30-36`](../../src/hardware/virtio_net_capsule/client/mod.rs#L30-L36 "REPLY_INBOX")). |
| `capability.rs` | `gate_call`: the caller must have a pid and hold `CAP_DRIVER` ([`src/hardware/virtio_net_capsule/capability.rs:25-34`](../../src/hardware/virtio_net_capsule/capability.rs#L25-L34 "CAP_DRIVER")). |
| `protocol/header.rs` | Wire constants shared with the userland driver ([`src/hardware/virtio_net_capsule/protocol/header.rs:17-20`](../../src/hardware/virtio_net_capsule/protocol/header.rs#L17-L20 "ProtocolMismatch")). |
| `protocol/ops.rs` | The five op codes ([`src/hardware/virtio_net_capsule/protocol/ops.rs:21-25`](../../src/hardware/virtio_net_capsule/protocol/ops.rs#L21-L25 "OP_RX_PACKET")). |
| `protocol/codec.rs` | Request encoding and version 1 response decoding through the lifecycle transport ([`src/hardware/virtio_net_capsule/protocol/codec.rs:24-35`](../../src/hardware/virtio_net_capsule/protocol/codec.rs#L24-L35 "decode_v1_response")). |
| `client/transport.rs` | The reply inbox, the sender name and the lock around each round trip ([`src/hardware/virtio_net_capsule/client/transport.rs:32-35`](../../src/hardware/virtio_net_capsule/client/transport.rs#L32-L35 "TRANSPORT_LOCK")). |
| `client/seq.rs` | The request id counter, starting at 1 ([`src/hardware/virtio_net_capsule/client/seq.rs:24-28`](../../src/hardware/virtio_net_capsule/client/seq.rs#L24-L28 "next_request_id")). |
| `client/status_map.rs` | The map from the status the capsule returns to `DriverNetError` ([`src/hardware/virtio_net_capsule/client/status_map.rs:29-37`](../../src/hardware/virtio_net_capsule/client/status_map.rs#L29-L37 "lift")). |
| `error.rs` | `DriverNetError` ([`src/hardware/virtio_net_capsule/error.rs:22-34`](../../src/hardware/virtio_net_capsule/error.rs#L22-L34 "DriverNetError")). |
| `lab.rs`, `lab/` | The second driver for the lab card ([`src/hardware/virtio_net_capsule/lab.rs:16-26`](../../src/hardware/virtio_net_capsule/lab.rs#L16-L26 "lab card")). |

## Wire form

| Constant | Value |
|---|---|
| `MAGIC` | `0x4E4E_4554`, the bytes "NNET" ([`src/hardware/virtio_net_capsule/protocol/header.rs:22`](../../src/hardware/virtio_net_capsule/protocol/header.rs#L22 "MAGIC")) |
| `VERSION` | 1 ([`src/hardware/virtio_net_capsule/protocol/header.rs:23`](../../src/hardware/virtio_net_capsule/protocol/header.rs#L23 "VERSION")) |
| `MAC_LEN` | 6 bytes ([`src/hardware/virtio_net_capsule/protocol/header.rs:25`](../../src/hardware/virtio_net_capsule/protocol/header.rs#L25 "MAC_LEN")) |
| `ETH_HEADER_LEN`, `MTU` | 14 bytes and 1500 bytes ([`src/hardware/virtio_net_capsule/protocol/header.rs:26-27`](../../src/hardware/virtio_net_capsule/protocol/header.rs#L26-L27 "MTU")) |
| `MIN_ETHERNET_FRAME` | 60 bytes ([`src/hardware/virtio_net_capsule/protocol/header.rs:28`](../../src/hardware/virtio_net_capsule/protocol/header.rs#L28 "MIN_ETHERNET_FRAME")) |
| `MAX_ETHERNET_FRAME`, `MAX_TX_PAYLOAD_BYTES` | MTU plus header, 1514 bytes ([`src/hardware/virtio_net_capsule/protocol/header.rs:29-30`](../../src/hardware/virtio_net_capsule/protocol/header.rs#L29-L30 "MAX_TX_PAYLOAD_BYTES")) |
| `MAX_PAYLOAD_BYTES` | 1514 plus 32, 1546 bytes, the largest response ([`src/hardware/virtio_net_capsule/protocol/header.rs:32-34`](../../src/hardware/virtio_net_capsule/protocol/header.rs#L32-L34 "MAX_PAYLOAD_BYTES")) |

## Calls

Every call first passes `gate_call`, takes the next request id, encodes its op with an empty body or the frame, and makes one round trip ([`src/hardware/virtio_net_capsule/client/healthcheck.rs:28-33`](../../src/hardware/virtio_net_capsule/client/healthcheck.rs#L28-L33 "round_trip")).

| Function | Op | Result |
|---|---|---|
| `healthcheck` | 1 | `Ok` only when the round trip completes with status 0, else `DeviceFailure` ([`src/hardware/virtio_net_capsule/client/healthcheck.rs:34-37`](../../src/hardware/virtio_net_capsule/client/healthcheck.rs#L34-L37 "DeviceFailure")) |
| `link_status` | 2 | true when the first body byte is not 0; an empty body is `ProtocolMismatch` ([`src/hardware/virtio_net_capsule/client/link_status.rs:38-41`](../../src/hardware/virtio_net_capsule/client/link_status.rs#L38-L41 "ProtocolMismatch")) |
| `mac_address` | 3 | the first 6 bytes of the body; a shorter body is `ProtocolMismatch` ([`src/hardware/virtio_net_capsule/client/mac_address.rs:38-43`](../../src/hardware/virtio_net_capsule/client/mac_address.rs#L38-L43 "MAC_LEN")) |
| `tx_packet` | 4 | refuses a frame under 60 bytes with `InvalidArgument` and over 1514 bytes with `OversizedRequest` before the round trip ([`src/hardware/virtio_net_capsule/client/tx_packet.rs:33-38`](../../src/hardware/virtio_net_capsule/client/tx_packet.rs#L33-L38 "OversizedRequest")) |
| `rx_packet` | 5 | a 4 byte little-endian length, then that many frame bytes; a body shorter than either is `ProtocolMismatch` ([`src/hardware/virtio_net_capsule/client/rx_packet.rs:42-53`](../../src/hardware/virtio_net_capsule/client/rx_packet.rs#L42-L53 "from_le_bytes")) |

A status that is not 0 goes through `lift`:

| Status | Error |
|---|---|
| -22 | `InvalidArgument` ([`src/hardware/virtio_net_capsule/client/status_map.rs:24`](../../src/hardware/virtio_net_capsule/client/status_map.rs#L24 "E_INVAL")) |
| -5 | `DeviceFailure` ([`src/hardware/virtio_net_capsule/client/status_map.rs:25`](../../src/hardware/virtio_net_capsule/client/status_map.rs#L25 "E_IO")) |
| -11 | `RxQueueEmpty`, since receive does not block ([`src/hardware/virtio_net_capsule/client/status_map.rs:26`](../../src/hardware/virtio_net_capsule/client/status_map.rs#L26 "E_AGAIN"), [`src/hardware/virtio_net_capsule/client/status_map.rs:33`](../../src/hardware/virtio_net_capsule/client/status_map.rs#L33 "RxQueueEmpty")) |
| -90 | `OversizedRequest` ([`src/hardware/virtio_net_capsule/client/status_map.rs:27`](../../src/hardware/virtio_net_capsule/client/status_map.rs#L27 "E_MSGSIZE")) |
| any other | `DeviceFailure` ([`src/hardware/virtio_net_capsule/client/status_map.rs:35`](../../src/hardware/virtio_net_capsule/client/status_map.rs#L35 "DeviceFailure")) |

`RxQueueEmpty` is kept apart from `DeviceFailure` so a caller can poll without reading the empty case as an error ([`src/hardware/virtio_net_capsule/error.rs:17-20`](../../src/hardware/virtio_net_capsule/error.rs#L17-L20 "RxQueueEmpty")).

## Transport

Requests go out under the sender name `kernel.driver_virtio_net`, and replies come back to `endpoint.4294967305`, the inbox the spawn also names as its reply inbox ([`src/hardware/virtio_net_capsule/client/transport.rs:29-33`](../../src/hardware/virtio_net_capsule/client/transport.rs#L29-L33 "SENDER_NAME"), [`src/hardware/virtio_net_capsule/spawn.rs:23`](../../src/hardware/virtio_net_capsule/spawn.rs#L23 "REPLY_INBOX")). `round_trip` holds `TRANSPORT_LOCK` through `lock_yielding`, so one request is in flight at a time, and passes the liveness record of the driver to the shared transport ([`src/hardware/virtio_net_capsule/client/transport.rs:42-57`](../../src/hardware/virtio_net_capsule/client/transport.rs#L42-L57 "lock_yielding")). Transport errors map one to one onto `Dead`, `Stale`, `TransportFailure` and `ProtocolMismatch` ([`src/hardware/virtio_net_capsule/client/transport.rs:59-66`](../../src/hardware/virtio_net_capsule/client/transport.rs#L59-L66 "map_err")).

## The lab card driver

A lab build runs a second virtio-net driver for the lab card: the same signed capsule under the instance endpoints its manifest declares, with its own liveness ([`src/hardware/virtio_net_capsule/lab.rs:16-18`](../../src/hardware/virtio_net_capsule/lab.rs#L16-L18 "lab card")). Its scope row admits only the card at the PCI location the kernel was built with, and with nothing there its claims are refused and it exits ([`src/hardware/virtio_net_capsule/lab.rs:21-25`](../../src/hardware/virtio_net_capsule/lab.rs#L21-L25 "location")).

| Item | Value |
|---|---|
| Service and ports | `driver.virtio_net1` on 4262, replies on 4263 to `endpoint.driver.virtio_net1.reply` ([`src/hardware/virtio_net_capsule/lab/driver.rs:31-34`](../../src/hardware/virtio_net_capsule/lab/driver.rs#L31-L34 "driver.virtio_net1")) |
| Requested capabilities | IPC, Memory, serial Debug, Driver, DeviceEnum, Mmio, Dma, Pio, as the uplink driver ([`src/hardware/virtio_net_capsule/lab/driver.rs:58-65`](../../src/hardware/virtio_net_capsule/lab/driver.rs#L58-L65 "requested_caps")) |
| Liveness | its own `CapsuleState`, read through `lab_state` ([`src/hardware/virtio_net_capsule/lab/driver.rs:37`](../../src/hardware/virtio_net_capsule/lab/driver.rs#L37 "CapsuleState"), [`src/hardware/virtio_net_capsule/lab/driver.rs:73-75`](../../src/hardware/virtio_net_capsule/lab/driver.rs#L73-L75 "lab_state")) |
| Spawned when | right after the uplink driver, in a kernel built with `nonos-lab-raw-net`, once the inventory has a virtio-net device ([`src/userspace/init/spawn_plan/drivers_virtio_display/net.rs:24`](../../src/userspace/init/spawn_plan/drivers_virtio_display/net.rs#L24 "NetworkVirtio"), [`src/userspace/init/spawn_plan/drivers_virtio_display/net.rs:33-46`](../../src/userspace/init/spawn_plan/drivers_virtio_display/net.rs#L33-L46 "nonos-lab-raw-net")) |
| Reached by | `net.raw` alone ([`src/services/registry/nics.rs:71`](../../src/services/registry/nics.rs#L71 "driver.virtio_net1"), [`src/services/registry/held_cards.rs:56`](../../src/services/registry/held_cards.rs#L56 "LAB_CARD")) |

Before it spawns, the driver writes a `[LAB] card` line with the card location, the lab address and the lab networks ([`src/hardware/virtio_net_capsule/lab/driver.rs:41-45`](../../src/hardware/virtio_net_capsule/lab/driver.rs#L41-L45 "[LAB] card")). `location` writes the PCI location as `segment:bus:device.function` in hex, 12 bytes such as `0000:00:04.0` ([`src/hardware/virtio_net_capsule/lab/location.rs:18-19`](../../src/hardware/virtio_net_capsule/lab/location.rs#L18-L19 "location")).
