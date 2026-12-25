# capsule_driver_bt_usb

Status: in Standard (`microkernel-full-gui`,
[`Cargo.toml:1310`](../../Cargo.toml#L1310 "nonos")), spawned at boot wherever an xHCI host is
([`drivers_bt.rs:26-35`](../../src/userspace/init/spawn_plan/drivers_bt.rs#L26-L35 "nonos")); not
in Hardened or Air-Gapped, which take Bluetooth out (`radioFeatures`,
[`config.nix:72`](../../tools/nix/config.nix#L72 "radioFeatures"),
[`config.nix:132`](../../tools/nix/config.nix#L132 "radioFeatures"),
[`config.nix:140`](../../tools/nix/config.nix#L140 "radioFeatures")). Its trust set is in
`nonos-data/trust/capsules`
([driver_bt_usb.manifest.bin](../../nonos-data/trust/capsules/driver_bt_usb.manifest.bin)). The
host proofs of the Realtek patch loader pass on a modelled RTL8821C
([nonos_bt_rtl_proofs](../nonos_bt_rtl_proofs/README.md)); it is not yet run on hardware.

## Role

`capsule_driver_bt_usb` is a Bluetooth LE host for USB controllers
([`main.rs:17-21`](src/main.rs#L17-L21 "usb")). It finds a controller on the ports of
driver.xhci0 ([`pipes.rs:17-19`](src/usb/pipes.rs#L17-L19 "xhci0")), brings it up with standard
HCI commands after the setup its vendor needs, and sends a controller of any other vendor no
vendor command ([`mod.rs:4-5`](src/vendor/mod.rs#L4-L5 "vendor")). It finds a HID keyboard or mouse
with a passive scan ([`find.rs:62`](src/link/find.rs#L62 "scan_passive")), pairs with LE Secure
Connections ([`again.rs:18`](src/link/again.rs#L18 "Secure")), and posts the input of the device
as driver.usb_hid0 posts a USB keyboard and mouse
([`keys.rs:17-18`](src/hid/keys.rs#L17-L18 "HID")).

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

The class is [`descriptor.rs:27`](../nonos_bt_hci/src/usb/descriptor.rs#L27 "CLASS"); the handle
`driver.bt_usb0` is [Capsule.mk](Capsule.mk#L10 "CAPSULE_HANDLE").

## Parts

- [What it needs from driver.xhci0, the layers, Realtek controllers and a link](docs/controllers.md)
- [MediaTek and Intel controllers, and what is not yet done](docs/vendors.md)
- [The log, the NBTC v2 protocol and the contract](docs/nbtc.md)
- [The microkernel and interface contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [The failure model, the implemented surface, wire, state, operating rules and release](docs/release.md)
