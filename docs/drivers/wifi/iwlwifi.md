# Intel Wi-Fi (iwlwifi)

The iwlwifi driver [capsule](../../overview/glossary-boot-root-record.md#capsule) names every Intel Wi-Fi card from the 7260 to the AX210 family and the Wi-Fi 7 BE200 and BE201, and runs only those whose firmware image the tree carries: the SO platforms (AX211, and AX201 modules on those platforms), the discrete AX210, Meteor Lake, the 22000 family (AX200, and AX201 on Qu and QuZ platforms), the BE200 and the BE201 ([`userland/capsule_driver_iwlwifi/src/firmware/carried.rs:19-21`](../../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L19-L21 "22000")). Those paths have run only against a modelled device.

## State in this release

No Intel Wi-Fi card has a report from real hardware. The paths it runs pass host tests against a model of the device and its firmware (`iwlwifi_proofs`). An Intel card whose image is not carried is named on the console and left unclaimed, and the capsule exits with `present, not run by this driver; given up` ([`userland/capsule_driver_iwlwifi/src/verdict.rs:56`](../../../userland/capsule_driver_iwlwifi/src/verdict.rs#L56 "present, not run by this driver; given up"), [`userland/capsule_driver_iwlwifi/src/main.rs:66`](../../../userland/capsule_driver_iwlwifi/src/main.rs#L66 "EXIT_GAVE_UP")). Until a hardware report exists, do not count on Wi-Fi from an Intel card in this release; the alternatives are listed under [Wi-Fi chips with no driver](not-supported.md#what-to-use-instead).

## Which cards do what

The driver takes an Intel PCI function of class 0x02, subclass 0x80, with a memory BAR0, whose firmware image the tree carries ([`userland/capsule_driver_iwlwifi/src/pci_match.rs:57-59`](../../../userland/capsule_driver_iwlwifi/src/pci_match.rs#L57-L59 "is_supported_adapter"), `is_supported_adapter`; [`userland/capsule_driver_iwlwifi/src/firmware/carried.rs:44-47`](../../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L44-L47 "runs"), `runs`). The card names come from `name` ([`userland/capsule_driver_iwlwifi/src/firmware/generation.rs:28`](../../../userland/capsule_driver_iwlwifi/src/firmware/generation.rs#L28 "name")).

| Cards | PCI device ids (vendor 8086) | State |
|---|---|---|
| 7260, 3160, 7265, 3165, 3168 | 08b1 to 08b4, 095a, 095b, 3165, 3166, 24fb | Not run: no boot path, left unclaimed |
| 8260, 4165, 8265, 8275 | 24f3 to 24f6, 24fd | Not run: no boot path, left unclaimed |
| 9260, 9162, 9461, 9462, 9560 | 2526, 271b, 271c, 30dc, 31dc, 9df0, a370 | Not run: no boot path, left unclaimed |
| AX200 | 2723 | Partial: runs `iwlwifi-cc-a0-77.ucode` on the 22000-family path whatever its MAC and radio ids; host-proven, never booted on an AX200 |
| AX201 or 9560 on Qu and QuZ platforms | 02f0, 06f0, 34f0, 3df0, 43f0, 4df0, a0f0 | Partial: an AX201 (HR radio) runs a Qu or QuZ image on the 22000-family path, host-proven, never booted; a 9560 (JF radio) is refused by name |
| AX211, AX201 module on SO platforms | 51f0, 51f1, 54f0, 7a70, 7af0, 7f70 | Partial: boot, scan and join pass against the model |
| AX210 discrete (TY) | 2725 | Partial: runs `iwlwifi-ty-a0-gf-a0-86.ucode`; host-proven, never booted on an AX210 |
| Meteor Lake (MA) | 2729, 7e40 | Partial: runs the ma-b0-gf-a0 or ma-b0-gf4-a0 image, and refuses a MAC step other than B; host-proven, never booted |
| AX210 family ids with no transport values | a74f, 272f | Not run: no transport values, left unclaimed |
| BE200 (Gl, discrete) | 272b | Partial: boot, scan and join pass against the model in the V2 CSR layout; host-proven, never booted on a BE200 |
| BE201 (Bz, the CNVi of Lunar Lake and Arrow Lake) | a840, 7740, 4d40 | Partial: as the BE200; host-proven, never booted on a BE201 |

The images per id are in `images` ([`userland/capsule_driver_iwlwifi/src/firmware/carried.rs:29-42`](../../../userland/capsule_driver_iwlwifi/src/firmware/carried.rs#L29-L42 "images")). The AX200 takes the cc-a0 image whatever its MAC and radio ids say ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/select/qu.rs:27-28`](../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/select/qu.rs#L27-L28 "AX200")), a Qu or QuZ part without an HR radio is refused ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/select/qu.rs:33-34`](../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/select/qu.rs#L33-L34 "RfNotBundled")), and an MA MAC not at step B is refused ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/select.rs:103-104`](../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/select.rs#L103-L104 "STEP_B")). The 22000 family is host-proven only: its boot runs against a modelled 22000 part, its join and data run end to end on a modelled Qu AX201, and no 22000-family part has booted it ([`userland/iwlwifi_proofs/src/gen3_gen2_tests/mod.rs:11-12`](../../../userland/iwlwifi_proofs/src/gen3_gen2_tests/mod.rs#L11-L12 "join_tests::gen2")); the same holds for TY and MA ([`userland/iwlwifi_proofs/src/gen3_ty_ma_tests/mod.rs:8`](../../../userland/iwlwifi_proofs/src/gen3_ty_ma_tests/mod.rs#L8 "No TY or MA part has booted it")). The transport values are per PCI id ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/select/transports.rs:42-57`](../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/select/transports.rs#L42-L57 "transport"), `transport`), and `identify` refuses an id without them with `NotSoDevice` ([`userland/capsule_driver_iwlwifi/src/server/radio/bring/identify.rs:40-41`](../../../userland/capsule_driver_iwlwifi/src/server/radio/bring/identify.rs#L40-L41 "NotSoDevice")).

## BE200 and BE201

The BZ family runs the same gen3 boot as the AX210 family in the second CSR layout of Linux v6.12 (`gen3::csr::CsrLayout::V2`): D0A through MAC_INIT and MAC_STATUS, NIC access on bits 21 and 20, the software reset and the bus-master stop in CSR_GP_CNTRL, the ROM started by CSR_FUNC_SCRATCH and ROM_START, the MSI-X software error on bit 5, the receive index through HBUS_TARG_WRPTR, four-byte used-ring entries and 4096-entry byte count tables. The transport values are those of cfg/bz.c: the BE200 (`iwl_gl_trans_cfg`) is discrete with no LTR delay, the BE201 (`iwl_bz_trans_cfg`) integrated with a 2500 us LTR delay; both have the 12000 us low-latency crystal.

| Card | MAC, step | Radio | Firmware file | PNVM file |
|---|---|---|---|---|
| BE200, 8086:272b | Gl 0x47, C (CSR_HW_REV) | FM 0x112, C | `iwlwifi-gl-c0-fm-c0-92.ucode` (1913128 bytes) | `iwlwifi-gl-c0-fm-c0.pnvm` (295036 bytes) |
| BE201, 8086:a840, 7740, 4d40 | Bz 0x46, B (read from the CNVi, CNVI_AUX_MISC_CHIP) | FM 0x112, C | `iwlwifi-bz-b0-fm-c0-92.ucode` (1926176 bytes) | `iwlwifi-bz-b0-fm-c0.pnvm` (295356 bytes) |

The four files are those of linux-firmware at commit bf992df7a95b5e19bb8f8546eb4d7c53ab2598d0, firmware API 92, in `nonos-bootloader/firmware/intel/`, pinned by sha256 in `scripts/baselines/upstream.sha256`. Licence: Redistributable, under LICENCE.iwlwifi_firmware (the linux-firmware WHENCE), the text in `nonos-bootloader/firmware/intel/LICENSE`. These images list PHY_CONTEXT_CMD version 5 and LINK_CONFIG_CMD version 2, which the driver encodes (for a legacy link they are the bytes of versions 4 and 1), and answer the regulatory update in its version 8 reply. Any other MAC step, radio step, a dual-radio (fm4) module or another radio is refused by name (step 4; a radio step is detail 0x7000s).

This is host-proven only, never booted on a BE200 or BE201: `iwlwifi_proofs` parses the real files, boots both images against a model that answers only V2 bits, and catches a mutant of each V2 rule (`gen3_bz_tests`). [The real-hardware checklist](../../hardware/real-hardware-checklist-intel-wifi.md#intel-be200-and-be201) says what a first boot should show.

## Parts

- [Firmware choice and bring-up](iwlwifi/bring-up.md)
- [Station address, scanning, joining and authority](iwlwifi/running.md)
- [The status reply, the firmware files and the tests](iwlwifi/status.md)

## Not supported

- Hidden networks, open, TKIP and Enterprise networks.
- 6 GHz, HT, VHT and HE rates, rate scaling, QoS and aggregation. Power save is the Linux balanced scheme only.
- Interrupt-driven operation, roaming, access point and monitor mode.

## See also

- [Wi-Fi drivers](README.md)
- [Realtek RTL8821CE](rtl8821ce.md)
- [Wi-Fi chips with no driver](not-supported.md)
- [The broker API](../broker-api.md)
- [IOMMU](../../kernel/iommu.md)
- [Hardware support matrix](../../hardware/MATRIX.md)
