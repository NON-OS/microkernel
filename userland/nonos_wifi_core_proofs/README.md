# nonos_wifi_core_proofs

Host tests for `nonos_wifi_core`, the chip-independent half of the Intel and
Realtek Wi-Fi drivers. It depends on `nonos_wifi_core` by path and calls its
public API. No hardware and no chip driver are involved. Everything in `src/`
is `#[cfg(test)]`, so the library is empty outside a test build.

## What is tested

475 tests, among them:

| File | Tests | What it checks |
|---|---|---|
| `crypto_tests.rs`, `crypto_kdf_tests.rs` | 3 | AES-128-CMAC against RFC 4493, HMAC-SHA256 and HKDF against RFC 5869 A.1, and the PSK from 64 hex digits or a passphrase through PBKDF2 (IEEE 802.11-2020 J.4.2) |
| `bip_gmac_tests.rs` | 3 | BIP-GMAC-256 (IEEE 802.11-2020 12.5.4): the MMIE laid out as 9.4.2.54, the MIC exactly the GCM tag over no plaintext, verification returning the IPN, Retry, Power Management, More Data and the sequence number left unbound |
| `bip_gmac_reading_tests.rs` | 2 | the two BIP-GMAC-256 readings no printed vector here confirms, each pinned: the frame control bits masked in the AAD, and the IPN most significant octet first in the nonce |
| `bip_gmac_refusal_tests.rs` | 3 | BIP-GMAC-256 refusals: a changed body, address or IPN, a replay, another key id or key, a frame without an MMIE, unicast, non-management, out-of-range IPN and key id |
| `bip_frame_tests.rs` | 3 | the frames BIP takes before any MIC: BIP-CMAC refuses one marked Protected or Ordered though signed so; BIP-GMAC takes management frames only, refuses one shorter than its header, and leaves an HT Control field out of the MIC |
| `sae/` | 9 | WPA3-SAE against IEEE 802.11-2020 Annex J.10 (bytes copied from the transcription of hostapd in `common_module_tests.c`), for hunting and pecking and for hash-to-element, then the exchange end to end |
| `handshake/` | 9 | the supplicant against IEEE 802.11-2020 12.7.6 and 12.7.7: repeated message 1, RSNE downgrade in message 3, forged and replayed frames, repeated message 3 without a key reinstall, group key handshake, SAE AKM, larger key data |
| `supplicant_tests.rs`, `supplicant_sim.rs` | 2 | the GTK keeps the key index the access point sent |
| `mlme/` | 7 | WPA2 and WPA3-SAE joins against a simulated access point, a WPA3 network shown as PSK-only refused, foreign frames ignored, the reasons a join ends, and the rates offered in the association request |
| `eapol_bounds_tests.rs` | 4 | the EAPOL-Key MIC over the key data the frame announces only, an announcement past the frame refused; no MIC under a CMAC key that is not 16 octets; key data unwrap refused past 64 blocks or in part blocks |
| `rsn_tests.rs`, `rsn_select_tests.rs`, `rsn_select_protect_tests.rs`, `rsn_key_data_tests.rs` | 10 | RSNE parsing and defaults, AKM choice, TKIP group cipher refused, a protected join refused unless BIP-CMAC-128, PSK-SHA256 taken only with protection and at its level, the RSNE of the station, and the key data walk |
| `receive/` | 8 | CCMP receive against IEEE 802.11-2012 M.6.4 and a QoS vector, then which frames `LinkStation::receive` delivers or drops |
| `data_parse_tests.rs` | 5 | a received data MPDU to its Ethernet frame: FromDS and ToDS ends, the QoS header and a hardware-decrypted frame's CCMP header passed over, no LLC/SNAP or a cut shim refused; software CCMP at a 48-bit PN; an element past 255 octets or the buffer refused |
| `protect_tests.rs`, `protect_mgmt_tests.rs`, `ccmp_malformed_tests.rs`, `ccmp_view_tests.rs` | 9 | transmit-side CCMP and protected deauthentication, against IEEE 802.11-2012 M.9.2; a CCMP header without ExtIV or without room for its MIC refused; and the MAC header length with Address 4, QoS Control and HT Control |
| `station_tests.rs`, `station_counter_tests.rs` | 5 | the station data path with hardware and software CCMP, counters, and no transmit while unassociated |
| `netif/` | 7 | the `net.core` link protocol: MAC address, link status, transmit, receive and malformed requests, over a mock link |
| `scan_list_tests.rs`, `scan_list_bounds_tests.rs` | 7 | the shared scan list: signal encoding, refresh, dBm to percent clamping, and malformed input dropped |
| `scan_list_full_tests.rs` | 3 | with more networks in range than the list holds, the strongest listed; a weaker newcomer pushes none out; networks with no signal measured take turns |
| `fuzz_parse_tests.rs` | 4 | beacons and RSN elements from `corpus/`, cut short, grown past their end, with lengths at their extremes and fields repeated (`fuzz_mut.rs`), read or refused with no panic, nothing from past the frame and no SSID over 32; a list fed every variant keeps its reply whole; an element repeated to the end read once |
| `privacy/hold_tests.rs` | 1 | how long one step of the background scan holds the core on a busy air of many networks, printed as a `[HOLD]` line for `tools/radio-hold.sh` |
| `privacy/listen_tests.rs` | 1 | the background scan, swept over the world domain thousands of times with a hidden network on the air, hands the radio no frame to send: no probe, so nothing leaves the machine while nothing is joined |
| `privacy/rest_tests.rs` | 3 | on a low battery the background scan rests five minutes between sweeps, at most a sweep's tuning in each, and sends nothing; the rest runs out once the battery is not low; the five minutes and the 20% are libc's own rule |

