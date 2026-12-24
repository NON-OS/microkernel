# Real-hardware checklist: Intel AX210, AX200 and AX201

The checks for the AX210, Meteor Lake and 22000 family cards, and what a card this driver does not run prints.

## Intel AX210 (discrete) and Meteor Lake

The iwlwifi driver TY and MA paths (the discrete AX210 8086:2725; the
Meteor Lake CNVi 8086:7e40 and 2729 with an AX211-class module, [`carried.rs:31-32`](../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L31-L32 "TyGf")) are
host-proven only: neither has booted. They run the AX211 path with the image of each MAC and PNVM file; the AX210 is discrete (its LTR in the CSR,
no image-loader spin), a dual-radio Meteor Lake module (GF4) puts its 5 GHz
PHY on the second LMAC. Run the BE200 list above with these changes.

- [ ] What to boot: a `standard-dev` image at or after the TY and MA commit,
      on a desktop with an AX210 card (an M.2 card, not the AX211 CNVi) or a
      Meteor Lake (Core Ultra 1st gen) laptop with Intel Wi-Fi.
- [ ] Before: as for the BE200 (`lspci -nn -d 8086:`, `dmesg | grep -i
      iwlwifi`; on Meteor Lake the `loaded firmware version` line names
      ma-b0-gf-a0 or ma-b0-gf4-a0).
- [ ] Identity: `[iwlwifi] pci 0x00002725` then `[iwlwifi] firmware
      iwlwifi-ty-a0-gf-a0-86.ucode` ([`blob.rs:34-36`](../../userland/capsule_driver_iwlwifi/src/firmware/blob.rs#L34-L36 "TyGf")); or `pci 0x00007e40` (or `2729`) then
      `iwlwifi-ma-b0-gf-a0-86.ucode` or `-gf4-a0-86.ucode`, the one Linux
      loaded. A step 4 refusal: detail 0x5xxxx an MA MAC not at step B,
      0x7xxxx an MA radio not at step A, 0x3xxxx an HR or other radio.
- [ ] ALIVE: `firmware alive: status 0x0000cafe ...`, then `platform NVM
      section 0x... given` (or `no platform NVM section for this SKU`). On
      the AX210 a step 7 detail 0x30 points at the discrete LTR; keep the
      `secure boot status` line.
- [ ] NVM, scan, join (WPA2 and WPA3) and DHCP as for the BE200. On a GF4
      module, join a 5 GHz network as well as a 2.4 GHz one: that is the
      second-LMAC PHY context.
- [ ] Send back: as for the BE200, saying AX210 card or Meteor Lake laptop.

## Intel AX200 and AX201 (22000 family)

The iwlwifi driver 22000-family path (the discrete AX200 8086:2723; the
AX201 CNVi on Ice, Comet, Tiger and Jasper Lake platforms, 8086:02f0,
06f0, 34f0, 3df0, 4df0, 43f0 and a0f0, [`carried.rs:35-38`](../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L35-L38 "CcHr")) is
host-proven only: it has never booted on any of them. It boots through the
version 1 context info ([`gen2/ctxt_info.rs:23`](../../userland/capsule_driver_iwlwifi/src/firmware/gen3/gen2/ctxt_info.rs#L23 "CtxtInfoV1")), not those of the AX210, and its rings, packets, receive
descriptor and transmit command are those of this family; a first boot is the
test of each.

- [ ] What to boot: a `standard-dev` image at or after the 22000-family
      commit, on a laptop with an AX201 (Ice, Comet, Tiger or Jasper Lake
      with Intel Wi-Fi 6) or a machine with an AX200 card.
- [ ] Before: if the machine runs Linux, save `lspci -nn -d 8086:` and
      `dmesg | grep -i iwlwifi` (its `loaded firmware version` line names
      Qu-b0-hr-b0, Qu-c0-hr-b0, QuZ-a0-hr-b0 or cc-a0; its subsystem id is in
      `lspci -nnv`).
- [ ] Identity: `[iwlwifi] pci 0x000002f0` (or the platform id) then
      `[iwlwifi] firmware iwlwifi-Qu-b0-hr-b0-77.ucode` (or `-Qu-c0-`,
      `-QuZ-a0-`), the one Linux loaded; on the AX200 `pci 0x00002723` and
      `iwlwifi-cc-a0-77.ucode` ([`blob.rs:39-42`](../../userland/capsule_driver_iwlwifi/src/firmware/blob.rs#L39-L42 "QuB0Hr")). A step 4 refusal with detail 0x30105 is a
      9560-class JF module on that id (not run, expected); 0x5xxxx a Qu MAC
      of another step; 0x4xxxx a CDB radio.
- [ ] Start: no `radio not up: the persistence bit of the device is set and
      write-protected` ([`outcome/text.rs:43`](../../userland/capsule_driver_iwlwifi/src/firmware/gen3/outcome/text.rs#L43 "persistence"); step 3 detail 4, or step 7 detail 0x14); if it
      appears, a cold power-off, not a reboot, should clear it. Step 3
      detail 3 (step 7 detail 0x13) means a peripheral write did not wake
      the MAC.
- [ ] ALIVE: `firmware alive: status 0x0000cafe umac 77.N sku 0x...`, no
      PNVM line (an HR radio has none). If it never comes (step 7, detail
      0x30), keep the `secure boot status` line before it: it says whether
      the ROM took the context info.
- [ ] NVM: `[iwlwifi] up: N channels, tx ant A, regulatory 0x....`, then
      `radio up; passive scanning`, without `joining off: ...` or `scan
      request version other than 15 or 17` ([`speaks.rs:34`](../../userland/capsule_driver_iwlwifi/src/firmware/gen3/dev/speaks.rs#L34 "scan")).
- [ ] Scan: `first scan complete: N networks from M beacons` within about
      ten seconds, with networks on both bands (the version 15 request puts
      the band of each channel in another byte than the AX210 request does; a scan
      that sees 2.4 GHz only, or none, points there).
- [ ] Join (WPA2, then WPA3): `join: port open; sent 4 ...` (WPA3: `sent
      5`), then DHCP and a page load as for the BE200. Keep a download
      running for a minute: the transmit rings wrap every 256 frames ([`csr/gen2.rs:12`](../../userland/capsule_driver_iwlwifi/src/firmware/gen3/csr/gen2.rs#L12 "max_tfd_queue_size")), and a
      stall after a few hundred frames points at the wrap.
- [ ] Send back: as for the BE200, with which laptop or card, the Linux
      firmware name and the subsystem id from `lspci -nnv`.

## Intel cards this driver does not run

- [ ] On a machine with a 7000, 8000 or 9000-family card (7265, 8265, 9260,
      9560 on Cannon Lake or Whiskey Lake): `[iwlwifi] pci 8086:<id> <what>:
      present, not run by this driver; given up` ([`verdict.rs:56`](../../userland/capsule_driver_iwlwifi/src/verdict.rs#L56 "put")), no claim, then `[EXIT]
      <service> status 6: device present, bring-up failed and was given up` ([`end_rule.rs:44`](../../src/process/exit/end_rule.rs#L44 "EXIT_GAVE_UP"));
      not status 2. Send back the line and `lspci -nn -d 8086:`.
