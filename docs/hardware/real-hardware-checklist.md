# The real-hardware checklist

One copy per machine and boot. Part of [the real-hardware kit](real-hardware-kit.md).

## Before booting

- [ ] Machine number from the kit, CPU family and memory size (no brand serials).
- [ ] Firmware settings: VT-d or AMD-Vi on or off; Secure Boot on or off; SATA mode
      (AHCI, RAID/RST or VMD); CSM or legacy boot off.
- [ ] The image commit and profile (`standard-dev` or `hardened-dev`).
- [ ] If the machine also runs Linux: `lspci -nn` and `lsusb` saved to a file.

## The boot

- [ ] The boot menu appears. Photo.
- [ ] The splash: how far it gets, whether it says devices are unconfined. Photo.
- [ ] The desktop appears, and how long after the boot menu, roughly.
- [ ] Keyboard types; the touchpad or mouse moves the pointer; buttons click.
- [ ] Screen at its native resolution; brightness keys change it (laptops).
- [ ] Sound from the speakers and the headphone jack; volume keys work.
- [ ] Wired network: a cable plugged in gets an address (Settings, Network).
- [ ] Wi-Fi: networks are listed, one joins, a page loads in the browser.
- [ ] Storage: the installer lists the internal disk (do not install unless that is the test).
- [ ] USB: a stick and a keyboard work in a port on the machine and in a hub.
- [ ] Battery level and charging state shown; the lid closes the screen (laptops).
- [ ] Proofs: the Device memory line, and what it says. Photo.

## Afterwards

- [ ] In the Terminal: `log > boot-log.txt`, then `log driver- exit > drivers.txt`.
- [ ] The hardware report, on a build that carries `hwreport` (no image profile does on
      2026-12-20, see [the tool](hwreport-tool.md)): it writes
      `/home/nonos/hwreport-<build>-<n>.txt` ([`save.rs:25`](../../userland/capsule_hwreport/src/pure/save.rs#L25 "HOME")); take it off the machine as [What to
      collect](report-collect.md#read-the-log-in-the-nonos-terminal) says.
- [ ] Anything that failed, in a sentence each: what you did, what you expected, what happened.

## Parts

- [Battery, AC and lid; the clock page; threads, revoke and the syscall kill](real-hardware-checklist-power-clock.md)
- [Intel Wi-Fi on a first boot, and the BE200 and BE201](real-hardware-checklist-intel-wifi.md)
- [Intel AX210, Meteor Lake, AX200 and AX201, and the cards not run](real-hardware-checklist-intel-wifi-ax.md)
- [MediaTek MT7921 and MT7922](real-hardware-checklist-mediatek.md)
- [USB Ethernet: ASIX AX88179 and Realtek RTL8153](real-hardware-checklist-usb-ethernet.md)
- [Realtek RTL8822CE and RTL8852BE Wi-Fi](real-hardware-checklist-realtek-wifi.md)
- [Bluetooth on the reference, Intel and MediaTek laptops](real-hardware-checklist-bluetooth.md)
