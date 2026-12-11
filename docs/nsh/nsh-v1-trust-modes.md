# nsh/1 trust modes: what a hosting provider can and cannot do

A NØNOS machine that serves nsh/1 can run on hardware the operator owns,
on a rented dedicated server, on a rented virtual machine, or in a
confidential VM. The client checks the same handshake in each, but what
that check proves about the hosting provider differs. This page states it
for each mode, plainly, including what no check can stop.

The provider is assumed hostile: it owns the hardware, the hypervisor, the
firmware update path, the network up to the machine, the console, the
power, and the clock it hands the machine.

## The modes at a glance

| Mode | Root of trust | Provider can read memory | Provider can change what runs undetected | Provider can stop it |
|---|---|---|---|---|
| A. Bare metal, discrete TPM 2.0 | The TPM, and the firmware measured at enrolment | With physical attacks | No, by software; with physical attacks, yes | Yes |
| B. Bare metal, firmware TPM (AMD fTPM, Intel PTT) | The CPU security processor, and the measured firmware | With physical attacks | No, by software; with physical attacks, yes | Yes |
| C. Virtual machine with a virtual TPM | The provider | Yes | Yes | Yes |
| D. Virtual machine without a TPM | None | Yes | Yes | Yes |
| E. Confidential VM, AMD SEV-SNP or Intel TDX | The CPU vendor root | No | No | Yes |

No mode protects availability. A provider can always power the machine
off, pause it, drop its packets or delete its disk. Every mode below is
about confidentiality and integrity only.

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

## E. Confidential VM

The CPU encrypts guest memory with a key the hypervisor never sees, and
checks that the hypervisor does not remap or replay guest pages (the
reverse map table on SEV-SNP, the secure EPT on TDX). The CPU measures
the initial guest image at launch and signs a report under a key that
chains to the CPU vendor root ([nsh-v1-cvm.md](nsh-v1-cvm.md),
[nsh-v1-cvm-tdx.md](nsh-v1-cvm-tdx.md)).

Protects against the provider:

- reading or changing guest memory, whether by software or by a DMA
  device;
- launching another image and presenting it as this one: the measurement
  differs and the client refuses (`snp-measurement`, `tdx-measurement`);
- answering for the guest from elsewhere: the report binds this handshake
  challenge, which binds the host keys;
- a debuggable guest: the guest policy or TD attributes say so and the
  client refuses (`snp-guest-policy`, `tdx-debug`).

Does not protect against:

- **anything the guest hands the provider**: the virtual disk, the
  network and the console are the provider. The guest must encrypt its
  disk with a key the provider cannot derive, and the provider sees every
  packet. nsh encrypts the session; the disk key must come from the CPU
  (an SEV-SNP derived key bound to the measurement) or from the operator
  over an attested session, never from a virtual TPM the provider runs;
- **the clock**: time comes from the provider. Expiry and revocation
  freshness checked against the guest clock can be held back;
- **side channels and faults**: published attacks on SEV-SNP and TDX
  single-step the guest, observe ciphertext, inject interrupts or exploit
  firmware faults. The client refuses a TCB below the minimum its policy
  names, which is the only defence a check can give;
- **the CPU vendor**: the vendor root signs every report. A vendor that
  signs a false report, or loses its keys, defeats this mode.

## Where NØNOS stands

| Mode | State |
|---|---|
| A, B | Served. The client checks the boot chain and the enrolment. The EK certificate is not checked. |
| C | Served, and indistinguishable from A and B to the client. It offers no protection from the provider. |
| D | Refused by the host itself. |
| E | The client half exists: `nsh_cvm` checks SEV-SNP reports and TDX quotes against pinned vendor roots, proved on reports recorded on real hardware. The `NONOSATT` version 6 document carries neither. The kernel detects a plain SEV guest (`SEV_STATUS`), but it does not validate its pages or speak through a GHCB, which SEV-SNP needs, nor make the TDCALLs TDX needs. A NØNOS confidential VM needs that kernel work and hardware with SEV-SNP or TDX to run it on. |

An operator who needs protection from the provider today runs mode A or B
on hardware whose firmware was enrolled under the control of the operator,
and keeps the physical attacks above in the threat model.
