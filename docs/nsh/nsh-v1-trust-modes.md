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

## Parts

- [Modes A to D: bare metal and virtual machines, with and without a TPM](nsh-v1-trust-modes-tpm.md)
- [Mode E: confidential VMs, and where NØNOS stands](nsh-v1-trust-modes-cvm.md)
