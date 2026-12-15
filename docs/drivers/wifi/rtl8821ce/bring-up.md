# Bring-up

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
stateDiagram-v2
  [*] --> Claim
  Claim --> NotClaimed
  Claim --> Power
  Power --> PowerFailed
  Power --> DeadMmio
  Power --> Firmware
  Firmware --> FirmwareFailed
  Firmware --> NoDma
  Firmware --> Radio
  Radio --> EfuseFailed
  Radio --> NoStationAddress
  Radio --> Ready
```

The driver goes as far as it can and then serves whatever stage it reached, so the Settings panel can show why the radio is down. Claim, Power, Firmware and Radio are the four phases.

1. Claim: `start_driver` finds the chip, claims it and maps its registers ([`userland/capsule_driver_rtl8821ce/src/start.rs:44-50`](../../../../userland/capsule_driver_rtl8821ce/src/start.rs#L44-L50 "start_driver"), `start_driver`). With no chip the capsule exits with `EXIT_ABSENT` (2). A refused claim is retried on the shared bring-up schedule in `nonos_libc`: 7 attempts, the sleep between them starting at 100 ms and doubling up to 3.2 s ([`userland/libc/src/bringup/schedule.rs:21-26`](../../../../userland/libc/src/bringup/schedule.rs#L21-L26 "BRINGUP_ATTEMPTS"), `BRINGUP_ATTEMPTS`, `BRINGUP_MAX_DELAY_MS`). Running out leaves the driver serving `NotClaimed`.
2. Power: the power-on sequence runs, the chip is read back and Bus Master is turned on. A chip whose power cycle or registers fail, or that is refused Bus Master, is given back, and the driver exits with `EXIT_GAVE_UP` ([`userland/capsule_driver_rtl8821ce/src/start.rs:53-57`](../../../../userland/capsule_driver_rtl8821ce/src/start.rs#L53-L57 "probe"), `probe`).
3. The PCIe link is held out of L1, which gates clocks inside the chip. A DBI read or write that never completes is named on the console (`userland/capsule_driver_rtl8821ce/src/start_board.rs`, `link_and_board`; `userland/capsule_driver_rtl8821ce/src/pcie/awake.rs`, `hold_link_awake`). The PCIe completion timeout is left on, unlike rtw88, so a completion that never comes ends in an error rather than a DMA engine waiting for good.
4. The efuse is read on the freshly powered MAC (`userland/capsule_driver_rtl8821ce/src/start_board.rs`, `link_and_board`; `userland/capsule_driver_rtl8821ce/src/efuse/info.rs`, `read`).
5. Firmware: the 8051 firmware is downloaded through reserved-page staging and DDMA (`userland/capsule_driver_rtl8821ce/src/fwload/load.rs`, `load`). Failure stops at `FirmwareFailed`. The staging buffer and beacon ring are kept for the reserved pages of power save.
6. The four DMA regions of the data path are mapped, and the card is pointed at both rings before the transmit and receive engines are enabled, as rtw88 sets the rings up before `rtw_mac_init`; then the MAC table runs (`userland/capsule_driver_rtl8821ce/src/start_ready.rs`, `up_to_ready`; `userland/capsule_driver_rtl8821ce/src/link/rings.rs`, `engines_on`). A region that does not map stops at `NoDma`; an engine that does not start stops at `FirmwareFailed`.
7. Radio: `build_radio` configures the PHY from the efuse and draws the station address (`userland/capsule_driver_rtl8821ce/src/serve/radio/up.rs`, `build_radio`). Failures stop at `EfuseFailed` for an efuse that still does not read or an RF front-end with no register table, or at `NoStationAddress` (`userland/capsule_driver_rtl8821ce/src/serve/radio/phy.rs`, `phy_setup`).

Every DMA region, the firmware staging buffer and beacon ring among them, is mapped uncached and below 4 GiB, since the buffer descriptors carry 32-bit addresses. A grant that still ends above 4 GiB is given back and the map refused (`userland/capsule_driver_rtl8821ce/src/fwload/map.rs`, `map_dma32`).

A bring-up that passes every phase ends at `Ready`. The stage numbers are listed in `Stage` ([`userland/capsule_driver_rtl8821ce/src/serve/stage.rs:22-44`](../../../../userland/capsule_driver_rtl8821ce/src/serve/stage.rs#L22-L44 "Stage")) and their panel texts on the [Wi-Fi overview](../overview/stages.md#bring-up-stages).

Every wait is by elapsed time, with the rtw88 budget for the same step, and is asked once more at its deadline; between looks, and through a delay, the capsule idles a millisecond in the kernel rather than spin a core (`userland/capsule_driver_rtl8821ce/src/wait.rs`, `until_ms`, `delay_ms`). A download that does not finish leaves the 8051 halted, its clock off and the WL platform held in reset (`userland/capsule_driver_rtl8821ce/src/fw/prep/run.rs`, `abort`). A bring-up that stops short stops the engines of the chip and then turns Bus Master off before it serves its stage, as does giving the chip back (`userland/capsule_driver_rtl8821ce/src/setup/master.rs`, `stopped`, `release`). Whether halting the 8051 also stops a wedged DDMA channel on silicon is not shown by the host tests.

The card is a Wi-Fi and Bluetooth combo. The driver hands the shared antenna to Wi-Fi and keeps the Bluetooth grant low; Bluetooth is not driven ([`userland/capsule_driver_rtl8821ce/src/coex/wl_only.rs:34-51`](../../../../userland/capsule_driver_rtl8821ce/src/coex/wl_only.rs#L34-L51 "take_antenna"), `take_antenna`).
