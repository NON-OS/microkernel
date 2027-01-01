# nonos_wifi_client fuzz

cargo-fuzz targets for the join and link messages between the client and the
Wi-Fi drivers, and for their scan results
([`Cargo.toml:17`](Cargo.toml#L17 "join and link")); the targets mount
[`src/join_wire/`](../src/join_wire/mod.rs), [`src/wire.rs`](../src/wire.rs) and
[`src/network.rs`](../src/network.rs) by path
([`join_wire.rs:26`](fuzz_targets/join_wire.rs#L26 "join_wire")), so they fuzz
the code the client runs; see [nonos_wifi_client](../README.md).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`join_wire`](fuzz_targets/join_wire.rs#L44 "assert") | Any bytes as a driver's connect and link replies and as the network and passphrase a join is sent with: nothing panics; a connect reply reads its status, counters, state, AKM and access point code each from its own offset, and as zero past a reply that stops short; a link reply's SSID is never longer than the reply or `SSID_MAX`, its AKM and history are read after a whole SSID only, a missing history reads as lost, and it pins WPA3 only while associated; a join body holds the SSID, the passphrase and the flags at their places. | nightly ([list](../../../fuzz/targets.json)) |
| [`scan_wire`](fuzz_targets/scan_wire.rs#L33 "fuzz_target!(") | Any bytes as a scan result: nothing panics; the networks read are the whole entries from the start, each field from its own place, up to the count given and no further than the first entry cut short or with an SSID too long. | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/nonos_wifi_client/fuzz
cargo +nightly-2026-01-16 fuzz run <target>
```

CI names each target in `fuzz/targets.json` as crate `userland/nonos_wifi_client` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-nonos_wifi_client-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run under cargo-fuzz for this page. On 2026-12-22 a plain build of `join_wire`, with no
  coverage instrumentation, ran 79,638,372 inputs in 121 s without a failure: a
  smoke run, not a fuzzing campaign. The same build, with the AKM read after a
  cut SSID, failed within a minute. A target checks only what its assertions
  name.
- The messages only: the saved networks, sealed on disk, are not reached here.
