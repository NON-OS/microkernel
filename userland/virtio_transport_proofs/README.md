# virtio_transport_proofs

Host proofs for the shared virtio 1.0 PCI transport, `userland/nonos_virtio`.
Each `#[path]` pulls in the shipping source module of that crate by module, so the
tests run the code the virtio-net, virtio-blk, virtio-rng and virtio-gpu
capsules boot with, against synthetic config spaces, a broker in host memory
and a model device.

## What it proves

73 `#[test]` functions:

- the capability walk over QEMU modern-only layout and over hostile ones:
  duplicates, truncated capabilities, I/O and absent BARs, pointer loops,
  pointers out of range, capabilities over the MSI-X table (`caps_tests`,
  `walk_tests`);
- the config-space snapshot the transport choice reads (`select_tests`),
  and that the register window mapped for a modern-only function is never
  the MSI-X BAR (`msix_bar_tests`, `map_tests`);
- the drivers' rule (`modern_caps`): modern whenever the function presents
  every structure its driver maps, the capabilities of a transitional one read
  too; a transitional function missing one kept legacy, a modern-only one
  refused by the structure it lacks, and a modern-only virtio-rng, which has
  no device configuration, driven modern (`modern_caps_tests`,
  `modern_only_tests`);
- feature negotiation (`features_tests`);
- the bring-up order and queue programming against a model device
  (`bringup_tests`, `queue_tests`);
- the notify arithmetic and the bounds of every register access
  (`notify_tests`, `mmio_tests`).

## What it does not prove

What a real device does with these writes, and interrupt delivery through the
The interrupt path of IOMMU, which is that of the kernel.

## Run

```sh
cd userland/virtio_transport_proofs && cargo test --release
```

See [drivers](../../docs/drivers/README.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
