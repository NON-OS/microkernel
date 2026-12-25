# Settings

Every panel of the Settings window, what each row changes, and how long a change lasts.

## Parts

- [The General, Network, Wi-Fi and Bluetooth panels](settings-general-and-connections.md)
- [The Security, Appearance, Accessibility, Privacy, Sound, Updates and Developer panels](settings-security-and-system.md)

## How Settings works

Settings (`app.settings`) is an editor for the [policy store](../overview/glossary-peer-list.md#policy-store), the service that holds the system choices. When the window opens it reads every value it shows. Each change you make is sent to the policy store at once, and on success the desktop shows the notice `settings applied`. If the policy store does not answer, the values shown are defaults, the status strip says `Policy service unavailable - values shown are not stored`, and Settings asks again on its own. While the store is still putting back what an earlier boot kept, the strip says `The saved settings are not read yet - those shown are defaults`, until the values arrive.

A row only exists when some code acts on its value. Settings keeps a list of the fields it shows, each with the code that reads it, and the build fails if a row names a field outside that list, or if a listed field has no row.

A card note breaks across as many lines as the window width needs, and the card grows to hold them, so no note runs past its card edge.

## Moving around

| Key | What it does |
|---|---|
| `Up`, `Down`, `Home`, `End`, `PgUp`, `PgDn` | Move between rows. On the Wi-Fi and Bluetooth pages, and on a page of one row or none, they scroll the page instead. |
| `Left`, `Right` | Step a value down or up. |
| `Space`, `Enter` | Switch a toggle, or step a choice. |
| `Tab`, `]` | Next panel. |
| `Shift+Tab`, `[` | Previous panel. |
| `Ctrl+F`, `/` | Put the keyboard in the search field. `Esc` leaves it. |
| `Ctrl+V`, `Shift+Insert` | Paste into the field being edited. |
| `Esc` | Close the window. |

Click the search field, or press `Ctrl+F` or `/`, to find a row by name; `Up` and `Down` pick a result and `Enter` opens it. The Wi-Fi and Bluetooth panels have keys of their own, listed under [Wi-Fi](settings-general-and-connections.md#wi-fi) and [Bluetooth](settings-general-and-connections.md#bluetooth).

## The eleven panels

The panels, in sidebar order:

| Panel | What it covers |
|---|---|
| General | `This machine name, the clock and notifications.` |
| Network | How NONOS connects to networks and the internet. |
| Wi-Fi | Find and join a wireless network. |
| Bluetooth | Pair a keyboard or mouse, and see its battery. |
| Security | `This machine keys and the protections the kernel keeps on.` |
| Appearance | The wallpaper and how the pointer moves. |
| Accessibility | The colour filter, contrast and magnifier of each display. |
| Privacy | What this machine keeps once it is switched off. |
| Sound | System tones and how loud they are. |
| Updates | The image this machine is running. |
| Developer | How the scheduler shares the processor. |

## What Settings does not have

- No keyboard layout row. The layout is chosen at first boot and cycled with `Ctrl+Alt+Space`; see [Keyboard layouts](keyboard-layouts.md). The policy store has the field, but Settings does not list it.
- No switch to turn back on an app turned off at setup. Settings does not list that field either.
- No shutdown or restart row. Power Off is in the desktop menu and on the Power key, and it wipes memory before the machine goes off; see [Keys the desktop answers](desktop.md#keys-the-desktop-answers).

## How long a change lasts

The policy store keeps its values in memory.

- On an amnesic boot, the default, every change is gone at power off.
- On a machine where `Keep data across reboots` is on, the policy store writes the values it keeps to `/nonos/settings/values` about a second after your last change, and puts them back at the next boot after the answers of setup. Until they are back, a program asking for one of them gets no answer yet, rather than the default.
- The values kept are the ones a panel lets you set: your name and the name of the computer, the model, the clock, the theme, high contrast, text size, animations, the wallpaper, the arrangement, scale and accessibility of the displays, the pointer, sound, notifications, the network choices, the lock and the scheduler switch. The keyboard layout and the apps setup turned off are kept too ([`userland/policy_proto/src/settings_record/keep_of.rs:34-82`](../../userland/policy_proto/src/settings_record/keep_of.rs#L34-L82 "keep_of")).
- A record that is damaged, or that a later version wrote, is not read. The answers of setup and the defaults stand. Settings says `The saved settings could not be read - the defaults are in use` until something is changed ([`userland/capsule_settings/src/settings/ui/status_bar.rs:30`](../../userland/capsule_settings/src/settings/ui/status_bar.rs#L30 "KEPT_REFUSED")). That change writes a new record ([`userland/capsule_policy/src/restore/values.rs:29`](../../userland/capsule_policy/src/restore/values.rs#L29 "refused")).

## Where this comes from

The source behind the facts above, at the commit in the footer.

- How Settings works
  - An editor for the policy store: `capsule_settings` in [`userland/capsule_settings/README.md:5-6`](../../userland/capsule_settings/README.md#L5-L6 "capsule_settings").
  - The `settings applied` notice: `notify_applied` in [`userland/capsule_settings/src/settings/ipc/notify_shell.rs:30-33`](../../userland/capsule_settings/src/settings/ipc/notify_shell.rs#L30-L33 "notify_applied").
  - The status strip when the policy store does not answer: `message` in [`userland/capsule_settings/src/settings/ui/status_bar.rs:70-73`](../../userland/capsule_settings/src/settings/ui/status_bar.rs#L70-L73 "message").
  - The build checks rows against the list of fields: `all_placed` in [`userland/capsule_settings/src/settings/schema/coverage.rs:50-61`](../../userland/capsule_settings/src/settings/schema/coverage.rs#L50-L61 "all_placed"), and `all_listed` in [`userland/capsule_settings/src/settings/schema/coverage_listed.rs:38-60`](../../userland/capsule_settings/src/settings/schema/coverage_listed.rs#L38-L60 "all_listed").
- Moving around
  - The keys: `keyboard_only` in [`userland/capsule_settings/src/settings/event/on_event.rs:97`](../../userland/capsule_settings/src/settings/event/on_event.rs#L97 "keyboard_only") for `Shift+Tab`, `Ctrl+F` and `/`, and `on_event_browsing` in [`userland/capsule_settings/src/settings/event/on_event_browsing.rs:32`](../../userland/capsule_settings/src/settings/event/on_event_browsing.rs#L32 "on_event_browsing") for the rest.
- The eleven panels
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
  - The change goes to the kernel: `on_bool_set` in [`userland/capsule_policy/src/push/on_bool_set.rs:24`](../../userland/capsule_policy/src/push/on_bool_set.rs#L24 "on_bool_set").
- What Settings does not have
  - The fields Settings lists: `ALL_FIELDS` in [`userland/capsule_settings/src/settings/schema/all_fields.rs:24`](../../userland/capsule_settings/src/settings/schema/all_fields.rs#L24 "ALL_FIELDS").
- How long a change lasts
  - Written about a second after the last change: `QUIET_MS` in [`userland/capsule_policy/src/keep/tick.rs:30-32`](../../userland/capsule_policy/src/keep/tick.rs#L30-L32 "QUIET_MS").
  - The kept fields and `/nonos/settings/values`: `KEPT` in [`userland/policy_proto/src/settings_record.rs:53-60`](../../userland/policy_proto/src/settings_record.rs#L53-L60 "VALUES_PATH").

## See also

- [The desktop](desktop.md)
- [Files](files.md)
- [Keyboard layouts](keyboard-layouts.md)
- [Sound and media](audio.md)
- [Wi-Fi and networking](wifi-and-networking.md)
- [Privacy networks](privacy-network.md)
- [First boot](../install/first-boot.md)
