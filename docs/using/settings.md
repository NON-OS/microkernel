# Settings

Every panel of the Settings window, what each row changes, and how long a change lasts.

## How Settings works

Settings (`app.settings`) is an editor for the [policy store](../overview/glossary-peer-list.md#policy-store), the service that holds the choices of the system. When the window opens it reads every value it shows. Each change you make is sent to the policy store at once, and on success the desktop shows the notice `settings applied`. If the policy store does not answer, the values shown are defaults, the status strip says `Policy service unavailable - values shown are not stored`, and Settings asks again on its own.

A row only exists when some code acts on its value. Settings keeps a list of the fields it shows, each with the code that reads it, and the build fails if a row names a field outside that list, or if a listed field has no row.

The note of a card breaks across as many lines as the width needs of the window, and the card grows to hold them, so no note runs past the edge of its card.

## Moving around

| Key | What it does |
|---|---|
| `Up`, `Down`, `Home`, `End`, `PgUp`, `PgDn` | Move between rows. |
| `Left`, `Right` | Step a value down or up. |
| `Space`, `Enter` | Switch a toggle, or step a choice. |
| `Tab`, `]` | Next panel. |
| `[` | Previous panel. |
| `Ctrl+V`, `Shift+Insert` | Paste into the field being edited. |
| `Esc` | Close the window. |

Click the search field to find a row by name. The Wi-Fi and Bluetooth panels have keys of their own, listed below.

## The ten panels

The panels, in sidebar order:

| Panel | What it covers |
|---|---|
| General | This machine name, the clock and notifications. |
| Network | How NONOS connects to networks and the internet. |
| Wi-Fi | Find and join a wireless network. |
| Bluetooth | Pair a keyboard or mouse, and see its battery. |
| Security | This machine keys and the protections the kernel keeps on. |
| Appearance | The wallpaper and how the pointer moves. |
| Privacy | What this machine keeps once it is switched off. |
| Sound | System tones and how loud they are. |
| Updates | The image this machine is running. |
| Developer | How the scheduler shares the processor. |

### General

| Row | What it changes |
|---|---|
| `Your name` | The name the Terminal shows in its prompt and in `whoami`. Never sent on a network. |
| `Hostname` | the name of the computer, shown in the Terminal. Never sent on a network. |
| `Qwen model` | The model tier `qwen` runs when no tier is named. `Left` and `Right` choose. See [Local model](local-ai.md). |
| `Timezone (hours from UTC)` | The offset the menu bar clock uses. |
| `24-hour clock` | the format of the menu bar clock. |
| `Notifications` | Notices from apps. Warnings and errors always show. |

### Network

| Row | What it changes or shows |
|---|---|
| `Default network` | The route the [Browser](browser.md) starts on, and the one Music downloads and the Terminal `curl` and `git` take: `Nym mixnet`, `Tor` or `Direct`. A route never falls back to another. |
| `Connection`, `IP address`, `Gateway`, `DNS` | What the DHCP client holds, read live. |
| `Network address` | Where the address of the wired card came from, as its driver says. On Hyper-V: `Private, new each boot`, or `Assigned by Hyper-V` with the line under it: Hyper-V drops a chosen address unless MAC spoofing is on for the adapter of this VM. Empty for a card that always uses the address it drew for the boot. |
| `Wireless adapter` | The name of the first wireless controller on the PCI bus, or `None detected`. It names the adapter only; it does not say NONOS drives it. |

The note under `Default network` says Qwen downloads take it. They do not in this release: model downloads take Tor whatever this row says, unless you ask for one download to go direct, and the wallet turns a `Direct` choice into Nym or Tor. See [Privacy networks](privacy-network.md) for what each route hides and costs.

### Wi-Fi

| Row | What it changes or shows |
|---|---|
| `Wi-Fi` | The radio. Off leaves the network and stops every scan and join. |
| `Status`, `Last join` | The link, and how the last join went. |
| Networks | The networks found by the last scan. |
| `Remember networks I join` | Whether a network you join is saved. It is saved only on a machine where `Keep data across reboots` is on. |
| Saved networks | The saved networks, sealed with the TPM machine key. |

WPA2-Personal and WPA3-Personal (SAE) networks can be joined. Open networks cannot: the join engine refuses a network with no RSN element. The note of the panel `WPA2-Personal or open. WPA3 (SAE) cannot be joined.` is older than this code and says the reverse. The keys of the panel: `Enter` or `Space` scans, `C` or a click joins the highlighted network, `D` leaves, `R` switches remembering, `F` forgets the highlighted saved network, and `W` switches the radio. While you type a passphrase, `Tab` shows or hides it, so a symbol the keyboard layout moved can be checked before joining. See [Wi-Fi and networking](wifi-and-networking.md).

### Bluetooth

| Row | What it shows |
|---|---|
| `Controller` | Whether the Bluetooth driver found a Bluetooth controller, the laptop built-in one (on its internal USB) or a USB adapter, and started it: `Controller ready`, or `No Bluetooth controller found`. |
| `Status` | The link: `Off: not looking for devices`, `Looking for devices`, `Connecting`, `Securing the link`, or which device is connected. |
| `Scanning` | Whether the driver is looking for keyboards and mice. |
| `Pairing` | Whether a new device may pair now, and for how many seconds more. Otherwise only paired devices connect. |
| `Asks` | What pairing needs from you: digits to type on the device, the digits the device shows, or a number to check. |
| Paired devices | Each paired device by its address, whether it was paired with a check, whether it is connected, and its battery. |

The keys of the panel: `S` starts or stops scanning, `P` lets one new device pair within the next minute, `Up` and `Down` choose a device, and `F` forgets it. When a device shows six digits, type them and press `Enter`. When both sides show a number, `Y` says they match and `N` says they do not. `N` also declines a passkey. A device you pair is kept only until the machine switches off.

The Bluetooth driver is in the Standard image and starts wherever the machine has an xHCI USB host; on an RTL8821CE laptop it first loads the patch of Realtek into the Bluetooth controller of the card. Hardened and Air-Gapped images carry no Bluetooth, so there the panel says `Bluetooth is not running` and its keys ask nothing. To pair a keyboard: press `P`, put the keyboard in pairing mode, and type on it the six digits `Asks` shows, then its `Enter`. A mouse pairs with nothing to type, and is marked `Paired without a check: Just Works`; a keyboard paired that way does not type. See [the Bluetooth driver](../../userland/capsule_driver_bt_usb/README.md).

### Security

| Row | What it shows |
|---|---|
| `Machine key` | Asked of the TPM each time the panel opens. Saved Wi-Fi passphrases are sealed with it. |

The panel also notes that SMEP, SMAP, UMIP, NX and WP are set at boot when the CPU has them. Nothing here can switch them off. See [Protections and limits](../security/protections-and-limits.md).

### Appearance

| Row | What it changes |
|---|---|
| `Wallpaper` | the wallpaper of the desktop. |
| `Wallpapers kept` and the list under it | Which wallpapers are read from the disk at all. The wallpaper of the desktop is always kept. |
| `Pointer speed` | How far the pointer moves. It scales mouse movement only. |

Four wallpapers ship, by the NØNOS team: `Canyon neon`, the default, then `Canyon real`, `Canyon real soft` and `Neon sign` (`nonos-data/wallpapers/catalog.txt`, `userland/policy_proto/src/wallpaper_labels.rs`). Each is served only if its bytes match its SHA-256 pin (`userland/nonos_wallpapers/src/pins.rs`). The 62 wallpapers of 0.9.2 and earlier stay in the source tree and are not in the build.

A wallpaper picked in 0.9.2 or earlier was kept by its place in the old list of 63, and that place now names another picture or none. So after an update, a kept choice reads as `Canyon neon` with all four kept, and everything else kept with it, such as the name, keyboard and network, is restored as it was. Pick again in `Wallpaper` to change it. The setup record says this with its version, 7 (`userland/policy_proto/src/setup_record/era.rs`); the settings record says it with an entry naming the era of the list (`userland/policy_proto/src/settings_record/era.rs`).

### Privacy

| Row | What it shows |
|---|---|
| `Keep data across reboots` | Whether this machine keeps data. Read only: the Mode step of the setup turns it on with `Install to this computer`, a disk NONOS was installed to has it on at every boot, and without it nothing is written to disk. |

The note under the row says `Files and installed apps are kept between boots`. Only part of that holds. A Qwen model installed from the store is kept, but a Linux package is held in memory until restart, and files you make in Files or Editor are not kept. What is kept when the field is on, and what is not even then, is on [Files](files.md#what-is-kept-after-power-off).

### Sound

| Row | What it changes or shows |
|---|---|
| `Output device` | What the sound hardware reported when the panel opened, for example `Speakers and headphone jack` or `Headphones`, or the reason nothing plays. |
| `System sound` | the tones of the desktop, on or off. |
| `Volume` | How loud the tones of the desktop are. |
| `Alert sounds` | A tone for warnings and errors. |

`Volume` here is the tones' level only. The master volume, which every sound passes through, is set with the volume keys or the slider in Music. The notes under `System sound` and `Volume` still say Music has its own volume; in this release The Music slider is the master volume. See [Sound and media](audio.md).

### Updates

| Row | What it shows |
|---|---|
| `Version`, `Commit`, `Toolchain`, `Architecture` | What was recorded when this image was built. |

The panel shows no "signed" badge: Settings cannot check the image signature itself, so it does not claim one. To install a newer image, see [Update](../install/update.md).

### Developer

| Row | What it changes |
|---|---|
| `Preemptive scheduling` | Whether the timer ends the turn of a program, so none can hold the processor. The policy store passes the change to the kernel. |

## What Settings does not have

- No keyboard layout row. The layout is chosen at first boot and cycled with `Ctrl+Alt+Space`; see [Keyboard layouts](keyboard-layouts.md). The policy store has the field, but Settings does not list it.
- No switch to turn back on an app turned off at setup. Settings does not list that field either.
- No shutdown or restart row. Power Off is in the menu of the desktop and on the Power key, and it wipes memory before the machine goes off; see [Keys the desktop answers](desktop.md#keys-the-desktop-answers).

## How long a change lasts

The policy store keeps its values in memory.

- On an amnesic boot, the default, every change is gone at power off.
- On a machine where `Keep data across reboots` is on, the policy store writes the values it keeps to `/nonos/settings/values` about a second after your last change, and puts them back at the next boot after the answers of the setup. Until they are back, a program asking for one of them gets no answer yet, rather than the default.

## Where this comes from

The source behind the facts above, at the commit in the footer.

- How Settings works
  - An editor for the policy store: `capsule_settings` in [`userland/capsule_settings/README.md:5-6`](../../userland/capsule_settings/README.md#L5-L6 "capsule_settings").
  - The `settings applied` notice: `notify_applied` in [`userland/capsule_settings/src/settings/ipc/notify_shell.rs:32-35`](../../userland/capsule_settings/src/settings/ipc/notify_shell.rs#L32-L35 "notify_applied").
  - The status strip when the policy store does not answer: `message` in [`userland/capsule_settings/src/settings/ui/status_bar.rs:54-56`](../../userland/capsule_settings/src/settings/ui/status_bar.rs#L54-L56 "message").
  - The build checks rows against the list of fields: `all_placed` in [`userland/capsule_settings/src/settings/schema/coverage.rs:50-61`](../../userland/capsule_settings/src/settings/schema/coverage.rs#L50-L61 "all_placed"), and `all_listed` in [`userland/capsule_settings/src/settings/schema/coverage_listed.rs:38-60`](../../userland/capsule_settings/src/settings/schema/coverage_listed.rs#L38-L60 "all_listed").
- Moving around
  - The keys: `on_event_browsing` in [`userland/capsule_settings/src/settings/event/on_event_browsing.rs:30`](../../userland/capsule_settings/src/settings/event/on_event_browsing.rs#L30 "on_event_browsing").
- The ten panels
  - Sidebar order: `SECTIONS` in [`userland/capsule_settings/src/settings/section.rs:32`](../../userland/capsule_settings/src/settings/section.rs#L32 "SECTIONS").
  - The rows of each panel are in `userland/capsule_settings/src/settings/schema/blocks/`, and the labels come from `label_of` in [`userland/policy_proto/src/field_label.rs:19`](../../userland/policy_proto/src/field_label.rs#L19 "label_of").
- Network
  - The three route names: `ROUTE_LABELS` in [`userland/policy_proto/src/route.rs:35`](../../userland/policy_proto/src/route.rs#L35 "ROUTE_LABELS").
  - The adapter is named, never driven: `PCI_CLASS_NETWORK` in [`userland/capsule_settings/src/wifi/wifi_class.rs:25-35`](../../userland/capsule_settings/src/wifi/wifi_class.rs#L25-L35 "PCI_CLASS_NETWORK").
  - Downloads take Tor and the wallet never goes direct: `for_installs` and `for_wallet` in [`userland/nonos_route_link/src/chosen.rs:41-49`](../../userland/nonos_route_link/src/chosen.rs#L41-L49 "for_wallet").
- Wi-Fi
  - Saved only when data is kept: `put` in `userland/nonos_wifi_client/src/saved/write.rs:17-22`.
  - Open networks refused: `OpenNetwork` in `userland/nonos_wifi_core/src/mlme/beacon.rs:50-51`.
  - The panel keys: `wifi_key` in [`userland/capsule_settings/src/settings/event/wifi_key.rs:42-55`](../../userland/capsule_settings/src/settings/event/wifi_key.rs#L42-L55 "wifi_key").
- Bluetooth
  - The panel keys: `bt_key` in [`userland/capsule_settings/src/bluetooth/panel/key.rs:46-67`](../../userland/capsule_settings/src/bluetooth/panel/key.rs#L46-L67 "bt_key").
  - What each key asks of the driver: `act` in [`userland/capsule_settings/src/bluetooth/panel/act.rs:31-50`](../../userland/capsule_settings/src/bluetooth/panel/act.rs#L31-L50 "act").
  - Six digits must be typed: `value` in `userland/capsule_settings/src/bluetooth/panel/digits.rs`.
  - Bonds last for the boot only: `Not yet` in `userland/capsule_driver_bt_usb/README.md`.
- Privacy
  - `Keep data across reboots` is read only: `read_only` in [`userland/capsule_settings/src/settings/schema/read_only.rs:27-29`](../../userland/capsule_settings/src/settings/schema/read_only.rs#L27-L29 "read_only").
- Sound
  - The Music slider is the master volume: `MasterVolume` in [`userland/capsule_audio_player/src/audio_client/master.rs:23-29`](../../userland/capsule_audio_player/src/audio_client/master.rs#L23-L29 "MasterVolume").
- Updates
  - No signed badge: `UPDATES` in [`userland/capsule_settings/src/settings/schema/blocks/updates.rs:19-22`](../../userland/capsule_settings/src/settings/schema/blocks/updates.rs#L19-L22 "UPDATES").
- Developer
  - The change goes to the kernel: `on_bool_set` in [`userland/capsule_policy/src/push/on_bool_set.rs:22`](../../userland/capsule_policy/src/push/on_bool_set.rs#L22 "on_bool_set").
- What Settings does not have
  - The fields Settings lists: `ALL_FIELDS` in [`userland/capsule_settings/src/settings/schema/all_fields.rs:24`](../../userland/capsule_settings/src/settings/schema/all_fields.rs#L24 "ALL_FIELDS").
- How long a change lasts
  - Written about a second after the last change: `QUIET_MS` in [`userland/capsule_policy/src/keep/tick.rs:30-32`](../../userland/capsule_policy/src/keep/tick.rs#L30-L32 "QUIET_MS").
  - The kept fields and `/nonos/settings/values`: `KEPT` in [`userland/policy_proto/src/settings_record.rs:47-53`](../../userland/policy_proto/src/settings_record.rs#L47-L53 "VALUES_PATH").

## See also

- [The desktop](desktop.md)
- [Files](files.md)
- [Keyboard layouts](keyboard-layouts.md)
- [Sound and media](audio.md)
- [Wi-Fi and networking](wifi-and-networking.md)
- [Privacy networks](privacy-network.md)
- [First boot](../install/first-boot.md)
