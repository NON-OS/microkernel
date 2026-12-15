# Firmware choice on the SO platforms

`select` picks the image from the MAC type and step in CSR_HW_REV and the RF type in CSR_HW_RF_ID, as Linux names it ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/select.rs:101-135`](../../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/select.rs#L101-L135 "select"), `select`). The MAC types are SO 0x37, SO-F 0x43, TY 0x42 and MA 0x44; the RF types are GF 0x10D and HR 0x10C or 0x10A ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/select.rs:113-122`](../../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/select.rs#L113-L122 "MAC_SO"), `MAC_SO`, `RF_GF`).

| MAC | RF | Image | In the tree |
|---|---|---|---|
| SO or SO-F | GF, single radio | `iwlwifi-so-a0-gf-a0-86.ucode` | yes |
| SO or SO-F | HR | `iwlwifi-so-a0-hr-b0-84.ucode` | yes |
| TY | GF | `iwlwifi-ty-a0-gf-a0` | no |
| MA, step B | GF | `iwlwifi-ma-b0-gf-a0` | no |
| any | GF dual radio (CDB), JF, blank | none | refused |

Only the two SO images are bundled ([`userland/capsule_driver_iwlwifi/src/firmware/blob.rs:51-61`](../../../../userland/capsule_driver_iwlwifi/src/firmware/blob.rs#L51-L61 "gen3_blob"), `gen3_blob`). No platform NVM (PNVM) file is committed, so the firmware runs on its built-in defaults ([`userland/capsule_driver_iwlwifi/src/firmware/blob.rs:59-61`](../../../../userland/capsule_driver_iwlwifi/src/firmware/blob.rs#L59-L61 "gen3_pnvm"), `gen3_pnvm`).

## Bring-up

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
  Setup["setup: claim, BAR0, line"] --> Check{"transport values"}
  Check -- no --> NoAir["NoAirPath"]
  Check -- yes --> Take["take the NIC, read CSR_HW_REV"]
  Take --> Pick["select firmware"]
  Pick -- not bundled --> NoAir
  Pick --> Boot["boot to ALIVE"]
  Boot --> Up["post-ALIVE commands"]
  Up --> Scan["passive scan"]
  Up --> Join["joins, when can_join"]
```

1. Setup claims the function and maps BAR0, then takes the NIC and waits for the MAC clock as the Linux probe does (`userland/capsule_driver_iwlwifi/src/init.rs`, `bring_up`). It binds INTx when firmware routed a line, else one MSI-X vector, else runs polled ([`userland/capsule_driver_iwlwifi/src/setup/irq_plan.rs:25-33`](../../../../userland/capsule_driver_iwlwifi/src/setup/irq_plan.rs#L25-L33 "ERRNO_STALE"), `ERRNO_STALE`). It maps no memory for the device. The [hardware broker](../../../overview/glossary-hardware-broker.md#hardware-broker) gives a network-class device at most 64 pages in one DMA grant ([`src/hardware/broker/dma/limits.rs:31-37`](../../../../src/hardware/broker/dma/limits.rs#L31-L37 "dma_page_limit_for_class"), `dma_page_limit_for_class`), so the driver spreads its memory over several grants.
2. `bring_up` reads CSR_HW_REV, the CRF, CNVi and WFPM ids and CSR_HW_RF_ID in the Linux probe order (`userland/capsule_driver_iwlwifi/src/firmware/gen3/select/probe.rs`, `probe`), takes the NIC, selects the image and maps the control, receive and firmware regions ([`userland/capsule_driver_iwlwifi/src/server/radio/bring/map.rs:29-42`](../../../../userland/capsule_driver_iwlwifi/src/server/radio/bring/map.rs#L29-L42 "map_all"), `map_all`).
3. It boots the firmware to ALIVE, then runs the post-ALIVE commands ([`userland/capsule_driver_iwlwifi/src/server/radio/bring/map.rs:29-42`](../../../../userland/capsule_driver_iwlwifi/src/server/radio/bring/map.rs#L29-L42 "map_all"), `boot`, `up`).
4. After ALIVE every device interrupt is masked and the driver polls; the cause registers still latch for the error checks ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/start.rs:40-48`](../../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/start.rs#L40-L48 "mask_interrupts"), `mask_interrupts`). The interrupt bound at setup is acknowledged once there and never waited on.
5. It checks that the firmware runs every join command at the layout the driver encodes; if not, it only scans ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/start/reset.rs:58-69`](../../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/start/reset.rs#L58-L69 "mask_interrupts"), `check_join_api`).

A failure after the firmware was told where its memory is stops the device and keeps the grants mapped, so nothing the device may still write to is handed back ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/start/reset.rs:68-73`](../../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/start/reset.rs#L68-L73 "stop_device"), `stop_device`). A firmware that fails while running is not restarted ([`userland/capsule_driver_iwlwifi/src/firmware/gen3/start/reset.rs:68-70`](../../../../userland/capsule_driver_iwlwifi/src/firmware/gen3/start/reset.rs#L68-L70 "stop_device"), `Lost`).
