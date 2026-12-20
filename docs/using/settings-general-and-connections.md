# Settings: the General, Network, Wi-Fi and Bluetooth panels

What each of the first four panels of [Settings](settings.md) holds.

## General

| Row | What it changes |
|---|---|
| `Your name` | The name the Terminal shows in its prompt and in `whoami`. Never sent on a network. |
| `Hostname` | The name of the computer, shown in the Terminal. Never sent on a network. |
| `Qwen model` | The model tier `qwen` runs when no tier is named. `Left` and `Right` choose. See [Local model](local-ai.md). |
| `Timezone (hours from UTC)` | The offset the menu bar clock uses. |
| `24-hour clock` | The format of the menu bar clock. |
| `Notifications` | Notices from apps. Warnings and errors always show. |

## Network

| Row | What it changes or shows |
|---|---|
| `Default network` | The route the [Browser](browser.md) starts on, and the one Music downloads and the `curl` of the Terminal and `git` take: `Nym mixnet`, `Tor` or `Direct`. A route never falls back to another. |
| `Connection`, `IP address`, `Gateway`, `DNS` | What the DHCP client holds, read live. |
| `Network address` | Where the address of the wired card came from, as its driver says. On Hyper-V: `Private, new each boot`, or `Assigned by Hyper-V` with the line under it: `Hyper-V drops a chosen address unless MAC spoofing is on for this VM adapter.` Empty for a card that always uses the address it drew for the boot. |
| `Wireless adapter` | The name of the first wireless controller on the PCI bus, or `None detected`. It names the adapter only; it does not say NONOS drives it. |

The note under `Default network` says Qwen downloads take it. They do not in this release: model downloads take Tor whatever this row says, unless you ask for one download to go direct, and the wallet turns a `Direct` choice into Nym or Tor. See [Privacy networks](privacy-network.md) for what each route hides and costs.

## Wi-Fi

| Row | What it changes or shows |
|---|---|
| `Wi-Fi` | The radio. Off leaves the network and stops every scan and join. |
| `Status`, `Last join` | The link, and how the last join went. |
| Networks | The networks found by the last scan. |
| `Remember networks I join` | Whether a network you join is saved. It is saved only on a machine where `Keep data across reboots` is on. |
| Saved networks | The saved networks, sealed with the TPM machine key. |

WPA2-Personal and WPA3-Personal (SAE) networks can be joined. Open networks cannot: the join engine refuses a network with no RSN element. The panel note `WPA2-Personal or open. WPA3 (SAE) cannot be joined.` is older than this code and says the reverse. The panel keys: `Enter` or `Space` scans, `C` or a click joins the highlighted network, `D` leaves, `R` switches remembering, `F` forgets the highlighted saved network, and `W` switches the radio. While you type a passphrase, `Tab` shows or hides it, so a symbol the keyboard layout moved can be checked before joining. See [Wi-Fi and networking](wifi-and-networking.md).

## Bluetooth

| Row | What it shows |
|---|---|
| `Controller` | Whether the Bluetooth driver found a Bluetooth controller, the built-in one of the laptop (on its internal USB) or a USB adapter, and started it: `Controller ready`, or `No Bluetooth controller found`. |
| `Status` | The link: `Off: not looking for devices`, `Looking for devices`, `Connecting`, `Securing the link`, or which device is connected. |
| `Scanning` | Whether the driver is looking for keyboards and mice. |
| `Pairing` | Whether a new device may pair now, and for how many seconds more. Otherwise only paired devices connect. |
| `Asks` | What pairing needs from you: digits to type on the device, the digits the device shows, or a number to check. |
| Paired devices | Each paired device by its address, whether it was paired with a check, whether it is connected, and its battery. |

The panel keys: `S` starts or stops scanning, `P` lets one new device pair within the next minute, `Up` and `Down` choose a device, and `F` forgets it. When a device shows six digits, type them and press `Enter`. When both sides show a number, `Y` says they match and `N` says they do not. `N` also declines a passkey. A device you pair is kept only until the machine switches off.

The Bluetooth driver is in the Standard image and starts wherever the machine has an xHCI USB host; on an RTL8821CE laptop it first loads the Realtek patch into the card Bluetooth controller. Hardened and Air-Gapped images carry no Bluetooth, so there the panel says `Bluetooth is not running` and its keys ask nothing. To pair a keyboard: press `P`, put the keyboard in pairing mode, and type on it the six digits `Asks` shows, then its `Enter`. A mouse pairs with nothing to type, and is marked `Paired without a check: Just Works`; a keyboard paired that way does not type. See [the Bluetooth driver](../../userland/capsule_driver_bt_usb/README.md).
