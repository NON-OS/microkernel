# ASUS NUC 15 Pro

Arrow Lake-H (Core Ultra 200H), Intel I226-V or I226-LM 2.5 GbE, Intel Wi-Fi 7 BE201 or BE202 on the Arrow Lake CNVi (8086:7740), Intel HD Audio 8086:7728, M.2 NVMe, Thunderbolt 4. Parts: [ASUS specifications][nuc15]. Build and stick: [common steps](README.md#common-to-every-plan).

## Firmware setup

- Secure Boot off; boot from USB first.
- Storage: if the setup offers RST, VMD or "RAID", note which it is, then boot once as it ships before changing it (step 5).
- VT-d on (the default); the second boot of step 7 turns it off.

## Steps

1. Lead a cable from the I226 port to a router that gives DHCP. Boot the stick. Note how long the desktop takes.
2. Before NONOS, from a Linux live stick: `lspci -nn > lspci.txt` and `lsusb > lsusb.txt` (no image profile carries the device report of NONOS yet, see [the tool](../hwreport-tool.md)). Check the Wi-Fi is 8086:7740 and the NIC 8086:125c or 125b ([`userland/capsule_driver_igc/src/constants/pci.rs:35-36`](../../../userland/capsule_driver_igc/src/constants/pci.rs#L35-L36 "0x125B")).
3. Network: `log igc net-core dhcp > igc-1.txt`. Then load any HTTPS page in the browser once on each network: `Nym mixnet`, `Tor`, `Direct, not anonymised`, chosen in the browser network panel ([Privacy networks](../../using/privacy-network.md)).
4. Pull the cable for ten seconds, put it back: `log igc net-core dhcp > igc-2.txt`.
5. Storage: the installer disk list (do not install). If firmware had VMD on: `log VMD BLOCK > vmd.txt`, then turn VMD off, boot again, and save the disk list again.
6. Wi-Fi: Settings, Wi-Fi. `log iwlwifi > wifi.txt`. The driver carries the Bz image for 8086:7740 ([`userland/capsule_driver_iwlwifi/src/firmware/carried.rs:34`](../../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L34 "0x7740")); this card has not run, so the file records whether it lists and joins, or the line that says why not.
7. Reboot with VT-d off in the firmware: `log IOMMU > iommu-off.txt`, and a photo of the Device memory line of Proofs.
8. Sound: play the test sound in Settings through HDMI or the headphone jack; `log hda audio > audio.txt`.
9. USB: a stick and a keyboard in a Thunderbolt port, then through a hub: `log xhci usb > usb.txt`.

## What passes

- `igc-1.txt`: `[DRIVER-IGC] capsule spawned` ([`src/userspace/init/spawn_plan/drivers_nic.rs:55`](../../../src/userspace/init/spawn_plan/drivers_nic.rs#L55 "DRIVER-IGC")); `igc: up 125c link=up` (or 125b for the LM, [`userland/capsule_driver_igc/src/init/announce.rs:34`](../../../userland/capsule_driver_igc/src/init/announce.rs#L34 "text")); `igc: link up 2500 full` or the speed the router offers ([`userland/capsule_driver_igc/src/link/report.rs:32`](../../../userland/capsule_driver_igc/src/link/report.rs#L32 "text")); `[NET-CORE] bind: interface up on driver.igc_0` ([`userland/capsule_net_core/src/setup/log.rs:62`](../../../userland/capsule_net_core/src/setup/log.rs#L62 "tag")); a `[DHCP] lease <address>` line ([`userland/capsule_net_dhcp/src/dora/lease_line.rs:65`](../../../userland/capsule_net_dhcp/src/dora/lease_line.rs#L65 "push")). The pages in step 3 load, through Nym and through Tor too.
- `igc-2.txt`: `igc: link down`, then `link up`, then a new lease.
- No `[EXIT] driver.igc_0` line anywhere; no line holds a MAC address.
- `vmd.txt`, with VMD on: `[VMD] 7d0b ...: RST/VMD is on; bringing up the drives behind it` ([`src/drivers/pci/vmd/report.rs:33`](../../../src/drivers/pci/vmd/report.rs#L33 "str")) and a function of class 010802; with it off, `[VMD] no Intel VMD on segment 0` ([`src/drivers/pci/vmd/ensure.rs:37`](../../../src/drivers/pci/vmd/ensure.rs#L37 "Line")). Either way the installer lists the NVMe disk, or says to switch the storage mode.
- `wifi.txt`: a scan list, a join and a lease, or a line naming 8086:7740 and why it is not run.
- `audio.txt`: `[DRIVER-HDA] capsule spawned` ([`src/userspace/init/spawn_plan/drivers_storage.rs:58`](../../../src/userspace/init/spawn_plan/drivers_storage.rs#L58 "DRIVER-HDA")) and the codec found; a sound heard.
- `usb.txt`: the xHCI driver bound both the PCH and the TCSS controllers; the stick lists in Files.

[nuc15]: https://www.asus.com/displays-desktops/nucs/nuc-mini-pcs/asus-nuc-15-pro/techspec/
