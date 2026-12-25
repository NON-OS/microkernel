# wifi_panel_proofs

Host-runnable proofs for the Wi-Fi client that Settings uses: the scan and
connect wire format, driven against crafted scan buffers with no device and
no renderer. The wire source, the client join and link messages and its
saved-network list are included through `#[path]`, and
`../nonos_wifi_client/src/wipe.rs` with them.

| Tests | What they hold |
|---|---|
| `join_tests` | the join and link messages |
| `scan_fuzz_tests.rs` | the scan reply from `corpus/scan_reply`, cut short, grown past its end, with counts and lengths at their extremes and entries repeated: read to the first entry that is not whole, never more networks than the count or the octets hold, no SSID over 32, no panic |
| `saved/saved_tests.rs` | the saved-network list, including the flags that keep a WPA3 network off WPA2 |

Run: `cargo test` in this directory. Settings is described in
[System apps and services](../../docs/using/apps.md).
