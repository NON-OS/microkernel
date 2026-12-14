# Memory and the Vault: design

A memory record is a text under a label, sealed with ChaCha20-Poly1305 under a random 32-byte key that exists once, in a `KeyTable`; recall ranks only the partitions of the labels the caller names, and forgetting drops the key. The key table reaches a disk only as one Vault record sealed under the machine root bound to the calling capsule, at a generation a TPM counter floor keeps from going back. This page follows a record from the call that writes it to the call that forgets it; the [README](README.md) has the figure and the status.

## Labels

A `Label` is a 64-bit number, the capability table entry of the kernel that covers the record (a project folder, a mail account, a browser profile), never one an application chose; a `RecordId` numbers a record within the store ([`label.rs:22`](../../../userland/nonos_memory/src/label.rs#L22 "Label"), [`label.rs:26`](../../../userland/nonos_memory/src/label.rs#L26 "RecordId")). The kernel grant set uses the same type, `Label = u64` ([`src/thought/grant/types.rs:23`](../../../src/thought/grant/types.rs#L23 "Label")). Nothing on main yet hands a label from the capability table to the store: the caller passes the number.

## Writing a record

`Store::remember(label, text, key, nonce)` takes the next record id, gives that record the key, seals the text and indexes its words in the partition of the label ([`store.rs:53`](../../../userland/nonos_memory/src/store.rs#L53 "remember")). If sealing fails the key is forgotten again, so a refused key or nonce keeps nothing ([`store.rs:60-71`](../../../userland/nonos_memory/src/store.rs#L60-L71 "RecordId")):

```rust
        let record = RecordId(self.next);
        let after = self.next.checked_add(1).ok_or(MemoryError::Exhausted)?;
        self.keys.insert(label, record, key)?;
        let mut blob = vec![0u8; text.len() + OVERHEAD];
        match seal(&self.keys, Header { label, record }, nonce, text, &mut blob) {
            Ok(n) => blob.truncate(n),
            Err(e) => {
                self.keys.forget(label, record);
                return Err(e);
            }
        }
        self.parts.entry(label).or_default().add(record, text, blob);
```

`KeyTable::insert` refuses an all-zero key as `NoEntropy` and a second key for a record that has one as `Duplicate`, and overwrites the bytes it was handed ([`keys.rs:62`](../../../userland/nonos_memory/src/keys.rs#L62 "insert"), [`keys.rs:74`](../../../userland/nonos_memory/src/keys.rs#L74 "Duplicate")). The id counter never reuses an id; when it runs out the store answers `Exhausted` ([`error.rs:48`](../../../userland/nonos_memory/src/error.rs#L48 "Exhausted")). The roadmap describes a record key derived from a label key ([memory.md](../../roadmap/memory.md)); the code takes a random key instead, since a key derived from one that is kept can be derived again and erasing it would make nothing unreadable ([`lib.rs:20-22`](../../../userland/nonos_memory/src/lib.rs#L20-L22 "derived")).

## The sealed record

A sealed record is a 28-byte header (`NONOSMEM`, version 1, three reserved zero bytes, label and record id little endian), the 12-byte nonce, the ciphertext and the 16-byte tag; [operations.md](operations.md#formats) has the byte table ([`record.rs:27-31`](../../../userland/nonos_memory/src/record.rs#L27-L31 "MAGIC")). The 28 header bytes are the associated data ([`record.rs:81`](../../../userland/nonos_memory/src/record.rs#L81 "aad")), so a record renamed to another label or id opens under neither key. `open` checks length, magic, version and the reserved bytes before any key is looked up, and a record with no key answers `NoKey` ([`record.rs:54-62`](../../../userland/nonos_memory/src/record.rs#L54-L62 "parse"), [`record.rs:92`](../../../userland/nonos_memory/src/record.rs#L92 "NoKey")).

## The word index

Each label has one `Part`: its sealed records and a map from word to the records that hold it ([`part.rs:35`](../../../userland/nonos_memory/src/part.rs#L35 "Part")). A word is a run of ASCII letters and digits, lower-cased, with bytes above ASCII kept inside the word; one letter alone is not a word ([`part.rs:28`](../../../userland/nonos_memory/src/part.rs#L28 "words")). The index lives in memory only: the image for a disk holds no word, and loading indexes the texts again as they open ([`image.rs:17-19`](../../../userland/nonos_memory/src/image.rs#L17-L19 "index")). There is no embedding index; the roadmap names one, the code has words alone.

## Recall

`Store::recall(granted, query, k)` builds the set of granted labels and reads only their partitions; the query words are looked up afterwards ([`recall.rs:41-51`](../../../userland/nonos_memory/src/recall.rs#L41-L51 "recall")):

```rust
        let query: BTreeSet<Vec<u8>> = words(query).collect();
        let labels: BTreeSet<Label> = granted.iter().copied().collect();
        let mut hits: Vec<Hit> = labels
            .iter()
            .filter_map(|l| Some((*l, self.parts.get(l)?)))
            .flat_map(|(label, part)| {
                let found = part.scores(&query).into_iter();
                found.map(move |(record, score)| Hit { label, record, score })
            })
            .collect();
```

A score is the number of query words a record holds; hits sort by score, then newer record first, and at most `k` return ([`part.rs:61`](../../../userland/nonos_memory/src/part.rs#L61 "scores"), [`recall.rs:52`](../../../userland/nonos_memory/src/recall.rs#L52 "sort_by")). A label not granted adds to no score, so over a thousand generated queries a store that also holds such a label answers exactly as one that never held it ([`tests/recall.rs`](../../../userland/nonos_memory/src/tests/recall.rs)).

The grant itself is checked in the kernel, by `src/thought/grant`: `check` allows `Recall(l)` only when the grants cover `l`, and `narrow` gives a forked thought only what both its parent and its request hold ([`check.rs:23-28`](../../../src/thought/grant/check.rs#L23-L28 "check"), [`narrow.rs:27`](../../../src/thought/grant/narrow.rs#L27 "narrow")):

```rust
pub fn check(g: &Grants, r: Request) -> Result<(), Refusal> {
    let ok = match r {
        Request::Open(l) | Request::Recall(l) => g.covers(l),
        Request::Tool(t) => t < 64 && (g.tools >> t) & 1 == 1,
        Request::Network => g.network,
    };
```

The kernel `recall` keeps the indices of records whose label is covered and counts the rest, with the query not an input ([`src/thought/grant/recall.rs:34`](../../../src/thought/grant/recall.rs#L34 "recall")); its Lean model is row F-15 of [formal.md](../../release/0.9.4/formal.md). The store takes `granted` as an argument and trusts it: until a recall system call passes it the labels of the kernel grants (row M-2, open), the wall is only as good as the caller.

## Forgetting

`KeyTable::forget` removes the key of one record and `forget_label` the partition of a label; the `Key` drop overwrites its bytes with volatile writes ([`keys.rs:87`](../../../userland/nonos_memory/src/keys.rs#L87 "forget"), [`keys.rs:97`](../../../userland/nonos_memory/src/keys.rs#L97 "forget_label"), [`wipe.rs:22`](../../../userland/nonos_memory/src/wipe.rs#L22 "wipe")). `Store::forget` also drops the sealed bytes and every index entry naming the record ([`store.rs:88`](../../../userland/nonos_memory/src/store.rs#L88 "forget"), [`part.rs:51`](../../../userland/nonos_memory/src/part.rs#L51 "remove")). A copy of the sealed bytes elsewhere stays, and opens under no key left: the tests try each remaining key on the AEAD directly ([`tests/forget.rs`](../../../userland/nonos_memory/src/tests/forget.rs)).

## Keeping it: the key table, the image and amnesic sessions

`seal_table` encodes the table (`NONOSMKT`, version 2, count, generation, then label, id and key per record, in order) and seals it as Vault record `memory.keys` under the machine root ([`encode.rs:34`](../../../userland/nonos_memory/src/encode.rs#L34 "encode"), [`sealed.rs:44`](../../../userland/nonos_memory/src/sealed.rs#L44 "TABLE_RECORD"), [`sealed.rs:57`](../../../userland/nonos_memory/src/sealed.rs#L57 "seal_table")). The Vault has no rollback guard, so an older sealed table would hand back a forgotten key; `open_table` takes a floor, the value of a TPM NV counter that only counts up, and refuses an older generation ([`sealed.rs:77-86`](../../../userland/nonos_memory/src/sealed.rs#L77-L86 "open_table")):

```rust
pub fn open_table(root: &[u8; 32], blob: &[u8], floor: u64) -> Result<Opened, MemoryError> {
    let mut plain = vec![0u8; blob.len()];
    let opened = nonos_vault::open(root, TABLE_RECORD, blob, &mut plain);
    let table = opened.map_err(MemoryError::Vault).and_then(|n| decode(&plain[..n]));
    wipe(&mut plain);
    let (keys, generation) = table?;
    if generation < floor {
        return Err(MemoryError::Stale { generation, floor });
    }
    Ok(Opened { keys, generation })
}
```

A forget runs in two steps, safe to stop between: seal the table at the counter plus one over the old one, then advance the counter; stopped between, the new table still opens and the caller advances the counter to the generation it returns ([`sealed.rs:23-31`](../../../userland/nonos_memory/src/sealed.rs#L23-L31 "Forgetting")). `decode` refuses records out of order, repeated, with an all-zero key or a wrong count, so one table has one encoding ([`encode.rs:48`](../../../userland/nonos_memory/src/encode.rs#L48 "decode")). No capsule reads or advances that counter yet.

`Store::image` writes the sealed records alone (`NONOSMST`, next id, count, length and bytes per record); `Store::load` opens them under a key table, leaves out a record with no key (forgotten), and refuses a changed, cut, reordered or repeated record, an id past the next one, and a key with no record ([`image.rs:51`](../../../userland/nonos_memory/src/image.rs#L51 "image"), [`image.rs:71`](../../../userland/nonos_memory/src/image.rs#L71 "load"), [`image.rs:107`](../../../userland/nonos_memory/src/image.rs#L107 "entries")). `KeyTable::amnesic` gives and erases keys as any table does; `seal_table`, `image` and `load` refuse it with `Amnesic`, so its keys live only in that value ([`keys.rs:50`](../../../userland/nonos_memory/src/keys.rs#L50 "amnesic"), [`sealed.rs:63-64`](../../../userland/nonos_memory/src/sealed.rs#L63-L64 "Amnesic")).

## The Vault root

A Vault record key is HKDF-SHA256 with a fixed salt, the machine root as input, and `nonos.vault.record.v1:` plus the record name (1 to 64 bytes) as info ([`derive.rs:23-44`](../../../userland/nonos_vault/src/derive.rs#L23-L44 "subkey"), [`subkey.rs:59`](../../../userland/nonos_vault/src/subkey.rs#L59 "INFO_PREFIX")). The record is `NONOSVLT`, version 2, name length, a reserved byte, nonce, ciphertext and tag, the header authenticated as read ([`blob.rs:47`](../../../userland/nonos_vault/src/blob.rs#L47 "header"), [`parse.rs:40`](../../../userland/nonos_vault/src/parse.rs#L40 "parse")). The caller fetches the root under `ROOT_LABEL`, `\x01nonos.vault.root.v2`, bound to its own namespace ([`subkey.rs:47`](../../../userland/nonos_vault/src/subkey.rs#L47 "ROOT_LABEL")); the salt keeps the old bytes so records sealed under the legacy root still open ([`subkey.rs:51-55`](../../../userland/nonos_vault/src/subkey.rs#L51-L55 "SALT")):

```rust
/// HKDF's extract salt. It was ROOT_LABEL's bytes before the root became
/// bound, and stays those bytes: a record's key is HKDF(salt, root, record),
/// so a record sealed before can still be opened with the legacy root, and
/// only the root, never the derivation, tells the two apart.
pub(crate) const SALT: &[u8] = b"nonos.vault.root.v1";
```

The first byte 1 is the kernel `BOUND_PREFIX`; for such a label the kernel appends BLAKE3 of the manifest namespace of the caller before the TPM derives, so two capsules naming `ROOT_LABEL` get different roots ([`bound_label.rs:37`](../../../src/security/tpm/machine_key/bound_label.rs#L37 "BOUND_PREFIX"), [`bound_label.rs:115`](../../../src/security/tpm/machine_key/bound_label.rs#L115 "bound_label")). `LEGACY_ROOT_LABEL`, `nonos.vault.root.v1`, is unbound and derived only for the keyring and the shield, to open a record sealed before and seal it again; every other caller is refused ([`subkey.rs:37`](../../../userland/nonos_vault/src/subkey.rs#L37 "LEGACY_ROOT_LABEL"), [`bound_label.rs:88`](../../../src/security/tpm/machine_key/bound_label.rs#L88 "nonos.vault.root.v1"), [`either.rs:55`](../../../userland/capsule_keyring/src/vault/either.rs#L55 "legacy_root")). This closed ledger row H-21 of [holes.md](../../security/holes.md).

## Limits

- The store trusts the `granted` list it is handed; no system call joins it to the kernel grants yet (M-2 open), and M-6, injection through recalled text, is open ([ai.md](../../release/0.9.4/ai.md)).
- Nothing writes records, the image or the sealed table to a disk, and no capsule reads or advances the TPM counter (M-1, M-4 built, not gated).
- A Vault record stops opening after a firmware, bootloader or kernel change, and the Vault alone does not stop rollback ([`nonos_vault/src/lib.rs:37-48`](../../../userland/nonos_vault/src/lib.rs#L37-L48 "rollback")). More in [operations.md](operations.md#limits).

## Check it yourself

```sh
cargo test --release --manifest-path userland/nonos_memory/Cargo.toml
cargo test --release --manifest-path userland/nonos_vault/Cargo.toml
cargo test --release --manifest-path userland/kernel_proofs/Cargo.toml thought_grant
cargo test --release --manifest-path userland/tpm_key_proofs/Cargo.toml vault_root
```
