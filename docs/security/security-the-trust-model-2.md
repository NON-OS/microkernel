# Security: The trust model, continued

Part of [Security](README.md).

## The trust model, continued

Drivers are capsules too. A driver reaches its device only through the kernel
[broker](../overview/glossary-hardware-broker.md#broker), and a claimed device is moved into the
driver [IOMMU
domain](../overview/glossary-hardware-broker.md#iommu-domain) before it is
powered (`attach` in `src/hardware/broker/claim/claim.rs:37-41`). Where no
remapping unit is in service, that confinement does not exist, and the boot log
says so. [Capsule isolation](capsule-isolation.md) covers this.

The keys that protect data across boots come from the TPM. A [data
volume](../overview/glossary-claim-epoch.md#data-volume) formatted now has a
random key, stored only wrapped under a key the TPM gives a kernel the release
approved on this machine (`fresh` and `kek` in
[`src/fs/blockfs_volume/key_pick.rs:46-61`](../../src/fs/blockfs_volume/key_pick.rs#L46-L61 "fresh")). A volume formatted earlier, or on a
boot with no approval, opens with a key derived through `derive_for_kernel` and
never stored (`legacy` in [`src/fs/blockfs_volume/key_pick.rs:37-42`](../../src/fs/blockfs_volume/key_pick.rs#L37-L42 "legacy")). An
orderly shutdown or reboot goes through `terminate`, which wipes process memory,
kernel stacks, the key vault and the heap before handing the machine back to the
firmware, but leaves the data volume key and other kernel statics
(`src/security/zerostate/terminate.rs:39-43`). The desktop Power Off and the
installers' restart both go that way, through the power capsule
(`userland/capsule_power/src/off/mod.rs`, `userland/capsule_power/src/off/rule.rs`). [Device secrets and
keys](device-secrets-and-keys.md) lists what is kept, where, and for how long.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TD
    FW["UEFI firmware"] --> BL["NONOS bootloader"]
    BL --> K["kernel"]
    K --> C["capsules"]
    C --> G["Linux guests"]
    FW -.-> T["TPM PCRs"]
    BL -.-> T
```

Solid arrows show which code starts which. Dotted arrows show measurements going
into the TPM PCRs, which the kernel later uses to derive keys and to check the
bootloader.


## What each layer enforces

| Layer | What enforces it |
|---|---|
| Capsule admission | `verify_with_publisher_measured` checks the certificate binding, namespace, capability ceiling, signatures, payload hash, target triple and declared [endpoints](../overview/glossary-dma-pool.md#endpoint), in that order, then that the grant fits the manifest ([`src/security/capsule_manifest/verify/publisher.rs:32-58`](../../src/security/capsule_manifest/verify/publisher.rs#L32-L58 "verify_with_publisher_measured")) |
| System calls | `resolve` checks the MAC of the token, the boot it was minted in, the address space, the revocation epoch, then the call itself ([`src/syscall/contract/resolver/resolve.rs:34-46`](../../src/syscall/contract/resolver/resolve.rs#L34-L46 "resolve")) |
| IPC | `caller_satisfies_endpoint` refuses a send unless the sender holds every bit the endpoint requires ([`src/syscall/microkernel/ipc/send_caps.rs:40-67`](../../src/syscall/microkernel/ipc/send_caps.rs#L40-L67 "caller_satisfies_endpoint")) |
| Devices | `claim` refuses a device that a remapping unit in service could not confine ([`src/hardware/broker/claim/claim.rs:26-48`](../../src/hardware/broker/claim/claim.rs#L26-L48 "claim")) |
| Data at rest | `seal` encrypts each 512-byte sector of the data volume with ChaCha20-Poly1305, bound to its LBA ([`src/fs/cryptoblock/seal.rs:26-52`](../../src/fs/cryptoblock/seal.rs#L26-L52 "seal")); the [package store](../overview/glossary-linux-personality.md#package-store) beside it is written unencrypted |
| Shutdown | `zerostate_shutdown_wipe` quiesces devices, then wipes the data volume key, the key vault, DMA buffers, process memory, kernel stacks and the heap with the file system caches ([`src/security/hardening/memory_sanitization/shutdown_wipe.rs:31-36`](../../src/security/hardening/memory_sanitization/shutdown_wipe.rs#L31-L36 "zerostate_shutdown_wipe")) |

None of these defends against everything. [Protections and
limits](protections-and-limits.md) lists what NONOS addresses and what it does
not, each in one table.
