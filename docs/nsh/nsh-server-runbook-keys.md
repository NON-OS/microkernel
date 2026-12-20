# nsh in the server profile: what ships and the seal

This page covers sections 1 and 2 of the runbook: the contents of the profile, where each key lives, and the seal.

## 1. What ships, and where the keys live

The `server` profile (`tools/nix/config.nix`) is the `standard` system
with `nonos-server`, which turns on both nsh capsules:

- **nsh.front** holds CoreExec, Network, IPC and Memory, and nothing else.
  It listens on TCP 2222 while the chosen network is Direct, never through
  Nym or Tor, and drives `nsh_server` for one connection at a time. It
  holds **no host secret** and compiles no identity in: there is no
  `include_bytes!` in it and no identity directory beside it.
- **nsh.attest** holds CoreExec, IPC, Memory, Crypto, FileSystem and
  AttestRead, and **not** Network. It answers nsh.front alone (the pid the
  kernel bound the `nsh.front` name to). It quotes the TPM for each
  handshake, as before; it holds the host hybrid keys and signs for
  nsh.front; and it reads the records of the machine itself for each connection.

The keys sit in nsh.attest rather than in a third capsule. The split the
kernel enforces is that no process holding Network is quoted to; the host
keys need the same rule, since a process that reaches the network and
holds the keys could carry them away. nsh.attest already holds no Network
and already answers only nsh.front, so the keys join the one capsule whose
answers are bound to the handshake anyway: the signature over the
transcript and the quote over the same transcript come from the same
place. A separate nsh.keys would add a capsule, a trust set and an IPC hop
without narrowing anything: a process that took over either capsule could
already answer as the host for as long as it ran, and neither can reach the
network. nsh.front can ask nsh.attest to sign a 64-byte digest; it can never
read the keys.

The desktop profiles (`standard`, `hardened`, `airgapped`, `qemu`, `core`)
refuse both capsules: `tools/nix/config.nix` refuses the features beside a
release loader without `nonos-server`, and the kernel refuses them at
compile time (`src/lib.rs`). `make check-nsh-release-refused` proves both
directions: each nsh feature refused in a production and a release kernel
without `nonos-server`, both allowed with it, both allowed in a
development twin, and nsh.front refused without nsh.attest.

## 2. The seal

The build has no input that is an uncommitted secret. The nsh capsules
build from committed files alone, so the seal build of every capsule runs
with no identity file present.

1. `tools/nix/capsules.json` lists 168 release capsules (`dev_only`
   false), nsh-attest and nsh-front among them; the two left `dev_only`
   are shield-vectors and attack, which the release filter keeps out.
2. One run seals the profile: `make seal PROFILE=server`. It signs every
   release capsule with Ed25519 and ML-DSA-65 and STARK-enrols it, nsh.front
   and nsh.attest with the rest, and writes their trust sets under
   `nonos-data/trust/capsules/` (`nsh_front.*`, `nsh_attest.*`).
3. Once those trust sets are committed, take `nsh-attest` and `nsh-front`
   out of `scripts/baselines/unsealed.txt` and out of the unsealed list in
   `docs/build/feature-inventory.md`: `scripts/check_release_trust.py`
   fails while a sealed slug is still listed.
4. `make build PROFILE=server` writes its receipt, named for the profile, under `receipts/` ([`tools/nonos-receipt:265-274`](../../tools/nonos-receipt#L265-L274 "record")).

Nothing here touches a key the seal does not already hold. No host key,
enrolment, role table or revocation list is an input of the build or a
byte of the image.
