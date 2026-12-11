# nsh-client-policy/1: the client policy file

A client trusts a fleet through one signed file. It names the enrolment
authorities, the accepted releases, the withdrawn enrolments, and every
host by name with its addresses. The fleet operator signs it with a fleet
policy key; each client pins that key by its key id once, out of band. A
client that holds the file needs no other trust file and no DNS: it dials
the addresses the file names. It stores no host key, because a host is
known by its enrolment and its attestation, never by a key seen before.

Implemented in: `userland/nsh_attest/src/policy/file/`. Proofs:
`userland/nsh_attest_proofs/src/tests/policy_file.rs`,
`policy_file_shape.rs`; fuzz target `attest_client_policy`.

## Layout

Little-endian, as `nsh-enrol/1`. Every field is read in order, every count
is bounded before its items are read, and nothing may follow the
signature.

| Field | Size | Rule |
|---|---|---|
| magic | 4 | `NSHC` |
| version | 2 | 1 |
| reserved | 2 | zero |
| `fleet_id` | 16 | not all zeros (`Policy::new`) |
| `serial` | 8 | at least the highest serial this client opened |
| `issued_ms` | 8 | Unix milliseconds at signing, as the signer states |
| authorities | 1 + n x 1984 | n from 1 to 16; Ed25519 then ML-DSA-65 public key; ascending by key id |
| releases | 1 + n x release | n from 1 to 64 |
| revoked | 4 + n x 64 | n from 0 to 65 536 SHA-512 certificate digests, ascending |
| hosts | 2 + n x host | n from 0 to 1024, ascending by name |
| signer | 1984 | the fleet policy key; its key id must be the pinned one |
| signature | 64 + 3309 | Ed25519 then ML-DSA-65 over the labelled digest |

A release is a version (1 byte length, 1 to 32 printable ASCII bytes),
then PCR 8, PCR 9, the loader digest and the `nsh.front` measurement, 32
bytes each, then a 1 byte count of 0 to 32 network-stack measurements of
32 bytes. A host is a name (1 byte length, 1 to 253 bytes in host name
shape, lowercase), a port (2 bytes, not 0), and a 1 byte count of 1 to 8
addresses, each a family byte, 4 or 6, and 4 or 16 address bytes.

The signature covers every byte before it, under the label
`nsh/1 client-policy\0`: the signed digest is
SHA-512(`nsh/1 client-policy\0` || bytes). No signature made for an
enrolment, a grant, an `nsh-policy/1` or any other purpose verifies here.

## Opening a file

`open(file, anchor, min_serial)` checks, in this order, and refuses the
whole file at the first that fails:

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
serial as the highest opened opens again; a lower one never does.

What each test shows:

- a good file opens with its serial, its issue time and its hosts, and a
  name it does not hold finds no host;
- a file signed by any other key is refused at the anchor;
- one changed bit in the fleet, in a host address, in either signature
  half or at the end of the file is a `Signature` refusal, and in the
  signer key an `Anchor` refusal;
- serial 9 opens with 9 stored and is refused with 10 stored;
- each list reversed or holding one item twice is refused as `Order`;
- a zero fleet and a zero PCR 8 are refused as `Policy`;
- every cut of the file, one trailing byte, another magic, version or
  reserved byte, no authority or release, 17 authorities, 33 network
  measurements, an uppercase or malformed host name, port 0, no address,
  9 addresses and address family 5 are refused as `Format`.

The fuzz target opens every input under a key id no input can carry and
requires `Format` or `Anchor`.

## nsh with a signed policy

```
nsh --policy FILE --anchor HEX --state DIR --host NAME --key FILE --grant FILE
```

`--anchor` is the key id of the fleet policy key, 64 hex digits, as
`nsh-enrol client-policy` prints it. `--state` is a directory `nsh` owns;
it keeps the highest serial opened for each anchor in `ANCHOR.serial`, 8
bytes little-endian, written beside and renamed over so a crash leaves the
old serial or the new one. A kept serial that cannot be read is a refusal,
never a 0.

`nsh` opens the file with the kept serial as the floor, then keeps the
serial of the file it opened, then looks up `--host` (lowercased) in the
file, then dials each address the file gives for it, in order, on its
port. No name is resolved, so no DNS query leaves the client. Every check
of [nsh-v1-attest.md](nsh-v1-attest.md) then runs on the host it reached,
against the authorities, releases and withdrawn enrolments of the file.

The policy flags and the loose-file flags (`--connect`, `--fleet`,
`--authority`, `--releases`, `--revoked-enrol`) are two whole ways of
naming the fleet; a command line with any flag of both, or with one way
cut short, is a usage error.

Implemented in: `userland/nsh_client/src/connect/trust.rs`, `signed.rs`,
`serial.rs`. Proofs: `userland/nsh_client_proofs/src/tests/connect_policy.rs`
shows the file address dialled for a name no resolver knows and its
serial kept; an older file refused and never dialled; another signer, a
changed byte, an unnamed host and a kept serial of 3 bytes each refused
with no connection; and each mixed or cut command line refused.
`userland/nsh_server_proofs/src/tests/cli_policy.rs` runs the real client
against the loopback nsh/1 host: with only the signed policy it dials the
address the policy names, passes every check, logs in and runs a command;
with a policy signed by another key it exits 255 and dials nothing.

## What the file does not protect

- **Freshness.** `serial` stops rollback only against a client that has
  seen the newer file. A client given only an old file, never a newer
  one, accepts the old file. `issued_ms` is a claim of the signer, not a
  trusted clock.
- **Addresses.** The file fixes where the client dials. A network that
  answers on such an address still meets the full attestation check: the
  address chooses the peer, the handshake proves it.
- **The anchor itself.** A client pinned to the wrong key id trusts
  whatever that key signs. The key id is checked out of band once.
