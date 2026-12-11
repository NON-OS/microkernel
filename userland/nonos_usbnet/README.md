# nonos_usbnet

The core every USB network class driver shares: the client side of
driver.xhci0 (with a polled bulk IN, so an idle link never holds the
controller), the descriptor walk, the NNET frame service net.core and net.l2
speak, and the search for the device. A driver capsule brings its binding
and its transfer framing and calls `run`.

These driver capsules build on it:
[capsule_driver_ax88179](../capsule_driver_ax88179/README.md),
[capsule_driver_bt_usb](../capsule_driver_bt_usb/README.md),
[capsule_driver_ccid](../capsule_driver_ccid/README.md),
[capsule_driver_cdc_acm](../capsule_driver_cdc_acm/README.md),
[capsule_driver_cdc_ecm](../capsule_driver_cdc_ecm/README.md),
[capsule_driver_cdc_ncm](../capsule_driver_cdc_ncm/README.md),
[capsule_driver_fido](../capsule_driver_fido/README.md),
[capsule_driver_netvsc](../capsule_driver_netvsc/README.md),
[capsule_driver_rndis](../capsule_driver_rndis/README.md),
[capsule_driver_rtl8153](../capsule_driver_rtl8153/README.md),
[capsule_driver_usb_audio](../capsule_driver_usb_audio/README.md),
[capsule_driver_usb_mic](../capsule_driver_usb_mic/README.md),
[capsule_driver_uvc](../capsule_driver_uvc/README.md).

## Build and test

```
cargo build --manifest-path userland/nonos_usbnet/Cargo.toml
cargo test --manifest-path userland/usbnet_proofs/Cargo.toml
```

The crate has no tests of its own.
[usbnet_proofs](../usbnet_proofs/README.md) mounts its modules at the same
paths the drivers name and proves them against a played driver.xhci0, with
fuzz targets for every reply it reads.

## Limits

No test reaches a USB controller; the device and the controller are played
by the proofs.
