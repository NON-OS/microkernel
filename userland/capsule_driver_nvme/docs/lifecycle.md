# capsule_driver_nvme: lifecycle and the implemented surface

How `capsule_driver_nvme` starts and serves, and what it implements today; part of [capsule_driver_nvme](../README.md).

## Runtime lifecycle

The capsule lists every NVMe PCI function (one console line each), tries them
in order with an Intel Optane memory cache module last, and serves one: the
first disk whose namespace gets an I/O queue. For each one tried it claims the
function, sets Memory Space and Interrupt Disable, maps BAR0, binds MSI-X,
disables the controller and waits for RDY to read 0, and only then sets Bus
Master: a predecessor that died without its teardown can leave the
controller running on queues and a host memory buffer the kernel has freed,
and no refusal path sets it. It then allocates admin and IO queue DMA,
programs AQA/ASQ/ACQ, enables the controller, identifies it, asks for one I/O queue
pair (SET FEATURES Number of Queues) and gives a DRAM-less drive the host
memory buffer it asks for (SET FEATURES Host Memory Buffer, up to 64 MiB in
4 MiB pieces, or HMMIN when larger, never past 128 MiB), identifies the
namespace, reads the SMART / health log, and creates one IO queue pair. A
refused queue count or buffer is carried on from; one never answered fails
the attempt, and once an attempt that asked for them fails no later attempt
asks; a controller not chosen is disabled and released. It then serves IPC.

Teardown, on every path (`setup/device.rs`), disables the controller while its
memory is still mapped, writes the PCI Command register without Bus Master,
unbinds the IRQ, unmaps MMIO and releases the claim. The release is the guard:
it clears Bus Master, reads it back, and only then drains every DMA grant. The
driver never unmaps memory it gave the controller, so no frame is freed while
a controller whose disable failed can still write it. The Command of the driver
write is defence in depth: the broker ORs Command bits in today
(`src/hardware/broker/pci/command.rs`), and the write takes effect once the
the K6 of kernel makes it store exactly the bits named.

## Current implemented surface

- Claims a real NVMe PCI function.
- Sets Memory Space and Interrupt Disable through brokered PCI config write,
  and Bus Master once the controller is seen stopped.
- Maps controller registers.
- Binds MSI-X; the I/O completion queue raises it and the I/O waits park on
  it.
- Allocates and zeroes admin queue DMA through the broker.
- Programs AQA/ASQ/ACQ and enables the controller.
- Issues Identify Controller.
- Issues Identify CNS 02h for the active namespace list and Identify Namespace
  for the first active NSID when the controller reports namespaces.
- Issues Get Log Page for the standard SMART / health log; a refusal leaves a
  zeroed snapshot and does not stop the bring-up.
- Creates one IO submission/completion queue pair.
- Allocates PRP list and sector data DMA.
- Serves capacity, read, write, and flush requests over IPC.
- Aborts an I/O command that timed out, and resets the controller and
  rebuilds its queues in place when the Abort does not settle it.
- Exposes controller and namespace identity over IPC.
- Exposes selected health counters over IPC without exposing raw log DMA.
