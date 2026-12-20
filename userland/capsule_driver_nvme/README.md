# capsule_driver_nvme

## Role

`capsule_driver_nvme` is the NVMe controller capsule. It moves NVMe controller
logic out of the kernel and into a signed userland process that receives only
the hardware authority it needs.

The current production slice reaches the admin queue and one NVM IO queue pair:
it claims the PCI NVMe device, maps BAR0, binds MSI-X, allocates broker DMA for
admin queues, IO queues, PRP list, and data buffers, enables the controller,
issues Identify Controller plus Identify Namespace for the first active
namespace, snapshots the controller SMART / health log, and serves
read/write/flush block requests.

```text
driver.nvme0
    |
    | MkDeviceClaim + MkPciConfigWrite(memory space, INTx off; bus master
    |                                  once the controller is seen stopped)
    v
NVMe PCI function
    |
    +-- MkMmioMap(BAR0) ----------> controller registers
    +-- MkIrqBind(MSI-X) ---------> completion interrupt
    `-- MkDmaMap -----------------> admin queues / IO queues / data buffers
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle and the implemented surface](docs/lifecycle.md)
- [The failure model: a hostile controller, its waits, namespaces and transfer size](docs/failures.md)
- [Recovery: answering within the bound, abort and reset](docs/recovery.md)
- [The wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No discard, namespaces beyond the first active one, multipath, partition table,
filesystem, encryption, or cache policy is exposed here.
