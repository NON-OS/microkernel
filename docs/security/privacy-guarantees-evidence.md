# Privacy guarantees: booted evidence

This page holds section 7, the boots that back the network and amnesic rows, and what those boots do not show.

## 7. Booted evidence

### 2026-10-25, with the current tools

Every run boots one image: the `standard` profile development twin (`tools/nonos-dev-image --profile standard`, throwaway keys, sha256 `b1a79ab1…0e3cd4e`) built with the privacy and power-off changes together. QEMU 11.1.1 with OVMF, q35 with an Intel IOMMU (`--lane iommu=intel`): a release image refuses device DMA no IOMMU confines. No KVM, so the CPU was emulated (TCG). Each run lasted 25 minutes and nobody answered first-boot setup. The evidence is in [`privacy-evidence/2026-10-25/merge/`](privacy-evidence/2026-10-25/merge/).

**Network** ([`scripts/no_telemetry_qemu_capture.sh`](../../scripts/no_telemetry_qemu_capture.sh#L134 "nonos-pcap-egress"), the current judge): PASS, exit 0.

- The egress capture holds 2287 frames: 2284 from the guest, under one random locally administered MAC, and 3 from the firmware before NONOS ran; the ingress is a capture of its own (`egress.pcap`, `ingress.pcap`).
- 0 failures. Every peer the guest reached is pinned in the image: the five Nym bootstrap gateways on :9000, the Nym directory API at 92.39.63.14:443, and the seven Anyone directory authorities on :9230. No relay was learned.
- No DNS, NTP, discovery packet or IPv6. DHCP carried only the allowed options, went to broadcast or the server the network named, and the firmware DHCP passed the same rules. The parameter request list was Windows' (`egress-report.json`).
- `python3 tools/nonos-pcap-egress egress.pcap --ingress ingress.pcap` on the committed files gives the same PASS.

**Amnesic** ([`scripts/amnesic_boot_check.sh`](../../scripts/amnesic_boot_check.sh#L143-L145 "judge"), the current check): PASS, exit 0.

- Two boots on one machine: 25 minutes, then 120 s on the disk, system partition and variable store the first left (`--keep-machine`). Each serial log shows `driver.virtio_blk0` up and the store answered from the loader copy.
- After each boot, the sha256 of the data disk was `c88497c3…46670088`, as it went in, with no sector changed; the digest of the system partition was `4398ba31…6cef9d1`, as it went in, with no file changed; and no EFI variable but the firmware changed (`amnesic-report.json`, `amnesic-efi-vars-main.txt`, `amnesic-efi-vars-settle.txt`).

### 2026-10-24, with the tools at (superseded)

These runs booted the image named at the top. **They were judged by the tools as they stood at**: the network judge then read a capture holding both directions (the current one judges the guest egress alone, and FAILs the `egress.pcap` of that run), and the amnesic check then hashed no system partition and judged no second boot. They stand as history; the runs above replace them. The evidence is in `privacy-evidence/2026-10-24/`.

**Network, on other NICs** (the driver lanes, `docs/build/feature-inventory.md`): the same capture with an emulated Intel NIC in place of virtio-net. The e1000e lane passed with 2313 guest frames and the igb lane with 2307, every peer pinned. The usb-net lane is `EMPTY`, not a pass: the guest sent nothing over it. The report of each lane and serial console are in the evidence folder as `lane-<A|B|C|E>-report.json` and `lane-<…>-serial.log`, with the two NIC captures as `lane-A-e1000e.pcap` and `lane-B-igb.pcap`. Lanes A to C booted the image named at the top; lane E booted `2f423b3b…`.

**Amnesic, 2026-10-24** (the check then): PASS.

- The data disk sha256 was `1815711f…7b9b8310` before and after the boot.
- `driver.virtio_blk0` came up and stayed up (`amnesic-serial.log`), so the disk could have been written.
- 32 EFI variables changed, all under the GUIDs of the firmware and names, and 0 were NONOS (`amnesic-efi-vars.txt`).

**What these boots do not show:**

- They are idle first boots. Nobody chose to keep data, opened an app or browsed. The persist, remove and uninstall gates on such a boot are host-tested (§1); no boot exercised them through the UI.
- The Anyone client reached its authorities, but no relay appears in the capture, so the relay path, and the consensus-learned allowlist with it, was not exercised.
- The Nym client reached its gateways. Whether a mixnet session carried traffic is not shown.
- Real hardware is not covered: firmware differs, Wi-Fi drivers probe for SSIDs, and real NICs replace the emulated ones.
- No RAM was dumped. The wipes in §2 are host-tested and modelled, not observed.

Every privacy run, by date, with its screenshots: [privacy evidence](privacy-evidence/README.md).
