# Glossary: Linux personality

Part of [Glossary](glossary.md).

## Linux personality

The capsule `capsule_linux`, `app.linux`, which runs unmodified x86_64 Linux
programs as guests and answers the Linux system calls the kernel hands it. It is
the only capsule that holds ForeignExec, and it runs a program from the store
only when the proof kept beside it verifies. Explained in [The Linux
personality](../userland/linux-personality.md). Code:
[`userland/capsule_linux/Capsule.mk:56`](../../userland/capsule_linux/Capsule.mk#L56 "CAPSULE_OPTIONAL_CAPS").

## Loader policy

The bootloader policy an image is built with, weakest first: `dev-qemu`,
`standard-qemu`, `standard` or `production`. Each build profile sets the weakest
it allows, `production` for hardened and airgapped, and `dev-qemu`, which
compiles in the development override, is never sealed for release. Explained in
[Profiles](../build/profiles.md#the-floors). Code: [`tools/nix/config.nix:106`](../../tools/nix/config.nix#L106 "loaders").

## Machine key

A 32-byte key the TPM derives on request as an HMAC over a label, under a
primary key whose policy binds PCRs 0, 4, 7 and 9. Nothing is stored: one
machine in one boot state gets the same key every time, and a firmware, Secure
Boot, loader or kernel change gives another. The data volume key and the key
that seals saved Wi-Fi networks are machine keys; a capsule holding Crypto asks
for one with `CryptoMachineKey` ([crypto.rs:36](../../src/syscall/contract/cap_table/crypto.rs#L36 "CryptoMachineKey")), under any label except those of the kernel itself, which
start with a zero byte. Explained in [Device secrets and
keys](../security/device-secrets-and-keys-sealing.md#the-machine-key). Code:
[`src/security/tpm/machine_key/mod.rs:50`](../../src/security/tpm/machine_key/mod.rs#L50 "derive"), [`src/security/tpm/machine_key/pcrs.rs:24`](../../src/security/tpm/machine_key/pcrs.rs#L24 "BOUND_PCRS"),
[`src/security/tpm/machine_key/kernel_label.rs:32`](../../src/security/tpm/machine_key/kernel_label.rs#L32 "KERNEL_PREFIX").

## Manifest

<a id="capsule-manifest"></a>The publisher-signed binary record, schema version 4 ([constants.rs:22](../../src/security/capsule_manifest/schema/constants.rs#L22 "MANIFEST_SCHEMA_VERSION")), that describes one capsule: its certificate id, namespace, version, target triple, the BLAKE3 hash of its ELF, its required and optional capabilities, up to 16 endpoints, up to 64 IPC peers and up to 4 publisher signatures ([constants.rs:31](../../src/security/capsule_manifest/schema/constants.rs#L31-L35 "MAX_ENDPOINTS")). `verify_with_publisher` checks it at every spawn, and a grant outside it is refused with `GrantOutsideManifest` ([caps.rs:40](../../src/security/capsule_manifest/verify/caps.rs#L40 "GrantOutsideManifest")). Explained in [Manifests and capabilities](../userland/manifests-and-capabilities.md). Code: [`src/security/capsule_manifest/schema/manifest.rs:33`](../../src/security/capsule_manifest/schema/manifest.rs#L33 "CapsuleManifest"), [`src/security/capsule_manifest/verify/mod.rs:33`](../../src/security/capsule_manifest/verify/mod.rs#L33 "verify_with_publisher").

## NONOS ID certificate

A publisher certificate, signed by the trust anchor with both Ed25519 and
ML-DSA-65. It binds the publisher NONOS ID to its public keys, the namespaces
it may publish under, its capability ceiling and the trust-anchor epoch it was
issued under. Explained in [Signing and publisher
keys](../userland/signing-and-publisher-keys.md). Code:
[`src/security/nonos_id_cert/schema/cert.rs:29`](../../src/security/nonos_id_cert/schema/cert.rs#L29 "NonosIdCertificate"),
[`src/security/nonos_id_cert/policy.rs:28`](../../src/security/nonos_id_cert/policy.rs#L28 "NONOS_PRODUCTION_POLICY").

## Nym mixnet

The Nym anonymity network, route value `NYM`, and the default network for the
browser, the Terminal and the wallet. A program reaches it through `net.socks5`,
and when the policy store does not answer, the route is read as Nym, never as
Direct ([choice.rs:65](../../userland/route_choice/src/choice.rs#L65 "Unread")). Explained in [Privacy networks](../using/privacy-network.md). Code:
[`userland/policy_proto/src/route.rs:27`](../../userland/policy_proto/src/route.rs#L27 "NYM"), [`userland/nonos_route_link/src/chosen.rs:30`](../../userland/nonos_route_link/src/chosen.rs#L30 "chosen").

## Package store

<a id="store"></a>The region of a NONOS disk from sector 256 up to the disk plan at sector 245,760, headed by the magic `NONOSTR1` ([container.rs:30](../../userland/nonos_disk_map/src/container.rs#L30 "STORE_MAGIC")). The seal fills it with what `tools/nix/store.json` declares, the Linux userland, demo capsules, sample media and wallpapers among them ([`tools/nonos_seal/store.py:56`](../../tools/nonos_seal/store.py#L56 "wanted")); on a boot that keeps data, the file store adds each file a program asks it to keep, the answers of setup and kept settings among them. It is written unencrypted, and a Linux package install is not added to it but held in memory until restart. Explained in [Storage drivers](../drivers/storage/README-disks.md#the-disk-layout). Code: [`userland/nonos_disk_map/src/places.rs:40`](../../userland/nonos_disk_map/src/places.rs#L40 "STORE_BASE_LBA"), [`userland/capsule_vfs/src/server/handlers/store_persist.rs:28`](../../userland/capsule_vfs/src/server/handlers/store_persist.rs#L28 "store_persist"), [`userland/capsule_linux/src/linux/install/place/mod.rs:17`](../../userland/capsule_linux/src/linux/install/place/mod.rs#L17 "Placing").

## PCR

A TPM platform configuration register. The firmware extends PCR 4 with each UEFI
application it starts, the loader extends PCR 9 once for the admitted kernel,
NONOS binds its machine keys to PCRs 0, 4, 7 and 9, and a quote covers PCRs 0,
1, 2, 4, 7, 8, 9 and 14 ([document_consts.rs:41](../../src/security/attest_doc/document_consts.rs#L41 "QUOTED_PCRS")). Explained in [Measured boot and the
TPM](../security/measured-boot-and-tpm.md#pcrs). Code:
[`src/security/tpm/machine_key/pcrs.rs:24`](../../src/security/tpm/machine_key/pcrs.rs#L24 "BOUND_PCRS"), [`src/security/tpm/boot_reads/pcr4.rs:31`](../../src/security/tpm/boot_reads/pcr4.rs#L31 "pcr4").
