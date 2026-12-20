# capsule_driver_virtio_net: wire, operation and release

The wire format, state ownership, operating rules, release target and
evidence, checklists and verification.

## Wire format

Requests use the `NNET` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies begin with a 4-byte status word. MAC replies carry
6 bytes. Link replies carry 1 byte. RX replies carry length plus frame bytes.
TX requests carry one Ethernet frame bounded by `MAX_ETHERNET_FRAME`.

## State ownership

The capsule owns RX/TX virtqueues, packet buffers, the register grant, the
station address, and link state. `net.core` and `net.l2` own Ethernet/ARP
behavior. The kernel owns no
packet buffer beyond broker mappings.

## Operating rules

- Keep the driver protocol-blind.
- Never persist frames or peer identity.
- Treat RX-empty and link-down as ordinary states.
- Keep all hardware access behind broker grants.

## Release target

The finished virtio-net capsule is a signed raw-frame NIC service with stable
RX/TX queue refill, interrupt recovery, link/MAC reporting, QEMU validation, and
delivery into `net.core`. It remains protocol-blind: no ARP, IP, sockets,
firewall, or packet history is allowed in the driver.

## Release evidence

Release requires QEMU `virtio-net` frame round trip, `net.l2` ARP proof,
teardown DMA revocation proof, and host-network validation with packet boundaries
intact.

## Release checklist

- Signed manifest and kernel mirror present.
- QEMU virtio-net frame round trip passes.
- `net.l2` ARP proof passes above this driver.
- Teardown proof shows DMA/register/device claim revocation.
- Static gate proves no kernel network stack is imported.

## Verification

- Build: `make -B nonos-mk-driver-virtio-net`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: virtio-net must stay broker-only and must not import
  kernel network or driver code.
- Documentation check: this README is part of the driver-capsule acceptance
  criteria.
- Handbook: [drivers](../../../docs/drivers/README.md).

## Real bring-up checklist

Proved on the host, without a device: the transport choice, the capability
parse, feature negotiation, queue programming and the doorbell arithmetic
(`userland/virtio_transport_proofs`), and the receive path, the per-transport
header length and the modern MAC read (`userland/virtio_net_proofs`). Only a
boot shows the rest. Under QEMU q35, confirm both ways:

- Without an IOMMU (`-device virtio-net-pci`, transitional 0x1000 with its
  legacy I/O BAR and the virtio 1.0 structures): the log shows
  `[net-setup] transport` and then `modern pci`, `modern regmap`,
  `negotiate`, `dma`, `queues`, `done`; the link probe of net.core answers up;
  DHCP completes; TX and RX hold under load. With `disable-modern=on` the
  legacy path runs instead: `regmap`, `irq`, `negotiate`, `dma`, `queues`,
  `done`.
- With the IOMMU lane (`-device intel-iommu` with `QEMU_IOMMU_OPTS`, and the
  device with `QEMU_IOMMU_VIRTIO`, i.e. `iommu_platform=on,disable-legacy=on`;
  see mk/10-qemu.mk) (modern-only 0x1041): the log shows `modern pci`, `modern
  regmap`, `negotiate`, `dma`, `queues`, `done`, with no MkMmioMap refusal of
  BAR1 and no claim and release loop; VERSION_1 and ACCESS_PLATFORM are
  negotiated; a ping round-trips and ARP replies parse (the 12-byte header is
  cut right); the VT-d log shows no DMA fault.
- A NIC whose legacy QueueNumMax is not 256 (bhyve 1024, or QEMU with
  `rx_queue_size=1024` on a device without the modern structures): refused
  with `legacy queue size is not 256`, the device marked FAILED, no ring
  address written.
- A NIC that cannot come up: at most seven attempts over about six seconds,
  one `driver.virtio_net0: device present, bring-up failed` line, exit 6, no
  core left pegged. No virtio-net at all: exit 2 at once.
- A new MAC every boot. The driver never takes VIRTIO_NET_F_MAC and draws a
  locally administered address with `crypto_random` ([`src/setup/station.rs`](../src/setup/station.rs)),
  which every capsule may call, so the manifest (0x1B8018) holds no Crypto. Confirm the address differs across two
  boots and that DHCP completes. QEMU virtio-net accepts every frame by
  default; a hypervisor that filters frames by the MAC it assigned would drop
  the traffic, and that host needs its filter relaxed.
