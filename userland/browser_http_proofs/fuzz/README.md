# browser_http_proofs fuzz

cargo-fuzz target for the HTTP response path of the browser, mounted by
[browser_http_proofs](../README.md) from capsule_browser
([`Cargo.toml:17`](Cargo.toml#L17 "browser"),
[`Cargo.toml:31`](Cargo.toml#L31 "browser_http_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`http_response`](fuzz_targets/http_response.rs#L36 "assert") | Any bytes as a server response through the head scan, keep-alive framing, chunked bodies, inflate and Brotli codings and text transcoding: nothing panics or runs on, framing never claims more bytes than arrived, and a response called complete frames where it says. | nightly ([list](../../../fuzz/targets.json#L257 "http_response")) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/browser_http_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run http_response
```

CI names each target in `fuzz/targets.json` as crate `userland/browser_http_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L71 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L82 "minutes"), under the slug
`userland-browser_http_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

No seed script and no committed corpus: libFuzzer starts empty and grows `corpus/<target>/`, which
`.gitignore` keeps out of the tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
