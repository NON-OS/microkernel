# Real-hardware checklist: Bluetooth

The Bluetooth checks on the reference laptop and on the Intel and MediaTek laptops.

## Bluetooth on the reference laptop: the RTL8821CE Realtek controller

The RTL8821CE combo card carries Wi-Fi on PCIe (10ec:c821,
`capsule_driver_rtl8821ce`) and Bluetooth on the internal USB of the laptop,
behind xHCI (`capsule_driver_bt_usb`). The Bluetooth half needs Realtek
patch before it is used: the capsule loads `rtl8821c_fw.bin` and
`rtl8821c_config.bin` (linux-firmware, embedded, [`realtek/firmware.rs:12`](../../userland/capsule_driver_bt_usb/src/vendor/realtek/firmware.rs#L12 "FW")) with `nonos_bt_rtl`,
then brings it up and pairs Bluetooth LE keyboards and mice. It is
host-proven on a modelled RTL8821C only; this boot is its first on real
hardware. The `bt-usb:` lines print on a development image
(`standard-dev`; `Debug` granted). Hardened and Air-Gapped carry no
Bluetooth at all: both drop `radioFeatures` ([`config.nix:72`](../../tools/nix/config.nix#L72 "radioFeatures")).

- [ ] Before booting, under Linux if the HP has it: save `lsusb` (the
      Bluetooth line: 0bda:b00a, 0bda:c821 or 13d3:3529, [`nonos_bt_rtl ids.rs:18-22`](../../userland/nonos_bt_rtl/src/ids.rs#L18-L22 "RTL8821C_OTHER_VENDORS")), and
      `dmesg | grep -i 'bluetooth: hci0: RTL'` (its `rom_version status=0
      version=N`, `loading rtl_bt/rtl8821c_fw.bin` and `fw version 0x...`
      lines). The ROM version decides which patch is sent.
- [ ] Power the laptop fully off first (not a reboot from Linux): a patch
      Linux loaded survives a warm reboot, and the capsule then rightly
      says `Realtek controller runs its own firmware` ([`realtek/mod.rs:22`](../../userland/capsule_driver_bt_usb/src/vendor/realtek/mod.rs#L22 "say")) instead of loading.
      Try that warm case too, second, and note which line it gave.
- [ ] Boot a `standard-dev` image. In the Terminal: `log bt-usb`. Expected,
      in order: `bt-usb: started, looking for a controller` ([`run/drive.rs:33`](../../userland/capsule_driver_bt_usb/src/run/drive.rs#L33 "say")), then within a
      few seconds `bt-usb: Realtek patch loaded: ROM 1, firmware
      1975054488, 139 fragments` (ROM 0: 78 fragments; [`realtek/mod.rs:29`](../../userland/capsule_driver_bt_usb/src/vendor/realtek/mod.rs#L29 "Realtek")), then
      `bt-usb: controller up` ([`run/controller.rs:66`](../../userland/capsule_driver_bt_usb/src/run/controller.rs#L66 "say")).
- [ ] A refusal names its step: `controller not usable: ...` ([`run/probe.rs:54`](../../userland/capsule_driver_bt_usb/src/run/probe.rs#L54 "say"); binding; for
      `ACL endpoints refused` keep the whole log), `Realtek patch not
      loaded: no patch for this ROM version` (keep the Linux `rom_version`
      line), `... controller failed or refused the setup` (a fragment
      refused; [`error.rs:45-50`](../../userland/nonos_bt_rtl/src/error.rs#L45-L50 "NoPatchFor")), `controller given back: ...` ([`run/drive.rs:60`](../../userland/capsule_driver_bt_usb/src/run/drive.rs#L60 "say")). Keep that line.
- [ ] Settings, Bluetooth: Controller reads `Controller ready`, Status
      `Looking for devices`, Scanning `On` ([`said.rs:34-47`](../../userland/capsule_settings/src/bluetooth/panel/said.rs#L34-L47 "Controller")).
- [ ] A BLE keyboard (one that pairs by passkey): put it in pairing mode,
      press P on the page. The Asks row shows `Type NNNNNN on it, then
      its Enter`; type those six digits on the keyboard and Enter. The log
      shows `bt-usb: connected` ([`run/links.rs:81`](../../userland/capsule_driver_bt_usb/src/run/links.rs#L81 "say")), `paired` ([`paired.rs:29`](../../userland/capsule_driver_bt_usb/src/link/paired.rs#L29 "say")), `bond kept` ([`userland/capsule_driver_bt_usb/src/run/env.rs:45`](../../userland/capsule_driver_bt_usb/src/run/env.rs#L45 "say")), `HID ready:
      keyboard` ([`att.rs:60`](../../userland/capsule_driver_bt_usb/src/link/att.rs#L60 "say")), and no digits. Type in the Terminal: the letters appear.
      The Paired devices row reads `Paired with a passkey or number
      checked`, `Connected, battery N%`.
- [ ] A BLE mouse: P again, then pairing mode on the mouse. It pairs with
      nothing asked (`Paired without a code check`, [`addr.rs:42`](../../userland/capsule_settings/src/bluetooth/panel/addr.rs#L42 "Paired")); the pointer
      moves and the buttons click. A keyboard that paired by Just Works
      would not type: the log says `keys not posted: paired with no
      passkey typed` ([`att.rs:66`](../../userland/capsule_driver_bt_usb/src/link/att.rs#L66 "say")).
- [ ] Switch the keyboard off and on: `link lost` ([`ended.rs:47`](../../userland/capsule_driver_bt_usb/src/run/ended.rs#L47 "say")), then `encrypted with the
      kept bond` ([`again.rs:46`](../../userland/capsule_driver_bt_usb/src/link/again.rs#L46 "say")) and it types again without pairing. F forgets it.
- [ ] With the keyboard connected, press `B` on the Bluetooth page: within a
      second `link ended: the radio was turned off`, `controller given back:
      Bluetooth turned off` ([`say.rs:49`](../../userland/capsule_driver_bt_usb/src/run/say.rs#L49 "Off")), then
      `off; the radio stays down until Bluetooth is turned on` once
      ([`run/drive.rs:41`](../../userland/capsule_driver_bt_usb/src/run/drive.rs#L41 "say")), and no more `bt-usb:` lines. The keyboard stops
      typing and the Controller row reads `Radio off; nothing is sent to it`.
      Restart: it stays off. `B` again: `controller up`, and the keyboard
      comes back on its kept bond, not paired afresh.
- [ ] With Wi-Fi joined, pair and type again: the card Wi-Fi and
      Bluetooth share one antenna, and NONOS sets no coexistence; note any
      drop in either.
- [ ] Send back: `log bt-usb > bt.txt`, the boot log (`log > boot-log.txt`),
      the Linux lines above, the keyboard and mouse make and model.
      No `bt-usb:` line carries a Bluetooth address, a device name, a key
      or a passkey; report any that does.

## Bluetooth on the Intel and MediaTek laptops: T14 Intel, NUC 15 Pro, T14 AMD

The same capsule as the HP (`capsule_driver_bt_usb`), with the setup of the vendor before bring-up
([vendors.md](../../userland/capsule_driver_bt_usb/docs/vendors.md), "Intel
controllers" and "MediaTek MT7921 and MT7922"). Host-proven only; each of
these boots is the first on real hardware. Pairing, the page and what to send
back are the HP section above; only the setup lines differ. Use a
`standard-dev` image so the `bt-usb:` lines print.

- [ ] Before booting, under Linux if the machine has it: save `lsusb` (the
      8087:... or 0e8d:... Bluetooth line) and `dmesg | grep -i
      'bluetooth: hci0'` (Intel: the `Found device firmware: intel/ibt-...`
      line; MediaTek: `HW/SW Version` and the `BT_RAM_CODE_...` name).
- [ ] Power fully off first, as on the HP: firmware Linux loaded survives a
      warm reboot.
- [ ] T14 Intel (AX201 or AX211) and NUC 15 Pro (BE201 on Arrow Lake CNVi):
      `log bt-usb` shows `bt-usb: intel: sending ibt-...` ([`intel/steps.rs:58`](../../userland/capsule_driver_bt_usb/src/vendor/intel/steps.rs#L58 "say"); AX201
      `ibt-19-0-4`, AX211 `ibt-1040-0041`; the BE201 sends
      `ibt-0190-0291-iml` first, then `ibt-0190-0291-usb`; [`intel/files.rs:21-47`](../../userland/capsule_driver_bt_usb/src/vendor/intel/files.rs#L21-L47 "include_bytes")), then `intel:
      booted, DDC from ibt-...` ([`intel/steps.rs:64`](../../userland/capsule_driver_bt_usb/src/vendor/intel/steps.rs#L64 "say")) and `bt-usb: controller up`. A controller
      already running the carried build says `intel: firmware already
      running: ibt-...` ([`intel/steps.rs:45`](../../userland/capsule_driver_bt_usb/src/vendor/intel/steps.rs#L45 "say")); one running another says `running firmware is not
      ..., sent back to load it` and is found again. `firmware not carried:
      ...` ([`intel/steps.rs:49-55`](../../userland/capsule_driver_bt_usb/src/vendor/intel/steps.rs#L49-L55 "refuse")) names a file this release lacks: keep that line and the Linux
      one. On the BE201, a refusal after the loader stage may be the DSBR
      word, which NONOS sends as zero (Linux reads it from a UEFI
      variable; [`intel/fresh.rs:54`](../../userland/capsule_driver_bt_usb/src/vendor/intel/fresh.rs#L54 "DSBR")): keep the whole log.
- [ ] T14 AMD (MT7922): boot live from a stick built with the firmware
      package (the Wi-Fi section above; an installed disk has no package
      yet). `log bt-usb` shows `bt-usb: MediaTek MT7922 patched: N sections
      sent, M held` ([`mediatek/mod.rs:46`](../../userland/capsule_driver_bt_usb/src/vendor/mediatek/mod.rs#L46 "say")), then `controller up`. `MediaTek controller not set up:
      ...` ([`mediatek/mod.rs:50`](../../userland/capsule_driver_bt_usb/src/vendor/mediatek/mod.rs#L50 "say")) names the step; `the firmware package is missing from the boot
      medium` ([`mediatek/fail.rs:38`](../../userland/capsule_driver_bt_usb/src/vendor/mediatek/fail.rs#L38 "Missing")) means the stick has no `EFI/nonos/firmware/mediatek/`.
- [ ] Then the pairing steps of the HP section: a passkey keyboard, a Just Works
      mouse, switch the keyboard off and on. On a combo card note any Wi-Fi
      or Bluetooth drop while both run: NONOS sets no coexistence.
- [ ] Send back: `log bt-usb > bt.txt`, `log > boot-log.txt`, the Linux
      lines, and the keyboard and mouse make and model.
