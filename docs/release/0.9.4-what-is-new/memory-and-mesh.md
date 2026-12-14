# Memory, the vault and the Mesh

Memory keeps what the user does as records sealed one key each, recalled only from labels a grant covers and forgotten by erasing the key. The Mesh pairs two machines on one local link so they can move a thought, split a model by layers and keep backups of each other. 0.9.4 adds both as libraries (`userland/nonos_memory`, `userland/tide_mesh`) with host proofs, and binds the root the Vault derives its keys from to the calling capsule. The engine side of a moved or split session is on [tide.md](tide.md); the grant filter of the kernel is on [agents.md](agents.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    kroot[kernel: bound machine root]:::ring0
    vault[nonos_vault]:::trusted
    store[Store: one key per record]:::ring3
    table[KeyTable sealed with a generation]:::trusted
    stale[older table below the TPM floor]:::refused
    recall[recall by granted label]:::ring3
    code[eight-digit console code]:::trusted
    pair[Pair: sealed frames each way]:::ring3
    door[packet not link-local, hop limit not 255]:::refused
    eng[Tide engine]:::ring3
    shelf[Shelf on the peer]:::ring3
    kroot -->|root per namespace| vault
    vault -->|seal_table| table
    store -->|record keys| table
    table -->|generation below floor| stale
    store -->|partitions of granted labels| recall
    code -->|one digit a round| pair
    pair -->|refused before read| door
    eng -->|session image, hidden states| pair
    pair -->|backup sealed by the owner| shelf
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

## New in 0.9.4

### Memory

- `Store::remember` gives each text the next record id and a key of its own, seals it with ChaCha20-Poly1305 and indexes its words in the partition of its label; a refused key or nonce keeps nothing. [`userland/nonos_memory/src/store.rs:53`](../../../userland/nonos_memory/src/store.rs#L53 "remember"), [`userland/nonos_memory/src/record.rs:67`](../../../userland/nonos_memory/src/record.rs#L67 "seal")
- `Store::recall` picks the partitions of the granted labels before a word is looked up, so a label not granted cannot change the answer. [`userland/nonos_memory/src/recall.rs:41`](../../../userland/nonos_memory/src/recall.rs#L41 "recall")
- Forgetting drops and overwrites the only copy of the record key (or of every key of a label); the sealed bytes and index entries go with it. [`userland/nonos_memory/src/keys.rs:87`](../../../userland/nonos_memory/src/keys.rs#L87 "forget")
- The key table is sealed to the machine as one Vault record with a generation, and `open_table` refuses a generation below the TPM counter floor, so a copy from before a forget no longer opens. [`userland/nonos_memory/src/sealed.rs:57`](../../../userland/nonos_memory/src/sealed.rs#L57 "seal_table"), [`userland/nonos_memory/src/sealed.rs:84`](../../../userland/nonos_memory/src/sealed.rs#L84 "Stale")
- An amnesic table gives and erases keys like any other, and `seal_table` refuses it before a byte is encoded. [`userland/nonos_memory/src/keys.rs:50`](../../../userland/nonos_memory/src/keys.rs#L50 "amnesic"), [`userland/nonos_memory/src/sealed.rs:64`](../../../userland/nonos_memory/src/sealed.rs#L64 "Amnesic")
- `Store::image` writes the sealed records alone, no key and no word; `Store::load` opens it only under the key table and refuses a changed, cut, reordered or repeated record and a key with no record. [`userland/nonos_memory/src/image.rs:51`](../../../userland/nonos_memory/src/image.rs#L51 "image"), [`userland/nonos_memory/src/image.rs:71`](../../../userland/nonos_memory/src/image.rs#L71 "load")

### The Mesh

- Pairing: one machine shows an eight-digit code and the user types it on the other; after an X-Wing exchange each digit is proved in its own round under the exchanged key, so a machine in the middle learns one digit and gets no pair. [`userland/tide_mesh/src/code.rs:29`](../../../userland/tide_mesh/src/code.rs#L29 "Code"), [`userland/tide_mesh/src/keys.rs:40`](../../../userland/tide_mesh/src/keys.rs#L40 "keys"), [`userland/tide_mesh/src/commit.rs:32`](../../../userland/tide_mesh/src/commit.rs#L32 "commit")
- Every packet must come from a link-local address with hop limit 255 before it is read, and the door of a pair admits the other machine alone. [`userland/tide_mesh/src/link.rs:27`](../../../userland/tide_mesh/src/link.rs#L27 "HOPS"), [`userland/tide_mesh/src/link.rs:59`](../../../userland/tide_mesh/src/link.rs#L59 "admit")
- A thought moves: the image `Engine::depart` makes crosses in sealed frames and is gathered for `Engine::arrive`; a changed, lost or rerouted frame moves nothing. [`userland/tide_mesh/src/carry.rs:40`](../../../userland/tide_mesh/src/carry.rs#L40 "carry"), [`userland/tide_mesh/src/carry.rs:64`](../../../userland/tide_mesh/src/carry.rs#L64 "Gather")
- A model splits by layers: each machine measures its layer time and the layers its free bytes hold, `split` puts as many layers on the faster one as it has room for, and the hidden states cross as their bits. [`userland/tide_mesh/src/split.rs:37`](../../../userland/tide_mesh/src/split.rs#L37 "split"), [`userland/tide_mesh/src/states.rs:33`](../../../userland/tide_mesh/src/states.rs#L33 "send_states"), [`userland/tide_engine/src/engine/split.rs:35`](../../../userland/tide_engine/src/engine/split.rs#L35 "Split"), [`userland/tide_engine/src/engine/measure.rs:64`](../../../userland/tide_engine/src/engine/measure.rs#L64 "room")
- Backups: the owner seals a backup under a key the peer never holds, bound to its name and turn; the peer keeps it on a `Shelf` within a room, answers with its SHA-256 and gives it back by name. [`userland/tide_mesh/src/backup.rs:41`](../../../userland/tide_mesh/src/backup.rs#L41 "seal_backup"), [`userland/tide_mesh/src/lend.rs:43`](../../../userland/tide_mesh/src/lend.rs#L43 "lend"), [`userland/tide_mesh/src/shelf.rs:34`](../../../userland/tide_mesh/src/shelf.rs#L34 "Shelf")

## Changed

### Vault

- Records are sealed under a root bound to the calling capsule: `ROOT_LABEL` is now `\x01nonos.vault.root.v2`, which the kernel derives over the label and the namespace hash of the caller, so two capsules naming it get different keys. [`userland/nonos_vault/src/subkey.rs:47`](../../../userland/nonos_vault/src/subkey.rs#L47 "ROOT_LABEL")
- The retired unbound root stays as `LEGACY_ROOT_LABEL` only to open old records and seal them again, and the HKDF salt keeps its old bytes so those records still open. [`userland/nonos_vault/src/subkey.rs:37`](../../../userland/nonos_vault/src/subkey.rs#L37 "LEGACY_ROOT_LABEL"), [`userland/nonos_vault/src/subkey.rs:55`](../../../userland/nonos_vault/src/subkey.rs#L55 "SALT")
- The rollback floor the Vault documents is now the protected NV pair at 0x01000022 and 0x01000023; the old index at 0x01000020 is read only to carry its floor across. [`userland/nonos_vault/src/lib.rs:45`](../../../userland/nonos_vault/src/lib.rs#L45 "0x01000022")

`nonos_memory` and `tide_mesh` did not exist at 0.9.3.5.

## Status and limits

From [ai.md](../0.9.4/ai.md) and [0.9.4-gates.md](../0.9.4-gates.md). No row here has passed.

- M-1, M-4, M-5: built. Nothing writes to the store yet (no capture by the vault, shell, browser or agents), nothing writes the image and sealed table to a disk, no capsule reads and advances the TPM counter, and no login marks a session amnesic.
- M-2: open (no kernel caller of the grant filter, no recall system call). M-3: partial (proved in Lean; no kernel caller of `recall`). M-6: open.
- MS-1, MS-2, MS-3, MS-4: built, as libraries with host proofs. No transport over a NIC, no console prompt, no capsule uses `tide_mesh`, and nothing has run on two booted machines. MS-5: open.
- Gates M1 to M6, V1 to V6 and MS1 to MS5: open.

## Check it yourself

```sh
cargo test --release --manifest-path userland/nonos_memory/Cargo.toml
cargo test --release --manifest-path userland/tide_mesh/Cargo.toml
cargo test --release --manifest-path userland/nonos_vault/Cargo.toml
cargo test --release --manifest-path userland/tide_engine_proofs/Cargo.toml -- mesh_
```
