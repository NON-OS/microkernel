# capsule_driver_bt_usb: MediaTek and Intel controllers

This page covers the MediaTek MT7921 and MT7922 and the Intel controllers,
and what the capsule does not do yet.

## MediaTek MT7921 and MT7922

These answer HCI only once their ROM is patched. A controller Linux v6.12
`btusb.c` marks `BTUSB_MEDIATEK` for these chips (every 0e8d device with an
E0/01/01 interface, such as 0e8d:0608 and 0e8d:0616, and 28 modules by
Foxconn, Lite-On, AzureWave and 35f5; `userland/capsule_driver_bt_usb/src/vendor/mediatek/ids.rs`) is set
up as `btmtk_usb_setup` does, before Reset:
1. its chip id, ROM version and flavour read (vendor request 0x63); an id
   or revision with no patch in the package (MT7925, the MT7921 1a
   flavour) is refused;
2. its patch read from the firmware package (`MkInstallSource` kind 0x26,
   `BT_RAM_CODE_MT7961_1_2_hdr.bin`, or 0x27,
   `BT_RAM_CODE_MT7922_1_1_hdr.bin`) and held to its pinned length and
   SHA-256 before the chip is touched. The files are never in this capsule:
   MediaTek licence forbids a form the GPL or LGPL would cover, so they
   ship on the boot medium as the Wi-Fi driver do;
3. the Bluetooth subsystem reset through the registers of the USB wrapper, done
   within 1 s;
4. each section asked about over WMT (HCI vendor command 0xfc6f, answered
   by event 0xe4 on the default endpoint within 10 s): one already applied
   is left, one in progress is asked again 100 ms later at most 20 times;
   the rest is sent in 250-octet blocks flagged 1, 2 ... 3;
5. the endpoint reset option, then WMT function control 1: Bluetooth on.

Any refusal is logged (`MediaTek controller not set up:` and why) and the
controller given back; `MediaTek MT7922 patched: 2 sections sent, 0
held` otherwise. `bt_usb_proofs` runs all of it but the glue against a
modelled chip with made-up patch files.

## Not yet

- `MkInstallSource` is gated on DeviceEnum, which the manifest does not
  grant yet: until it does, a MediaTek controller is refused with "the
  firmware package is missing from the boot medium".

- Bonds last for this boot only (Decision 27). They are kept in the
  keyring when it keeps the records of this capsule, else in this
  the memory of the capsule until it stops; the log says which.
- Turning scanning off takes effect when the look under way ends, at
  most 10 s later.
- Directed advertising to an older private address of this host is heard
  only from a controller with the Extended Scanner Filter Policies
  feature (Vol 6, Part B, 4.6, bit 7). Such a controller scans with
  filter policy 0x02 (Vol 4, Part E, 7.8.10) and reports it as an LE
  Directed Advertising Report (7.7.65.11). The capsule takes it when the
  target resolves under the IRK of this host and the advertiser is bonded.
  Any other controller scans with policy 0x00. A peer that directs its
  advertising to an older address then reconnects only once it
  advertises undirected.

## Intel controllers

`src/vendor/intel/` loads an Intel controller (vendor 0x8087, the products
The btusb.c marks of Linux v6.12 BTUSB_INTEL_COMBINED) before the standard
bring-up, in the order `btintel_setup_combined` gives: Intel Read Version
(0xfc05) in TLV form, or the old form for JfP to CcP; Read Boot Params
(0xfc0d) on the old form; the firmware file chosen as
`btintel_get_fw_name_tlv` (or `btintel_get_fw_name`) names it; Secure Send
(0xfc09, on bulk OUT) of the CSS header, public key and signature (RSA, or
ECDSA when the secure boot engine of the controller is), then the commands in
aligned runs, in fragments of at most 252 octets; the Secure Send Result
within 5 s; Intel Reset (0xfc01) to the file boot address and its bootup
event within 1 s; for Blazar and later, the intermediate loader (-iml) that
way first, then, on a BlazarI B0, Intel DSBR (0xfc0a) sent as zero (Linux
takes it from the UEFI variable UefiCnvCommonDSBR, which this capsule does
not read), then the firmware the loader names by its id; Intel Write DDC
(0xfc8b) entry by entry; Intel event
mask (0xfc52); Reset. A controller already running the carried build is
not loaded; one running another build, or whose download fails, is reset
to its bootloader and found again.

The carried files are linux-firmware, unmodified, under
`nonos-bootloader/firmware/intel/` with `LICENCE.ibt_firmware`, pinned in
`scripts/baselines/upstream.sha256`: `ibt-19-0-4` (AX201, and the nine
ibt-19 names WHENCE links to it), `ibt-20-1-3` (AX200, also as the
byte-identical ibt-20-0-3) and `ibt-20-1-4` (AX200), `ibt-0041-0041`
(AX210), `ibt-1040-0041` (AX211, also as ibt-1040-4150 and ibt-1040-1050),
`ibt-0291-0291` (BE200), each .sfi with its .ddc; and for the BE201 on
Meteor Lake and Arrow Lake CNVi over USB, `ibt-0190-0291-iml.sfi` and
`ibt-0190-0291-usb` .sfi and .ddc. The BE201 of Lunar Lake is reached over PCIe
(btintel_pcie, the -pci files), which this capsule does not drive. Any
other is refused by name.
