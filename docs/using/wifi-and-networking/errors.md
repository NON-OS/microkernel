# Join errors

The `Last join` row [`wifi.rs:32`](../../../userland/capsule_settings/src/settings/schema/blocks/wifi.rs#L32 "Last join") reads `Not joined` after a join that failed, and says under it the driver answer [`live_wifi.rs:73`](../../../userland/capsule_settings/src/settings/ui/live_wifi.rs#L73 "Not joined"):

| Line | Code | What it means |
|---|---:|---|
| `Joined` | 0 | Associated, keys installed. DHCP starts next. [`join_text.rs:20`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L20 "Joined") |
| `The Wi-Fi card is not ready to join; turn Wi-Fi off and on` | -1 | The driver could not run the join at all. [`join_text.rs:21`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L21 "not ready to join") |
| `The network was not heard on any channel` | -2 | The driver hunted for the network and heard no beacon from it. Scan again. [`join_text.rs:22`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L22 "not heard") |
| `The Wi-Fi card did not take the network's keys; join again` | -3, -4 | The handshake finished and the card did not take the session keys. [`join_text.rs:23`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L23 "did not take the") |
| `The access point refused to let this computer join` | -5 | The access point refused authentication or association, with its own status code. [`join_text.rs:24`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L24 "refused to let") |
| `The handshake did not finish; check the passphrase` | -6 | A wrong WPA2 passphrase ends here: the access point drops the handshake without saying why. [`join_text.rs:29`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L29 "check the passphrase") |
| `Saved as WPA3, but it now offers only WPA2; not joined` | -7 | A possible downgrade. Forget the network with `F` only if you know why it changed. [`join_text.rs:30`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L30 "offers only WPA2") |
| `Open, TKIP and Enterprise networks are refused` | -8 | See the list of refused networks above. [`join_text.rs:31`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L31 "are refused") |
| `A passphrase is 8 to 63 characters, or 64 hex digits` | -9 | Fix the passphrase length. [`join_text.rs:32`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L32 "8 to 63") |
| `WPA3: the access point did not accept the password` | -10 | A wrong WPA3 password. [`join_text.rs:33`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L33 "did not accept") |
| `The network did not match what it announced; not joined` | -11 | The security of the access point changed during the handshake, a possible downgrade attempt. [`join_text.rs:34`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L34 "did not match what") |
| `No secure random numbers yet; wait, then join again` | -12 | The kernel gave the driver no random bytes. [`join_text.rs:35`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L35 "No secure random") |
| `Not joined again: the network was left from Settings` | -13 | The network was left from Settings since the join was asked, so it is not joined again. [`join_text.rs:36`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L36 "Not joined again") |
| `WPA3 could not start; try again` | -14 | SAE could not start from the randomness of the join. [`join_text.rs:37`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L37 "WPA3 could not start"), [`codes.rs:36`](../../../userland/capsule_driver_rtl8821ce/src/serve/connect/result/codes.rs#L36 "SAE could not start") |
| `Saved networks not opened: WPA3 only, and this is WPA2` | -16 | The saved list could not be opened (below), so every join is held to WPA3, and this network offers only WPA2. [`join_text.rs:38`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L38 "WPA3 only") [`closed.rs:16`](../../../userland/nonos_wifi_client/src/saved/closed.rs#L16 "SAVED_UNREADABLE") |
| `This driver cannot join networks yet` | -38 | The Intel driver cannot run a join on this card, or has no randomness for one [`services.rs:31`](../../../userland/nonos_wifi_client/src/driver/services.rs#L31 "CANNOT_JOIN"). The client gives the same code when it does not ask the driver [`services.rs:14`](../../../userland/nonos_wifi_client/src/driver/services.rs#L14 "cannot run one"). [`join_text.rs:39`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L39 "cannot join networks yet") |
| `The driver did not answer` | | No reply came from the driver. [`join_text.rs:40`](../../../userland/nonos_wifi_client/src/driver/join_text.rs#L40 "did not answer") |

A network not heard when joined (-2) that the scan before heard with a weak signal, one bar, says `Not heard this time; its signal was weak, so move closer` instead [`live_wifi.rs:109`](../../../userland/capsule_settings/src/settings/ui/live_wifi.rs#L109 "WEAK_UNHEARD").

A network joined that then goes away, out of range or turned off, makes the row read `Network lost`, with `Out of range or turned off; join again once it is back` under it. The driver tells Settings the link ended on its own, not by a leave, so the row stops saying `Joined`. If the driver joins it again, the row reads `Joined` again [`live_wifi.rs:77`](../../../userland/capsule_settings/src/settings/ui/live_wifi.rs#L77 "Network lost").

The panel also says why it did not act:

- `Wi-Fi is off; W turns it on` [`refusal.rs:21`](../../../userland/capsule_settings/src/settings/state/wifi/refusal.rs#L21 "RADIO_OFF")
- `No Wi-Fi driver is running` [`refusal.rs:22`](../../../userland/capsule_settings/src/settings/state/wifi/refusal.rs#L22 "NO_DRIVER")
- `Scan first: Enter, then C joins` [`refusal.rs:23`](../../../userland/capsule_settings/src/settings/state/wifi/refusal.rs#L23 "NOT_SCANNED")
- `Radio switch off: slide or press it`: the computer's own radio switch, or the key that works it, has the Wi-Fi card off. Only the Intel driver can tell. Until it is on, no scan or join is sent and the list is emptied. The link row says the same [`refusal.rs:26`](../../../userland/capsule_settings/src/settings/state/wifi/refusal.rs#L26 "SWITCH_OFF")
- `Still waiting for the last answer of the driver; try again when it comes` [`answer.rs:29`](../../../userland/capsule_settings/src/settings/state/wifi/answer.rs#L29 "STILL_OUT")

When a network cannot be remembered, the reason is one of: `Nothing is kept past this boot`, `No TPM to seal the passphrase with`, `Sealed before a kernel, firmware or Secure Boot change`, `The TPM did not give the sealing key`, `Sealed elsewhere or altered on disk`, `Saved networks are damaged`, `This network cannot be saved` or `No NØNOS store on this boot disk` [`error.rs:42-48`](../../../userland/nonos_wifi_client/src/saved/error.rs#L42-L48 "NoStore").

If the saved list cannot be opened, for any reason but `No NØNOS store on this boot disk`, it may hold a network saved as WPA3, so it fails closed [`error.rs:36-37`](../../../userland/nonos_wifi_client/src/saved/error.rs#L36-L37 "fails_closed"). No saved network is joined automatically [`saved.rs:44-49`](../../../userland/capsule_net_core/src/autojoin/saved.rs#L44-L49 "Err(e)"), and every join, from any panel, is WPA3-only until the list is forgotten [`closed.rs:39`](../../../userland/nonos_wifi_client/src/saved/closed.rs#L39 "wpa3_only"). The saved row gives the reason, with `Joins WPA3 only; F forgets all to save again` [`saved_rows.rs:24`](../../../userland/capsule_settings/src/settings/ui/saved_rows.rs#L24 "FORGET_ALL"). `F` withdraws the whole record [`saved.rs:33-34`](../../../userland/capsule_settings/src/settings/state/wifi/saved.rs#L33-L34 "forget_all"). You then join and remember each network again.
