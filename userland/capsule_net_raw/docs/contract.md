# capsule_net_raw: microkernel and interface contracts, authority and lifecycle

This page covers what the capsule asks of the microkernel, the interface it
serves, the authority it holds, what it keeps, and how it runs.

## Microkernel contract

- `CAPSULE_REQUIRED_CAPS := 0xC00000000019`: CoreExec (`0x01`), IPC (`0x08`),
  Memory (`0x10`), RawNetInject (bit 46) and RawNetCapture (bit 47).
  `CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, for the `[CAP-DENY]` line a refused
  caller leaves. The kernel mirror (`src/userspace/capsule_net_raw/spawn.rs`)
  requests CoreExec, IPC, Memory, `serial_debug_cap()`, RawNetInject and
  RawNetCapture.
- service `service:4452:net.raw`, reply `reply:4453:endpoint.net.raw.reply`;
  feature `nonos-capsule-net-raw`, namespace `systems.nonos.net.raw`.
- `CAPSULE_DEV_ONLY := 1`: no release lane signs or enrolls it.
- Syscalls: `MkArgs` (`mk_args`) for the lab at start; `MkIpcRecvFrom` and
  `MkIpcReply` to serve its port; `MkIpcCall` (`mk_ipc_call`,
  `mk_ipc_call_timeout`) to the lab card driver and the compositor;
  `MkServiceLookup` to find both; `MkCapCheck` (`mk_cap_check`) for each
  the bits of the caller; `MkPidAlive` for socket leases; `MkTimeMillis` for leases,
  rates and the neighbour table; `MkDebug` for `[CAP-DENY]`; `MkExit` when the
  heap does not initialise. `userland/net_raw_proofs` (`src/manifest`) holds
  each of these calls against the bits the manifest asks for.

## Interface contract

The wire is `nonos_raw_wire`, shared with every client. Four ops:

| Op | Value | Bits the caller must hold | Body | Reply body |
|---|---|---|---|---|
| `OP_OPEN` | 1 | RawNetInject for `WANT_INJECT` (1), RawNetCapture for `WANT_CAPTURE` (2) | `want` u32 | handle u32 |
| `OP_SEND` | 2 | RawNetInject, checked again on every send | handle u32, then one whole IPv4 packet | none, or one reason byte on `E_REFUSED` |
| `OP_RECV` | 3 | RawNetCapture, checked again on every take | handle u32 | missed u32, then one Ethernet frame |
| `OP_CLOSE` | 4 | none: only the holder of the socket can close it | handle u32 | none |

Statuses (`nonos_raw_wire/src/status.rs`): `E_OK` 0, `E_BAD` -1, `E_PERM` -2,
`E_NO_LAB` -3, `E_FULL` -4, `E_HANDLE` -5, `E_REFUSED` -6, `E_RATE` -7,
`E_AGAIN` -8, `E_IO` -9, `E_INDICATOR` -10. Refusal reasons for `E_REFUSED`:
`REASON_MALFORMED` 1, `REASON_SHAPE` 2, `REASON_SOURCE` 3,
`REASON_DESTINATION` 4, `REASON_PROTOCOL` 5.

## Authority

The kernel withholds RawNetInject and RawNetCapture from every capsule unless
the kernel was built with `nonos-lab-raw-net`
(`src/kernel_core/process_spawn/capsule_spawn/runner/lab_net.rs`), and the
build refuses that feature beside `nonos-release` or `nonos-production`.
`net.raw` holds both bits so that the compositor lights the band raw network
mark for it; it does not use them to reach anything itself. Its clients'
authority is checked by `net.raw` with `MkCapCheck` on each request.

The kernel lets `net.raw` alone send to `driver.virtio_net1`, and `net.raw` is
on the list of no other card, so it cannot reach the card of the person
(`src/services/registry/held_cards.rs`, `LAB_CARD`). The lab card is the
PCI function at `NONOS_LAB_NIC_BDF`, fixed when the kernel is built
(`build_lab_nic.rs`).

## Privacy and persistence

RawNetCapture reads every frame the lab card hears, other hosts' among them.
While any socket is open, the privacy band of the compositor shows the raw network
mark (two arrows, red). The mark is asked for before a socket exists: if the
compositor does not answer that the mark is shown, `OP_OPEN` returns
`E_INDICATOR` and nothing opens. The mark goes out when the last socket closes
or lapses.

Captured frames are kept in memory only, in a ring of the last 128 frames.
Frames are added only while a capturing socket is open. A new socket starts at
the head of the ring and cannot read frames heard before it opened. Frames already
in the ring are not wiped when the last socket closes; they stay in the
the memory of the process until they are overwritten or the process ends. Nothing is
logged or written to storage, apart from the `[CAP-DENY]` line, which names the
the pid of caller, the op and the bits asked.

## Runtime lifecycle

Init spawns `net.raw` after the lab card driver
(`src/userspace/init/spawn_plan/network/spawn_raw.rs`). Its arguments are the address of the lab card and the lab networks, `NONOS_LAB_ADDR` and
`NONOS_LAB_NETS` from the build of the kernel (`lab_args.rs` in the mirror).
`_start` initialises the heap and enters the loop in `userland/capsule_net_raw/src/server/main_loop.rs`:
wait up to 5 ms for a request, answer it, take up to 64 frames from the card
(learning ARP, answering ARP for the lab address, filling the ring), then close
any socket whose holder has ended or that has not been used for 10 s. It does
not exit and is not restarted.

The driver of the lab card is looked up at the first `OP_OPEN`, and its MAC address
read then; the result is kept for the life of the process.
