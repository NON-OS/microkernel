# nsh in the server profile: first boot of a machine

This page covers section 3 of the runbook: the first boot of a machine, a machine with no TPM, and a new kernel or firmware.

## 3. First boot of a machine

Boot the image on a machine with a TPM 2.0, firmware or discrete (a vTPM
under QEMU: `--tpm`).

1. Walk first-boot setup. Choose **Direct** on the network step, and a mode
   that keeps state: the host keys are kept in the store only once setup
   has chosen to keep.
2. nsh.attest makes the host keys on the machine: an Ed25519 seed and an
   ML-DSA-65 key pair from the kernel generator
   ([`userland/capsule_nsh_attest/src/keys/make.rs:28`](../../userland/capsule_nsh_attest/src/keys/make.rs#L28 "seed"),
   [`userland/capsule_nsh_attest/src/keys/make.rs:32`](../../userland/capsule_nsh_attest/src/keys/make.rs#L32 "keypair")). It seals them under the
   machine key of the TPM, derived under a label bound to the
   namespace of nsh.attest itself, so no other capsule
   can derive the key that opens them
   ([`userland/capsule_nsh_attest/src/keys/label.rs:24`](../../userland/capsule_nsh_attest/src/keys/label.rs#L24 "BOUND_PREFIX")), and keeps the sealed file at
   `/nonos/nsh/host.keys` ([`userland/capsule_nsh_attest/src/keys/mod.rs:46`](../../userland/capsule_nsh_attest/src/keys/mod.rs#L46 "KEYS_PATH")).
   Nothing is made in the clear
   ([`userland/capsule_nsh_attest/src/keys/mod.rs:25`](../../userland/capsule_nsh_attest/src/keys/mod.rs#L25 "clear")).
   Until the store keeps what is written, the keys are held in memory and
   kept as soon as it does, so the keys the operator enrols are the ones
   kept ([`userland/capsule_nsh_attest/src/keys/mod.rs:160`](../../userland/capsule_nsh_attest/src/keys/mod.rs#L160 "unkept")).
3. Once the keys are kept and the machine holds no enrolment, nsh.attest
   writes the **enrolment request** under `/nonos/nsh`
   ([`userland/capsule_nsh_attest/src/server.rs:62`](../../userland/capsule_nsh_attest/src/server.rs#L62 "write")):
   - `host.public`: the host keys, the Ed25519 key then the ML-DSA-65 key
     (32 and 1952 bytes, [`userland/nsh_front_wire/src/lib.rs:80`](../../userland/nsh_front_wire/src/lib.rs#L80 "KEYS_LEN")),
     as `nsh-enrol --host-keys` reads them ([`userland/capsule_nsh_attest/src/request.rs:34`](../../userland/capsule_nsh_attest/src/request.rs#L34 "PUBLIC_PATH"));
   - `enrol.nonce`: a nonce from the kernel generator, in hex
     ([`userland/capsule_nsh_attest/src/challenge.rs:36`](../../userland/capsule_nsh_attest/src/challenge.rs#L36 "nonce_text"));
   - `enrol.doc`: the kernel NONOSATT v6 document
     ([`src/security/attest_doc/document_consts.rs:25`](../../src/security/attest_doc/document_consts.rs#L25 "DOC_VERSION")), quoted by the TPM over
     `SHA-256("nsh-enrol challenge\0" || nonce || H(host keys))`
     ([`userland/capsule_nsh_attest/src/challenge.rs:27`](../../userland/capsule_nsh_attest/src/challenge.rs#L27 "LABEL"), [`userland/capsule_nsh_attest/src/challenge.rs:32`](../../userland/capsule_nsh_attest/src/challenge.rs#L32 "sha256"));
   - `ek.public`, `ek.cert` and `ak.public`: the TPM keys the registrar
     checks ([`userland/capsule_nsh_attest/src/tpm_keys.rs:31-33`](../../userland/capsule_nsh_attest/src/tpm_keys.rs#L31-L33 "EK_PUBLIC_PATH")).

   So one image enrols on any number of machines: each makes its own keys
   and its own request ([`userland/capsule_nsh_attest/src/request.rs:25`](../../userland/capsule_nsh_attest/src/request.rs#L25 "request")).
4. Until it is enrolled, nsh.front turns every connection away before keys
   with `UNENROLLED` ([`userland/capsule_nsh_front/src/unready.rs:55`](../../userland/capsule_nsh_front/src/unready.rs#L55 "Unenrolled")),
   and the client says so (section 7).

On a development twin every step is said on the serial line, with the host
key id, SHA-256 of the public keys ([`userland/capsule_nsh_attest/src/keys/held.rs:48`](../../userland/capsule_nsh_attest/src/keys/held.rs#L48 "sha256")), for example
([`userland/capsule_nsh_attest/src/said.rs:59`](../../userland/capsule_nsh_attest/src/said.rs#L59 "Made"), [`userland/capsule_nsh_attest/src/said.rs:68`](../../userland/capsule_nsh_attest/src/said.rs#L68 "Request"),
[`userland/capsule_nsh_front/src/unready.rs:65`](../../userland/capsule_nsh_front/src/unready.rs#L65 "Missing")):

```
[NSH-ATTEST] host keys made on this machine at first boot, sealed to the TPM and kept, key id 3f0c...
[NSH-ATTEST] enrolment request written to /nonos/nsh: host.public, enrol.nonce, enrol.doc, ek.public, ek.cert, ak.public, key id 3f0c...
[NSH-FRONT] turned away: not enrolled, /nonos/nsh holds no enrol roles roles.anchor revocations
```

A release image writes no capsule line to the serial console; the client
is told the refusal instead ([`userland/capsule_nsh_attest/src/said.rs:21`](../../userland/capsule_nsh_attest/src/said.rs#L21 "Debug")).

### No TPM

With no TPM (QEMU with no vTPM, most development machines), nsh.attest
makes no keys, claims no attestation and fakes nothing: the machine key
call answers that there is no TPM ([`userland/capsule_nsh_attest/src/keys/seal.rs:38`](../../userland/capsule_nsh_attest/src/keys/seal.rs#L38 "NoTpm")), and nsh.attest
says so once ([`userland/capsule_nsh_attest/src/said.rs:64`](../../userland/capsule_nsh_attest/src/said.rs#L64 "NoTpm")):

```
[NSH-ATTEST] no TPM: no host keys and no attestation; nsh serves no one
```

nsh.front turns every connection away with `UNATTESTED`
([`userland/capsule_nsh_front/src/unready.rs:52`](../../userland/capsule_nsh_front/src/unready.rs#L52 "Unattested")).

### A new kernel or firmware

The machine key belongs to the boot state. After an update that changes
it, the sealed keys no longer open: nsh.attest sets them aside as
`/nonos/nsh/host.keys.prev`, makes new keys
([`userland/capsule_nsh_attest/src/keys/mod.rs:131`](../../userland/capsule_nsh_attest/src/keys/mod.rs#L131 "set_aside"),
[`userland/capsule_nsh_attest/src/keys/mod.rs:48`](../../userland/capsule_nsh_attest/src/keys/mod.rs#L48 "PREV_PATH")), and writes a new request
([`userland/capsule_nsh_attest/src/request.rs:19`](../../userland/capsule_nsh_attest/src/request.rs#L19 "set")).
Enrol the machine again (section 4); the old certificate names the old
keys and PCRs, and the client refuses it.
