# Bring-up stages

The status operation returns a stage byte, and the panel shows its text ([`userland/nonos_wifi_client/src/driver/stage.rs:48-61`](../../../../userland/nonos_wifi_client/src/driver/stage.rs#L48-L61 "DriverStage"), `DriverStage`).

| Stage | Code | Panel text |
|---|---|---|
| `Ready` | 0 | `Ready` |
| `NotClaimed` | 1 | `The card could not be claimed` |
| `PowerFailed` | 2 | `The card did not power on` |
| `DeadMmio` | 3 | `The card did not answer; turn the computer off and on` |
| `FirmwareFailed` | 4 | `The card firmware did not load` |
| `NoDma` | 5 | `Not enough memory for the Wi-Fi card; restart the computer` |
| `EfuseFailed` | 6 | `The card calibration did not read` |
| `NoStationAddress` | 7 | `No private Wi-Fi address could be made; restart the computer` |
| `NoAirPath` | 8 | `This card is not supported; use Ethernet or USB tethering` |
| `Restarting` | 9 | `The card firmware stopped; restarting it` |
| `PackageMissing` | 10 | `The firmware package is missing from the boot medium` |
| `PackageMismatch` | 11 | `The firmware package does not match this build` |
| `ChipInit` | 12 | `The card did not finish setting up its radio` |
| `GaveUp` | 13 | `The card firmware kept stopping; restart the computer` |
| any other | | `The driver reported an unknown stage` |

After `NotClaimed` the status reply of the RTL8821CE also carries the claim step the kernel refused (1 the claim, 2 the Memory Space write of the command register, 3 the register map) and the error number, in words 9 and 10 of its body (`userland/capsule_driver_rtl8821ce/src/setup/claim_note.rs`). Settings and the setup wizard show them as `not claimed: claim refused, busy (-16)` (`userland/nonos_wifi_client/src/driver/stop.rs`, `StopWhy`).

The RTL8821CE also serves `DeadMmio` once its card reads back all ones while serving; its radio is down from then on.

The `NoAirPath` line points at what this build has a driver for: a wired card, or a phone or adapter on USB through the CDC-ECM, CDC-NCM and RNDIS drivers. The wired drivers take a DHCP lease on QEMU but have no report from a real card ([the receive fault](../../ethernet/README.md#the-receive-fault)). See [what to use instead](../not-supported.md#what-to-use-instead).

When no Wi-Fi driver answers at all, the panel names the chip by its PCI ids and says whether NONOS has a driver for it ([`userland/capsule_settings/src/settings/ui/live_no_driver.rs:21-36`](../../../../userland/capsule_settings/src/settings/ui/live_no_driver.rs#L21-L36 "no_driver"), `no_driver`). The lines it can show are listed under [how to tell](../not-supported.md#how-to-tell).

## Saved networks

- The list holds at most 4 networks, each passphrase at most 64 bytes ([`userland/nonos_wifi_client/src/saved/list.rs:20-22`](../../../../userland/nonos_wifi_client/src/saved/list.rs#L20-L22 "SLOTS"), `SLOTS`, `PASS_MAX`). Saving a fifth drops the oldest network not pinned to WPA3, or the oldest of all when all four are pinned, keeps nothing of it, and returns its name for the panel to show on screen only (`userland/nonos_wifi_client/src/saved/list_put.rs`, `put_dropping`).
- It is one file, `/nonos/wifi/saved`, sealed with ChaCha20-Poly1305 ([`userland/nonos_wifi_client/src/saved/list_put.rs:31-46`](../../../../userland/nonos_wifi_client/src/saved/list_put.rs#L31-L46 "put_dropping"), `PATH`).
- The key is the TPM [machine key](../../../overview/glossary-linux-personality.md#machine-key) for the label `wifi/saved-networks`, asked for with `machine_key` and wiped after each use ([`userland/nonos_wifi_client/src/saved/key.rs:22-30`](../../../../userland/nonos_wifi_client/src/saved/key.rs#L22-L30 "machine_key"), `with_key`).
- With no TPM, or after the boot state changed (a firmware, Secure Boot, loader or kernel change), the list cannot be opened ([`userland/nonos_wifi_client/src/saved/key.rs:23-27`](../../../../userland/nonos_wifi_client/src/saved/key.rs#L23-L27 "NoTpm"), `NoTpm`, `BootChanged`).
- A network is written only on a boot that keeps state ([`userland/nonos_wifi_client/src/saved/write.rs:49-52`](../../../../userland/nonos_wifi_client/src/saved/write.rs#L49-L52 "keeps_state"), `keeps_state`).
- A network joined with SAE is saved as WPA3, so no later join accepts WPA2 for it ([`userland/nonos_wifi_client/src/saved/store.rs:41-44`](../../../../userland/nonos_wifi_client/src/saved/store.rs#L41-L44 "remember"), `remember`).

## Autojoin and losing the link

At boot `net.core` tries the saved networks it hears. A round tries each once. One refused for a reason anyone on the air could forge (a handshake that did not finish, which is also how a deauthentication looks, or the security of a beacon) comes round again, at most 8 rounds, each after twice the wait before, from 4 s up to 60 s; only a passphrase of the wrong length, a message 3 that did not match the beacon, or the person leaving ends it (`userland/capsule_net_core/src/autojoin/machine/codes.rs`, `refused`; `machine/after.rs`, `after_attempt`). With none in range it scans again after 15 s and gives up after 8 empty passes ([`userland/capsule_net_core/src/autojoin/machine/after.rs:26-31`](../../../../userland/capsule_net_core/src/autojoin/machine/after.rs#L26-L31 "after_attempt"), `RESCAN_MS`, `EMPTY_PASSES_MAX`). A join handed to a driver is watched for 25 s ([`userland/capsule_net_core/src/autojoin/machine/consts.rs:33-36`](../../../../userland/capsule_net_core/src/autojoin/machine/consts.rs#L33-L36 "EMPTY_PASSES_MAX"), `JOIN_WATCH_MS`).

After one join succeeds, autojoin is done for that boot ([`userland/capsule_net_core/src/autojoin/machine/watch.rs:26-30`](../../../../userland/capsule_net_core/src/autojoin/machine/watch.rs#L26-L30 "after_watch"), `after_watch`). An association that ends on its own, the access point gone or out of range, is joined again by `net.core` when the network is saved: the first try 2 seconds after the loss, each wait twice the last up to a minute, then every minute, and at once when the background scan hears the network again ([`userland/capsule_net_core/src/autojoin/machine/rejoin.rs:16-25`](../../../../userland/capsule_net_core/src/autojoin/machine/rejoin.rs#L16-L25 "Joining the network again")). One the person left is not. When the bound link goes down and comes back, `net.core` asks DHCP for the lease again ([`userland/capsule_net_core/src/iface/relink.rs:42-49`](../../../../userland/capsule_net_core/src/iface/relink.rs#L42-L49 "Returned"), `Change::Returned`).
