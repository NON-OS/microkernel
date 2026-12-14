# nonos_dev_listing

The Agora listing that `nonos dev publish` hands the market for an app built
on this machine: the entry and release documents `marketplace_abi` reads, and
the proposal the Terminal hands the key holder, checked strictly and sealed by
the developer key into the one-entry index the market reads
([`src/lib.rs:17`](src/lib.rs#L17 "release")). It is `no_std` and pure; the
signature is made by whoever holds the key and passed in
([`Cargo.toml`](Cargo.toml)). `capsule_terminal` builds proposals with it and
`capsule_keyring` checks and seals them; `nonos_dev_release_check`,
`devkey_proofs` and `demo_screen_proofs` also depend on it.

## What it holds

| Module | Role |
|---|---|
| [`parts`](src/parts.rs#L30 "TEXT_MAX") | what varies between two listings: name, digests, capabilities in manifest words, trailer hash, the four proof anchors, free text |
| [`fields`](src/fields.rs#L36 "APP_PREFIX") | the entry and its one release: id `community.` plus the name, BLAKE3-256 of the program and of the manifest |
| [`check`](src/check.rs#L27 "PROPOSAL_MAX") | the strict reading: one whole unsigned entry of the current schema, for this key, under `community.`, exactly the bytes a build here makes |
| [`seal`](src/seal.rs#L37 "OPERATOR_ID") | the proposal, the summary shown to the person, the key id, and the sealed index |

## What its tests prove

| File | Property | Cite |
|---|---|---|
| `tests/listing.rs` | the proposal reads back as the market decoder reads it; the key id is BLAKE3 of the public key | [listing](tests/listing.rs#L28 "the_proposal_reads_back_as_the_market_reads_it") |
| `tests/seal.rs` | a sealed index verifies under the developer key; nothing is signed for a refused proposal | [verify](tests/seal.rs#L46 "a_sealed_index_verifies_under_the_developer_key_twice"), [refused](tests/seal.rs#L107 "nothing_is_signed_for_a_refused_proposal") |
| `tests/seal.rs` | a proposal for another key or id, a signed or misshapen one, and truncated or oversize bytes are refused | [other key](tests/seal.rs#L70 "a_proposal_for_another_key_or_id_is_refused") |
| `tests/strict.rs` | a price or a payee is refused; an id other than the name is refused; proof anchors must be the four a build names | [price](tests/strict.rs#L53 "a_price_or_a_payee_is_refused"), [anchors](tests/strict.rs#L100 "proof_anchors_must_be_the_four_a_build_names") |
| `tests/strict.rs` | phrases no build writes, and text past its bound or not printable, are refused | [phrases](tests/strict.rs#L80 "phrases_no_build_writes_are_refused") |

The strict check means a scripted Terminal cannot slip a price, a payee or
another id under an app name the person approves.

## Run it

```sh
CARGO_TARGET_DIR=/tmp/t cargo test --offline --manifest-path userland/nonos_dev_listing/Cargo.toml
```

Run on 2026-12-14: 15 tests passed, 0 failed.

## Limits

It builds and checks documents; it holds no key and sends nothing. No Agora
contract is deployed.
The flow is in [build an app](../../docs/using/build-an-app.md).