`tests/capped_heap.rs` runs in a binary of its own, under an allocator that
refuses any block taking the live heap past 64 KiB, a 256th of the 16 MiB
the driver's heap may grow to. A scan flooded with 512 of the longest
beacons, each one a network the join could take, then a WPA3 join to its
SAE commit, stay under it; the most live was about 21 KiB.

`ap_sim.rs`, with its parts in `ap_sim/`, is the authenticator side of the
four-way and group key handshakes that the MLME and handshake tests drive the
station against. `iwlwifi_proofs` and `rtl8821ce_proofs` include it by
`#[path]`, so it stays at that path. `hex.rs` turns the hex test vectors into
bytes.

Two expected outputs have no published answer to check against: the protected
deauthentication MPDU in `protect_tests.rs` and the QoS CCMP frame in
`receive/ccmp_tests.rs`. Both were computed with the Python `cryptography` AES-CCM,
as the file headers say.

## What it does not cover

It does not run either driver, touch hardware or test the CCMP of a chip
offload. AES-CCM itself against RFC 3610 is in `iwlwifi_proofs`. The
`cfg(kani)` lint is declared in `Cargo.toml`, but the crate has no Kani proofs.

## Running

`cargo test --release` from this directory. The crate ends in `_proofs` and
has a `Cargo.lock`, so `nix flake check` runs it as
`proofs-nonos_wifi_core_proofs`. Nothing depends on it. See
[Drivers](../../docs/drivers/README.md) and
[the proofs page](../../docs/overview/proving-the-kernel.md).

## The scan's cost

[`examples/scan_cost.rs`](examples/scan_cost.rs) times the background scan's
own work on the host: 48 beacons read for their name and security, one whole
sweep of the world domain's 38 channels with a radio that hands the scanner
the same beacons on each, and the list encoded for the Settings panel.
[`scan_cost.py`](scan_cost.py) builds it at two commits from one copy and runs
the two in turn; [`test_scan_cost.py`](test_scan_cost.py) holds its reading
and its choice of commit.

```sh
python3 userland/nonos_wifi_core_proofs/scan_cost.py                 # the start of today against HEAD
python3 userland/nonos_wifi_core_proofs/scan_cost.py --before HEAD   # one commit against itself: the noise
```

Run here on 2026-12-24, the start of the day (`df6818a6d`) against this
change, fastest of 9 rounds of 21 runs on 4 host CPUs: 14585 ns before and
14316 ns after, then 14804 and 14607, the same within the noise; one commit
against itself gave -2.8%. Each step found the same count at both. The only
change to the scan that day forgets the list as the radio goes off; the
sweep, the beacon reading and the encoding are as they were. A sweep's work
is near 13 µs on the host, while it listens 120 ms on each channel
([`scan_step.rs:24`](../nonos_wifi_core/src/regdom/scan_step.rs#L24 "PASSIVE_DWELL_MS")),
4.56 s in all: the air, not the code, is what a scan waits on. These are a
host's figures with no radio answering, not a boot's.
