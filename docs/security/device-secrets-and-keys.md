# Device secrets and keys

Where NONOS keeps secrets, what protects each one, what is lost at power off, and what an orderly shutdown wipes.

## The short version

- The keys that protect data across boots are derived from the [TPM](../overview/glossary-stark-proof.md#tpm) on demand and never stored ([`src/security/tpm/machine_key/derive.rs:44`](../../src/security/tpm/machine_key/derive.rs#L44 "derive")). The same machine in the same boot state gets the same key; any other machine or boot state gets a different one ([`BOUND_PCRS`](../../src/security/tpm/machine_key/pcrs.rs#L24 "BOUND_PCRS")).
- Key records in the keyring live in RAM and are gone at reboot. The wallet sealed records are the exception, and they open only on this machine.
- On an installed disk, the [data volume](../overview/glossary-claim-epoch.md#data-volume) is encrypted per sector. On a live boot it lives in RAM under a key made for that boot.
- The capsule store on the NONOS disk, the [package store](../overview/glossary-linux-personality.md#package-store), is not encrypted. A file persisted there is readable by anyone who holds the disk, unless the [capsule](../overview/glossary-boot-root-record.md#capsule) that wrote it sealed it first.
- An orderly shutdown or reboot wipes process memory, kernel stacks, the kernel key vault and its heap, but not the data volume key, the token MAC key or a live boot in-memory volume. The desktop Power Off and the installers' restart run it, through the power capsule (see [Wiped at shutdown and reboot](device-secrets-and-keys-storage.md#wiped-at-shutdown-and-reboot)). A panic wipes the kernel heap and powers off, but not process memory (`src/security/zerostate/panic_wipe.rs`). A forced power-off or a power cut wipes nothing.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    T["TPM"] --> MK["machine key"]
    T --> AP["approved keys"]
    AP --> DV["data volume key, wrapped"]
    MK --> VR["vault root"]
    MK --> W["saved Wi-Fi list"]
    VR --> R["sealed records"]
    RNG["RNG"] --> S["live boot volume key"]
    RNG --> TK["token MAC key"]
    RNG --> SK["Shield store key"]
```

The TPM produces the [machine key](../overview/glossary-linux-personality.md#machine-key), from which the vault root and the key for the saved Wi-Fi list come, and, under the approval of the release, the keys the random key of the data volume is wrapped under. The vault root in turn keys the sealed records of the keyring. The RNG produces the keys that live for one boot only: the live boot volume key, the token MAC key and the Shield store key.

## Parts

- [The machine key, the device secret, the keyring and sealed records](device-secrets-and-keys-sealing.md)
- [The data volume, the capsule store, RAM only and the wipe at shutdown](device-secrets-and-keys-storage.md)

## See also

- [Measured boot and the TPM](measured-boot-and-tpm.md)
- [Randomness and cryptography](randomness-and-cryptography.md)
- [Protections and limits](protections-and-limits.md)
- [Capsule isolation](capsule-isolation.md)
- [Wallet](../using/wallet.md)
- [Install to disk](../install/install-to-disk.md)
- [Update](../install/update.md)
