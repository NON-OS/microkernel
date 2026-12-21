# capsule_driver_bt_usb: MediaTek and Intel controllers

This page covers the MediaTek MT7921 and MT7922 and the Intel controllers,
and what the capsule does not do yet.

## MediaTek MT7921 and MT7922

These answer HCI only once their ROM is patched ([`mod.rs:6-13`](../src/vendor/mediatek/mod.rs#L6-L13 "MediaTek")). A controller
Linux v6.12 `btusb.c` marks `BTUSB_MEDIATEK` for these chips (every 0e8d device with an
E0/01/01 interface, such as 0e8d:0608 and 0e8d:0616, and 28 modules by
Foxconn, Lite-On, AzureWave and 35f5, [`ids.rs:6-43`](../src/vendor/mediatek/ids.rs#L6-L43 "MediaTek")) is set
up as `btmtk_usb_setup` does, before Reset ([`setup.rs:6-12`](../src/vendor/mediatek/setup.rs#L6-L12 "MediaTek")):
1. its chip id, ROM version and flavour read (vendor request 0x63, [`reg.rs:6-10`](../src/vendor/mediatek/reg.rs#L6-L10 "registers")); an id
   or revision with no patch in the package is refused ([`chip.rs:6-12`](../src/vendor/mediatek/chip.rs#L6-L12 "chip"));
2. its patch read from the firmware package (`MkInstallSource` kind 0x26,
   `BT_RAM_CODE_MT7961_1_2_hdr.bin`, or 0x27,
   `BT_RAM_CODE_MT7922_1_1_hdr.bin`, [`files.rs:23-32`](../src/vendor/mediatek/files.rs#L23-L32 "Bluetooth")) and held to its pinned length and
   SHA-256 before the chip is touched ([`pins.rs:6-14`](../src/vendor/mediatek/pins.rs#L6-L14 "Bluetooth")). The files are never in this capsule:
   the MediaTek licence forbids a form the GPL or LGPL would cover, so they
   ship on the boot medium beside those of the Wi-Fi driver ([`files.rs:6-10`](../src/vendor/mediatek/files.rs#L6-L10 "MkInstallSource"));
3. the Bluetooth subsystem reset through the registers of the USB wrapper, done
   within 1 s ([`reset.rs:6-14`](../src/vendor/mediatek/reset.rs#L6-L14 "reset"), [`reset.rs:21-22`](../src/vendor/mediatek/reset.rs#L21-L22 "LOOK_MS"));
4. each section asked about over WMT (HCI vendor command 0xfc6f, answered
   by event 0xe4 on the default endpoint within 10 s, [`wmt.rs:24-27`](../src/vendor/mediatek/wmt.rs#L24-L27 "OPCODE")): one already applied
   is left, one in progress is asked again 100 ms later at most 20 times;
   the rest is sent in 250-octet blocks flagged 1, 2 ... 3 ([`load.rs:10-27`](../src/vendor/mediatek/load.rs#L10-L27 "progress"));
5. the endpoint reset option, then WMT function control 1: Bluetooth on ([`setup.rs:10-11`](../src/vendor/mediatek/setup.rs#L10-L11 "WMT")).

Any refusal is logged (`MediaTek controller not set up:` and why) and the
controller given back; `MediaTek MT7922 patched: 2 sections sent, 0
held` otherwise ([`mod.rs:42-51`](../src/vendor/mediatek/mod.rs#L42-L51 "setup")). `bt_usb_proofs` runs all of it but the glue against a
modelled chip ([`mod.rs:12-13`](../src/vendor/mediatek/mod.rs#L12-L13 "glue")).

## Not yet

- Bonds last for this boot only (Decision 27). They are kept in the
  keyring when it keeps the records of this capsule, else in the memory
  of the capsule until it stops; the log says which ([`bonds.rs:17-20`](../src/run/bonds.rs#L17-L20 "bonds"),
  [`bonds.rs:46-49`](../src/run/bonds.rs#L46-L49 "say")).
- Turning scanning off takes effect when the look under way ends, at
  most 10 s later ([`links.rs:38`](../src/run/links.rs#L38 "scan"), [`find.rs:32`](../src/link/find.rs#L32 "SCAN_MS")).
- Directed advertising to an older private address of this host is heard
  only from a controller with the Extended Scanner Filter Policies
  feature, bit 7 of the LE features ([`masks.rs:38-40`](../../nonos_bt_hci/src/host/masks.rs#L38-L40 "Extended"),
  [`bringup.rs:53-54`](../../nonos_bt_hci/src/host/bringup.rs#L53-L54 "extended")). Such a controller reports it as an LE
  Directed Advertising Report (7.7.65.11). The capsule takes it when the
  target resolves under the IRK of this host and the advertiser is bonded
  ([`aimed.rs:17-22`](../src/link/aimed.rs#L17-L22 "directed"), [`heard.rs:19-21`](../src/link/heard.rs#L19-L21 "Directed")).

## Intel controllers

`src/vendor/intel/` loads an Intel controller (vendor 0x8087, [`mod.rs:50`](../src/vendor/intel/mod.rs#L50 "VID"), the products
the btusb.c of Linux v6.12 marks BTUSB_INTEL_COMBINED, [`ids.rs:17-30`](../src/vendor/intel/ids.rs#L17-L30 "products")) before the standard
bring-up, in the order `btintel_setup_combined` gives ([`mod.rs:17-23`](../src/vendor/intel/mod.rs#L17-L23 "Intel")): Intel Read Version
(0xfc05) in TLV form ([`fresh.rs:30`](../src/vendor/intel/fresh.rs#L30 "READ_VERSION")), or the old form for JfP to CcP, with
Read Boot Params (0xfc0d) ([`legacy.rs:17-23`](../src/vendor/intel/legacy.rs#L17-L23 "TyP")); the firmware file chosen as
`btintel_get_fw_name_tlv` (or `btintel_get_fw_name`) names it ([`name.rs:17-22`](../src/vendor/intel/name.rs#L17-L22 "btintel_get_fw_name_tlv")); Secure Send
(0xfc09, on bulk OUT, [`ask.rs:17-20`](../src/vendor/intel/ask.rs#L17-L20 "Commands")) of the CSS header, public key and signature (RSA, or
ECDSA from TyP on, [`sfi.rs:17-22`](../src/vendor/intel/sfi.rs#L17-L22 "RSA")), then the commands in
aligned runs, in fragments of at most 252 octets ([`send.rs:17-27`](../src/vendor/intel/send.rs#L17-L27 "Secure")); the Secure Send Result
within 5 s ([`download.rs:17-21`](../src/vendor/intel/download.rs#L17-L21 "firmware")); Intel Reset (0xfc01) to the file boot address and its bootup
event within 1 s ([`boot.rs:17-21`](../src/vendor/intel/boot.rs#L17-L21 "Intel")); for Blazar and later, the intermediate loader (-iml) that
way first, then, on a BlazarI B0, Intel DSBR (0xfc0a) sent as zero (Linux
takes it from a UEFI variable, which this capsule does not read), then the firmware the loader names by its id
([`fresh.rs:17-21`](../src/vendor/intel/fresh.rs#L17-L21 "TLV"), [`fresh.rs:54-60`](../src/vendor/intel/fresh.rs#L54-L60 "Intel")); Intel Write DDC
(0xfc8b) entry by entry ([`ddc.rs:17-21`](../src/vendor/intel/ddc.rs#L17-L21 "DDC")); Intel event
mask (0xfc52) ([`end.rs:17`](../src/vendor/intel/end.rs#L17 "Intel")); Reset. A controller already running the carried build is
not loaded; one running another build, or whose download fails, is reset
to its bootloader and found again ([`steps.rs:31-49`](../src/vendor/intel/steps.rs#L31-L49 "Nothing"), [`boot.rs:43-46`](../src/vendor/intel/boot.rs#L43-L46 "bootloader")).

The carried files are linux-firmware, unmodified, under
`nonos-bootloader/firmware/intel/` with `LICENCE.ibt_firmware`, pinned in
`scripts/baselines/upstream.sha256` ([`carried.rs:17-22`](../src/vendor/intel/carried.rs#L17-L22 "firmware")): `ibt-19-0-4` (AX201, and the nine
ibt-19 names WHENCE links to it), `ibt-20-1-3` (AX200, also as the
byte-identical ibt-20-0-3) and `ibt-20-1-4` (AX200), `ibt-0041-0041`
(AX210), `ibt-1040-0041` (AX211, also as ibt-1040-4150 and ibt-1040-1050),
`ibt-0291-0291` (BE200), each .sfi with its .ddc; and for the BE201 on
Meteor Lake and Arrow Lake CNVi over USB, `ibt-0190-0291-iml.sfi` and
`ibt-0190-0291-usb` .sfi and .ddc ([`carried.rs:36-59`](../src/vendor/intel/carried.rs#L36-L59 "TABLE")). A file that is not
carried is refused by name ([`steps.rs:55`](../src/vendor/intel/steps.rs#L55 "firmware")).
