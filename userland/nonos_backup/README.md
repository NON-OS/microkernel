# nonos_backup

The wallet's encrypted backup file: the recovery words under a password the person chooses, which opens on any machine. `no_std`; the keyring makes and opens the file.

## The file

`NBAK`, version 1, the Argon2 memory, passes and lanes, a 32-byte salt, a four-byte account fingerprint, the day of the save and the length of the words, then the words under ChaCha20-Poly1305 and its tag ([`format.rs:19`](src/format.rs#L19 "magic")). The 53 bytes before the words are the associated data of the AEAD, so none of them changes without the file failing to open.

- Each save draws a fresh salt. Argon2id of the password under it, with this use named as the Argon2 associated data ([`userland/nonos_backup/src/seal.rs:32`](src/seal.rs#L32 "DOMAIN")), gives a key for that file alone, so its one nonce is used once with it.
- A save costs 64 MiB in one lane with 16 passes ([`userland/nonos_backup/src/seal.rs:29`](src/seal.rs#L29 "PARAMS")): RFC 9106's second recommended memory, and the most passes the kernel's Argon2 takes.
- On opening, a cost outside fixed bounds is refused before any work ([`userland/nonos_backup/src/format.rs:43`](src/format.rs#L43 "M_KIB")), and so is a file that is not exactly one header, its words and a tag ([`userland/nonos_backup/src/format.rs:100`](src/format.rs#L100 "parse")). A later version can raise the bounds without a new format.
- A wrong password and a file changed after it was saved are one refusal: nothing can tell them apart. A file that is cut, padded, of another version or not a backup at all is told as such.
- A password has at least 12 characters, typed twice alike ([`userland/nonos_backup/src/password.rs:22`](src/password.rs#L22 "MIN_CHARS")).
- The password is made one form before the key: Unicode NFC, in UTF-8, so an accented letter typed as one character on one layout and as a letter and its accent on another gives the same key ([`userland/nonos_backup/src/normal.rs:61`](src/normal.rs#L61 "normal")). ASCII, Latin-1, Latin Extended-A and the euro sign are taken; a password with any other character is refused when it is chosen ([`userland/nonos_backup/src/normal.rs:33`](src/normal.rs#L33 "takes")).

| Bytes | What |
|---|---|
| 0 to 3 | `NBAK` |
| 4 | version, 1 |
| 5 to 8 | Argon2 memory in KiB, 65536 |
| 9, 10 | Argon2 passes, 3 to 16; lanes, 1 to 4 |
| 11 to 42 | salt |
| 43 to 46 | the first four bytes of the wallet's first 0x address |
| 47 to 50 | the day of the save in UTC, counted from 1 January 1970; 0 when the clock was not set |
| 51, 52 | the length of the words, at most 512 |
| 53 on | the words, encrypted, then 16 bytes of tag |

Numbers are little endian. The fingerprint and the day can be read without the password, so whoever finds the file can match it to an address they already know.

## Opening one without NONOS

Any program with Argon2id (version 0x13) that takes associated data, and with ChaCha20-Poly1305 (RFC 8439), opens the file. The key is 32 bytes of Argon2id over the password and the salt, with no secret and the associated data `NONOS wallet backup v1 key`. The nonce is twelve zero bytes: the key is this file's alone. The associated data of the cipher is bytes 0 to 52. What comes out is the recovery words, lower case with one space between, which any BIP39 wallet takes.

With Python and its `argon2-cffi` and `cryptography` packages, on a computer that is not on a network:

```python
import getpass, sys, unicodedata
from argon2.low_level import Type, ffi, lib
from cryptography.hazmat.primitives.ciphers.aead import ChaCha20Poly1305

f = open(sys.argv[1], "rb").read()
assert f[:5] == b"NBAK\x01", "not a version 1 backup"
password = unicodedata.normalize("NFC", getpass.getpass()).encode()
given = [ffi.new("uint8_t[]", b) for b in (password, f[11:43], b"NONOS wallet backup v1 key")]
key = ffi.new("uint8_t[]", 32)
work = ffi.new("argon2_context *", dict(
    out=key, outlen=32, pwd=given[0], pwdlen=len(password), salt=given[1], saltlen=32,
    ad=given[2], adlen=26, t_cost=f[9], m_cost=int.from_bytes(f[5:9], "little"),
    lanes=f[10], threads=1, version=0x13))
assert lib.argon2_ctx(work, Type.ID.value) == 0
print(ChaCha20Poly1305(bytes(ffi.buffer(key))).decrypt(bytes(12), f[53:], f[:53]).decode())
```

Two files made by that library, not by this code, are the test vectors: password, key and whole file in [`tests/kat.rs`](src/tests/kat.rs), and in [`tests/layouts.rs`](src/tests/layouts.rs) with accented letters. A later version of the format must still open both.

## Saving it

The keyring makes a file, or opens one and compares what it holds with the words it keeps, off its serving thread ([`userland/nonos_backup/src/job.rs:112`](src/job.rs#L112 "run")); the words and the password are wiped when the job goes. The wallet writes the file beside the old backup, keeps it and reads it back ([`disk.rs:64`](src/disk.rs#L64 "stage")), has the keyring open what it read, and only then names it over the old backup and keeps it again ([`disk.rs:79`](src/disk.rs#L79 "finish")). The power going off at any step leaves the old backup or the new one, whole.

The Argon2 is the kernel's own, through `nonos_lock`; the AEAD is `nonos_seal`, held to the RFC 8439 vectors.

## What it proves

| Property | Test |
|---|---|
| A save matches a vector made outside this code, the key by the reference Argon2 and the rest by another ChaCha20-Poly1305, and opens again | [`userland/nonos_backup/src/tests/kat.rs:35`](src/tests/kat.rs#L35 "a_save_matches_the_outside_vector_and_opens_again") |
| A byte flipped anywhere in the file is refused | [`changed.rs:36`](src/tests/changed.rs#L36 "a_byte_flipped_anywhere_is_refused") |
| A file cut at any length, or padded, is refused before any work | [`changed.rs:53`](src/tests/changed.rs#L53 "a_file_cut_or_padded_is_refused_before_any_work") |
| A cost outside the bounds, another magic or version, is refused before any work | [`changed.rs:65`](src/tests/changed.rs#L65 "a_cost_outside_the_bounds_is_refused_before_any_work") |
| A wrong password is refused and the output is wiped | [`userland/nonos_backup/src/tests/changed.rs:92`](src/tests/changed.rs#L92 "a_wrong_password_is_refused_and_leaves_nothing_behind") |
| Two saves share no salt, key or ciphertext | [`userland/nonos_backup/src/tests/changed.rs:101`](src/tests/changed.rs#L101 "two_saves_share_no_salt_key_or_ciphertext") |
| A file the keyring makes opens to its words; a check tells the wallet's own words from other words and from a refusal | [`jobs.rs:32`](src/tests/jobs.rs#L32 "a_made_file_opens_to_the_words_and_a_check_tells_what_it_holds") |
| The words are kept as the phrase every wallet types, lower case with one space between | [`userland/nonos_backup/src/tests/jobs.rs:108`](src/tests/jobs.rs#L108 "the_words_as_text_are_the_phrase_lower_case_one_space_between") |
| The power going off after any step of a save keeps the old backup or the new one, and a save is said done only when it is | [`power.rs:96`](src/tests/power.rs#L96 "a_save_cut_at_any_step_keeps_the_old_backup_or_the_new_one") |
| A step refused, or a file read back changed, stops the save with nothing named the backup | [`power.rs:122`](src/tests/power.rs#L122 "each_refused_step_stops_the_save_and_says_where") |
| The keyring requests read back as written, and are refused cut, empty or too long | [`wires.rs:26`](src/tests/wires.rs#L26 "requests_read_back_as_written_and_are_refused_out_of_bounds") |
| Every answer of a job reads back, and a malformed one does not | [`userland/nonos_backup/src/tests/wires.rs:67`](src/tests/wires.rs#L67 "every_answer_reads_back_and_a_wrong_one_does_not") |
| Any bytes read as a header without a panic, and a header read writes back the same | [`rules.rs:42`](src/tests/rules.rs#L42 "any_bytes_parse_without_a_panic_and_round_trip"), and the [`header`](fuzz/fuzz_targets/header.rs#L26 "fuzz_target!") fuzz target |

## Run it

```sh
cargo test --manifest-path userland/nonos_backup/Cargo.toml
```

Run on 2026-12-23 on x86_64 Linux: 17 passed, 0 failed, in 13 s. The `header` fuzz target ran 18,456,950 inputs in 61 s with no failure.

## Restoring it

The keyring opens the file and keeps the words; the wallet is told their first address and the day of the save, shows both and asks once before the keyring stores them. What a file holds is taken only when it is a phrase as a save writes it, checksum included ([`phrase.rs:35`](src/phrase.rs#L35 "read")). A wrong password can be tried again at once and as often as the person likes: the 64 MiB and 16 passes of each try are what slows a guess down, and nothing ever locks the owner out.
