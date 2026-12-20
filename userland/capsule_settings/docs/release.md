# capsule_settings: operating rules and verification

The operating rules of `capsule_settings`, and how it is verified; part of [capsule_settings](../README.md).

## Operating rules

- A compile-time check fails the build if a field is listed but placed on no
  screen ([`src/settings/schema/coverage.rs`](../src/settings/schema/coverage.rs), `all_placed`).
- `Persistent` is shown and never edited ([`src/settings/schema/read_only.rs`](../src/settings/schema/read_only.rs));
  persistence is granted with consent in the setup wizard. The policy store
  itself has no read-only notion.
- Security shows no stored "keys generated" flag, which nothing set. Each
  time the page opens it asks the kernel for the TPM machine key under a
  label of its own, says what came back, and wipes the 32 bytes
  ([`src/settings/state/machine_key_probe.rs`](../src/settings/state/machine_key_probe.rs)).
- Updates reports `rustc -V` and the target of cargo as `build.rs` read them.
- Wi-Fi keys ([`src/settings/event/wifi_key.rs`](../src/settings/event/wifi_key.rs)): Enter or Space scans, C
  joins, D leaves, R remembers joins, F forgets, W turns the switch on or
  off. Off also leaves the joined network.
- Bluetooth keys ([`src/bluetooth/panel/key.rs`](../src/bluetooth/panel/key.rs)): S scans or stops, P lets
  one new device pair, Up and Down choose a device, F forgets it. Digits
  and Enter answer a passkey the device shows; all six must be typed,
  leading zeros too. Y and N answer a number both sides show; N also
  declines. Typed digits are wiped when they are sent, refused, or the
  question changes. The page never sees a key: NBTC carries none.

## Verification

- Build: `make nonos-mk-settings`; sign: `make nonos-mk-settings-sign`.
- Kernel mirror: `src/userspace/capsule_settings`, under the feature
  `nonos-capsule-settings`.
- `userland/wifi_panel_proofs` runs the Wi-Fi panel and the saved-network
  list on the host.
- `userland/capsule_settings_proofs` runs the section tables, the machine
  key row (`security_tests`), the Qwen tier choice (`qwen_tier_tests`),
  the Wi-Fi keys and refusals (`wifi_key_tests`), and the Bluetooth page
  (`bt_tests`): The client half of NBTC, each reply taken, the request of each key,
  and the rows' words.
- `userland/bt_usb_proofs` reads what the capsule answers with the same
  client half (`nbtc_proofs/client_*`).
