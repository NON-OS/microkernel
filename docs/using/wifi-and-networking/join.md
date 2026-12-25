# Join a Wi-Fi network

Open Settings and pick `Wi-Fi` in the sidebar. The page has four cards: `Wi-Fi` (the switch), `Connection`, `Networks` and `Saved networks` ([`wifi.rs:21`](../../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L21 "WIFI")).

1. Check that the `Wi-Fi` switch is on. `W` flips it ([`wifi_key.rs:59`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L59 "b'w'")).
2. Press Enter to scan ([`wifi_key.rs:48`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L48 "Enter")). The `Last join` row reads `Scanning...` until the driver answers ([`live_wifi.rs:43`](../../../userland/capsule_settings/src/settings/ui/live_wifi.rs#L43 "Scanning...")). Networks are listed strongest first ([`apply.rs:17`](../../../userland/capsule_settings/src/settings/state/wifi/apply.rs#L17 "strongest first")).
3. Move to a network with the arrow keys and press `C`, or click it ([`wifi.rs:40`](../../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L40 "A click or C")).
4. A secured network opens a passphrase line. Type the passphrase, press Tab to show or hide what you typed, Enter to join, or Esc to cancel ([`on_wifi_passphrase.rs:26-32`](../../../userland/capsule_settings/src/settings/event/on_wifi_passphrase.rs#L26-L32 "KEY_ESC")). Esc wipes what was typed ([`pass.rs:39`](../../../userland/capsule_settings/src/settings/state/wifi/pass.rs#L39 "wipe what was typed")), and so does leaving the Wi-Fi page ([`set_section.rs:33-34`](../../../userland/capsule_settings/src/settings/state/set_section.rs#L33-L34 "clear_passphrase")). A screen reader hears the line open with its keys, and whether Tab now shows or hides the passphrase, never the passphrase itself or its length ([`pass_words.rs:26-30`](../../../userland/capsule_settings/src/settings/state/wifi/pass_words.rs#L26-L30 "passphrase shown as typed"), [`spoken.rs:49`](../../../userland/capsule_settings/src/settings/ui/spoken.rs#L49 "TYPING")).
5. The row reads `Joining <name>...` until the join goes out, then each step: `Connecting` while the network is joined and the password checked, `Getting an address` once it is joined, then `Connected`, or one of the [join errors](errors.md) ([`live_wifi.rs:52`](../../../userland/capsule_settings/src/settings/ui/live_wifi.rs#L52 "Joining")). A step that waits too long says so: `No answer`, with `None in 30 seconds; turn Wi-Fi off and on, then retry` under it, or `No address`, with `None in 30 seconds; C on the network tries again, or restart the router` ([`join_step.rs:97`](../../../userland/capsule_settings/src/settings/state/wifi/join_step.rs#L97 "NO_ANSWER_NOTE")).
6. `D` leaves the network ([`wifi_key.rs:56`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L56 "b'd'")).

When a scan finds nothing, the `Networks` card says why, with the counts the driver kept while it listened:

- `No networks: nothing heard on any channel`: the card received nothing at all. Scan again; if it stays that way, the card is not receiving [`net_empty.rs:33`](../../../userland/capsule_settings/src/settings/ui/net_empty.rs#L33 "nothing heard").
- `No networks: <n> frames, none from a network`: the card hears the air, but no access point. Move closer to one, then scan again [`net_empty.rs:36`](../../../userland/capsule_settings/src/settings/ui/net_empty.rs#L36 "none from a network").
- `No networks: <n> beacons, none could be listed`: networks were heard, but none reached the list. Scan again [`net_empty.rs:39`](../../../userland/capsule_settings/src/settings/ui/net_empty.rs#L39 "none could be listed").

The page keeps its own keys:

| Key | What it does |
|---|---|
| `W` | Wi-Fi on or off. Off leaves the network and sends nothing: no scan, no join [`wifi.rs:24`](../../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L24 "Off leaves the network") |
| Enter or Space | Scan [`wifi_key.rs:49`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L49 "KEY_SPACE") |
| `C` or a click | Join the highlighted network [`wifi_key.rs:55`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L55 "b'c'") |
| `D` | Leave the network [`wifi_key.rs:56`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L56 "b'd'") |
| `R` | Turn `Remember networks I join` on or off [`wifi_key.rs:57`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L57 "b'r'") |
| `F` | Forget the highlighted saved network [`wifi_key.rs:58`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L58 "b'f'") |
| Up and Down | Move through the scanned and saved networks [`wifi_key.rs:46-47`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L46-L47 "KEY_UP") |
| Tab, `Shift+Tab`, `[` and `]` | Tab and `]` go to the next section, `Shift+Tab` and `[` to the previous one; `Ctrl+F` or `/` goes to the search [`wifi_key.rs:51-52`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L51-L52 "b']'") |
| Esc | Close Settings, or cancel the passphrase [`wifi_key.rs:44`](../../../userland/capsule_settings/src/settings/event/wifi_key.rs#L44 "Close") |

Each network sees its own hardware (MAC) address, made up for this machine and new on every boot. The address depends on the network name and its security (open, WPA2 or WPA3), so two networks cannot tell they met the same machine ([`mod.rs:17-22`](../../../userland/nonos_wifi_core/src/address/mod.rs#L17-L22 "locally administered"), [`bits.rs:45-49`](../../../userland/nonos_wifi_core/src/address/bits.rs#L45-L49 "security_of")). A network sees the same address on every join within one boot. After a restart it sees a new device ([`mod.rs:23`](../../../userland/nonos_wifi_core/src/address/mod.rs#L23 "outlives the boot")). So a router that reserves a lease or filters by MAC address cannot recognise this machine from one boot to the next.

There is no Terminal command to scan or join Wi-Fi in this release. The network commands of the Terminal are `ping`, `ifconfig` (or `ip`), `nslookup` (or `host`), `http` (or `curl`, `get`, `fetch`) and `nym` ([`net.rs:27-38`](../../../userland/capsule_terminal/src/command/builtin/nox/route/net.rs#L27-L38 "NAMES")).

First-boot setup has its own Network step. It starts on `No network`, marked `Default, private` ([`network.rs:36`](../../../userland/capsule_setup_wizard/src/render/screens/network.rs#L36 "No network")), so setup joins no Wi-Fi network unless you pick one. A plugged-in cable is used without asking, and setup says so when a wired driver is running ([`network_lines.rs:42-44`](../../../userland/capsule_setup_wizard/src/render/screens/network_lines.rs#L42-L44 "wired_present"), [`wired.rs:16-17`](../../../userland/capsule_setup_wizard/src/network/wired.rs#L16-L17 "wired_present")). No wired card has a report from real hardware yet (see [Ethernet](wired.md#ethernet)).
