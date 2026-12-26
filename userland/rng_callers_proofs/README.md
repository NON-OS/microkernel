# rng_callers_proofs

Host proofs that the kernel callers which make secrets draw only from the seeded RNG and refuse when it cannot answer: the nonce of a sealed sector, the keys of the data volume, the key store and the wipe of a disk ([`Cargo.toml:18`](Cargo.toml#L18 "seeded")). The kernel files are mounted where the kernel has them, with their real crypto (ChaCha20-Poly1305, SHA-256, HMAC, PBKDF2, BLAKE3, Argon2id); only the RNG, the clock, the log, the devices and the keyring stand in ([`lib.rs:17`](src/lib.rs#L17 "mounted")). No other crate depends on it; the flake runs it as `proofs-rng_callers_proofs` ([`checks.nix:23`](../../tools/nix/checks.nix#L23 "_proofs")).

## What it holds

| File | Role |
|---|---|
| [`mount_crypto.rs`](src/mount_crypto.rs#L21 "crypto"), [`mount_fs.rs`](src/mount_fs.rs#L22 "fs"), [`mount_volume.rs`](src/mount_volume.rs#L22 "blockfs_volume"), [`userland/rng_callers_proofs/src/mount_security.rs:21`](src/mount_security.rs#L21 "security"), [`mount_security_more.rs`](src/mount_security_more.rs#L25 "hardening") | the kernel trees, included into [`lib.rs`](src/lib.rs#L31 "mount_crypto") |
| [`stand_in/rng.rs`](src/stand_in/rng.rs#L41 "refuse") | the seeded RNG per thread: which draws refuse, a draw count, each answer kept |
| [`stand_in/rng_weak.rs`](src/stand_in/rng_weak.rs#L38 "note_weak") | the weak paths a caller must not use, each counting its calls |
| [`stand_in/`](src/stand_in/mod.rs#L17 "stands") | devices, RAM disk, keyring, log and CPU |

## What it proves

| Caller | Property | Test |
|---|---|---|
| Sealed sector | refuses with no randomness, and two seals of one block draw two nonces | [`seal.rs:30`](src/tests/seal.rs#L30 "seal_refuses_with_no_randomness_and_gives_no_sector"), [`:55`](src/tests/seal.rs#L55 "two_seals_of_one_block_draw_two_nonces") |
| Data volume | no keyed, formatted or session volume is made when any draw refuses | [`create.rs:36`](src/volume_tests/create.rs#L36 "no_keyed_volume_is_made_when_any_draw_refuses"), [`format.rs:25`](src/volume_tests/format.rs#L25 "no_volume_is_formatted_with_no_randomness"), [`session.rs:28`](src/volume_tests/session.rs#L28 "no_session_volume_is_started_when_either_draw_refuses") |
| Data volume | the key is sealed under the drawn salt and nonce | [`create.rs:59`](src/volume_tests/create.rs#L59 "the_keyed_volume_seals_its_drawn_key_under_the_drawn_salt_and_nonce") |
| Data volume | a refused stretch leaves its output as it was, and the stretch answers the refusal | [`stretch_refusal.rs:49`](src/volume_tests/stretch_refusal.rs#L49 "argon2id_writes_no_output_it_refuses"), [`:73`](src/volume_tests/stretch_refusal.rs#L73 "a_stretch_under_refused_parameters_answers_the_refusal") |
| Keys | a key is not made with no randomness; a refused rotation keeps the old key | [`keys.rs:50`](src/tests/keys.rs#L50 "a_key_is_not_made_with_no_randomness"), [`keys_rotate.rs:26`](src/tests/keys_rotate.rs#L26 "a_rotation_refused_keeps_the_old_key_in_use") |
| Self-test | the RNG check fails unseeded and passes seeded | [`kat.rs:27`](src/tests/kat.rs#L27 "the_rng_check_fails_unseeded_and_passes_seeded") |
| Erase | wipe passes take the weak word on purpose, so a wipe never waits on the seeded RNG | [`userland/rng_callers_proofs/src/tests/sanitize.rs:44`](src/tests/sanitize.rs#L44 "the_erase_passes_wipe_with_no_seeded_draw") |

## Run it

```sh
cargo test --manifest-path userland/rng_callers_proofs/Cargo.toml
```

Run on 2026-12-26: 27 passed, 0 failed. The test profile is optimised because PBKDF2 and Argon2id do real work.

## Limits

- It proves which source each caller draws from, not the quality of the seeded RNG; see [randomness](../../docs/security/randomness-generators.md) and [pqc_rng_proofs](../pqc_rng_proofs/README.md).
