# The real-hardware kit

What to boot, how, what to bring back and where to send it, for the project and anyone
testing NONOS on their own machines. Each boot closes rows in the
[coverage map](coverage.md); each report becomes a [support matrix](MATRIX.md) row or a fix.

## The machines, in order

Boot as many as you can reach, first to last. One of each kind is worth more than three of
one kind.

| # | Machine | What it proves | Coverage rows |
|---|---|---|---|
| 1 | The bench Gemini Lake laptop | nothing regressed since 6 October | the whole matrix |
| 2 | Any Intel laptop, 8th to 10th gen | AX201/9560 Wi-Fi, LPSS touchpad, the dword ACS | wifi, input, platform |
| 3 | Any Intel laptop, 11th gen or later | Intel VMD storage, AX211 Wi-Fi | storage, wifi |
| 4 | An Intel desktop, 300 to 800-series board | I219 or I225/I226, Realtek ALC, xHCI, hubs | net, audio, usb |
| 5 | An AMD desktop, 400 to 800-series board | RTL8111/8125, AMD-Vi, AHCI on the chipset | net, platform, storage |
| 6 | An AMD laptop | MediaTek Wi-Fi, AMDI0010 touchpad, EC and battery | wifi, input |
| 7 | A rack or tower server | I350, BCM5720 or X710, SATA or NVMe | net, storage |

Every machine is booted twice: once with VT-d or AMD-Vi on in the firmware setup, and once
with it off. With it off, the first boot must stop on the refusal card with
`[IOMMU] posture=refused` and `consent=0`, naming the DMA protection setting; then set DMA
protection off in the boot menu (it reads `off` in amber) and boot again. That boot must carry
`[IOMMU] posture=dma-allowlist` with `consent=1`, reach the desktop on its disk and
display, refuse every other DMA device by name, the Device memory line of Proofs must read `Open`, the
splash must say `device DMA not confined by hardware` in red, and the band of the compositor must have a red edge.

## The stick

1. Build the image with the real drivers: `make dev-image PROFILE=standard`. The image is
   `target/dev/tree/target/release/standard-dev/nonos.img` ([`tools/nonos-dev-image:95`](../../tools/nonos-dev-image#L95 "img")).
2. Write it and check the write: [Write a USB stick](../install/usb-stick.md). Note the
   commit (`git rev-parse --short HEAD`); a report without it cannot be placed.
3. A second stick, or the same one rewritten, with `make dev-image PROFILE=hardened` for one
   boot per machine with the IOMMU off: it must refuse device claims and say so.
4. The development image seals every capsule with throwaway keys. Never seal such an image
   for use. The e1000e, igb, igc and hub drivers it carries are in the Standard profile too
   ([`Cargo.toml:308-310`](../../Cargo.toml#L308-L310 "nonos-capsule-driver-igb"), [`Cargo.toml:332`](../../Cargo.toml#L332 "nonos-capsule-driver-usb-hub")), with their trust files committed under `nonos-data/trust/capsules`. The four reference machines have one-page plans
   in [Bring-up plans](bring-up/README.md).

## On each machine

[The checklist](real-hardware-checklist.md) is one page per machine: fill it in as you go.

## Sending it back

Put the checklist, the report file and the photos in one folder per machine, named by the
machine number above and the date, and send it to the maintainers. Never include serial
numbers, MAC addresses, network names, passwords or anything from your own files; the
[report rules](report-send.md#what-not-to-include) say what to leave out. The maintainers file each
report, and each one becomes matrix rows and fixes.
