# capsule_driver_virtio_input

## Role

`capsule_driver_virtio_input` drives virtio-input (PCI 1af4:1052): QEMU `virtio-tablet-pci`, `virtio-keyboard-pci` and `virtio-mouse-pci`, every function it finds, up to four ([`userland/capsule_driver_virtio_input/src/constants/pci.rs:17-22`](src/constants/pci.rs#L17-L22 "MAX_INPUTS")).
The tablet is what lets the pointer follow the host mouse without capturing it. Linux input events become NONOS input events on the kernel input ring, which the input router reads.

```text
virtio-input (tablet / keyboard / mouse)
    |
    | event queue DMA (struct virtio_input_event)
    v
driver.virtio_input0 --MkInputEventPost--> kernel input ring --> input_router
```

## Parts

- [The microkernel and interface contracts, authority and privacy](docs/contract.md)
- [The runtime lifecycle, the wire format, failure, state and operating rules](docs/runtime.md)
- [The implemented surface, the release target, its evidence and checklist](docs/release.md)

## Explicit non-goals today

No LEDs (status queue), no multitouch, no force feedback.

## Verification

- Build: `make -B nonos-mk-driver-virtio-input`
- Proofs: `cd userland/virtio_input_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
