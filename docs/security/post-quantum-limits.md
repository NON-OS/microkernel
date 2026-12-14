# What is still classical

Four parts of NONOS rest on elliptic curves or RSA today: the links off the machine (Tor, Nym and TLS, [`ext_groups.rs:25-30`](../../userland/nonos_tls/src/ext_groups.rs#L25-L30 "ext_groups")), the wallet keys, the TPM keys, and the device policy key that signs the boot-root record. The Shor algorithm, run on a large enough quantum computer, recovers the private key of each from its public key; hashes and symmetric ciphers face only generic search, which at best cuts the work to its square root. This page says where each classical primitive sits, why it is there, and what such an attacker could and could not do. Part of [Post-quantum cryptography](post-quantum.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    Recorder["recorded traffic"] -->|"X25519 and P-256 shares"| Links["Tor, Nym, TLS"]
    Wallet["wallet account"] -->|"secp256k1 public key"| Chain["chain"]
    Tpm["TPM keys"] -->|"P-256 and RSA-2048"| Quotes["quotes and enrolment"]
    Policy["device policy key"] -->|"P-256 signature"| Record["boot-root record"]
    Record -->|"admits loader root"| Kernel["kernel"]
    Kernel -->|"Ed25519 and ML-DSA-65"| Capsule["capsule"]
    class Kernel ring0
    class Capsule,Links ring3
    class Policy,Tpm trusted
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

Each label names the classical primitive on that link; only the last arrow, capsule admission, is hybrid.

## Tor and Nym links

`net.anon` makes an ephemeral X25519 key pair for each hop of a circuit, and checks directory and authority signatures with RSA through `crypto_pool` ([`userland/capsule_net_anon/src/crypto/ecdh.rs:17`](../../userland/capsule_net_anon/src/crypto/ecdh.rs#L17 "X25519"), [`userland/capsule_net_anon/src/crypto/mod.rs:19`](../../userland/capsule_net_anon/src/crypto/mod.rs#L19 "RSA")). `net.nym` does an X25519 agreement with the packet key of each hop of a Sphinx packet, and its gateway handshake is X25519 too ([`userland/capsule_net_nym/src/route/sphinx/blocks.rs:38`](../../userland/capsule_net_nym/src/route/sphinx/blocks.rs#L38 "x25519_shared"), [`userland/capsule_net_nym/src/gateway_client/handshake/derive.rs:17`](../../userland/capsule_net_nym/src/gateway_client/handshake/derive.rs#L17 "X25519")). Each client speaks the handshakes its network runs, and none of those in this tree has a post-quantum part; the full table is on [How the Nym and Tor transports are built](anonymity-transports.md#where-each-primitive-runs).

An attacker who records the traffic today and later runs the Shor algorithm can recover each X25519 shared secret from the public keys on the wire, and read the layers those secrets protected. Forging a directory signature or a relay certificate needs that computer while the connection is made; a signature checked before then is not undone.

## TLS in the browser and in `nonos_tls`

The browser, the wallet, the Terminal and the transports link `nonos_tls` ([`userland/capsule_browser/Cargo.toml:34`](../../userland/capsule_browser/Cargo.toml#L34 "nonos_tls")). It offers two groups, X25519 then secp256r1, because relays of the Tor lineage answer ECDHE over P-256 alone ([`userland/nonos_tls/src/ext_groups.rs:21-30`](../../userland/nonos_tls/src/ext_groups.rs#L21-L30 "GROUP_SECP256R1")), and accepts certificate signatures in ECDSA P-256, P-384 and RSA ([`userland/nonos_tls/src/verify_link/link.rs:21-36`](../../userland/nonos_tls/src/verify_link/link.rs#L21-L36 "verify_link")). No hybrid group is offered. `net.anon` also carries a TLS 1.2 fallback over P-256 ([TLS and certificate trust](tls-and-certificates.md#L183 "tls12")). The record ciphers (ChaCha20-Poly1305, AES-128-GCM, and AES-256-GCM in the TLS 1.2 fallback) are symmetric. The same recorded-traffic attack applies to every TLS session, and a forged server certificate needs the quantum computer during the handshake.

## The wallet: secp256k1

The keyring keeps each wallet key as `Secp256k1Eth` ([`userland/capsule_keyring/src/server/handlers/wallet_import.rs:41`](../../userland/capsule_keyring/src/server/handlers/wallet_import.rs#L41 "Secp256k1Eth")), signs a transaction over `keccak256(0x02 || rlp(fields))` ([`userland/capsule_keyring/src/server/handlers/sign_tx_rlp.rs:39-46`](../../userland/capsule_keyring/src/server/handlers/sign_tx_rlp.rs#L39-L46 "keccak256_into")), and gives the address as the last 20 bytes of keccak256 of the public key ([`wallet_address.rs:45-48`](../../userland/capsule_keyring/src/server/handlers/wallet_address.rs#L45-L48 "keccak256_into")). An EVM account is a secp256k1 key, so the wallet has no other scheme to sign with. A shielded transfer is settled by a transaction that some account sends ([private transfers](private-transfers.md#L13-L17 "transaction")): the notes inside stay sealed under X-Wing, but the sending account is a secp256k1 key like any other.

With a quantum computer, anyone who holds the public key of an account can compute its private key and sign as it. An account that has sent a transaction has shown its public key, since a signature of this scheme reveals it; an account that has only received shows only its address, a hash.

## The TPM

The attestation key is a restricted ECDSA P-256 key ([`src/security/tpm/ak/template.rs:43-48`](../../src/security/tpm/ak/template.rs#L43-L48 "TPM_ECC_NIST_P256")), the endorsement key is RSA-2048 or ECC P-256 ([`src/security/tpm/enroll/ek_calls.rs:39-41`](../../src/security/tpm/enroll/ek_calls.rs#L39-L41 "EccP256")), and the release key that approves the device secret policy is loaded into the TPM as a P-256 key ([`src/security/tpm/device_secret/public.rs:40`](../../src/security/tpm/device_secret/public.rs#L40 "TPM_ECC_NIST_P256")). These are the algorithms the code asks the TPM for; [Measured boot and the TPM](measured-boot-and-tpm.md) has each step. A quantum attacker with the public half of the attestation key could sign quotes that name this machine, and one who computes the private half of the release policy key could approve a policy the TPM accepts. The machine key is `TPM2_HMAC` under a PCR policy, with no public key to attack ([`src/security/tpm/machine_key/mod.rs:19-21`](../../src/security/tpm/machine_key/mod.rs#L19-L21 "TPM2_HMAC")).

## The device policy key

The boot-root record is signed with ECDSA P-256 over a SHA-256 digest, under the device policy key the kernel is built with ([`src/security/boot/loader_check/key.rs:17-20`](../../src/security/boot/loader_check/key.rs#L17-L20 "P-256"), [`nonos-boot-measure/src/record/check.rs:24-29`](../../nonos-boot-measure/src/record/check.rs#L24-L29 "message")). Its public half is compiled into every kernel image ([`key.rs:24`](../../src/security/boot/loader_check/key.rs#L24 "POLICY_KEY")). An attacker who computes the private half could sign a record naming a loader root of their choosing, and the kernel check of the loader would accept it. The kernel image itself stays under the hybrid signature the loader checks ([`signature_hybrid.rs:41`](../../nonos-bootloader/src/kernel_verify/signature_hybrid.rs#L41 "signature_valid")).

## Limits

- **The STARK gates accept format 7.** `verify_slot` accepts format 8 and format 7 ([`nonos-boot-measure/src/gate/slot.rs:30`](../../nonos-boot-measure/src/gate/slot.rs#L30 "ACCEPTED")). Row SC-9 gives 78.0 to 78.3 provable bits for the deployed format 7 points and 100.39 for format 8 at its caps, against a target of 100, and is open ([`docs/release/0.9.4/security.md:32`](../release/0.9.4/security.md#L32 "SC-9")). These are classical soundness figures; no row in the tree states one against a quantum prover.
- **SC-9 lags the code.** The row says format 8 is not pinned, while `nonos-stark-enroll` makes format 8 proofs and its selftest requires them ([`nonos-stark-enroll/src/selftest_stark.rs:36-37`](../../nonos-stark-enroll/src/selftest_stark.rs#L36-L37 "Eight")).
- **The hybrid holds only as far as ML-DSA-65.** Row F-11 covers the guards of the ML-DSA-65 verifier and leaves EUF-CMA of either scheme out of scope; it is partial ([`docs/release/0.9.4/formal.md:19`](../release/0.9.4/formal.md#L19 "F-11")).
- **ML-KEM is not in the kernel.** No boot profile turns on an `mlkem` feature ([`Cargo.toml:1570-1575`](../../Cargo.toml#L1570-L1575 "mlkem768")).
- **The Mesh is a library.** No capsule uses `tide_mesh` ([`userland/tide_mesh/README.md:16`](../../userland/tide_mesh/README.md#L16 "capsule")), and MS-5, no Mesh traffic off the local link, is open ([`ai.md:109`](../release/0.9.4/ai.md#L109 "MS-5")).
- **Four comments describe the old capsule gate.** `against_root.rs` says the vendor root accepts only a v4 path-and-STARK trailer, `publisher_gate` says a publisher capsule needs one, and two feature notes in `Cargo.toml` still call a STARK proof fatal at spawn ([`Cargo.toml:409-410`](../../Cargo.toml#L409-L410 "STARK"), [`Cargo.toml:1597-1598`](../../Cargo.toml#L1597-L1598 "STARK"), [`src/security/capsule_attest/against_root.rs:17-25`](../../src/security/capsule_attest/against_root.rs#L17-L25 "vendor"), [`publisher_gate.rs:36-41`](../../src/kernel_core/process_spawn/capsule_spawn/runner/publisher_gate.rs#L36-L41 "attest_gate")). Both call `verify_against`, which in a release takes a v5 path and checks no proof ([`src/security/capsule_attest/path.rs:72-83`](../../src/security/capsule_attest/path.rs#L72-L83 "verify_v5")). This page follows the code.
- **The PQClean pin is a git object id.** `check-pqclean-pin.sh` hashes the vendored listing with `git hash-object` ([`nonos-ci/check-pqclean-pin.sh:46-49`](../../nonos-ci/check-pqclean-pin.sh#L46-L49 "hash-object")), and this repository uses the SHA-1 object format.

## Check it yourself

```sh
grep -n "GROUP_" userland/nonos_tls/src/ext_groups.rs
grep -rn "Secp256k1Eth" userland/capsule_keyring/src/server/handlers
grep -n "ACCEPTED" nonos-boot-measure/src/gate/slot.rs
git rev-parse --show-object-format
```

On this tree the last command printed `sha1`.
