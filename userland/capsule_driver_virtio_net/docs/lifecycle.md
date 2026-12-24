# capsule_driver_virtio_net: lifecycle and failures

How the capsule starts and runs, how it fails, and what it implements today.

## Runtime lifecycle

The capsule claims the virtio NIC, maps its registers, turns INTx off, resets
the device (status 0, read back by the clock, on either transport), negotiates, draws a station address, maps the RX/TX virtqueues,
enables the queues, only then turns Bus Master on, and serves
raw-frame IPC. Transmit never waits: a frame is queued and answered, and
buffers come back, wiped, at the next send or receive poll. Teardown resets the device, then releases
the claim; the broker clears Bus Master before it frees any grant, and the
driver unmaps nothing itself.

Whenever the function presents the virtio 1.0 structures (a transitional NIC
does too), it is driven over them, through the shared transport in
`userland/nonos_virtio`, with VERSION_1 negotiated, ACCESS_PLATFORM whenever the
device offers it, and a 12-byte net header. A transitional function keeps its
legacy registers when it lacks a usable structure; a modern-only one is refused. Both transports take a 256-entry ring
and nothing else: the grant and the ring offsets are sized for it, and a legacy
device cannot be told a smaller ring, so any other QueueNumMax is refused.

## Failure model

Setup failure releases the claim, which takes every grant with it. Bring-up is
tried a bounded number of times with a sleep between tries
(`nonos_libc::bring_up`); the capsule exits 2 when no NIC is present and 6 when
one is present but never comes up. A received frame longer than 1514 bytes, or
an entry naming no buffer, is dropped and its buffer recycled; it takes no
place in an `OP_RX_BATCH` reply, and a pass that found only such entries
answers that nothing is waiting. A transmit ring
that stays full for two seconds with the link up is a stopped device: the
capsule logs `transmit stalled`, resets and releases it, and brings it up again
with the same station address (init restarts no driver); one that stalls
again without completing a frame is reset after a wait that doubles, up to a
minute, and logged once per step. The link, asked every second by net.core,
is said on the console for the first answer and each change: `virtio-net:
link up`, or `virtio-net: link down: the host reports no link on this network
device`; a device that reports no link status is up. Every wait is by the uptime clock. Empty RX
is non-fatal. Protocol parsing never enters this driver.

## Current implemented surface

- Legacy and virtio 1.0 (modern) PCI transports, chosen per function.
- Initializes RX/TX queues.
- Validates queue physical addresses.
- Draws a station address per bring-up and reports it; the MAC of the device is never taken.
- Serves link, MAC, RX, RX batch and TX operations over IPC.
- Keeps protocol parsing above the driver boundary.
