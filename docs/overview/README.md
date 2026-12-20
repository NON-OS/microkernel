# The NONOS overview

Start here to learn what NONOS is, how its parts fit together and what it protects, before you read a detailed section.

## NONOS in six sentences

NONOS is a private operating system for running AI on hardware the person owns, built on a capability microkernel written in Rust that runs on every core the firmware enables; release images are for x86_64, and an aarch64 port runs as a preview. Device drivers, the network stack, the desktop and the apps run in ring 3, each as a signed [capsule](glossary-boot-root-record.md#capsule) that starts with only the capabilities its signed [manifest](glossary-linux-personality.md#manifest) grants. On Intel VT-d and AMD-Vi machines with the IOMMU on, the [IOMMU](glossary-hardware-broker.md#iommu) confines device DMA and remaps interrupts, so each PCI device a driver claims reaches only the buffers granted to that driver; AMD-Vi has run only under QEMU so far ([IOMMU](../kernel/iommu.md)). A boot keeps nothing on a disk unless the person chooses to install. The browser and the Terminal connect through the [Nym mixnet](glossary-linux-personality.md#nym-mixnet) unless the person picks another network, the wallet never connects directly, and downloads for an install go over [Tor](glossary-stark-proof.md#tor-network) unless the person asks for a direct one. On top of the system, [Tide](../userland/tide/README.md) runs language models on the CPU for [agents](../userland/agents/README.md) that build software against sealed tests, and the [Agora](../roadmap/nox-agora.md) lets a builder sell that work for NOX.

## Read in this order

1. [Mission](mission.md): what NONOS is for, who it is for, and what it is not.
2. [Architecture](architecture.md): the whole system in one diagram, then each part with links into the detailed sections.
3. [Design principles](design-principles.md): the rules the code follows, each with the code or the check that holds it.
4. [Threat model](threat-model.md): what NONOS protects, against whom, what it assumes, and what it leaves out.
5. [Glossary](glossary.md): the terms these pages use, each with the file that defines it.
6. [FAQ](faq.md): short answers to the questions people ask first.
7. [Proving the kernel core in Lean](proving-the-kernel.md): what Lean proves about capsules, the syscall gate, W^X and isolation, how the proofs track the code, and what they found.
8. [The NONOS 0.9.4 kernel](kernel-0.9.4.md): the boot chain, capsule admission, system calls and IPC, the proof surface, and what changed against 0.9.3.5.

## Where to go next

| If you are | Read next |
|---|---|
| a person with a laptop | [Install](../install/README.md), then [Using NONOS](../using/README.md) |
| an OS developer | [Kernel](../kernel/README.md), then [Drivers](../drivers/README.md) and [Userland](../userland/README.md) |
| a security reviewer | [Threat model](threat-model.md), then [Security](../security/README.md) |
| writing a driver or an app | [Writing a driver](../drivers/writing-a-driver.md) or [Writing an app](../userland/writing-an-app.md) |
| a contributor | [Build](../build/README.md), then [Contributing](../contributing/README.md) |

## See also

- [Documentation index](../README.md)
- [Design decisions](decisions.md): what each numbered decision settles
- [Diagrams](diagrams.md): the figures, each drawn from the code it names
- [Support matrix](../hardware/MATRIX.md)
- [Release notes for 0.9.3](../release/0.9.3.md)
- [Release notes for 0.9.2](../release/0.9.2.md)
