# nonos_wifi_core fuzz

cargo-fuzz targets for the readers in [nonos_wifi_core](../README.md) of frames that any radio in
range can send, before a station has joined and after, and of the requests other programs send a
Wi-Fi driver ([`Cargo.toml:32`](Cargo.toml#L32 "nonos_wifi_core")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`dot11_mgmt`](fuzz_targets/dot11_mgmt.rs#L114 "fuzz_target!(") | No reader panics, and every slice handed out lies inside its input. | nightly ([list](../../../fuzz/targets.json)) |
| [`sae_rx`](fuzz_targets/sae_rx.rs#L74 "fuzz_target!(") | A WPA3 exchange is accepted on the confirm of the access point only, with the key it holds, and its answers are bounded. | nightly ([list](../../../fuzz/targets.json)) |
| [`link_rx`](fuzz_targets/link_rx.rs#L73 "fuzz_target!(") | On a joined link only a frame sealed by the access point reaches the stack, whole and once. | nightly ([list](../../../fuzz/targets.json)) |
| [`mgmt_mic`](fuzz_targets/mgmt_mic.rs#L74 "fuzz_target!(") | A signed management frame verifies, a changed or unsigned one does not. | nightly ([list](../../../fuzz/targets.json)) |
| [`driver_wire`](fuzz_targets/driver_wire.rs#L65 "fuzz_target!(") | A reply answers its request at the length it says, in a buffer of any size. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

In `dot11_mgmt` one input runs through every reader below. The first byte is not frame data
([`dot11_mgmt.rs:47`](fuzz_targets/dot11_mgmt.rs#L47 "fn shape")):

- Its low three bits pick a management subtype to write over the frame control: beacon, probe
  response, association response, reassociation response, authentication, or none. That way
  mutations reach the readers behind that gate.
- Bit 3 sets the EAPOL key data length to the rest of the input
  ([`dot11_mgmt.rs:54`](fuzz_targets/dot11_mgmt.rs#L54 "mode & 8")).

The readers and what is checked of each:

- **Beacon and probe response:** [`parse_beacon`](../src/dot11/parse/parse_beacon.rs#L25 "pub fn parse_beacon").
  The SSID is at most 32 bytes, and the BSSID is bytes 16 to 21 of the frame
  ([`dot11_mgmt.rs:85`](fuzz_targets/dot11_mgmt.rs#L85 "SSID_LEN_MAX")).
- **RSN element:** [`parse_rsne`](../src/rsn/parse.rs#L32 "pub fn parse_rsne"), given what follows
  the element id and length, as [`mlme/judge.rs:52`](../src/mlme/judge.rs#L52 "parse_rsne") gives it.
- **Join choice:** `select`, under every join policy. A network saved as WPA3 is never joined
  without SAE on offer ([`dot11_mgmt.rs:79`](fuzz_targets/dot11_mgmt.rs#L79 "WPA3_ONLY")).
- **Rates:** `ap_rates`. A list with no rates in it falls back to the 802.11b/g set
  ([`dot11_mgmt.rs:64`](fuzz_targets/dot11_mgmt.rs#L64 "SUPPORTED_RATES_MAX")).
- **EAPOL-Key frame:** [`parse`](../src/eapol/parse/frame.rs#L15 "pub fn parse"). The key data is
  exactly the length the header names
  ([`dot11_mgmt.rs:119`](fuzz_targets/dot11_mgmt.rs#L119 "key_data.len() == n")).
- **Key data:** [`parse_key_data`](../src/eapol/kde/parse_key_data.rs#L25 "pub fn parse_key_data").
  It is read both from inside an EAPOL-Key frame and on its own. A GTK key id is at most 3
  ([`dot11_mgmt.rs:107`](fuzz_targets/dot11_mgmt.rs#L107 "key_id <= 3")).

The other targets sign and seal with keys of their own, since random bytes never pass a cipher:

- **`sae_rx`** runs a genuine exchange once, then mixes its commit and confirm, forged confirms and
  token requests into the frames of the input ([`sae_rx.rs:86`](fuzz_targets/sae_rx.rs#L86 "match what % 6")).
- **`link_rx`** seals the frames the input picks under the pairwise or the group key, in CCMP-128 or
  GCMP-256 ([`link_rx.rs:39`](fuzz_targets/link_rx.rs#L39 "fn seal")).
- **`mgmt_mic`** signs the input, then changes one covered byte of it
  ([`mgmt_mic.rs:39`](fuzz_targets/mgmt_mic.rs#L39 "fn spoil")).
- **`driver_wire`** gives the link protocol and the join request any bytes, and a reply buffer of any
  length ([`driver_wire.rs:89`](fuzz_targets/driver_wire.rs#L89 "let mut out")).

## Limits

- The key data is fuzzed as plaintext. The key unwrap and the MIC check in front of it are not
  fuzzed here.
- No seed script and no committed corpus. libFuzzer starts empty, and `.gitignore` keeps
  `corpus/` out of the tree.
- The SAE target derives its password element by hunting and pecking in both modes.
- The joined link of `link_rx` has no supplicant, so the key handshakes after a join and management
  frame protection inside the station are not reached there.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_wifi_core/fuzz
cargo +nightly-2026-01-16 fuzz run dot11_mgmt -- -max_total_time=1800
```
