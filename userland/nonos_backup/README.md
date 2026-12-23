# nonos_backup

The wallet's encrypted backup file: the recovery words under a password the person chooses, which opens on any machine. `no_std`; the keyring makes and opens the file.

## The file

`NBAK`, version 1, the Argon2 memory, passes and lanes, a 32-byte salt, a four-byte account fingerprint and the length of the words, then the words under ChaCha20-Poly1305 and its tag ([`format.rs:19`](src/format.rs#L19 "magic")). The 49 bytes before the words are the associated data of the AEAD, so none of them changes without the file failing to open.

- Each save draws a fresh salt. Argon2id of the password under it, with this use named as the Argon2 associated data ([`seal.rs:31`](src/seal.rs#L31 "DOMAIN")), gives a key for that file alone, so its one nonce is used once with it.
- A save costs 64 MiB in one lane with 16 passes ([`seal.rs:28`](src/seal.rs#L28 "PARAMS")): RFC 9106's second recommended memory, and the most passes the kernel's Argon2 takes.
- On opening, a cost outside fixed bounds is refused before any work ([`format.rs:41`](src/format.rs#L41 "M_KIB")), and so is a file that is not exactly one header, its words and a tag ([`format.rs:96`](src/format.rs#L96 "parse")). A later version can raise the bounds without a new format.
- A wrong password and a file changed after it was saved are one refusal: nothing can tell them apart. A file that is cut, padded, of another version or not a backup at all is told as such.
- A password has at least 12 characters, typed twice alike ([`password.rs:20`](src/password.rs#L20 "MIN_CHARS")).

## Saving it

The keyring makes a file, or opens one and compares what it holds with the words it keeps, off its serving thread ([`job.rs:89`](src/job.rs#L89 "run")); the words and the password are wiped when the job goes. The wallet writes the file beside the old backup, keeps it and reads it back ([`disk.rs:64`](src/disk.rs#L64 "stage")), has the keyring open what it read, and only then names it over the old backup and keeps it again ([`disk.rs:79`](src/disk.rs#L79 "finish")). The power going off at any step leaves the old backup or the new one, whole.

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
| A file the keyring makes opens to its words; a check tells the wallet's own words from other words and from a refusal | [`jobs.rs:32`](src/tests/jobs.rs#L32 "a_made_file_opens_to_the_words_and_a_check_tells_what_it_holds") |
| The words are kept as the phrase every wallet types, lower case with one space between | [`jobs.rs:73`](src/tests/jobs.rs#L73 "the_words_as_text_are_the_phrase_lower_case_one_space_between") |
| The power going off after any step of a save keeps the old backup or the new one, and a save is said done only when it is | [`power.rs:96`](src/tests/power.rs#L96 "a_save_cut_at_any_step_keeps_the_old_backup_or_the_new_one") |
| A step refused, or a file read back changed, stops the save with nothing named the backup | [`power.rs:122`](src/tests/power.rs#L122 "each_refused_step_stops_the_save_and_says_where") |
| The keyring requests read back as written, and are refused cut, empty or too long | [`wires.rs:26`](src/tests/wires.rs#L26 "requests_read_back_as_written_and_are_refused_out_of_bounds") |
| Every answer of a job reads back, and a malformed one does not | [`wires.rs:49`](src/tests/wires.rs#L49 "every_answer_reads_back_and_a_wrong_one_does_not") |
| Any bytes read as a header without a panic, and a header read writes back the same | [`rules.rs:42`](src/tests/rules.rs#L42 "any_bytes_parse_without_a_panic_and_round_trip"), and the [`header`](fuzz/fuzz_targets/header.rs#L26 "fuzz_target!") fuzz target |

## Run it

```sh
cargo test --manifest-path userland/nonos_backup/Cargo.toml
```

Run on 2026-12-23 on x86_64 Linux: 17 passed, 0 failed, in 13 s. The `header` fuzz target ran 18,456,950 inputs in 61 s with no failure.
