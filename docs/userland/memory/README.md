# Memory and the Vault

Memory (`userland/nonos_memory`) is the record store of what the person and the agents do on a NØNOS machine: each record is sealed with ChaCha20-Poly1305 under a random key of its own, kept in the partition of its label, recalled only from the labels the caller is granted, and forgotten by erasing the only copy of its key. The Vault (`userland/nonos_vault`) seals a named record to this machine in this boot state, under a key derived from the machine root the TPM produces; Memory keeps its key table as one Vault record, with a generation the TPM counter floor holds up. Both are `no_std` libraries with host proofs; no capsule, service or capability word serves Memory yet ([`userland/nonos_memory/src/lib.rs:38`](../../../userland/nonos_memory/src/lib.rs#L38 "no_std"), [`userland/nonos_vault/src/lib.rs:55`](../../../userland/nonos_vault/src/lib.rs#L55 "no_std")).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    tpm[TPM randomness]:::trusted
    store[Store: one key per record]:::ring3
    part[partition per label: sealed bytes and words]:::ring3
    table[KeyTable]:::ring3
    kroot[kernel: machine key bound to the caller]:::ring0
    vault[nonos_vault: memory.keys]:::trusted
    floor[TPM NV counter floor]:::trusted
    stale[table below the floor]:::refused
    amn[amnesic table]:::refused
    grant[kernel grant filter]:::ring0
    recall[Store::recall]:::ring3
    tpm -->|32-byte key, 12-byte nonce| store
    store -->|sealed record and its words| part
    store -->|record key| table
    kroot -->|root under ROOT_LABEL| vault
    table -->|seal_table at a generation| vault
    floor -->|open_table refuses| stale
    table -->|seal_table refuses| amn
    grant -->|granted labels| recall
    recall -->|reads only granted partitions| part
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

The arrow from the kernel grant filter to `Store::recall` is the design, not yet a call: the filter and the store are both on main, and nothing joins them (row M-2 below).

## What they guarantee

| Guarantee | How | Where |
|---|---|---|
| Records sealed one key each | `Store::remember` gives each text the next record id and the 32-byte key the caller hands in; the key is random, never derived, so erasing it erases something | [`store.rs:53`](../../../userland/nonos_memory/src/store.rs#L53 "remember"), [`lib.rs:21`](../../../userland/nonos_memory/src/lib.rs#L21 "random") |
| A record cannot be moved | The 28-byte header (magic, version, label, record id) is the associated data, so a record moved to another label or id fails its tag | [`record.rs:81`](../../../userland/nonos_memory/src/record.rs#L81 "aad") |
| Recall reads only granted labels | `Store::recall` picks the partitions of the granted labels before a word is looked up | [`recall.rs:41`](../../../userland/nonos_memory/src/recall.rs#L41 "recall") |
| Forgetting erases the key | `forget` and `forget_label` drop the only copy; the drop overwrites its 32 bytes | [`keys.rs:87`](../../../userland/nonos_memory/src/keys.rs#L87 "forget"), [`keys.rs:28`](../../../userland/nonos_memory/src/keys.rs#L28 "Drop") |
| An old key table does not come back | `open_table` refuses a table sealed below the TPM counter floor as `Stale` | [`sealed.rs:83`](../../../userland/nonos_memory/src/sealed.rs#L83 "floor") |
| An amnesic session leaves no key on disk | `seal_table` and `Store::image` refuse an amnesic table with `Amnesic` before a byte is encoded | [`sealed.rs:63`](../../../userland/nonos_memory/src/sealed.rs#L63 "is_amnesic"), [`image.rs:52`](../../../userland/nonos_memory/src/image.rs#L52 "is_amnesic") |
| A Vault record opens on this machine and boot state alone | The record key is HKDF-SHA256 of the machine root, which the TPM derives from its owner seed and the boot PCRs | [`nonos_vault/src/lib.rs:24`](../../../userland/nonos_vault/src/lib.rs#L24 "ChaCha20"), [`derive.rs:23`](../../../userland/nonos_vault/src/derive.rs#L23 "subkey") |
| The Vault root belongs to the caller | `ROOT_LABEL` starts with the kernel bound prefix, so the kernel derives over the label and the namespace hash of the caller | [`subkey.rs:47`](../../../userland/nonos_vault/src/subkey.rs#L47 "ROOT_LABEL"), [`bound_label.rs:115`](../../../src/security/tpm/machine_key/bound_label.rs#L115 "bound_label") |

The crates draw no randomness: the caller hands in key and nonce bytes from the TPM, and an all-zero key or nonce is refused as a dead source ([`keys.rs:69`](../../../userland/nonos_memory/src/keys.rs#L69 "NoEntropy"), [`nonos_vault/src/seal.rs:44`](../../../userland/nonos_vault/src/seal.rs#L44 "entropy")).

## The pages

| Page | For |
|---|---|
| [design.md](design.md) | How a record is written, sealed, labelled, recalled and forgotten; the key table under the TPM floor; the Vault root bound to the caller and the legacy root |
| [operations.md](operations.md) | Building and testing both crates, the API a developer calls, the error words, and the limits |

Related pages: the Mesh, which pairs two machines and keeps sealed backups on a peer, is [the Mesh](../tide/mesh.md); the wallet record the keyring seals is in [using the wallet](../../using/wallet.md); the machine key is in [measured boot and the TPM](../../security/measured-boot-and-tpm.md); the release note is [Memory, the vault and the Mesh](../../release/0.9.4-what-is-new/memory-and-mesh.md); the plan is [memory with walls](../../roadmap/memory.md) and [Vault and Harbour](../../roadmap/vault.md).

## Status in 0.9.4

Status words are copied from [ai.md](../../release/0.9.4/ai.md) (rows M-1 to M-6) and [0.9.4-gates-city.md](../../release/0.9.4-gates-city.md) (gates M1 to M6, V1 to V6), whose words are defined in [0.9.4-gates.md](../../release/0.9.4-gates.md): **built** is code on main with the gate not yet run, **open** is not started. No row here has passed.

| Row | What | Status |
|---|---|---|
| M-1 | everything the user does remembered, encrypted per record | built |
| M-2 | recall filtered by the grants of the kernel before ranking | open |
| M-3 | the filter proved in Lean over the code that runs | partial |
| M-4 | forgetting erases the key of the record | built |
| M-5 | amnesic mode: nothing persists after a session | built |
| M-6 | an injected instruction in recalled text cannot widen a grant | open |
| M1 to M6 | the Memory gates: recall under 100 ms on 8 GB, 1,000 adversarial recalls, disk scan after a forget, amnesic login, Lean over the extracted filter, prompt injection | open |
| V1 to V6 | the Vault gates: continuous history, encrypted backup, reminders, pseudonyms, pseudonymous publishing, secret scan | open |

The release row pages carry no V-* rows: the Vault has gates V1 to V6 alone, and the change of its root in 0.9.4 is recorded in the release note and in ledger row H-21 of [holes.md](../../security/holes.md) (fixed). The rows say what is missing: nothing writes to the store (no capture by the vault, the shell, the browser or the agents), nothing writes the image and the sealed table to a disk, no capsule reads and advances the TPM counter, no login marks a session amnesic, and the kernel filter has no caller and no recall system call ([ai.md](../../release/0.9.4/ai.md)).

## Check it yourself

```sh
cargo test --release --manifest-path userland/nonos_memory/Cargo.toml
cargo test --release --manifest-path userland/nonos_vault/Cargo.toml
```
