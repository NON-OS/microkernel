# Settings: the General, Network, Wi-Fi and Bluetooth panels

What each of the first four panels of [Settings](settings.md) holds.

## General

| Row | What it changes |
|---|---|
| `Your name` | The name the Terminal shows in its prompt and in `whoami`. Never sent on a network. | ([`field_label.rs:85`](../../userland/policy_proto/src/field_label.rs#L85 "Username"))
| `Hostname` | The name of the computer, shown in the Terminal. Never sent on a network. ([`field_label.rs:83`](../../userland/policy_proto/src/field_label.rs#L83 "Hostname")) |
| `Qwen model` | The model tier `qwen` runs when no tier is named. `Left` and `Right` choose. See [Local model](local-ai.md). ([`field_label.rs:86`](../../userland/policy_proto/src/field_label.rs#L86 "QwenTier")) |
| `Timezone (hours from UTC)` | The offset the menu bar clock uses. ([`field_label.rs:30`](../../userland/policy_proto/src/field_label.rs#L30 "Timezone")) |
| `24-hour clock` | The format of the menu bar clock. ([`field_label.rs:44`](../../userland/policy_proto/src/field_label.rs#L44 "ClockFormat24")) |
| `Notifications` | Notices from apps. Warnings and errors always show. ([`userland/capsule_settings/src/settings/schema/blocks/general.rs:44`](../../userland/capsule_settings/src/settings/schema/blocks/general.rs#L44 "NotificationsEnabled")) |

## Network

| Row | What it changes or shows |
|---|---|
| `Default network` | The route the [Browser](browser.md) starts on, and the one Music downloads and the `curl` of the Terminal and `git` take: `Nym mixnet`, `Tor` or `Direct`. A route never falls back to another. ([`userland/capsule_settings/src/settings/schema/blocks/network.rs:32`](../../userland/capsule_settings/src/settings/schema/blocks/network.rs#L32 "falls")) |
| `Nym cover` | The cover profile `net.nym` reports, and the most it lets a client receive, in KiB a second ([`nym_cover.rs:16-18`](../../userland/capsule_settings/src/settings/state/nym_cover.rs#L16-L18 "Nym")). |
| `Network for each app` | The network each app leaves through. An app set to Nym or Tor leaves through it whatever the default; `Enter` on the first row puts every app back on the default ([`userland/capsule_settings/src/settings/schema/blocks/network.rs:31-33`](../../userland/capsule_settings/src/settings/schema/blocks/network.rs#L31-L33 "title")). |
| `Connection`, `IP address`, `Gateway`, `DNS` | What the DHCP client holds, read live. ([`userland/capsule_settings/src/settings/schema/blocks/network.rs:26`](../../userland/capsule_settings/src/settings/schema/blocks/network.rs#L26 "DHCP")) A network that answers every site with one of its own addresses, as one asking you to sign in on its own page does, reads `Connected, but it wants you to sign in`, with the line under it saying that NØNOS does not open that page ([`live_net.rs:39-42`](../../userland/capsule_settings/src/settings/ui/live_net.rs#L39-L42 "sign in")). Press `S` on the Network page then to read why, in a page that closes on `Esc`, `Enter`, `Space` or a click; it opens only when you ask, never while you type in a field such as the Wi-Fi passphrase, and starts nothing ([`sign_in_key.rs:39`](../../userland/capsule_settings/src/settings/event/sign_in_key.rs#L39 "can_open"), [`sign_in_page.rs:32-34`](../../userland/capsule_settings/src/settings/ui/sign_in_page.rs#L32-L34 "Tor or Nym")). net.core judges this only from the names apps already looked up, and sends nothing to find out ([`reach.rs:106-110`](../../userland/capsule_net_core/src/server/handlers/dns/reach.rs#L106-L110 "wants_sign_in")). |
| `Network address` | Where the address of the wired card came from, as its driver says. On Hyper-V: `Private, new each boot`, or `Assigned by Hyper-V` with the line under it: `Hyper-V drops a chosen address unless MAC spoofing is on for this VM adapter.` ([`station_words.rs:24-25`](../../userland/capsule_settings/src/wifi/station_words.rs#L24-L25 "Private")) Empty for a card that always uses the address it drew for the boot. |
| `Wireless adapter` | The name of the first wireless controller on the PCI bus, or `None detected`. It names the adapter only; it does not say NONOS drives it. ([`userland/capsule_settings/src/settings/ui/live_net.rs:103`](../../userland/capsule_settings/src/settings/ui/live_net.rs#L103 "None")) |

The note under `Default network` says Qwen downloads take it. They do not in this release: model downloads take Tor whatever this row says ([`offer.rs:33`](../../userland/capsule_model_fetch/src/get/offer.rs#L33 "NOT_NYM")), unless you ask for one download to go direct, and the wallet turns a `Direct` choice into Nym or Tor ([`wallet_route.rs:17`](../../userland/capsule_wallet_nonos/src/wallet/net/wallet_route.rs#L17 "Direct")). See [Privacy networks](privacy-network.md) for what each route hides and costs.

## Wi-Fi

| Row | What it changes or shows |
|---|---|
| `Wi-Fi` | The radio. Off leaves the network and stops every scan and join. ([`wifi.rs:24`](../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L24 "Off")) |
| `Status`, `Last join` | The link, and how the last join went. ([`wifi.rs:32`](../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L32 "Status")) |
| Networks | The networks found by the last scan. ([`wifi.rs:38`](../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L38 "Networks")) |
| `Remember networks I join` | Whether a network you join is saved. It is saved only on a machine where `Keep data across reboots` is on. ([`wifi.rs:44`](../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L44 "Remember")) |
| Saved networks | The saved networks, sealed with the TPM machine key. ([`key.rs:6-7`](../../userland/nonos_wifi_client/src/saved/key.rs#L6-L7 "TPM")) |

WPA2-Personal and WPA3-Personal (SAE) networks can be joined. Open networks cannot: the join engine refuses a network with no RSN element ([`failure.rs:28-30`](../../userland/nonos_wifi_core/src/mlme/failure.rs#L28-L30 "RSN")). The panel note says so: `Joins WPA2 and WPA3 networks with a password. Open networks are refused.` ([`wifi.rs:30`](../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L30 "WPA2")). The panel keys: `Enter` or `Space` scans, `C` or a click joins the highlighted network, `D` leaves, `R` switches remembering, `F` forgets the highlighted saved network, and `W` switches the radio ([`wifi_key.rs:55-59`](../../userland/capsule_settings/src/settings/event/wifi_key.rs#L55-L59 "Join")). While you type a passphrase, `Tab` shows or hides it and says which, so a symbol the keyboard layout moved can be checked before joining ([`on_wifi_passphrase.rs:30-32`](../../userland/capsule_settings/src/settings/event/on_wifi_passphrase.rs#L30-L32 "KEY_TAB")). Leaving the Wi-Fi page, or the Settings window losing the keyboard, closes the field and wipes what you typed ([`set_section.rs:34`](../../userland/capsule_settings/src/settings/state/set_section.rs#L34 "clear_passphrase"), [`on_focus.rs:26`](../../userland/capsule_settings/src/settings/event/on_focus.rs#L26 "clear_passphrase")). See [Wi-Fi and networking](wifi-and-networking.md).

## Bluetooth

| Row | What it shows |
|---|---|
| `Controller` | Whether the Bluetooth driver found a Bluetooth controller, the built-in one of the laptop (on its internal USB) or a USB adapter, and started it: `Controller ready`, or `No Bluetooth controller found`. ([`userland/capsule_settings/src/bluetooth/panel/said.rs:37-38`](../../userland/capsule_settings/src/bluetooth/panel/said.rs#L37-L38 "Controller")) |
| `Status` | The link: `Off; S turns it on` (no link, and nothing is looked for), `Waiting to look again` (a link ended, and it waits before it looks again), `Looking for devices`, `Connecting`, `Securing the link`, or which device is connected. ([`userland/capsule_settings/src/bluetooth/panel/said.rs:95-96`](../../userland/capsule_settings/src/bluetooth/panel/said.rs#L95-L96 "IDLE")) |
| `Scanning` | Whether the driver is looking for keyboards and mice. ([`userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs:29`](../../userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs#L29 "Scanning")) |
| `Last action` | What the last scan, pair or forget came to, such as `Scanning for keyboards and mice`, `Bluetooth is busy. Try again` or `Forgotten. Pair it again to use it`; `--` before one. ([`userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs:30`](../../userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs#L30 "Last action")) |
| `Pairing` | Whether a new device may pair now, and for how many seconds more. Otherwise only paired devices connect. ([`userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs:38`](../../userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs#L38 "Pairing")) |
| `Asks` | What pairing needs from you: digits to type on the device, the digits the device shows, or a number to check. ([`userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs:39`](../../userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs#L39 "Asks")) |
| Paired devices | Each paired device by its address, whether it was paired with a check, whether it is connected, and its battery. ([`userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs:47`](../../userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs#L47 "BtDevices")) |

The panel keys: `S` starts or stops scanning, `P` lets one new device pair within the next minute, `Up` and `Down` choose a device, and `F` forgets it ([`key.rs:58-59`](../../userland/capsule_settings/src/bluetooth/panel/key.rs#L58-L59 "Scan")). When a device shows six digits, type them and press `Enter`. When both sides show a number, `Y` says they match and `N` says they do not. `N` also declines a passkey. A device you pair is kept only until the machine switches off. ([`userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs:45`](../../userland/capsule_settings/src/settings/schema/blocks/bluetooth.rs#L45 "Kept"))

The Bluetooth driver is in the Standard image and starts wherever the machine has an xHCI USB host; on an RTL8821CE laptop it first loads the Realtek patch into the card Bluetooth controller. Hardened and Air-Gapped images carry no Bluetooth, so there the panel says `Bluetooth is not running` and its keys ask nothing ([`notice.rs:51`](../../userland/capsule_settings/src/bluetooth/panel/notice.rs#L51 "Bluetooth")). To pair a keyboard: press `P`, put the keyboard in pairing mode, and type on it the six digits `Asks` shows, then its `Enter`. A mouse pairs with nothing to type, and is marked `Paired without a code check`; a keyboard paired that way does not type ([`addr.rs:42`](../../userland/capsule_settings/src/bluetooth/panel/addr.rs#L42 "code check")). See [the Bluetooth driver](../../userland/capsule_driver_bt_usb/README.md).
