# nvme_proofs: geometry, hostile controllers and bring-up

This page covers the proofs of namespace acceptance, the hostile controller
fuzz, the bring-up decisions on real hardware and the mapping of 512-byte
sectors, and what the host cannot prove.

## Namespace acceptance and the transfer ceiling (`geometry_tests.rs`, `geometry_format_tests.rs`, `geometry_mdts_tests.rs`)

Identify pages are built byte by byte and run through the real parsers and
`NamespaceGeometry::check`. NN 0 (absent namespace), NSID 0 and NSZE 0 are
refused; of all 256 LBADS values only 9 and 12 are taken; any metadata, an
FLBAS index past NLBAF and an index that needs FLBAS bits 6:5 are refused.
For all 256 MDTS values the per-command ceiling is at least one block, never
more than the 32 KiB data buffer, and exactly the limit of the spec; the request
parser under that ceiling never takes more.

## Hostile controller fuzz and named boundaries (`hostile_*tests.rs`)

Four xorshift loops, on the oracles of `hostile_rig.rs` written from the spec
apart from the driver, run the real decisions and loops: 200,000 rounds of
CAP, CSTS, elapsed time and the mapped window (`hostile_tests.rs`), one in 64
of those through the real ready loop on a random clock
(`hostile_loop_tests.rs`), 200,000 completion rings (`hostile_ring_tests.rs`)
and 200,000 identify pages (`hostile_identify_tests.rs`). None panics, none
succeeds where the spec does not allow it, no index leaves its range, and every
branch is reached in more than one round in a hundred. Named sets then pin 12
ready wait edges and 12 completion entry edges on every ring size
(`hostile_edge_tests.rs`) and 16 identify edges.
On the I/O queue (`nvm/hostile_status_tests.rs`), all 65,536 status words
end a read as they say: success only with every bit above the phase clear,
sent again twice only with Do Not Retry clear and no media error, and
answered with the controller's own status otherwise. Then 4,000 reads on
one queue meet a completion ring filled at random, each answered inside the
kernel's 35 s wait (the slowest 34.0 s on a 500 ms clock step) with a status
a client can read, at most three commands sent, and none sent behind a
command still the controller's.
The identify pages and the host memory buffer ask also have a cargo-fuzz
target, coverage guided ([fuzz](../fuzz/README.md)).

## Real hardware bring-up decisions (`bringup_tests.rs` and the `bringup_*_tests.rs` beside it)

The pure pieces a laptop SSD exercises and QEMU never did. The active
namespace list (`admin/active_ns.rs`): the first listed NSID is served, a
broadcast or past-NN entry is skipped, a zero ends the list, random pages
never yield 0, broadcast or past NN; only NVMe 1.1 and later (or a blank VS)
are asked. The reset (`admin/disable_step.rs`): EN set with RDY and CFS clear
waits for RDY or CFS before EN is cleared, bounded by CAP.TO, after which the
reset goes ahead; all ones is a device gone. A clock read that fails
(`clock/budget.rs`, the ready and pre-disable loops) ends the wait as
`ClockFailed` at whichever read failed, never spinning. CAP, ASQ and ACQ split
low dword first and join back for 100,000 values (`regs/lo_hi.rs`). An Optane
cache module is tried after every disk (`discover/rank.rs`), and the choice
(`discover/choice.rs`) serves a disk with I/O first, retries while a disk
failed, and never serves a controller that failed. The SCT of a failed completion,
SC and DNR are read from their bits, each namespace refusal names its field,
and a console line (`log/line.rs`) reads as written and never overruns.

## 512-byte sectors on native LBAs (`lba_map_tests.rs`, `lba_chunk_tests.rs`, `lba_disk_tests.rs`)

The kernel client (`src/hardware/nvme_capsule/client/lba_map.rs`) maps the
block layer sectors onto the LBAs of the namespace. For LBA sizes 512 to 8192
and every start and length up to 40 sectors the plan covers exactly the bytes
asked for, each unaligned end lies in one LBA, the body is LBA aligned, and a
512-byte namespace never needs a read-modify-write. The commands a body is
cut into never pass the per-command ceiling, which equals the capsule
for all 256 MDTS values at 512 and 4096. A simulated 4096-byte-LBA disk,
driven through the plan as the client drives the capsule, matches a 512-byte
model over 2,000 random reads and writes per geometry, and capacity is
reported in 512-byte sectors.

## What stays unproven on the host

The proofs run the driver decisions and loops, not its MMIO and DMA: the
volatile reads and writes, the order of calls in `setup/sequence/start.rs`
and `run.rs` (the admin queue, the enable and the namespace check after
`bring_up.rs`, whose claim, register-block check, disable and Bus Master
run on the fake) and the uptime clock of the kernel advancing are read from the
code, not executed. So are the console lines reaching serial (they need the
Debug capability, granted only by a `capsule-serial-debug` build), which
controller a real machine lists first, and the kernel client IPC round
trips around the map. They need a boot.
