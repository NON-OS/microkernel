# thought

`src/thought/` holds two pure rules for the thought, a running model treated as a kernel object ([roadmap](../roadmap/thought.md)). The KV page rule says which physical page backs each logical page of the working memory of a thought, and guarantees that a fork copies no byte and that no thought ever sees the write of another. The grant filter says what a thought may reach, and guarantees that a forked thought never holds more than its parent and that recall keeps only records under a granted label ([`src/thought/mod.rs:17`](../../src/thought/mod.rs#L17 "thought")).

Both rules are in the tree, not yet gated. No kernel path calls them yet: the module is declared in [`src/lib.rs:102`](../../src/lib.rs#L102 "thought") and nothing else under `src/` names it. There is no `thought_*` system call, no scheduler integration and no sleep to NVMe.

## The page rule

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    parent["parent Kv"] -->|fork: share count plus one| child["child Kv"]
    child -->|write to a page held alone| inplace["Write::InPlace"]
    child -->|write to a shared page| copy["Write::Copy from to"]
    copy -->|takes a page| pool["Pool free list"]
    child -->|release: count minus one| pool
    child -->|fork past MAX_SHARE| shared["KvError::Shared"]
    copy -->|no free page| full["KvError::Full"]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef trusted fill:#f1ecf8,stroke:#6a4fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class parent,child,inplace,copy,pool ring0
    class shared,full refused
```

A `Pool` holds one `u16` share count per physical page and a free list that fills from page 0 ([`src/thought/kv/types.rs:31`](../../src/thought/kv/types.rs#L31 "Pool")). A `Kv` is the list of physical pages behind the logical pages of one thought, and holds one share of each; only the rule itself makes one, so every page a `Kv` names is in the pool ([`src/thought/kv/types.rs:61`](../../src/thought/kv/types.rs#L61 "Kv")).

- `fork` gives the child a share of every page of the parent, allocates nothing and copies nothing ([`src/thought/kv/fork.rs:26`](../../src/thought/kv/fork.rs#L26 "fork")).
- `write` prepares logical page `i` for a write. A page the thought holds alone is written in place. A shared page is replaced in this thought by a fresh page, and the caller copies `from` into `to` before writing ([`src/thought/kv/write.rs:42`](../../src/thought/kv/write.rs#L42 "write")).
- `append` adds a fresh page held by the thought alone ([`src/thought/kv/write.rs:57`](../../src/thought/kv/write.rs#L57 "append")).
- `release` gives back every share; a page whose count reaches 0 returns to the free list ([`src/thought/kv/free.rs:23`](../../src/thought/kv/free.rs#L23 "release")).

The isolation invariant is enforced in `write`: a shared page is never written in place ([`src/thought/kv/write.rs:42-53`](../../src/thought/kv/write.rs#L42-L53 "write")).

```rust
pub fn write(pool: &mut Pool, kv: &mut Kv, i: usize) -> Result<Write, KvError> {
    if i >= kv.pages.len() {
        return Err(KvError::Past);
    }
    let p = kv.pages[i];
    if pool.shares(p) <= 1 {
        return Ok(Write::InPlace(p));
    }
    let q = take(pool).ok_or(KvError::Full)?;
    pool.refs[p as usize] -= 1;
    kv.pages[i] = q;
    Ok(Write::Copy { from: p, to: q })
}
```

Failure paths change nothing. `fork` checks every page against `MAX_SHARE` (65,535) before it touches a count, and refuses with `Shared` rather than wrap ([`src/thought/kv/fork.rs:30`](../../src/thought/kv/fork.rs#L30 "Shared"), [`src/thought/kv/types.rs:27`](../../src/thought/kv/types.rs#L27 "MAX_SHARE")). An empty pool gives `Full`; a logical page past the end gives `Past` ([`src/thought/kv/types.rs:76`](../../src/thought/kv/types.rs#L76 "KvError")). The rule takes no lock and allocates nothing beyond the page list of a thought, so a caller must hold the pool under its own lock ([`src/thought/kv/mod.rs:17`](../../src/thought/kv/mod.rs#L17 "pages")).

## The grant filter

`Grants` holds a sorted, duplicate-free list of labels, a 64-bit tool mask and a network flag; `Grants::NONE` holds nothing, and only `Grants::new` and `narrow` build one, so the sort order always holds ([`src/thought/grant/types.rs:28`](../../src/thought/grant/types.rs#L28 "Grants"), [`src/thought/grant/types.rs:42`](../../src/thought/grant/types.rs#L42 "new")). A label is the capability that covers a folder, a mail account, a browser profile or a note, and every memory record taken from it.

- `check` answers one `Request` (open, recall, tool or network). A refusal carries the request so it can be recorded; a tool number past 63 names no bit and is refused ([`src/thought/grant/check.rs:26`](../../src/thought/grant/check.rs#L26 "Tool")).
- `narrow` builds the grants of a child as the intersection of what the parent holds and what was asked: labels in both, tools in both, the network only if both have it. The result is covered by the parent whatever is asked ([`src/thought/grant/narrow.rs:27`](../../src/thought/grant/narrow.rs#L27 "narrow")).
- `recall` keeps, by index, only the records whose label is granted, and counts the rest. The query is not an input, so no wording of it reaches a record under another label ([`src/thought/grant/recall.rs:34`](../../src/thought/grant/recall.rs#L34 "recall")).

## Interfaces

| Item | Where | Returns |
|---|---|---|
| `fork(pool, parent)` | [`kv/fork.rs:26`](../../src/thought/kv/fork.rs#L26 "fork") | `Result<Kv, KvError>` |
| `write(pool, kv, i)` | [`kv/write.rs:42`](../../src/thought/kv/write.rs#L42 "write") | `Write::InPlace` or `Write::Copy { from, to }` |
| `append(pool, kv)` | [`kv/write.rs:57`](../../src/thought/kv/write.rs#L57 "append") | the new `PageId` |
| `release(pool, kv)` | [`kv/free.rs:23`](../../src/thought/kv/free.rs#L23 "release") | nothing; consumes the `Kv` |
| `check(g, r)` | [`grant/check.rs:23`](../../src/thought/grant/check.rs#L23 "check") | `Result<(), Refusal>` |
| `narrow(parent, asked)` | [`grant/narrow.rs:27`](../../src/thought/grant/narrow.rs#L27 "narrow") | `Grants` |
| `recall(g, labels)` | [`grant/recall.rs:34`](../../src/thought/grant/recall.rs#L34 "recall") | `Recalled { kept, refused }` |

The seven rule files are listed for extraction in [`verification/extraction/modules.json:478`](../../verification/extraction/modules.json#L478 "thought"). The Lean model of the page rule is [`formal/Formal/Thought/Kv.lean`](../../formal/Formal/Thought/Kv.lean), with `write_isolated` in [`formal/Formal/Thought/KvRun.lean:51`](../../formal/Formal/Thought/KvRun.lean#L51 "write_isolated"); grant monotonicity is `check_narrow` in [`formal/Formal/Thought/Grant.lean:58`](../../formal/Formal/Thought/Grant.lean#L58 "check_narrow").

## Limits

- Nothing in the kernel calls either rule; no system call, scheduler wave, sleep, move, seal or replay exists ([roadmap](../roadmap/thought.md)).
- A `Write::Copy` names the copy; the rule does not copy bytes. The caller must copy before writing.
- Release rows TH1 to TH6 are open, including TH6, the Lean proof of fork isolation and grant monotonicity over the extracted code ([gates](../release/0.9.4-gates-ai.md)).

## Check it yourself

The host tests include the rule files whole ([`userland/kernel_proofs/src/thought_kv/mod.rs:20`](../../userland/kernel_proofs/src/thought_kv/mod.rs#L20 "kv_rule")). On 2026-12-14 this ran 10 tests, 10 passed:

```sh
cargo test --manifest-path userland/kernel_proofs/Cargo.toml thought
```
