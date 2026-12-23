# nonos_backup

The wallet's encrypted backup file: the recovery words under a password the person chooses, which opens on any machine. `no_std`; the keyring makes and opens the file.

## The file

`NBAK`, version 1, the Argon2 memory, passes and lanes, a 32-byte salt, a four-byte account fingerprint and the length of the words, then the words under ChaCha20-Poly1305 and its tag ([`format.rs:19`](src/format.rs#L19 "magic")). The 49 bytes before the words are the associated data of the AEAD, so none of them changes without the file failing to open.

- Each save draws a fresh salt. Argon2id of the password under it, with this use named as the Argon2 associated data ([`seal.rs:31`](src/seal.rs#L31 "DOMAIN")), gives a key for that file alone, so its one nonce is used once with it.
- A save costs 64 MiB in one lane with 16 passes ([`seal.rs:28`](src/seal.rs#L28 "PARAMS")): RFC 9106's second recommended memory, and the most passes the kernel's Argon2 takes.
- On opening, a cost outside fixed bounds is refused before any work ([`format.rs:41`](src/format.rs#L41 "M_KIB")), and so is a file that is not exactly one header, its words and a tag ([`format.rs:96`](src/format.rs#L96 "parse")). A later version can raise the bounds without a new format.
- A wrong password and a file changed after it was saved are one refusal: nothing can tell them apart. A file that is cut, padded, of another version or not a backup at all is told as such.
- A password has at least 12 characters, typed twice alike ([`password.rs:20`](src/password.rs#L20 "MIN_CHARS")).

The Argon2 is the kernel's own, through `nonos_lock`; the AEAD is `nonos_seal`, held to the RFC 8439 vectors.

## What it proves

| Property | Test |
|---|---|
| A save matches a vector made outside this code, the key by the reference Argon2 and the rest by another ChaCha20-Poly1305, and opens again | [`kat.rs:34`](src/tests/kat.rs#L34 "a_save_matches_the_outside_vector_and_opens_again") |
| A byte flipped anywhere in the file is refused | [`changed.rs:36`](src/tests/changed.rs#L36 "a_byte_flipped_anywhere_is_refused") |
| A file cut at any length, or padded, is refused before any work | [`changed.rs:53`](src/tests/changed.rs#L53 "a_file_cut_or_padded_is_refused_before_any_work") |
| A cost outside the bounds, another magic or version, is refused before any work | [`changed.rs:65`](src/tests/changed.rs#L65 "a_cost_outside_the_bounds_is_refused_before_any_work") |
| A wrong password is refused and the output is wiped | [`changed.rs:89`](src/tests/changed.rs#L89 "a_wrong_password_is_refused_and_leaves_nothing_behind") |
| Two saves share no salt, key or ciphertext | [`changed.rs:98`](src/tests/changed.rs#L98 "two_saves_share_no_salt_key_or_ciphertext") |
| Any bytes read as a header without a panic, and a header read writes back the same | [`rules.rs:42`](src/tests/rules.rs#L42 "any_bytes_parse_without_a_panic_and_round_trip"), and the [`header`](fuzz/fuzz_targets/header.rs#L26 "fuzz_target!") fuzz target |

## Run it

```sh
cargo test --manifest-path userland/nonos_backup/Cargo.toml
```

Run on 2026-12-23 on x86_64 Linux: 10 passed, 0 failed, in 13 s. The `header` fuzz target ran 18,456,950 inputs in 61 s with no failure.
