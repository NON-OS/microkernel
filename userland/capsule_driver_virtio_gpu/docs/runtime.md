# capsule_driver_virtio_gpu: runtime

How the driver starts and runs, how it fails, what it implements, its wire and state, and its operating rules.

## Runtime lifecycle

Startup discovers a virtio-gpu PCI function (1af4:1050), claims it, turns
memory decode on with its legacy interrupt line off, maps the common, notify
and device structures through the shared transport (`userland/nonos_virtio`),
resets it (status 0, read back by the clock), negotiates features (VERSION_1,
VIRGL and EDID when offered, and ACCESS_PLATFORM whenever offered), allocates
queue DMA, programs control queue 0, and only then turns bus mastering on and
sets DRIVER_OK: a device left live by a dead predecessor may reach memory only
once it reads back reset and its queue is on this grant, and a device refused
at any step never may. It then reads the scanouts, reads the EDID of output 0 when
offered (the wire panel), runs a best-effort virgl render probe that only
logs whether 3D works, and takes every enabled scanout
([`src/display/take.rs`](../src/display/take.rs)): a zeroed DMA surface of the size of the host, a 2D resource
on it, sent whole, set on the scanout and flushed. A probe command that stalls
resets the device; the queue is restarted on the same grant and the outputs
are still taken ([`src/setup/probes.rs`](../src/setup/probes.rs)). It then serves the display wire,
waking at least every 500 ms so the watch of the server sees a silent owner.
Whether the claim is confined to an IOMMU domain is the kernel to enforce at
claim time; the capsule does not guess.

## Failure model

A failed attempt resets the device once its window is mapped and then
releases the claim, which takes every grant with it, whichever step failed;
nothing is unmapped before that. Bring-up is tried a bounded number of times with a sleep between tries
(`nonos_libc::bring_up`); the capsule exits 2 when no virtio-gpu is present and
6 when one is present but never comes up, and the compositor falls back to GOP.
A missing common, notify or device configuration (refused by the one it
lacks), no VERSION_1, a zero queue size, or FEATURES_OK rejection prevents the
capsule from serving. A scanout mode under 16x16, or whose frame would not fit
the display grant of the broker (32 MiB, one 3840x2160 frame), is recorded as
1280x720 rather than failing the bring-up; any other is taken as the device
gives it.

One control command is in flight at most, counted by the driver. A command
the device does not answer within `CTRLQ_MS` (2 s, by the uptime clock), or
answers out of turn, ends in a device reset: its chain named the staging page
the next command would reuse. By then the compositor draws into the
primaries and every output shows a surface whose pages the driver holds, so
the server never gives the device back or exits (the kernel would free the
pages under the host, and nothing restarts a driver). It recovers in place
on the next turn of the receive loop (`src/server/recover/`): the queue
restarted on the same grant, the surface of every output made again under its own
id on its own pages, loaded whole and set on its scanout
([`src/display/reshow.rs`](../src/display/reshow.rs)), at most three tries, each logged
(`driver.virtio_gpu0: control queue stalled; device reset, recovering (try 1
of 3)`). Surfaces in limbo go back to the kernel then: a reset host holds
none. If no try works, or the device stalls again after three recoveries in a
row without serving 30 s after any of them, it stays up and `Down`: the
device left reset, the claim and every grant kept, every output STATE LOST
and dark under a new generation, FLUSH and MODE_SET `ENXIO`, and the
compositor told `OUTPUT_NOTICE` `LEAVING` once, so it drives another display.
Only a failed service registration, before anyone holds a primary, resets the
device and gives it back before exit 1.

A silent owner (3 s, `nonos_gfx_serve` watch) has its primaries zeroed and
flushed twice, so each surface, the copy of the host and the screen hold none of its
frame. A blank a device did not take whole is tried again on the next wake. A
surface the host will not let go of stays in limbo with its pages mapped, never
handed back to the kernel while the host may read them. It is tried again on
every mode set and STATE ([`src/display/limbo.rs`](../src/display/limbo.rs)).

## Current implemented surface

- Virtio GPU PCI discovery for the modern ID (virtio-gpu has no
  transitional form, and nothing presents 0x1010).
- Brokered device claim, register map, and DMA queue allocation; polled.
- Virtio 1.0 initialization on the shared `userland/nonos_virtio`: the vendor
  capabilities parsed (first usable of each type, lengths and BARs checked,
  MSI-X table pages skipped), the regions mapped and bounds-checked, the
  features negotiated and the queue programmed.
- Config reads for events, scanout count, and capset count.
- The display wire: CAPS, MODES, STATE (with the host display events),
  SURFACE, FLUSH, MODE_SET and RETIRE, through `nonos_gfx_serve`, for every
  enabled scanout.
- Static gates for capability boundary and endpoint ownership.

## Wire format

The display wire 20-byte envelope (`NVGP` magic, version `1`) and its bodies,
as `nonos_gfx_wire` defines them. The private ops of the driver (0x02 to 0x0C)
were retired in G-77.

## State ownership

`driver.virtio_gpu0` owns only hardware-facing GPU state: PCI claim, register
grant, control queue DMA grant, the surface of each output (its DMA and its 2D
resource), the primaries' pages, and surfaces in limbo. The compositor owns surfaces, damage, focus, cursor, z-order, and
presentation policy.

## Operating rules

- Do not draw or composite in the driver capsule.
- Do not expose framebuffer pointers to userland clients.
- Keep scanout/resource policy above the driver.
- Keep queue DMA broker-owned and revoked on capsule exit.
- Add command submission only with bounded command/response buffers.
