# nonos_wifi_core fuzz

A cargo-fuzz target for the readers in [nonos_wifi_core](../README.md) of frames that any radio in
range can send before a station has joined
([`Cargo.toml:31`](Cargo.toml#L31 "nonos_wifi_core"), [`Cargo.toml:40`](Cargo.toml#L40 "dot11_mgmt")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`dot11_mgmt`](fuzz_targets/dot11_mgmt.rs#L114 "fuzz_target!(") | No reader panics, and every slice handed out lies inside its input. | nightly ([list](../../../fuzz/targets.json)) |

## How it works

One input runs through every reader below. The first byte is not frame data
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

## Limits

- The key data is fuzzed as plaintext. The key unwrap and the MIC check in front of it are not
  fuzzed here.
- No seed script and no committed corpus. libFuzzer starts empty, and `.gitignore` keeps
  `corpus/` out of the tree.
- SAE commit and confirm, the data and PMF frames, and the country element have no target yet.

## Check it yourself

Needs cargo-fuzz and the nightly that [`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel")
pins:

```
cd userland/nonos_wifi_core/fuzz
cargo +nightly-2026-01-16 fuzz run dot11_mgmt -- -max_total_time=1800
```
