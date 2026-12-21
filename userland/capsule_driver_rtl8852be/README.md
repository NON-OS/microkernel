# capsule_driver_rtl8852be

## Role

`capsule_driver_rtl8852be` is the Realtek RTL8852BE PCIe Wi-Fi hardware
capsule (PCI 10ec:b852 and 10ec:b85b, the ids of Linux v6.12
`rtw89/rtw8852be.c`, [`ids.rs:9-10`](src/ids.rs#L9-L10 "RTL8852BE_DEVICE_IDS")). It owns the device claim, the BAR mapping, the DMA
rings, the firmware download, the MAC, BB and RF bring-up and calibration,
channel switching and the frames in and out for `driver.rtl8852be0`
([Capsule.mk](Capsule.mk#L9 "CAPSULE_HANDLE")). The senders the kernel admits are those of every
Wi-Fi card ([`held_cards.rs:47-52`](../../src/services/registry/held_cards.rs#L47-L52 "net")).

```text
net.core, Settings, setup wizard (the only senders the kernel admits)
 |
 v
driver.rtl8852be0 -- brokered MMIO/DMA, polled --> Realtek RTL8852BE PCIe device
```

It is a port of Linux v6.12 `drivers/net/wireless/realtek/rtw89/` for
this one chip, run as a 20 MHz legacy (802.11a/b/g rate) station
([`chan.rs:3-6`](src/chan.rs#L3-L6 "MHz")). The
station above the frames is the shared `nonos_wifi_core` soft-MAC station
(`SoftStation`): scanning, authentication (open and WPA3-SAE),
association, the WPA2 and WPA3 handshakes and the receive checks;
CCMP-128 runs in the chip on keys the station installs, as rtw89 installs
them (the station writes each data frame CCMP header,
[`radio_impl.rs:5-6`](src/radio/radio_impl.rs#L5-L6 "CCMP")). IP, DHCP, DNS and sockets stay in the upper network
capsules. The link protocol, which puts raw frames on the air, is served
only to the process that owns `net.core` ([`serve.rs:4-5`](src/serve.rs#L4-L5 "gate")).

The chip is driven with no interrupt: the rings are polled between
requests, once every 100 ms when none comes
([`serve.rs:22`](src/serve.rs#L22 "IDLE_TIMEOUT_MS"), [`serve.rs:41`](src/serve.rs#L41 "IDLE_TIMEOUT_MS")).

## What it does not do

TSSI and DPK are not ported: TX power is open loop, from rtw89
world-wide regulation tables ([gen_txpwr.py](tables/gen_txpwr.py),
[hardware](docs/hardware.md)). No HT, VHT or HE rates, no 40/80 MHz channels
([`chan.rs:6`](src/chan.rs#L6 "MHz")), no 6 GHz, no power save (the chip stays awake; no PS
command is ever sent), no Bluetooth coexistence engine (the antenna is granted to Wi-Fi alone,
[`coex/mod.rs:3-5`](src/coex/mod.rs#L3-L5 "WL")), no RSSI reading (frames report 0, "no reading",
[`frames.rs:39`](src/radio/frames.rs#L39 "rssi_dbm")), and no single-antenna board variant (it
stops at `NoAirPath`, [`up.rs:36`](src/bring/up.rs#L36 "NoAirPath")).

## Parts

- [Contract, authority, privacy and the surface](docs/contract.md)
- [Lifecycle, failures and release](docs/lifecycle.md)
- [The bring-up, stage by stage, with the Linux functions](docs/stages.md)
- [Firmware and table licences](docs/licence.md)
- [Verification: the host proofs and their mutants](docs/verification.md)
- [Real hardware bring-up, and what is not a goal](docs/hardware.md)
- [The firmware file](firmware/README.md)
- [The generated tables](tables/README.md)
