# browser_http_proofs fuzz

cargo-fuzz targets for the HTTP response path of the browser and its charset decoders, mounted by
[browser_http_proofs](../README.md) from capsule_browser
([`Cargo.toml:17`](Cargo.toml#L17 "browser"),
[`Cargo.toml:31`](Cargo.toml#L31 "browser_http_proofs")).

## Targets

| Target | Property checked | CI list |
|---|---|---|
| [`http_response`](fuzz_targets/http_response.rs#L39 "assert") | Any bytes as a server response through the head scan, keep-alive framing, chunked bodies, inflate and Brotli codings and text transcoding: nothing panics or runs on, framing never claims more bytes than arrived, and a response called complete frames where it says; bytes after a frame never move it ([`http_response.rs:55`](fuzz_targets/http_response.rs#L55 "the frame moved")), each refusal agrees with the other readings of the same bytes, and no read holds more than six times the inflate cap and twice its size at once. | nightly ([list](../../../fuzz/targets.json)) |
| [`http_framing_model`](fuzz_targets/http_framing_model.rs#L69 "Some(start + declared)") | A response built from the input, so its framing is known: a `Content-Length` body frames at its length exactly when that many bytes came and is refused as short otherwise, a second length that differs is refused, a chunked body cut from the input reads back as it and is short at every earlier cut, an unreadable size line is refused, and no length reads to the close; fields that do not frame never move it. | nightly ([list](../../../fuzz/targets.json)) |
| [`http_brotli`](fuzz_targets/http_brotli.rs#L29 "assert") | Any bytes as a Brotli body, through `undo_coding` as the response path calls it: nothing panics, nothing decodes past its cap (the inflate cap, and 256 times the coded size), a body is whole or refused, and the same bytes framed as a `Content-Encoding: br` response give the same body or none. | nightly ([list](../../../fuzz/targets.json)) |
| [`charsets`](fuzz_targets/charsets.rs#L74 "fuzz_target!(") | Any bytes in every encoding the browser reads, through `http/response/charset` as it ships: ASCII reads as itself in every ASCII-compatible encoding ([`charsets.rs:60`](fuzz_targets/charsets.rs#L60 "assert_eq!(out.as_bytes(), b)")), no decoder makes more characters than it was given bytes ([`charsets.rs:58`](fuzz_targets/charsets.rs#L58 "assert!(chars <= b.len())")), a label names the same encoding however it is cased or spaced, and a response body always comes out UTF-8 ([`charsets.rs:83`](fuzz_targets/charsets.rs#L83 "assert!(core::str::from_utf8")). | nightly ([list](../../../fuzz/targets.json)) |

## Run it

Needs cargo-fuzz and the nightly that
[`rust-toolchain.toml`](../../../rust-toolchain.toml#L2 "channel") pins; libFuzzer runs with
AddressSanitizer, and a crash input lands in `artifacts/<target>/`.

```
cd userland/browser_http_proofs/fuzz
cargo +nightly-2026-01-16 fuzz run http_response
```

CI names each target in `fuzz/targets.json` as crate `userland/browser_http_proofs` plus the target
name; [`fuzz_targets.py`](../../../nonos-ci/fuzz_targets.py#L91 "does not name") fails when a
`[[bin]]` here is missing from it. The nightly
[`fuzz.yml`](../../../.github/workflows/fuzz.yml#L13 "cron") runs the `ci` entries through
[`fuzz-run.sh`](../../../nonos-ci/fuzz-run.sh#L35 "cargo fuzz run"), 30 minutes each unless an entry
sets [`minutes`](../../../nonos-ci/fuzz_targets.py#L108 "minutes"), under the slug
`userland-browser_http_proofs-<target>` ([fuzz](../../../fuzz/README.md)).

## Seeds and corpus

`http_response` starts from [`seed.py`](seed.py), which writes each response under
`../vectors/cases/` and `../vectors/hostile/` as a seed; the list asks for it (`"seed": true`). The
other targets start empty. libFuzzer grows `corpus/<target>/`, which `.gitignore` keeps out of the
tree (line 2, `corpus/`).

## Limits

- Not run for this page (2026-12-14); a target checks only what its assertions name.
