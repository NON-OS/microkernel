# capsule_net_ntp: lifecycle and failures

This page covers what the capsule keeps, its runtime lifecycle, its failure model, and what is implemented today.

## Privacy and persistence

- under Direct the request goes out in the clear. the server and every observer
  on the path see the machine address every 15 minutes. the request
  transmit timestamp is a random word, never the local clock (`src/nonce.rs`).
- nothing is persisted. the serial line `[NTP] SYNC ok unix_ms=<ms>` prints the
  time applied; `[NTP] time sync skipped: <reason>` says why nothing was asked.

## Runtime lifecycle

spawned by the verified path. each turn of the loop asks
`nonos_route_link::direct_refusal()`, which reads the policy store default
network. while the answer is a refusal, `step` (`userland/capsule_net_ntp/src/decide.rs`) logs the reason
once, the RTC time is kept, and the capsule looks again every `ROUTE_CHECK_MS`,
30 s (`sleep_ms`, built on `MkYield`). an unknown or unreadable default counts as
the mixnet and refuses. only once Direct is the default does it look up
`net.udp`, bind its port and run the exchange, then sleep `RESYNC_INTERVAL_MS`,
15 minutes, before the next turn. on a machine set to an anonymous network
nothing of this capsule touches the network. the `microkernel-net-ntp` profile
carries no policy store, so there the default cannot be read and the capsule
never asks a server.

## Failure model

- `sync_once` (`userland/capsule_net_ntp/src/sync.rs`) sends the request, resends every `RESEND_MS`,
  400 ms, and polls `OP_RECV` until a datagram from 162.159.200.1 port 123 passes
  the checks or `EXCHANGE_DEADLINE_MS`, 3000 ms, pass. it then gives up for this
  turn and keeps the RTC time.
- a datagram from any other source, or one that fails the checks, is ignored, so
  one forged packet cannot cancel the exchange.
- a transmit time before 1970 is refused instead of wrapping the clock; the
  kernel then refuses a time outside 2025-01-01 to 2100-01-01.
- under Nym or Tor the exchange never runs and the RTC time is kept.

## Current implemented surface

the route check, the single-server SNTP exchange, the reply validation and the
`MkTimeAdjust` apply. one compiled server, no fallback and no backoff beyond the
fixed 15 minute interval. no served IPC handler.
