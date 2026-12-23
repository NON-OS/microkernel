# Security a join accepts

The choice is made by `select` from the RSN element of the access point and the flags ([`userland/nonos_wifi_core/src/rsn/select/choose.rs:23-70`](../../../../userland/nonos_wifi_core/src/rsn/select/choose.rs#L23-L70 "select")).

- WPA3-Personal (SAE) whenever the access point offers it and can protect management frames ([`userland/nonos_wifi_core/src/rsn/select/choose.rs:39-44`](../../../../userland/nonos_wifi_core/src/rsn/select/choose.rs#L39-L44 "akm_sae"), `Akm::Sae`).
- SAE runs over group 19 only, NIST P-256 ([`userland/nonos_wifi_core/src/sae/group/number.rs:20`](../../../../userland/nonos_wifi_core/src/sae/group/number.rs#L20 "GROUP_19"), `GROUP_19`), with the password element from hash-to-element or from hunting and pecking ([`userland/nonos_wifi_core/src/sae/group/number.rs:20`](../../../../userland/nonos_wifi_core/src/sae/group/number.rs#L20 "GROUP_19"), `h2e`, `hnp`).
- WPA2-Personal otherwise: PSK-SHA256 when the access point offers it and can protect management frames, plain PSK if not ([`userland/nonos_wifi_core/src/sae/group/number.rs:20`](../../../../userland/nonos_wifi_core/src/sae/group/number.rs#L20 "GROUP_19"), `PskSha256`).
- A network saved as WPA3 that now offers only WPA2 is refused as a downgrade ([`userland/nonos_wifi_core/src/rsn/select/choose.rs:45-55`](../../../../userland/nonos_wifi_core/src/rsn/select/choose.rs#L45-L55 "allow_psk"), `Downgrade`).
- The pairwise cipher is GCMP-256 where both the access point and the radio offer it and CCMP-128 otherwise; a group cipher the radio does not run, TKIP among them, is refused ([`userland/nonos_wifi_core/src/rsn/select/ciphers.rs:24-36`](../../../../userland/nonos_wifi_core/src/rsn/select/ciphers.rs#L24-L36 "ciphers"), `UnsupportedCipher`).
- Enterprise (802.1X), fast transition and OWE have no AKM here ([`userland/nonos_wifi_core/src/rsn/select/choose.rs:72`](../../../../userland/nonos_wifi_core/src/rsn/select/choose.rs#L72 "UnsupportedAkm"), `UnsupportedAkm`).
- Open networks and access points that admit only 802.11n stations are refused ([`userland/nonos_wifi_core/src/mlme/failure.rs:30-41`](../../../../userland/nonos_wifi_core/src/mlme/failure.rs#L30-L41 "OpenNetwork"), `OpenNetwork`, `NeedsHt`).

## Which access point a join takes

The hunt hears every beacon and probe response for the network before a join starts, and each becomes a candidate if this station could join it as it claims to be; the rule is the one the join itself runs ([`userland/nonos_wifi_core/src/mlme/judge.rs:39-43`](../../../../userland/nonos_wifi_core/src/mlme/judge.rs#L39-L43 "judge"), `judge`). Candidates rank by security (SAE, then PSK-SHA256, then PSK), then signal, then how often each was heard (`userland/nonos_wifi_core/src/bss/candidate.rs`, `Candidate::key`). A frame naming a known BSSID with other RSN elements is a candidate of its own, so a forged beacon never replaces the candidate of the access point (`userland/nonos_wifi_core/src/bss/list.rs`, `Candidates::hear`). At most eight are kept and a better one replaces the worst (`MAX_CANDIDATES`). A join the access point ended (a refusal, silence, a password it could not prove, message 3 elements unlike its beacon) goes on to the next, at most three joins in all, each under fresh randomness (`userland/nonos_wifi_core/src/bss/next.rs`, `moves_on`; `userland/nonos_wifi_core/src/bss/list.rs`, `MAX_TRIES`). A failure on this side ends the request. A network heard only as one that cannot be joined answers with the reason the last such frame gave (`userland/nonos_wifi_core/src/bss/take.rs`, `Candidates::refusal`).

On a joined link the access point may run the four-way handshake again for a new pairwise key. A message 1 is answered while the keys in use carry on; a message 3 naming a new ANonce is checked under the PTK of that ANonce, and only if it verifies does that key take over, after message 4 has gone out under the old one, with packet numbers and replay counters started afresh (`userland/nonos_wifi_core/src/wpa/supplicant/rekey.rs`, `on_rekey_message3`; `userland/nonos_wifi_core/src/station/rekey.rs`, `LinkStation::set_pairwise_key`). Nothing waits between message 1 and message 3, so a forged message 1 costs one message 2 and can neither change a key nor stop the rekey of the access point. The SNonce of the rekey is derived under the current KCK and KEK from the ANonce, a seed of fresh randomness and the count of rekeys finished; the randomness of the join gives the first seed and the driver draws a new one after each rekey that finishes (`userland/nonos_wifi_core/src/wpa/supplicant/seed.rs`, `Supplicant::reseed_rekey`).

The frame parsers of the core, the judge and candidate list of the join, the supplicant, SAE and a joined link are fed noise and mutated well-formed frames from a seeded generator ([`userland/nonos_wifi_core_proofs/src/sweep/fuzz.rs:35`](../../../../userland/nonos_wifi_core_proofs/src/sweep/fuzz.rs#L35 "mutate"), `Rng::mutate`; `sweep/parse_beacon_fuzz.rs`, `sweep/parse_eapol_fuzz.rs`, `handshake/fuzz_tests.rs`, `mlme/fuzz_judge.rs`, `mlme/fuzz_sae.rs`, `receive/fuzz.rs`). Nothing may panic, the answer of a parser must lie inside its frame, and no frame altered where a MIC or confirm covers it may be answered, change a key or carry a join forward. A beacon whose SSID element is longer than 32 octets is not a beacon ([`userland/nonos_wifi_core/src/dot11/parse/parse_beacon.rs:25`](../../../../userland/nonos_wifi_core/src/dot11/parse/parse_beacon.rs#L25 "parse_beacon"), `parse_beacon`).

On a joined link a received frame reaches the stack only from the access point, protected and above the replay counter; fragments and A-MSDUs are dropped ([`userland/nonos_wifi_core/src/station/receive/ethertype_eapol.rs:43-57`](../../../../userland/nonos_wifi_core/src/station/receive/ethertype_eapol.rs#L43-L57 "RxDrop"), `RxDrop`).

## What a join answers

The panel turns the code from the driver into one line with `join_text` ([`userland/nonos_wifi_client/src/driver/join_text.rs:18-39`](../../../../userland/nonos_wifi_client/src/driver/join_text.rs#L18-L39 "join_text")).

| Code | Panel text |
|---|---|
| 0 | `Joined` |
| -1 | `The Wi-Fi card is not ready to join; turn Wi-Fi off and on` |
| -2 | `The network was not heard on any channel` |
| -3, -4 | `The Wi-Fi card did not take the network's keys; join again` |
| -5 | `The access point refused to let this computer join` |
| -6 | `The handshake did not finish; check the passphrase` |
| -7 | `Saved as WPA3, but the network now offers only WPA2; not joined` |
| -8 | `The network security is not supported (open, TKIP or Enterprise)` |
| -9 | `A passphrase is 8 to 63 characters, or 64 hex digits` |
| -10 | `WPA3: the access point did not accept the password` |
| -11 | `The network did not match what it announced; not joined, to be safe` |
| -12 | `No secure random numbers were ready; wait a moment, then join again` |
| -38 | `This driver cannot join networks yet`, the code `CANNOT_JOIN` |
| -101 | `The driver did not answer`, the code `NO_REPLY` |
| any other | `The join failed` |

The client answers -38 itself, and sends no passphrase, for a driver its table marks as unable to join ([`userland/nonos_wifi_client/src/driver/find.rs:58-62`](../../../../userland/nonos_wifi_client/src/driver/find.rs#L58-L62 "joins"), `joins`). All five drivers in the table are marked as able to join ([`userland/nonos_wifi_client/src/driver/services.rs:34-40`](../../../../userland/nonos_wifi_client/src/driver/services.rs#L34-L40 "SERVICES"), `SERVICES`), so every join reaches the driver, and the iwlwifi driver answers -38 itself when its radio cannot join.
