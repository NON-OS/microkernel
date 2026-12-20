# nsh in the server profile: first boot of a machine

This page covers section 3 of the runbook: the first boot of a machine, a machine with no TPM, and a new kernel or firmware.

## 3. First boot of a machine

Boot the image on a machine with a TPM 2.0, firmware or discrete (a vTPM
under QEMU: `--tpm`).

1. Walk first-boot setup. Choose **Direct** on the network step, and a mode
   that keeps state: the host keys are kept in the store only once setup
   has chosen to keep.
2. nsh.attest makes the host keys on the machine: an Ed25519 seed and an
   ML-DSA-65 key pair from the kernel generator. It seals them under the
   machine key of the TPM, derived under a label bound to the
   namespace of nsh.attest itself (`capsule_nsh_attest/src/keys/label.rs`), so no other capsule
   can derive the key that opens them, and keeps the sealed file at
   `/nonos/nsh/host.keys`. Nothing is ever written in the clear. Until the
   store keeps what is written, the keys are held in memory and kept as
   soon as it does, so the keys the operator enrols are the ones kept.
3. Once the keys are kept and the machine holds no enrolment, nsh.attest
   writes the **enrolment request** under `/nonos/nsh`:
   - `host.public`: the host keys, the Ed25519 key then the ML-DSA-65 key
     (1984 bytes), as `nsh-enrol --host-keys` reads them;
   - `enrol.nonce`: a nonce from the kernel generator, in hex;
   - `enrol.doc`: the kernel NONOSATT v5 document, quoted by the TPM over
     `SHA-256("nsh-enrol challenge\0" || nonce || H(host keys))`, the
     challenge `nsh-enrol challenge` computes.

   So one image enrols on any number of machines: each makes its own keys
   and its own request.
4. Until it is enrolled, nsh.front turns every connection away before keys
   with `UNENROLLED`, and the client says so (section 7).

On a development twin every step is said on the serial line, with the host
key id (SHA-256 of `host.public`), for example:

```
[NSH-ATTEST] host keys made on this machine at first boot, sealed to the TPM and kept, key id 3f0c...
[NSH-ATTEST] enrolment request written to /nonos/nsh: host.public, enrol.nonce, enrol.doc, key id 3f0c...
[NSH-FRONT] turned away: not enrolled, /nonos/nsh holds no enrol roles roles.anchor revocations
```

A release image writes no capsule line to the serial console; the client
is told the refusal instead.

### No TPM

With no TPM (QEMU with no vTPM, most development machines), nsh.attest
makes no keys, claims no attestation and fakes nothing: the machine key
call answers that there is no TPM, and nsh.attest says so once:

```
[NSH-ATTEST] no TPM: no host keys and no attestation; nsh serves no one
```

nsh.front turns every connection away with `UNATTESTED`.

### A new kernel or firmware

The machine key belongs to the boot state. After an update that changes
it, the sealed keys no longer open: nsh.attest sets them aside as
`/nonos/nsh/host.keys.prev`, makes new keys, and writes a new request.
Enrol the machine again (section 4); the old certificate names the old
keys and PCRs, and the client refuses it.
