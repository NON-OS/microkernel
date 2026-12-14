# anon_tls12_proofs

Host proofs for the TLS 1.2 link client of `net.anon`, compiled from the files of [`capsule_net_anon`](../capsule_net_anon) by `#[path]` ([`src/lib.rs:32`](src/lib.rs#L32 "tls12")). The handshakes it replays were recorded from a real OpenSSL server, and the PRF and SHA-384 answers come from Python `hashlib` and `hmac`, FIPS 180 and RFC 4231, so no expected value is computed by the code under test ([`Cargo.toml:5`](Cargo.toml#L5 "OpenSSL")). Two stand-ins give the files their crate paths: [`shim`](shim/README.md) as `nonos_libc` and [`tls_shim`](tls_shim/README.md) as `nonos_tls` ([`Cargo.toml:20`](Cargo.toml#L20 "nonos_libc")). 34 tests pass, 1 recording test is ignored by default.

## What it holds

| Path | Holds |
|---|---|
| [`src/lib.rs`](src/lib.rs) | `tls12` and `fallback` from the capsule; `crypto` and `trace` from `src/shim` |
| [`src/tests/`](src/tests.rs) | the tests below, with `cases.rs`, `expect.rs` and `replay.rs` helpers |
| [`vectors/`](vectors) | recorded client and server bytes and outcomes per case; `record.py`, `hash_vectors.py`, `mitm.py` |
| [`fuzz/`](fuzz/fuzz_targets/anon_tls12.rs) | a fuzz target |

## What it proves

| File | Property |
|---|---|
| [`openssl_replay.rs`](src/tests/openssl_replay.rs) | every recording replays byte for byte at any split; both suites, PSS and PKCS#1 over both hashes; a TLS 1.3 server negotiating 1.2 is refused by its mark; every single-byte change to the server handshake is refused ([`openssl_replay.rs:127`](src/tests/openssl_replay.rs#L127 "every_single_byte_change_to_the_servers_handshake_is_refused")) |
| [`hello_tests.rs`](src/tests/hello_tests.rs) | the ClientHello offers TLS 1.2, two AEAD suites, P-256 and nothing to resume ([`hello_tests.rs:24`](src/tests/hello_tests.rs#L24 "the_hello_offers_tls12_two_aead_suites_p256_and_nothing_to_resume")) |
| [`server_tests.rs`](src/tests/server_tests.rs) | what was not offered is refused; every truncation of every server message is refused without panic; the key exchange must be named, uncompressed P-256 ([`server_tests.rs:93`](src/tests/server_tests.rs#L93 "every_truncation_of_every_server_message_is_refused_without_panic")) |
| [`mitm_tests.rs`](src/tests/mitm_tests.rs) | a relayed certificate with a substituted key share is refused by its signature ([`mitm_tests.rs:29`](src/tests/mitm_tests.rs#L29 "a_substituted_key_share_is_refused_by_its_signature")) |
| [`record_tests.rs`](src/tests/record_tests.rs) | AEAD framing per RFC 7905 and RFC 5288, sequence numbers, out-of-order or altered records refused ([`record_tests.rs:55`](src/tests/record_tests.rs#L55 "a_record_opened_as_another_type_or_out_of_order_or_altered_is_refused")) |
| [`prf_tests.rs`](src/tests/prf_tests.rs), [`sha384_tests.rs`](src/tests/sha384_tests.rs) | the PRF over SHA-256 and SHA-384 at every length used; SHA-384 and HMAC-SHA384 at block and padding edges ([`prf_tests.rs:24`](src/tests/prf_tests.rs#L24 "prf_over_sha256_and_sha384_at_every_length_used")) |
| [`spki_tests.rs`](src/tests/spki_tests.rs) | the key found in a certificate is the one it holds; every truncation and flipped length is handled ([`spki_tests.rs:41`](src/tests/spki_tests.rs#L41 "every_truncation_and_every_flipped_length_is_handled")) |

[`record.rs`](src/tests/record.rs) records a new handshake from `openssl s_server` on demand only, through `NONOS_TLS12_RECORD` ([`record.rs:61`](src/tests/record.rs#L61 "NONOS_TLS12_RECORD")).

## Run it

```sh
cargo test --manifest-path userland/anon_tls12_proofs/Cargo.toml
nix build .#checks.x86_64-linux.proofs-anon_tls12_proofs -L
```

Run here on 2026-12-14 with `--offline --locked`: 34 passed, 0 failed. Every `*_proofs` directory with a lock file is a Nix lane ([`checks.nix:22`](../../tools/nix/checks.nix#L22 "proofDirs")).

## Limits

- Replays are of recorded bytes; no live network is used in `cargo test`.
- The RSA verify in the proofs is the `rsa` crate, not the crypto pool capsule ([`tls_shim/Cargo.toml:5`](tls_shim/Cargo.toml#L5 "signature")).
- TLS 1.3 is out of scope: the client offers 1.2 only.
