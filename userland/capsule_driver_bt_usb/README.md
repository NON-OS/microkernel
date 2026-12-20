# capsule_driver_bt_usb

Status: in Standard (`microkernel-full-gui`), spawned at boot wherever an
xHCI host is; not in Hardened or Air-Gapped, which take Bluetooth out
(`radioFeatures`, tools/nix/config.nix). Its trust set was written at the
0.9.3.5 seal (nonos-data/trust/capsules/driver_bt_usb.*). B-43 is in driver.xhci0. Host
proofs pass end to end on a modelled RTL8821C; not yet run on hardware.

## Role

`capsule_driver_bt_usb` is a Bluetooth LE host for USB controllers. It
finds a controller on the ports of driver.xhci0, brings it up with standard HCI
commands only, finds a HID keyboard or mouse with a passive scan, pairs
with LE Secure Connections, and posts the input of the device exactly as
driver.usb_hid0 posts a USB keyboard and those of mouse.

```text
Bluetooth keyboard or mouse
        |  LE, encrypted after pairing
        v
USB Bluetooth controller (class E0/01/01)
        |
        v
driver.xhci0 -- control OUT, interrupt IN (events), bulk pair (ACL)
        |
        v
driver.bt_usb0 -- HCI, L2CAP, SMP, ATT/GATT, HOGP --> input ring
```

## Parts

- [What it needs from driver.xhci0, the layers, Realtek controllers and a link](docs/controllers.md)
- [MediaTek and Intel controllers, and what is not yet done](docs/vendors.md)
- [The log, the NBTC v1 protocol and the contract](docs/nbtc.md)
- [The microkernel and interface contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [The failure model, the implemented surface, wire, state, operating rules and release](docs/release.md)
