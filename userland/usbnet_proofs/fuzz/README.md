# usbnet_proofs fuzz targets

cargo-fuzz targets for the USB network core (`userland/nonos_usbnet`): how
it reads the replies of driver.xhci0. Each target runs the shipped source,
mounted by path, on arbitrary input and checks the properties its file
states at the top, beyond the absence of a panic.

| Target | Input and property |
|---|---|
| `usbnet_bulk_in` | driver.xhci0 reply to one bulk IN poll, carrying the device bytes and their count, any way it may come, read by the XhciBus of the core::bulk_in_poll, which the NCM, ECM and AX88179 drivers' buses call |
| `usbnet_xhci_replies` | driver.xhci0 reply to a control transfer in or out, an interrupt IN look, a bulk OUT or an interrupt OUT, any way it may come, read by the XhciBus of the core, the bus every USB NIC driver binds and moves frames through |

Every target here is registered in `fuzz/targets.json` under `ci`.

Run one locally with a nightly toolchain and cargo-fuzz:

    cd userland/usbnet_proofs/fuzz
    cargo fuzz run usbnet_bulk_in -- -max_total_time=60

A crash leaves its input under `artifacts/<target>/`; the corpus each run
grows is under `corpus/<target>/`. See [fuzz/README.md](../../../fuzz/README.md)
for how CI runs them.
