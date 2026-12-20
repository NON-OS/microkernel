# capsule_driver_ahci: the failure model

Every way the capsule can fail, and what it does in each case.

## Failure model

With no AHCI controller in the device list the capsule logs one line and exits
`EXIT_ABSENT` (2) before claiming anything. A controller whose claim,
Memory Space write, MMIO map or HBA reset fails, or with a port still running
after the reset and a stop of its own, is skipped and released without ever
getting Bus Master; when no disk comes up on any controller (none opened, or
every port empty or failing), the whole walk is retried on the shared bounded
schedule (`nonos_libc::bring_up`: seven tries, sleeping between them), and
running out logs the last cause and exits `EXIT_GAVE_UP` (6). A port whose
link, DMA, signature, or ATA identify fails is stopped. Unserved ports on the
controller kept are parked: stopped, then their regions unmapped, since the
port served keeps Bus Master on. Every other controller goes back whole: its
ports stopped, Bus Master written off (a no-op until K6), then the release,
which frees their regions once it reads Bus Master back off. Requests never
touch a port that is not the one served.

Taken for an HBA: any SATA function (class 01h subclass 06h, whatever its
prog-if) and an Intel RST RAID-mode function (01h/04h, which is AHCI
underneath), never an Intel VMD ([`src/discover/rule.rs`](../src/discover/rule.rs), whose id list the
proof crate holds to the kernel `src/hardware/inventory/vmd.rs`). The ABAR
may be as small as the registers of one port (0x180 bytes): Intel PCH ABARs are
commonly 2 KiB and AMD FCH ones 1 KiB, often off a page boundary; the broker
maps such a BAR by its page and hands back the VA of its first byte.

Bring-up, per controller: Memory Space at the claim, Bus Master not yet;
BIOS/OS handoff when CAP2.BOH; GHC.HR within 1 s (a controller that does not
reset is left alone), with CAP and PI written back when the reset cleared
them; Bus Master only once every implemented port the window reaches reads
PxCMD.ST, CR, FRE and FR clear and no slot in PxCI or PxSACT (a driver that
died without its Drop leaves its engines armed on frames the kernel has
freed), a port the reset did not stop given ST and FRE off and CR and FR
waited out first; then PxCMD.SUD (and POD with CAP.CPD) on every implemented
port, since with staggered spin-up a port sends no COMRESET until SUD is set
and reads DET = 0 with a disk attached. Every implemented port is then tried:
its own COMRESET decides whether a disk is there (the link quiet for 200 ms is
an empty port), a disk gets up to 10 s to clear BSY while it spins up, and
only an ATA signature is identified. Every wait is on the monotonic clock
([`src/constants/timing.rs`](../src/constants/timing.rs)). On an HBA without CAP.S64A every DMA buffer is
asked for below 4 GiB (`MK_DMA_MAP_DMA32`). Each port tried logs one `[ahci]`
serial line with PxSSTS, PxTFD, PxSERR, PxSIG and PxCMD.

PI is the word of the controller, and its bits may be sparse: the walk covers
up to CAP.NP + 1 ports or the highest PI bit, whichever is higher, and a zero
PI falls back to the first CAP.NP + 1 ports. A port is walked only when its
whole register block lies inside the ABAR window the broker actually mapped
(`controller/window.rs`): a 1 KiB BAR reaches ports 0 to 5, 2 KiB ports 0 to
13, 4 KiB ports 0 to 29, and the broker clamps a window that would expose an
MSI-X table. A port PI names past the window is never read.

The IDENTIFY DEVICE block is the bytes of the drive, so the driver copies it out
of the DMA buffer once and holds the copy to fixed rules (`src/identity/`)
before it serves anything. A block that breaks a rule refuses the disk: its
port is parked as if IDENTIFY had failed, and nothing is clamped or guessed.

