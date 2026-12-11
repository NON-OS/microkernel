# Security: Pages in this section

Part of [Security](README.md).

## Pages in this section

Boot and admission:

- [Boot chain and signatures](boot-chain-and-signatures.md): how the kernel and
  capsules are signed with Ed25519 and ML-DSA, and who checks each signature.
- [Deterministic signing and enrollment](signing-determinism.md): why the
  build host ML-DSA-65 and P-256 signatures and its enrollment are
  deterministic, and what that costs.
- [Rollback protection](rollback-protection.md): how an older, signed image is
  refused.
- [STARK attestation](stark-attestation.md): the proofs a capsule, the kernel
  and the bootloader carry, and the anonymous device proof.
- [STARK transcripts](stark-transcripts.md): why the separate FRI transcript of the
  kernel profile is sound, its error with two query sets, and the grinding bound.
- [Kernel attestation profile v2](kernel-profile-v2.md): the design that brings the
  kernel and bootloader gates to 100 provable bits, and the move to it.
- [Private NOX transfers without a relayer](private-transfers.md): one
  transfer, one transparent proof, one transaction from any account; the
  specification, privacy, threat model, audit scope and gas as measured.
- [Measured boot and the TPM](measured-boot-and-tpm.md): which PCRs are
  extended, the kernel check of the bootloader, the machine key and the
  attestation key.

The running system:

- [Capsule isolation](capsule-isolation.md): address spaces, the capability
  check on every NONOS system call, IPC rules, driver confinement and the Linux
  sandbox.
- [Device secrets and keys](device-secrets-and-keys.md): the keyring, sealed
  records, the encrypted data volume, what stays in RAM and what is wiped at
  shutdown.
- [Randomness and cryptography](randomness-and-cryptography.md): where random
  bytes come from, the two generators, the crypto system calls and which code
  runs which algorithm.
- [Agora threats](agora-threats.md): what an app, a peer or a publisher can
  try against the Marketplace and the reviews the City carries, what stops
  each attempt and which test fails without it.
- [Privacy guarantees](privacy-guarantees.md): what NONOS promises about
  leaving no trace and leaking nothing on the network, each promise with its
  proof and whether it was booted, host-tested or is design only.

The network:

- [TLS and certificate trust](tls-and-certificates.md): the TLS 1.3 client
  capsules share, how a certificate chain is checked, where the roots come from
  and which clock dates are read against.
- [Privacy: every way off the machine](privacy.md): each capsule that holds
  Network and each place the image reaches, why, and how to turn it off; with
  [the privacy threat model](privacy-threat-model.md).
- [How the Nym and Tor transports are built](anonymity-transports.md): the
  two anonymity transports, the cryptography on their wire, how each checks its
  directory, and what they lack. Under it, [the Nym
  transport](anonymity-transports-nym.md) (`net.nym`) and [the Tor
  transport](anonymity-transports-tor.md) (`net.anon`), one page each.

Limits, checks and reports:

- [Protections and limits](protections-and-limits.md): the threats NONOS
  addresses and the ones it does not.
- [Checking the security claims yourself](checking-the-claims.md): the tools in
  the tree that test these claims, how to run them and what they printed at this
  commit.
- [The self-test](self-test.md): three boots in which a program tries what an
  attacker would, and the checker that passes only when every attempt was
  refused.
- [Reporting a vulnerability](reporting-a-vulnerability.md): how to report a
  security bug privately.
- [Service names](service-names.md): who may hold a service name, and what a
  capsule loaded from the store may declare.

The capability bits are described in [Capsule isolation](capsule-isolation.md)
and [ABI capabilities](../abi/capabilities.md), and the bit table that
`scripts/check_docs_caps.py` holds to the kernel is in [Capabilities: what each
bit admits](../kernel/capabilities-what-each-bit.md).
