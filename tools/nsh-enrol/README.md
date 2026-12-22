# nsh-enrol

The tool of the fleet operator for nsh/1 enrolment certificates (`nsh-enrol/1`,
[docs/nsh/nsh-v1-attest.md](../../docs/nsh/nsh-v1-attest.md)). Run it on the machine of the operator. No
image or capsule builds it.

```
nsh-enrol keygen --out DIR
nsh-enrol challenge --host-keys FILE
nsh-enrol body --expect FILE --answer FILE --doc DOC --nonce HEX \
    --host-keys FILE --host NAME \
    --fleet HEX --loader HEX [--loader HEX ...] [--boot-app HEX ...] \
    --days N --authority FILE --out FILE
nsh-enrol sign --body FILE --expect HEX --key FILE --out FILE
nsh-enrol show --cert FILE --authority FILE
nsh-enrol inspect --doc FILE | --serial FILE [--challenge HEX]
nsh-enrol credential --ek-public FILE --ek-cert FILE [--ek-ca FILE ...] \
    --ak-public FILE --out DIR
nsh-enrol activated --expect FILE --answer FILE
nsh-enrol client-policy --key FILE --fleet HEX --serial N --authority FILE \
    [--authority FILE ...] --releases FILE [--revoked FILE ...] \
    [--host NAME=ADDR[,ADDR...]@PORT ...] --out FILE
nsh-enrol files-pin --authority FILE [--authority FILE ...] \
    --releases FILE [--revoked FILE ...]
```

- **`keygen`** writes a new fleet authority key to `authority.secret`
  (mode 0600) and `authority.public`, and prints its key id. Keep the
  secret offline.
- **`challenge`** draws a fresh nonce and prints it with the challenge for
  those host keys: SHA-256 of a label, the nonce and the host keys' digest.
  Ask the machine for a document over that challenge.
- **`body`** takes the machine `NONOSATT` version 5 document and runs the
  the checks of the client on it:
  - the document parses;
  - the quote binding and signature are correct;
  - the event log replays to PCRs 0, 1, 2, 4, 7 and 14.

  The AK comes only from the activation: `--expect` is the
  `credential.expect` of `credential`, `--answer` what the machine gave
  back, judged as `activated` judges it. The document must answer the
  challenge for `--nonce` and these host keys, so it is fresh and names
  them. It must also be quoted by that AK. Exactly one `--loader` digest must be in PCR 4.
  Every other application there must be one the operator expects
  (`--boot-app`), and becomes a boot application, each once, in the order
  it ran; there can be at most eight.

  The output is every field of the certificate before the signature. It is
  shown, with its SHA-256.
- **`sign`** signs only the body whose SHA-256 is `--expect`, and only
  while it has not run out. It uses both halves of the authority key, then
  checks the certificate as the client will: it must parse, name this
  authority, and verify. It shows the certificate, then writes it.
- **`show`** checks a certificate against the public key of an authority and
  prints its fields.
- **`inspect`** checks a document as far as it can be without an
  enrolment, and describes it: each capsule PCR 14 records, what admitted
  it (`vendor`, `path-only`, `developer` or `local-build`), and whether a
  release would take them all. The entries of the registry come with the
  the proof of the session, not the document, so their authority is not shown. `--serial` reads the one a development
  image prints after its boot.
- **`credential`** checks the EK certificate of the machine to a pinned
  TPM vendor root and makes a credential to that EK for its AK, which
  must be the kernel AK template; it writes `credential.blob`,
  `credential.secret` and the operator file `credential.expect` into a
  new directory ([docs/nsh/nsh-v1-ek.md](../../docs/nsh/nsh-v1-ek.md)).
- **`activated`** prints the AK only when the answer of the machine is
  that credential.
- **`files-pin`** prints the `--files-sha256` an `nsh` client gives when
  it takes these files loose, in place of a client policy: SHA-256 of
  `nsh-client-files/1` and a NUL, then each file in the order given, which
  is the order the client reads them (`--authority`, `--releases`,
  `--revoked-enrol`), as its length in eight little-endian bytes and its
  bytes. Run it where the files are made, and hand the pin over apart
  from them.
- **`client-policy`** writes the signed `nsh-client-policy/1` file the
  clients of a fleet hold
  ([docs/nsh/nsh-v1-client-policy.md](../../docs/nsh/nsh-v1-client-policy.md)).
  `--key` is the fleet policy key, a `keygen` key kept apart from the
  enrolment authorities it lists. `--releases` is the file `nsh
  --releases` reads; `--revoked` files are lists of SHA-512 certificate
  digests. Each `--host` names a host, its addresses and its port; names
  are lowercased. Lists are sorted, so flag order does not matter. The
  file is opened as a client pinned to that key would open it; a file a
  client would refuse is not written. It prints the serial, the host
  count and the policy key id each client pins.

A public key, an authority or those of a host, is the Ed25519 key then the
ML-DSA-65 key: 1984 bytes. A file is written whole or not at all, and
never over an existing one.

## What it does not do

`body` takes the AK only from an activation: the expect file of
`credential` and the answer the machine wrote, which nsh.attest gets from
its TPM (`src/security/tpm/enroll`, `activate_credential`). It does not
itself talk to the machine; the operator carries the files both ways.

The tests are in `userland/nsh_attest_proofs` (`tests/tool`), against
documents built there, and in `tests/` for the command line and the
serial reader.
