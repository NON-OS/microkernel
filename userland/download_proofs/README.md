# download_proofs

Host proofs for [`nonos_download`](../nonos_download/README.md), the file downloader `capsule_audio_player` uses ([`Cargo.toml`](../capsule_audio_player/Cargo.toml)). They show what the first bytes of a file must be to count as audio, which redirects, resumes and refusals a response head leads to, that chunked bodies decode in any split, and which addresses are refused ([`Cargo.toml:4`](Cargo.toml#L4 "nonos_download")). 24 tests pass.

## What it holds

| File | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | the test modules; `nonos_download` is a path dependency ([`Cargo.toml:18`](Cargo.toml#L18 "nonos_download")) |

## What it proves

| File | Property |
|---|---|
| [`audio_tests.rs`](src/audio_tests.rs) | two MPEG frames back to back are an MP3; sync bits with impossible fields are not a frame; an ID3 tag is skipped to the first frame; a broken tag header is not believed; WAV plays too ([`audio_tests.rs:58`](src/audio_tests.rs#L58 "sync_bits_with_impossible_fields_are_not_a_frame")) |
| [`plan_tests.rs`](src/plan_tests.rs) | redirects are followed, stop at the limit and never go to plain HTTP; a file over 200 MB is refused before any byte is written; a resume takes only the rest ([`plan_tests.rs:50`](src/plan_tests.rs#L50 "a_file_over_200_mb_is_refused_before_any_byte_is_written")) |
| [`chunked_tests.rs`](src/chunked_tests.rs) | a chunked body comes out whole however it is split; a bad size or missing CRLF is an error, not a guess ([`chunked_tests.rs:38`](src/chunked_tests.rs#L38 "a_bad_size_or_a_missing_crlf_is_an_error_not_a_guess")) |
| [`url_tests.rs`](src/url_tests.rs) | HTTPS addresses with ports and queries are taken; plain HTTP and anything odd is refused with a reason ([`url_tests.rs:33`](src/url_tests.rs#L33 "plain_http_and_anything_odd_is_refused_with_a_reason")) |

## Run it

```sh
cargo test --manifest-path userland/download_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-download_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 24 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- No connection is made; response heads and bodies are written in the tests.
- The audio check reads headers only; it does not decode audio.
