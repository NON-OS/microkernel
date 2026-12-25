# capsule_driver_nvme: the failure model

How `capsule_driver_nvme` treats a hostile controller and fails safely; part of [capsule_driver_nvme](../README.md).

## Failure model

Every setup phase is a barrier with reverse-order rollback. Controller timeout,
admin completion error, stale claim, or DMA allocation failure prevents service
start; a refused MSI-X bind leaves the I/O waits yielding between rounds of
polling instead of parking on the interrupt. Runtime block requests validate
size and capacity before submitting commands.

The controller registers and completion entries are treated as hostile:

- Register block. A controller whose CAP or VS reads zero is refused, and so
  is one whose CAP.DSTRD would put a doorbell the driver rings (the I/O
  completion head is the highest) past the part of BAR0 the broker mapped.
  The broker ends that window below an MSI-X table sharing BAR0, so it can be
  shorter than the BAR.
- Enable and disable waits. After writing CC.EN the driver polls CSTS for
  CAP.TO * 500 ms, never less than 5 s, so no CAP can hold one wait past
  127.5 s. A CSTS that reads all ones (a device pulled from the bus) ends
  either wait at once and is never taken as ready or as disabled. CSTS.CFS
  ends the enable wait at once. The disable wait is the reset that clears CFS,
  so it waits for RDY and CFS both to clear: a controller left fatal by
  firmware or an earlier boot is reset and served; a CFS still set when that
  wait runs out is named fatal, not slow. A CSTS that never flips is a
  timeout. Before clearing CC.EN the reset waits, within CAP.TO, for a
  controller found with EN set and RDY clear (mid-enable, as firmware can
  leave it) to show RDY or CFS, as NVMe asks; a clock that cannot be read
  ends every wait as a failed attempt instead of one that never expires.
  Each of these fails the attempt, which releases everything it claimed and
  goes back to the bounded retry schedule.
- Completion waits (admin and I/O share one loop). An entry is taken only
  when its phase tag is that of this pass, its SQ id is the queue the command was
  issued on (0 for admin, 1 for I/O) and its command id is the one issued. A
  phase-correct entry for anything else is consumed and the wait goes on, so
  a completion that arrives after its own wait timed out cannot stall the
  queue. Any bit in the status field above the phase tag fails the command.
  The SQ head the controller reports is never read into the state of the driver;
  the driver head and tail stay below the ring sizes, and each ring fits its
  DMA region by a compile-time check. An admin wait ends 5 s after it began
  (30 s for SET FEATURES Host Memory Buffer) and an I/O wait 30 s, or sooner
  when its request is due sooner (checked every 1024 polls), whatever the
  controller writes. Between rounds of polls an I/O wait parks on the MSI-X interrupt the
  I/O completion queue raises, at most 2 ms a park, so it does not spin a core.
- Recovery ([`src/recover/`](../src/recover)). A command with no completion in its 30 s: how every request is still answered within the bound, and how the command is aborted or the controller reset, is on [its own page](recovery.md#recovery).
- Namespace. The served NSID is the first one Identify CNS 02h lists as
  active (NSID 1 when the controller refuses the list, as NVMe 1.0 does, or
  its VS is below 1.1). It gets an I/O queue only when the controller reports at
  least one namespace (NN), NSZE is not zero, the format FLBAS selects is one
  the namespace has (index at most NLBAF, FLBAS bits 6:5 clear), that format
  carries no metadata, and its block size is 512 or 4096 bytes. Otherwise the
  controller is given back and the driver leaves with `EXIT_EMPTY`, so the
  boot disk walk passes over it. A namespace deleted or formatted away while it is served, which the
  controller then answers Invalid Namespace or Format (status 0Bh), is said
  once on the console in plain words and takes the I/O queue with it: every
  later read, write or flush of its files is answered `E_NODEV` at once. A
  Namespace Not Ready with Do Not Retry clear is sent again. The driver asks
  for no Asynchronous Event, so it reads the namespace's Identify page again
  where a change shows ([`resize.rs`](../src/recover/resize.rs)): when the
  kernel asks the capacity, and when a command is answered LBA Out of Range
  (80h). A new size is taken and said once in plain words; no namespace, an
  empty one, metadata or another block size takes the queue as a deleted one
  does. A drive whose CSTS reads all ones is taken as gone first, with no
  command sent, so asking the capacity of a pulled drive does not wait.
- Registers. CAP, ASQ and ACQ move as two 32-bit accesses, low dword first.
  With MSI-X refused, INTMS is set to all ones after the enable, so a pin or
  MSI interrupt nothing services cannot stay asserted.
- Bring-up lines. With the Debug capability (`capsule-serial-debug`) the
  capsule says each controller seen, any admin command that failed with its
  SCT, SC and DNR, and why a namespace got no I/O queue (block size, MS,
  FLBAS, NLBAF, MDTS). A namespace that can be served but whose I/O queue
  cannot be created fails the attempt, so the retry schedule runs.
- Transfer size. One command moves at most the 32 KiB data buffer, and less
  when the MDTS of the controller is smaller; MDTS 0 and any MDTS too large to
  shift mean the buffer. Larger requests are refused before submission.

`userland/nvme_proofs` runs this code on the host against scripted
controllers, a hostile fuzz and a named boundary set, and runs the I/O queue,
recovery, teardown and `setup/sequence/bring_up.rs` (the claim through Bus
Master, on controllers a predecessor left running, mid-enable, mid-disable
or fatal) over a libc shim against a controller played on host memory. What
it cannot run is real MMIO and DMA and the order of calls in
`setup/sequence/start.rs` and `run.rs`.

With no NVMe controller in the device list the capsule logs one line and
exits `EXIT_ABSENT` (2) before claiming anything. A controller that is present
but fails setup is retried on the shared bounded schedule
(`nonos_libc::bring_up`: seven tries, sleeping between them, each failed try
having released its claim); running out logs the last cause and exits
`EXIT_GAVE_UP` (6).
