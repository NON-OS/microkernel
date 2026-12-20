# nsh/1 trust modes: bare metal and virtual machines

This page covers modes A to D: bare metal with a discrete or firmware TPM, and a virtual machine with or without a virtual TPM.

## A. Bare metal with a discrete TPM 2.0

What the client proves: the host signed the handshake with keys an
enrolled TPM attestation key vouches for; the boot chain replays to the
quoted PCRs; PCRs 0, 1, 2 and 7 are the firmware values recorded at
enrolment; PCR 4 holds the release loader; PCR 14 holds only
vendor-admitted capsules ([nsh-v1-attest.md](nsh-v1-attest.md)). The disk
key is derived by the TPM under PCRs 0, 4, 7 and 9
(`src/security/tpm/machine_key/pcrs.rs`), so the disk opens only in the
measured boot.

Protects against the provider:

- booting another kernel, loader or capsule set: the PCRs change and the
  client refuses before any credential is sent;
- reading the disk offline: the key never leaves the TPM unsealed outside
  the measured boot;
- reflashing the firmware after enrolment: PCR 0 changes and the client
  refuses (`pcr0`);
- answering for the machine from elsewhere: the host keys are sealed to
  this TPM, and the transcript signature and the quote both bind the
  handshake.

Does not protect against:

- **physical attacks on memory**: unless the firmware turns on Intel TME
  or AMD SME, which the kernel detects and reports
  (`src/memory/encryption`), RAM holds plaintext, open to cold boot and to
  a memory interposer. With TME or SME the DIMMs hold ciphertext, but a
  DMA device the IOMMU does not confine before the kernel sets it up still
  reads plaintext through the CPU;
- **the TPM bus**: a discrete TPM talks to the CPU over LPC or SPI in the
  clear. Someone with the board in hand can sniff an unsealed key or
  inject PCR values with an interposer;
- **the firmware at enrolment**: the PCR 0, 1, 2 and 7 values are taken
  from the machine at enrolment. Firmware the provider altered before then
  is enrolled as it is;
- **a TPM that is not a TPM**: enrolment checks the quote, not that the
  attestation key belongs to a hardware TPM. The EK certificate is not
  checked against the TPM vendor roots, so a software TPM the provider
  runs at enrolment is accepted as one. Until that check exists, the
  enrolment is only as good as the path the request travelled
  ([nsh-vps-runbook.md](nsh-vps-runbook.md), section 3).

## B. Bare metal with a firmware TPM

The same as A, with two differences. There is no TPM bus to sniff: the
TPM runs inside the CPU security processor. And the TPM is only as good as
that processor firmware, which the platform vendor ships and the provider
can update; an update changes the measured firmware and the client
refuses until the machine is enrolled again.

## C. Virtual machine with a virtual TPM

The virtual TPM is a program the provider runs. Its keys, its PCRs and
its sealed data are files on the host. The provider can quote any PCR
values it likes, unseal the disk key, read guest memory directly, and
change guest code while it runs.

Protects against: other tenants, and anyone on the network between the
client and the machine. The handshake still authenticates the host keys
and encrypts the session.

Does not protect against the provider at all. A client that logs in to
mode C trusts the provider exactly as much as a client of any ordinary
VPS. The quote looks the same as a quote from mode A; only the EK
certificate check above tells them apart, and some providers issue their
virtual TPMs EK certificates of their own.

## D. Virtual machine without a TPM

nsh.attest makes no keys and claims no attestation, and nsh.front turns
every connection away with `UNATTESTED`
([nsh-server-runbook.md](nsh-server-runbook.md), "No TPM"). Nothing is
served, so nothing is exposed through nsh.
