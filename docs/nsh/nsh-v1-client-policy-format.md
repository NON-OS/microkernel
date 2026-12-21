# nsh-client-policy/1: layout and opening a file

This page gives the layout of a client policy file and the steps the client takes to open one.

## Layout

Little-endian, as `nsh-enrol/1`. Every field is read in order, every count
is bounded before its items are read, and nothing may follow the
signature ([`userland/nsh_attest/src/policy/file/parse.rs:48`](../../userland/nsh_attest/src/policy/file/parse.rs#L48 "parse")).

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHC` ([`userland/nsh_attest/src/policy/file/mod.rs:36`](../../userland/nsh_attest/src/policy/file/mod.rs#L36 "MAGIC")) |
| version | 2 | 1 ([`userland/nsh_attest/src/policy/file/mod.rs:38`](../../userland/nsh_attest/src/policy/file/mod.rs#L38 "VERSION")) |
| reserved | 2 | zero ([`userland/nsh_wire/src/reader.rs:61`](../../userland/nsh_wire/src/reader.rs#L61 "zero")) |
| `fleet_id` | 16 | not all zeros (`Policy::new`, [`userland/nsh_attest/src/policy/build.rs:50`](../../userland/nsh_attest/src/policy/build.rs#L50 "fleet_id")) |
| `serial` | 8 | at least the highest serial this client opened ([`userland/nsh_attest/src/policy/file/verify.rs:85`](../../userland/nsh_attest/src/policy/file/verify.rs#L85 "min_serial")) |
| `issued_ms` | 8 | Unix milliseconds at signing, as the signer states |
| authorities | 1 + n x 1984 | n from 1 to 16 ([`userland/nsh_attest/src/policy/mod.rs:37`](../../userland/nsh_attest/src/policy/mod.rs#L37 "MAX_AUTHORITIES")); Ed25519 then ML-DSA-65 public key ([`userland/nsh_attest/src/policy/file/item.rs:48`](../../userland/nsh_attest/src/policy/file/item.rs#L48 "key"), [`userland/nsh_wire/src/keys.rs:25`](../../userland/nsh_wire/src/keys.rs#L25 "ML_PUBLIC_LEN")); ascending by key id |
| releases | 1 + n x release | n from 1 to 64 ([`userland/nsh_attest/src/policy/mod.rs:35`](../../userland/nsh_attest/src/policy/mod.rs#L35 "MAX_RELEASES")) |
| revoked | 4 + n x 64 | n from 0 to 65 536 SHA-512 certificate digests, ascending ([`userland/nsh_attest/src/policy/mod.rs:41`](../../userland/nsh_attest/src/policy/mod.rs#L41 "MAX_REVOKED")) |
| hosts | 2 + n x host | n from 0 to 1024, ascending by name ([`userland/nsh_attest/src/policy/file/mod.rs:40`](../../userland/nsh_attest/src/policy/file/mod.rs#L40 "MAX_HOSTS")) |
| signer | 1984 | the fleet policy key; its key id must be the pinned one ([`userland/nsh_attest/src/policy/file/verify.rs:74`](../../userland/nsh_attest/src/policy/file/verify.rs#L74 "anchor")) |
| signature | 64 + 3309 | Ed25519 then ML-DSA-65 over the labelled digest ([`userland/nsh_wire/src/keys.rs:26`](../../userland/nsh_wire/src/keys.rs#L26 "ML_SIG_LEN")) |

A release is a version (1 byte length, 1 to 32 printable ASCII bytes),
then PCR 8, PCR 9, the loader digest and the `nsh.front` measurement, 32
bytes each, then a 1 byte count of 0 to 32 network-stack measurements of
32 bytes. A host is a name (1 byte length, 1 to 253 bytes in host name
shape, lowercase), a port (2 bytes, not 0), and a 1 byte count of 1 to 8
addresses, each a family byte, 4 or 6, and 4 or 16 address bytes
([`userland/nsh_attest/src/policy/file/item.rs:56`](../../userland/nsh_attest/src/policy/file/item.rs#L56 "release"), [`userland/nsh_attest/src/policy/file/item.rs:74`](../../userland/nsh_attest/src/policy/file/item.rs#L74 "host")).

The signature covers every byte before it, under the label
`nsh/1 client-policy\0`: the signed digest is
SHA-512(`nsh/1 client-policy\0` || bytes). No signature made for an
enrolment, a grant, an `nsh-policy/1` or any other purpose verifies here
([`userland/nsh_crypto/src/labels.rs:50`](../../userland/nsh_crypto/src/labels.rs#L50 "ClientPolicy"), [`userland/nsh_attest/src/policy/file/verify.rs:77`](../../userland/nsh_attest/src/policy/file/verify.rs#L77 "labelled")).

## Opening a file

`open(file, anchor, min_serial)` checks, in this order, and refuses the
whole file at the first that fails ([`userland/nsh_attest/src/policy/file/verify.rs:72`](../../userland/nsh_attest/src/policy/file/verify.rs#L72 "open"), [`userland/nsh_attest/src/policy/file/verify.rs:31`](../../userland/nsh_attest/src/policy/file/verify.rs#L31 "FileError")):

| Step | Refusal | What it means |
|---|---|---|
| 1 | `Format` | the bytes are not this layout, or a field is outside its bounds |
| 2 | `Anchor` | the signer key id is not the pinned one |
| 3 | `Signature` | either signature half fails |
| 4 | `Rollback` | `serial` is below the highest serial this client opened |
| 5 | `Order` | authorities, revoked digests or hosts are not strictly ascending, so none appears twice |
| 6 | `Policy` | the contents break a rule of `Policy::new` ([nsh-v1-enrol.md](nsh-v1-enrol.md)) |

The shape is read before any signature, so a malformed file costs no
signature check. The anchor is checked before the signature, so a file
from another key is refused without verifying it. A file with the same
serial as the highest opened opens again; a lower one never does
([`userland/nsh_attest/src/policy/file/verify.rs:73`](../../userland/nsh_attest/src/policy/file/verify.rs#L73 "parse")).

What each test shows:

- a good file opens with its serial, its issue time and its hosts, and a
  name it does not hold finds no host ([`userland/nsh_attest_proofs/src/tests/policy_file.rs:26`](../../userland/nsh_attest_proofs/src/tests/policy_file.rs#L26 "a_good_file_opens_with_its_hosts"));
- a file signed by any other key is refused at the anchor
  ([`userland/nsh_attest_proofs/src/tests/policy_file.rs:35`](../../userland/nsh_attest_proofs/src/tests/policy_file.rs#L35 "a_file_signed_by_another_key_is_refused_at_the_anchor"));
- one changed bit in the fleet, in a host address, in either signature
  half or at the end of the file is a `Signature` refusal, and in the
  signer key an `Anchor` refusal
  ([`userland/nsh_attest_proofs/src/tests/policy_file.rs:41`](../../userland/nsh_attest_proofs/src/tests/policy_file.rs#L41 "a_change_to_either_signature_half_or_the_body_is_refused"));
- serial 9 opens with 9 stored and is refused with 10 stored
  ([`userland/nsh_attest_proofs/src/tests/policy_file.rs:56`](../../userland/nsh_attest_proofs/src/tests/policy_file.rs#L56 "a_serial_below_the_highest_opened_is_refused"));
- each list reversed or holding one item twice is refused as `Order`
  ([`userland/nsh_attest_proofs/src/tests/policy_file.rs:63`](../../userland/nsh_attest_proofs/src/tests/policy_file.rs#L63 "every_list_out_of_order_or_repeated_is_refused"));
- a zero fleet and a zero PCR 8 are refused as `Policy`
  ([`userland/nsh_attest_proofs/src/tests/policy_file.rs:78`](../../userland/nsh_attest_proofs/src/tests/policy_file.rs#L78 "a_signed_policy_that_breaks_a_policy_rule_is_refused"));
- every cut of the file, one trailing byte, another magic, version or
  reserved byte, no authority or release, 17 authorities, 33 network
  measurements, an uppercase or malformed host name, port 0, no address,
  9 addresses and address family 5 are refused as `Format`
  ([`userland/nsh_attest_proofs/src/tests/policy_file_shape.rs:31`](../../userland/nsh_attest_proofs/src/tests/policy_file_shape.rs#L31 "every_cut_and_a_trailing_byte_are_refused"),
  [`userland/nsh_attest_proofs/src/tests/policy_file_shape.rs:50`](../../userland/nsh_attest_proofs/src/tests/policy_file_shape.rs#L50 "counts_outside_their_bounds_are_refused"),
  [`userland/nsh_attest_proofs/src/tests/policy_file_shape.rs:63`](../../userland/nsh_attest_proofs/src/tests/policy_file_shape.rs#L63 "a_host_outside_its_shape_is_refused")).

The fuzz target opens every input under a key id no input can carry and
requires `Format` or `Anchor`
([`userland/nsh_attest_proofs/fuzz/fuzz_targets/attest_client_policy.rs:27`](../../userland/nsh_attest_proofs/fuzz/fuzz_targets/attest_client_policy.rs#L27 "FileError")).
