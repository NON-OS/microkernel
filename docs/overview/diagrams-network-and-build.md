# Diagrams: network, Linux programs, building and the model

This page holds the diagrams of the network and keys, Linux programs and the Marketplace, building and installing, and the formal model.

## Network and keys

![How the traffic of a program leaves the machine](../media/diagram-network-routes.svg)

*Figure 15. How the traffic of a program leaves the machine. Sources: [`docs/security/anonymity-transports.md`](../security/anonymity-transports.md), [`docs/using/privacy-network.md`](../using/privacy-network.md).*

![Who holds the wallet keys](../media/diagram-keyring-wallet.svg)

*Figure 16. Who holds the wallet keys. Sources: [`userland/capsule_keyring/README.md`](../../userland/capsule_keyring/README.md), [`docs/security/device-secrets-and-keys.md`](../security/device-secrets-and-keys.md).*

![A machine and Ethereum](../media/diagram-machine-and-ethereum.svg)

*Figure 17. A machine and Ethereum. Sources: [`docs/security/stark-attestation.md`](../security/stark-attestation.md), [`abi/NOX_CONTRACTS.md`](../../abi/NOX_CONTRACTS.md).*

## Linux programs and the Marketplace

![From a system call to a window](../media/diagram-window-path.svg)

*Figure 18. From a system call to a window. Sources: [`docs/userland/linux-personality.md`](../userland/linux-personality.md), [`userland/compositor/README.md`](../../userland/compositor/README.md).*

![How the box of a program is bound at launch](../media/diagram-box-binding.svg)

*Figure 19. How the box of a program is bound at launch. Sources: [`userland/nonos_linux_policy/README.md`](../../userland/nonos_linux_policy/README.md), [`userland/capsule_linux/src/linux/app/bind.rs:42`](../../userland/capsule_linux/src/linux/app/bind.rs#L42 "bind").*

![How a listing becomes a running program](../media/diagram-marketplace-trust.svg)

*Figure 20. How a listing becomes a running program. Sources: [`docs/using/marketplace.md`](../using/marketplace.md), [`docs/userland/marketplace-catalogue.md`](../userland/marketplace-catalogue.md).*

![From a Marketplace listing to a window](../media/diagram-install-and-run.svg)

*Figure 21. From a Marketplace listing to a window. Sources: [`docs/using/marketplace.md`](../using/marketplace.md), [`docs/release/0.9.3-what-is-new.md`](../release/0.9.3-what-is-new.md).*

## Building and installing

![From source to a sealed image](../media/diagram-source-to-image.svg)

*Figure 22. From source to a sealed image. Sources: [`docs/build/seal.md`](../build/seal.md), [`docs/build/reproducible-builds.md`](../build/reproducible-builds.md).*

![From a live session to an installed disk](../media/diagram-live-to-installed.svg)

*Figure 23. From a live session to an installed disk. Sources: [`docs/install/first-boot.md`](../install/first-boot.md), [`docs/install/install-to-disk.md`](../install/install-to-disk.md), [`docs/install/update.md`](../install/update.md).*

## The formal model

![What is proven, and about what](../media/diagram-formal-layers.svg)

*Figure 24. What is proven, and about what. Sources: [`formal/README.md`](../../formal/README.md), [`docs/overview/proving-the-kernel.md`](proving-the-kernel.md).*

![The kernel as one state machine](../media/diagram-formal-state-machine.svg)

*Figure 25. The kernel as one state machine. Sources: [`formal/Formal/Step.lean:238`](../../formal/Formal/Step.lean#L238 "Step"), [`docs/overview/proving-the-kernel.md`](proving-the-kernel.md).*

![How the model keeps up with the code](../media/diagram-formal-drift.svg)

*Figure 26. How the model keeps up with the code. Sources: [`formal/scripts/gen_tables.py:485`](../../formal/scripts/gen_tables.py#L485 "main"), [`docs/overview/proving-the-kernel.md`](proving-the-kernel.md).*

![From a trap to a handler](../media/diagram-formal-gate.svg)

*Figure 27. From a trap to a handler. Sources: [`formal/Formal/Headline.lean:129`](../../formal/Formal/Headline.lean#L129 "syscall_gate_completeness"), [`docs/overview/proving-the-kernel.md`](proving-the-kernel.md).*

![Memory between capsules](../media/diagram-formal-isolation.svg)

*Figure 28. Memory between capsules. Sources: [`formal/Formal/Proofs/Isolation.lean:27`](../../formal/Formal/Proofs/Isolation.lean#L27 "Iso"), [`docs/overview/proving-the-kernel.md`](proving-the-kernel.md).*

![The grant bound, before and after](../media/diagram-formal-grant-bound.svg)

*Figure 29. The grant bound, before and after. Sources: [`src/syscall/microkernel/capability/grant_rule.rs:25`](../../src/syscall/microkernel/capability/grant_rule.rs#L25 "may_grant"), [`docs/overview/proving-the-kernel.md`](proving-the-kernel.md).*
