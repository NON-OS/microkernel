# rtl8821ce_proofs

Host proofs for the RTL8821CE Wi-Fi driver (`capsule_driver_rtl8821ce`). The
crate includes the shipping driver source with `#[path]` and drives it against
a modelled register file, and links `nonos_wifi_core` as the capsule does. Its
access point simulator is `nonos_wifi_core_proofs/src/ap_sim.rs`, included the
same way.
The receive path is also fuzzed: [`fuzz/`](fuzz/README.md) holds the
`rtl8821ce_rx` target, run nightly from `fuzz/targets.json`.

## What it proves

266 `#[test]` functions, among them:

- the power sequence, efuse read, firmware header, sections, staging and
  download over DDMA and H2C (`pwr_tests`, `efuse_tests`, `fw_tests`,
  `sections_tests`, `staging_tests`, `ddma_tests`, `download_tests`,
  `h2c_tests`, `prep_tests`);
- the MAC, PHY and RF init tables and the receive path (`mac_tests`,
  `mac_trx_tests`, `phy_tests`, `phy_rxpath_tests`, `tables_tests`);
- the receive ring and descriptor checks (`rx_tests`);
- the passive scan, and that the beacon hunt sends a probe only for a network
  marked hidden, naming only it (`scan_tests`, `connect_tests`);
- association, the link and the link port net_core drives (`assoc_tests`,
  `link_tests`, `linkport_tests`);
- the hardware security engine key install (`sec_tests`);
- how long a scan drain pass of a full ring and a channel hop hold the core,
  and that the serve loop sleeps on a receive that fails at once, printed
  for `tools/radio-hold.sh` (`scanner_tests::hold`);
- on a low battery the background scan rests five minutes on the first
  channel between sweeps, and sweeps back to back on the charger; the rule
  is the capsule's own (`scanner_tests::rest`);
- the answer to a frame neither request family takes (`serve_refuse_tests`);
- every DMA region within 32-bit reach and the rings set before the engines
  run (`dma_tests`), and a card that left the bus (`linkport_tests::gone`);
- power save: the Link Control of the host, the L1 enables of the chip, the watch, the
  firmware commands and reserved pages, on the link and the serving radio
  (`ps_tests`, `serve::busy_tests`, `serve::sleep_tests`);
- the signal read from the PHY status, and the hunt and the scan list ranked
  and filled by it (`signal_tests`, `serve::connect::rank_tests`,
  `serve::scan_signal_tests`);
- the whole serve stage, mounted file by file with a libc shim for its kernel
  calls, fed hostile requests from net_core and strangers, and a hunt fed
  hostile frames (`serve::hostile_tests`, `serve::connect::hunt_tests`).

The crate includes `firmware/rtw8821c_fw.bin` with `include_bytes!`; without
that file it does not compile.

## What it does not prove

That a real RTL8821CE accepts this sequence, joins a network or carries data.
No hardware log for this driver is committed.

## Run

```sh
cd userland/rtl8821ce_proofs && cargo test --release
```

See [drivers](../../docs/drivers/README.md) and
[proofs](../../docs/overview/proving-the-kernel.md).
