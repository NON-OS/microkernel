# Real-hardware checklist: MediaTek MT7921 and MT7922

The checks for the MediaTek Wi-Fi cards.

## MediaTek MT7921 and MT7922

The mt7921e driver (14c3:7961 MT7921E/RZ608, 14c3:0616 and 14c3:7922
MT7922/RZ616, 14c3:0608, 14c3:7920, 0b48:7922, [`ids.rs:17-24`](../../userland/capsule_driver_mt7921/src/ids.rs#L17-L24 "PCI_IDS")) is host-proven only: it has
never run on a card. A first boot is its test. The `[mt7921]` lines print on
a development image (`Debug` granted to the capsule); on another image the
Settings Wi-Fi panel shows the stage. A ThinkPad T14 Gen 4 AMD carries the
MT7922.

- [ ] What to boot: the sealed `standard` image (or a `standard-dev` from
      `tools/nonos-dev-image`) at or after the commit whose seal places the
      firmware package, or `make nonos-mk-usb-img`. Either way the stick
      `EFI/nonos/firmware/mediatek/` holds six `WIFI_*` files and
      `LICENCE.mediatek` ([`mediatek_firmware.py:28`](../../scripts/mediatek_firmware.py#L28 "ESP_DIR"), [`fw/package.rs:34`](../../userland/capsule_driver_mt7921/src/fw/package.rs#L34 "FILES"); check with `mdir` or by mounting the stick). A stick
      without them boots silently past them and the panel reads "The firmware
      package is missing from the boot medium" ([`stage_kind.rs:72`](../../userland/nonos_wifi_client/src/driver/stage_kind.rs#L72 "PackageMissing")). Boot it live: an installed
      disk does not carry the package yet. Wi-Fi on in the firmware settings.
- [ ] Before: if the machine runs Linux, save `lspci -nn -d 14c3:` and
      `dmesg | grep -i mt79` (the `HW/SW Version` and `WM Firmware Version`
      lines). Booting straight from Windows or Linux (a warm reboot) is
      fine and worth trying once: the driver resets a card left running.
- [ ] Power and identity: `[mt7921] stage power: driver owns the card` ([`bringup/mod.rs:57`](../../userland/capsule_driver_mt7921/src/bringup/mod.rs#L57 "line")), then
      `[mt7921] chip 0x00007961 rev 0x000000NN` ([`bringup/mod.rs:62`](../../userland/capsule_driver_mt7921/src/bringup/mod.rs#L62 "Line"); or `0x00007922`, or
      `0x00007920`). `stopped at stage 2` or `stage 3` here ([`bringup/mod.rs:46`](../../userland/capsule_driver_mt7921/src/bringup/mod.rs#L46 "Line")): keep the line.
- [ ] Package: `[mt7921] package: WIFI_MT7922_patch_mcu_1_1_hdr.bin verified`
      and `... WIFI_RAM_CODE_MT7922_1.bin verified` (the MT7961 or 1a names
      on the other chips, [`package.rs:25-33`](../../userland/capsule_driver_mt7921/src/bringup/package.rs#L25-L33 "Line")). `missing` is stage 10: the stick has no package;
      `does not match its sha256` is stage 11: the files are those of
      another release. Neither touches the card past its ownership.
- [ ] Rings and firmware: `[mt7921] stage rings: WFDMA on, six rings
      armed` ([`rings.rs:38`](../../userland/capsule_driver_mt7921/src/bringup/rings.rs#L38 "line")), `[mt7921] stage firmware: patch and RAM code running`,
      `[mt7921] stage mac: up, bands 1,1` ([`start.rs:30-42`](../../userland/capsule_driver_mt7921/src/bringup/start.rs#L30-L42 "line")). On a failure, `firmware failed at
      step N` (1 a bad patch, 2 the semaphore, 3 the announcement of a piece,
      4 its bytes, 5 the patch finish, 6 a bad RAM image, 7 the start,
      8 never ready, 9 the MCU ownership) or `mac init failed at step N`
      (1 capabilities, 2 efuse, 3 MAC enable, 4 channel domain, 5 RX path,
      6 transmit power limits), then `attempt N failed; resetting`; after
      three, `card quiet: WFDMA off, bus master off` ([`rings.rs:46`](../../userland/capsule_driver_mt7921/src/bringup/rings.rs#L46 "line")) and `stopped at stage 4`.
- [ ] Interface: `[mt7921] stage interface: station added` ([`start.rs:71`](../../userland/capsule_driver_mt7921/src/bringup/start.rs#L71 "line")), `[mt7921] stage
      ready: scanning` ([`bringup/mod.rs:42`](../../userland/capsule_driver_mt7921/src/bringup/mod.rs#L42 "line")), `[mt7921] serving driver.mt7921e0` ([`serve/mod.rs:46`](../../userland/capsule_driver_mt7921/src/serve/mod.rs#L46 "line")). `stopped at
      stage 7` means the kernel gave no randomness.
- [ ] Scan: within about ten seconds the Settings panel lists the networks
      in range, 2.4 and 5 GHz. If it lists none, the status reply
      diagnostic words (chip, channel grants, grants missed, bad frames,
      refused commands) say whether the firmware ever granted a channel;
      keep the log.
- [ ] Join WPA3 first if the router offers it (WPA3 or WPA2/WPA3 mixed: the
      station picks SAE), then WPA2: the panel reads Joined. Both are proven
      on the host only; say which security the access point ran, and whether
      it is 2.4 or 5 GHz.
- [ ] Keys: as the join finishes, `[mt7921] pairwise key in the chip` and
      `[mt7921] group key in the chip` ([`keys.rs:37`](../../userland/capsule_driver_mt7921/src/radio/keys.rs#L37 "said")). `pairwise key refused by the
      firmware` means the station fell back to CCMP in software: report it,
      and whether DHCP still works (that says whether the chip passes up a
      protected frame it holds no key for). Joined with both keys in but no
      lease: the status reply bad-frames word rising means the chip
      reports decrypt errors; keep the log. Leave the link up past the
      group rekey of the access point (often an hour): a second `group key in the
      chip`, and traffic still flowing, is the rekey working.
- [ ] DHCP: `[NET-CORE] bind: interface up on driver.mt7921e0` ([`setup/log.rs:62`](../../userland/capsule_net_core/src/setup/log.rs#L62 "tag")), then a
      lease (`[NET-CORE] lease-status state=...`, [`userland/capsule_net_core/src/iface/dhcp/emit_status_selfcheck.rs:31`](../../userland/capsule_net_core/src/iface/dhcp/emit_status_selfcheck.rs#L31 "NET-CORE")); a page loads in the
      browser. Leave it a few minutes, on battery too: a line `[mt7921]
      ownership: taken back from the firmware, time N` ([`wake.rs:46`](../../userland/capsule_driver_mt7921/src/power/wake.rs#L46 "Line")) means the laptop
      power management took the card and the driver took it back (expected
      rarely, keep it); `ownership: the firmware holds the card and would
      not give it back` ([`wake.rs:35`](../../userland/capsule_driver_mt7921/src/power/wake.rs#L35 "Line")) means nothing is sent until it does, and `card
      stopped answering: radio off` ([`diag.rs:48`](../../userland/capsule_driver_mt7921/src/radio/diag.rs#L48 "line")) ends the session: either is the thing
      to report.
- [ ] Send back: the boot log (`log > boot-log.txt`), `log driver- exit >
      drivers.txt`, the Linux lines above if any, the laptop model and
      card, and the first `[mt7921]` line that differs from this list. The
      driver lines never carry a MAC address, SSID or BSSID.
