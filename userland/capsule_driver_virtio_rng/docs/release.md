# capsule_driver_virtio_rng: wire, operation and release

The wire format, state ownership, operating rules, release target and
evidence, checklists and verification.

## Wire format

Requests use the `NORD` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies begin with a 4-byte status word. Fill replies return
bounded entropy bytes. `MAX_FILL_BYTES` is 4096.

## State ownership

The capsule owns the virtqueue, entropy DMA buffer, register grant, and device
claim. The entropy service owns pool policy. The crypto capsule owns
cryptographic use of entropy.

## Operating rules

- Never fabricate entropy.
- Never persist samples.
- Bound every fill request.
- Fail closed if broker setup or device completion fails.

## Release target

The finished virtio-rng capsule is a signed entropy-source service with
startup health checks, refill handling, QEMU validation, hardware-equivalent
virtio proof, and strict delivery to the kernel.
It provides source bytes only and never becomes the system CSPRNG or key
generator.

## Release evidence

Release requires QEMU fill validation, entropy-service handoff proof, request-bound
tests, teardown DMA revocation proof, and no fallback path that fabricates
entropy.

## Release checklist

- Signed manifest and kernel mirror present.
- QEMU fill validation passes.
- The kernel consumes the source through IPC (nothing calls the client yet).
- Bounds tests reject oversized requests.
- Teardown proof shows DMA/register/device claim revocation.

## Verification

- Build: `make -B nonos-mk-driver-virtio-rng`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: the capsule must stay free of kernel driver imports and
  direct hardware access.
- Documentation check: this README is required by CI and describes authority,
  privacy, current surface, and non-goals.
- Handbook: [drivers](../../../docs/drivers/README.md) and
  [adding a driver](../../../docs/drivers/writing-a-driver.md), which walks
  through this capsule.

## Real bring-up checklist

Proved on the host, without a device: the transport choice, the capability
parse, feature negotiation, queue programming and the doorbell arithmetic
(`userland/virtio_transport_proofs`), and the legacy handshake and queue
size, the request ring, the deadline of the fill, a late completion that is never
served, and the reset-before-release orders (`userland/virtio_rng_proofs`). Only a boot shows the rest. Under QEMU q35,
confirm both ways:

- Without an IOMMU (`-device virtio-rng-pci`, transitional 0x1005): the
  driver binds modern, the sanity fill passes (the capsule does not exit 3 or
  4) and fill requests of different sizes return fresh, different bytes.
- A slow backend (`-object rng-random,id=r,filename=/dev/urandom -device
  virtio-rng-pci,rng=r,max-bytes=1,period=60000`): a fill times out, the
  `driver.virtio_rng: request stalled; resetting the device` line appears,
  and the device comes back.
- With the IOMMU lane (`-device intel-iommu` with `QEMU_IOMMU_OPTS`, and the
  device with `QEMU_IOMMU_VIRTIO`, i.e. `iommu_platform=on,disable-legacy=on`;
  see mk/10-qemu.mk) (modern-only 0x1044): the same, with VERSION_1 and
  ACCESS_PLATFORM negotiated, the device writing entropy through the IOMMU into
  the DMA grant, and no DMA fault in the VT-d log.
- A device that cannot come up: at most seven attempts, one
  `driver.virtio_rng: device present, bring-up failed` line, exit 6. No
  virtio-rng at all: exit 2 at once.
