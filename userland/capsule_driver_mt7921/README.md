# capsule_driver_mt7921

## Role

`capsule_driver_mt7921` is the MediaTek MT7921, MT7922 and MT7920 PCIe Wi-Fi hardware capsule
(14c3:7961, 7922, 0608, 0616, 7920; 0b48:7922, [`ids.rs:13-23`](src/ids.rs#L13-L23 "VENDOR_MEDIATEK")),
written from the mt76 of Linux v6.12 ([`ids.rs:8`](src/ids.rs#L8 "Linux")). It owns the device
claim, the BAR mapping, the WFDMA rings, the firmware download, the MCU bring-up, the channel
requests and the frame descriptors for `driver.mt7921e0`
([Capsule.mk](Capsule.mk#L12 "CAPSULE_HANDLE")).

```text
net.core, Settings, setup wizard (the only senders the kernel admits)
 |
 v
driver.mt7921e0 (shared soft-MAC station over this radio)
 |   brokered MMIO/DMA, polled            MkInstallSource (kinds 0x20..0x25)
 v                                         ^
MediaTek MT7921/MT7922 PCIe device         loader: EFI/nonos/firmware/mediatek
```

The senders the kernel admits are `WIFI_STACK`
([`held_cards.rs:47-52`](../../src/services/registry/held_cards.rs#L47-L52 "net")); the six
firmware slots start at kind 0x20 ([`package.rs:27`](src/fw/package.rs#L27 "SLOT_FIRST"),
[`pins.rs:13`](src/fw/pins.rs#L13 "PINS")).

The 802.11 management, SAE and the WPA2 handshakes and the receive checks run in the shared
`nonos_wifi_core` crate ([`mod.rs:6-7`](src/serve/mod.rs#L6-L7 "SoftStation")); CCMP-128 runs in
the chip, on the keys the station installs once a join or a rekey is done, as Linux
`mt7921_set_key` installs them ([`keys.rs:7`](src/radio/keys.rs#L7 "mt7921_set_key"),
[`key.rs:6`](src/vif/key.rs#L6 "mt7921_set_key")). IP and above stay in the upper network
capsules. This capsule drives the radio and moves frames; it holds no profile and no credential,
and keeps no key past the command that carries it. Host-proven only: no card has run it
([mt7921 page](../../docs/drivers/wifi/mt7921.md)).

The firmware of the card is never in this capsule: the loader reads the pinned package from the
boot medium and the driver refuses any file whose sha256 is not the one in `src/fw/pins.rs`
([`package.rs:6-12`](src/fw/package.rs#L6-L12 "firmware")).

The stage map with its Linux citations, the firmware package and what is not done:
[docs/drivers/wifi/mt7921.md](../../docs/drivers/wifi/mt7921.md).

## Parts

- [Contract, authority, privacy and the surface](docs/contract.md)
- [Lifecycle, failures, release and verification](docs/release.md)

## Source

- `src/hw`: the register window (fixed map, L1 remap) ([mod.rs](src/hw/mod.rs#L6 "BAR0")).
- `src/power`: ownership, identity, the WFSYS reset ([mod.rs](src/power/mod.rs#L6 "Power")).
- `src/dma`: grants, descriptors, the six rings, the WFDMA ([mod.rs](src/dma/mod.rs#L6 "WFDMA")).
- `src/mcu`: command frames, events, the send and wait ([mod.rs](src/mcu/mod.rs#L6 "MCU")).
- `src/fw`: the package pins, its read and check, patch and RAM download ([mod.rs](src/fw/mod.rs#L6 "firmware")).
- `src/init`: capabilities, efuse mode, MAC enable, channel domain, RX path ([mod.rs](src/init/mod.rs#L6 "MAC")).
- `src/vif`: the interface, BSS, station records, channel requests, filter ([mod.rs](src/vif/mod.rs#L6 "BSS")).
- `src/mac`: TXD/TXP, RXD, tokens, transmit-free reports, rates ([mod.rs](src/mac/mod.rs#L6 "frame")).
- `src/radio`: the `Radio` the shared station drives ([mod.rs](src/radio/mod.rs#L6 "station")).
- `src/bringup`, `src/serve`: the stages in order, and the service loop
  ([mod.rs](src/bringup/mod.rs#L6 "Bring"), [mod.rs](src/serve/mod.rs#L6 "Serving")).