- The 48-bit Address feature set must be supported and enabled (word 83 bit
  10 and word 86 bit 10, each counted only when its validity bits read 01b).
  Every command the driver issues is a 48-bit one, so a disk without it is
  refused, and the 28-bit count in words 60-61 is never read.
- The logical sector must be 512 bytes: word 106, under its validity bits,
  with words 117-118 when bit 12 says the sector is longer. 512 is the one
  size the wire format, the PRD byte count and every copy are sized by, and
  the one the kernel block layer addresses, so a 4096-byte disk is refused
  like any other figure. The figure is compared, never used to size anything.
- Words 100-103 must count at least one sector and fewer than 2^48, the most
  a FIS can address. That count is the capacity served.

Every read and write is held to the served capacity before a command is built.
The request parser refuses a zero count, more than 64 sectors, an LBA plus
count that overflows u64, and a span past the end; `transfer` checks the span
again (`engine/span.rs`, also bounded by 2^48), whoever asked for it, so the
probe reads at bring-up pass the same gate. The byte count of the one PRD entry comes
from `engine/prd_count.rs`: nonzero, even, at most the 32 KiB data buffer the
driver owns and within the 4 MiB a PRD entry can carry. A count it refuses
builds nothing.

The end of a command is judged from the port registers alone (`engine/verdict.rs`,
`engine/completion.rs`). Before issue the engine must run (PxCMD.ST and CR),
the device must have cleared BSY and DRQ, and the port must show no slot
issued or queued (`engine/prepare.rs`). A port that reads no device or its PHY
offline (PxSSTS.DET 0 or 4, or any value but 1 and 3: the disk pulled) is
refused at once. A device without a link (DET 1) has its link reset, at most
once in the 31 s window of ATA after the last COMRESET; inside that window the
request is refused at once. A drive still busy within ATA 31 s of the last
COMRESET a recovery sent is still in that reset: the request fails after 1 s
and the drive is left to finish. Any other port that is not so within 1 s is
recovered once and given 1 s more, and is otherwise given no command. While
waiting, each look reads PxCI first, then PxSACT, PxIS and PxTFD. A fatal PxIS
bit, an overflow (PxIS.OFS), a link change (PxIS.PRCS or PCS: the PHY dropped,
or the drive reset itself and dropped the command), a PxCI bit for any slot
but 0, or any PxSACT bit fails the command. ERR in PxTFD fails it only once
slot 0 is clear: PxTFD changes only when a FIS arrives, so while the slot is
outstanding it may still hold the status of the previous command. Slot 0 clear
while PxTFD still shows BSY or DRQ is waited on, and a status that never
settles times out. A read or a write is done only when the HBA byte count
(PRDBC) equals the request. A failed or unfinished command never hands its
buffer to a client: the reply is PxTFD in the ATA status range only when the
drive itself failed the command (PxIS.TFES, ERR set in PxTFD), since only then
is the status that of the disk; `E_TIMEDOUT` when it never finished; `E_NODEV` once
the port is wedged; and `E_IO` otherwise: an HBA error of its own, a link
change, slots the driver never issued, a short transfer, no disk.

The port is then recovered by how the command failed (`engine/recover.rs`,
`engine/kick.rs`): errors cleared, engine stopped, and, for a command the
drive never finished, one the HBA failed with an error of its own (HBFS, HBDS,
IFS, OFS), one ended by a link change, or one that left BSY or DRQ set, a
COMRESET, which ends whatever the drive was still doing before slot 0 buffer
takes the next command (`engine/cause.rs`). Command List Override, which
clears only the HBA copy of BSY and DRQ, is never used: a command sent past
it reaches a drive still at work or still resetting. An engine that will not
stop is met with a COMRESET and a second stop; one that still will not leaves
the port wedged, and every later request fails at once with `E_NODEV` without
touching its buffers. The engine restarts with FIS receive on. A request,
waits and recoveries all, ends inside the 35 s wait of the kernel for a reply
(`constants/budget.rs`), and every wait sleeps between looks once it has spun
for a millisecond.
