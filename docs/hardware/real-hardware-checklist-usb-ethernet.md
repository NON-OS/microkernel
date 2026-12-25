# Real-hardware checklist: USB Ethernet

The checks for the ASIX AX88179 and Realtek RTL8153 USB Ethernet adapters.

## USB Ethernet: ASIX AX88179

The AX88179 driver (`driver.ax88179_0`) is host-proven only: QEMU has no
AX88179 and it has never run on one. A first boot with a dongle is its
test. The `[usbnet ax88179]` lines print on a development image (`Debug`
granted to the capsule); on another image, Settings' Network page says
whether the wired interface came up.

- [ ] What to boot: a development image with `microkernel-driver-ax88179`
      added ([`Cargo.toml:884`](../../Cargo.toml#L884 "microkernel-driver-ax88179"); it is not in Standard until the project decides whether
      Linux-derived register programming may ship), with an AX88179 or
      AX88178A dongle (ASIX 0b95:1790 or 0b95:178a, [`ax/ids.rs:26-27`](../../userland/capsule_driver_ax88179/src/ax/ids.rs#L26-L27 "0x1790"), or a rebrand listed in
      [BINDING.md](../../userland/capsule_driver_ax88179/BINDING.md)) and a
      cable to a network with DHCP. Try it in a USB 3 port, then a USB 2
      port, then behind a hub.
- [ ] Before: if the machine runs Linux, save `lsusb -v -d 0b95:` (the
      vendor:product, bcdDevice and the configurations offered). An
      AX88179A or B may offer a CDC NCM configuration: say which.
- [ ] Bind: `[usbnet ax88179] port N: bound` ([`classify.rs:51`](../../userland/nonos_usbnet/src/scan/classify.rs#L51 "say_port")), then `[usbnet ax88179] port N
      up, drawn station address programmed` ([`say/line.rs:70`](../../userland/nonos_usbnet/src/say/line.rs#L70 "put")). A line `port N 0b95:1790: <step>
      errno E` ([`say/line.rs:37`](../../userland/nonos_usbnet/src/say/line.rs#L37 "say_port")) instead names the bring-up step the chip refused; keep it.
      `not this driver device` for the dongle means its vendor:product is
      not listed or it showed no vendor interface.
- [ ] Link: with the cable in, `[NET-CORE] bind: interface up on
      driver.ax88179_0` ([`setup/log.rs:62`](../../userland/capsule_net_core/src/setup/log.rs#L62 "tag")) within about ten seconds, then a lease
      (`[NET-CORE] lease-status state=...`, [`userland/capsule_net_core/src/iface/dhcp/emit_status_selfcheck.rs:31`](../../userland/capsule_net_core/src/iface/dhcp/emit_status_selfcheck.rs#L31 "NET-CORE")); a page loads in the browser.
      Note the speed the switch or router shows for the port (10, 100 or
      1000).
- [ ] Unplug the cable, wait ten seconds, plug it in: the lease comes back.
      Unplug the dongle: `[usbnet ax88179] device stopped answering, given
      back` ([`run/serve.rs:57`](../../userland/nonos_usbnet/src/run/serve.rs#L57 "say")); plug it in again: bound and up again.
- [ ] A download of a few hundred megabytes in the browser completes;
      note how long it took.
- [ ] Send back: the boot log (`log > boot-log.txt`), `log usbnet >
      usbnet.txt`, the `lsusb` output if any, the dongle make and model,
      and the first `[usbnet ax88179]` line that differs from this list.
      The logs never carry a MAC address or a serial number from this
      driver.

## Realtek RTL8153 USB Ethernet adapter

The RTL8153 driver (`capsule_driver_rtl8153`) is host-proven only: it has
never driven a real adapter. A first plug-in is its test. The `[usbnet
rtl8153]` lines print on a development image (`Debug` granted to the
capsule). Use a machine whose built-in Ethernet NONOS does not drive, or
leave its cable out, so the lease can only come through the adapter.

- [ ] What to plug: an RTL8153 or RTL8153B adapter (Realtek 0bda:8153, or a
      Lenovo, Microsoft, TP-Link, Linksys, Samsung or Nvidia rebrand; the
      ids are in [BINDING.md](../../userland/capsule_driver_rtl8153/BINDING.md)), with a
      cable to a network that serves DHCP. If the machine also runs Linux,
      save `lsusb` and `dmesg | grep r8152` (its `Detected version` line).
- [ ] Boot a development image with `microkernel-driver-rtl8153` added ([`Cargo.toml:852`](../../Cargo.toml#L852 "microkernel-driver-rtl8153"); it
      is not in Standard until the project decides whether Linux-derived register
      programming may ship), then plug
      the adapter into a USB 3 port on the machine (not a hub) once the
      desktop is up; then try it again plugged in before boot.
- [ ] In the Terminal: `log rtl8153 net-core`. Expected, in order:
      `[usbnet rtl8153] started, looking for a device` ([`run/serve.rs:44`](../../userland/nonos_usbnet/src/run/serve.rs#L44 "say")),
      `[usbnet rtl8153] port N: bound` ([`classify.rs:51`](../../userland/nonos_usbnet/src/scan/classify.rs#L51 "say_port")),
      `[usbnet rtl8153] port N up, drawn station address programmed` ([`say/line.rs:70`](../../userland/nonos_usbnet/src/say/line.rs#L70 "put")),
      `[NET-CORE] bind: interface up on driver.rtl8153_0` ([`setup/log.rs:62`](../../userland/capsule_net_core/src/setup/log.rs#L62 "tag")), then the lease
      line, `[NET-CORE] lease held, with a gateway` (or `with no gateway` where the
      network names none; the line gives no address,
      [`emit_lease_marker.rs:26`](../../userland/capsule_net_core/src/iface/dhcp/emit_lease_marker.rs#L26 "lease held, with a gateway")), and a page
      loads in the browser.
- [ ] A refusal names its step: `chip is an RTL8156, not this driver
      errno -19` (another chip under a listed id, [`rtl/model.rs:56`](../../userland/capsule_driver_rtl8153/src/rtl/model.rs#L56 "Err")), `chip never finished
      loading its settings errno -110`, `PHY never came on errno -110`,
      `MAC reset never finished errno -110`, `buffer link list never ready
      errno -110` ([`rtl/bounds.rs:33-43`](../../userland/capsule_driver_rtl8153/src/rtl/bounds.rs#L33-L43 "AUTOLOAD")). Keep that line and the vendor:product it names.
- [ ] Unplug the cable, then plug it back: the link reads down, then up,
      and the lease comes back. Unplug the adapter: `device stopped
      answering, given back` ([`run/serve.rs:57`](../../userland/nonos_usbnet/src/run/serve.rs#L57 "say")); plug it in again: bound again.
- [ ] Send back: `log rtl8153 net-core > rtl8153.txt`, the boot log
      (`log > boot-log.txt`), the Linux lines above if any, the adapter
      make and model. No line from this driver carries a MAC address or a
      serial number.
