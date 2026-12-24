# nonos_eth_proof

Ethereum state read from a proof instead of taken on the word of a node, for
`no_std` capsules. No syscalls, no allocation; the only dependency is
keccak-256 (`sha3`, no default features).

Given a root the caller already trusts, a Merkle Patricia proof is walked
node by node: each node must hash to the reference its parent holds, so a
node that sent the proof can refuse to answer but cannot change what the
answer says.

- `verify(root, key, proof)`: the value at a hashed key, or `None` where the
  proof shows the key absent (an empty branch slot, or a leaf or extension
  whose path leaves the key). Nodes under 32 bytes are read inline from
  their parent. Every node given must be used, and at most `MAX_NODES` (65)
  are taken ([`src/trie.rs`](src/trie.rs), [`src/node.rs`](src/node.rs)).
- `account(state_root, address, proof)`: nonce, balance, storage root and
  code hash; an absent address is the empty account
  ([`src/account.rs`](src/account.rs)).
- `storage(storage_root, slot, proof)`: the 32-byte word; an absent slot is
  zero. A stored zero, which Ethereum never writes, is refused.
- Under the empty root, no node or the one node `0x80` shows every key
  absent ([`src/trie.rs:45-48`](src/trie.rs#L45-L48 "EMPTY_ROOT")).
- `vyper_slot`, `nested_slot`, `slot_after` and `address_key`: the slot
  where Vyper 0.4 keeps a HashMap value or a struct member, so a proof can
  be asked for the right word ([`src/slots.rs:17-21`](src/slots.rs#L17-L21 "Vyper 0.4")).
- `keccak`, `EMPTY_ROOT` and the RLP readers `next`, `single` and
  `list_items` are public too ([`src/lib.rs:41-42`](src/lib.rs#L41-L42 "list_items")).
- RLP is read strictly, one encoding per value: short forms where they fit,
  no leading zero in a length, no single byte below 0x80 wrapped, nothing
  after the item ([`src/rlp.rs`](src/rlp.rs)).

A proof that fails is an error, never read as absent, so bad bytes cannot
hide a value.

## What it does not do

It checks a proof against a root; it does not say which root to trust.
The state root has to come from a block header that hashes to a block hash
the caller trusts. Choosing that block is the job of whoever links this
crate. `capsule_nox_settle` links it: it hashes block headers for their
state root ([`header_check.rs:21`](../capsule_nox_settle/src/chain/header_check.rs#L21 "nonos_eth_proof"))
and takes storage words only from proofs under a state root it holds
([`proof_check.rs:23`](../capsule_nox_settle/src/chain/proof_check.rs#L23 "nonos_eth_proof")).

## Tests

```sh
cargo test
cargo build --release -Zbuild-std=core --target ../x86_64-nonos-user.json
```

- [`tests/mainnet.rs`](tests/mainnet.rs): mainnet block 26,651,102 as a
  public node answered `eth_getProof`
  ([`tests/fixtures/mainnet_26651102.json`](tests/fixtures/mainnet_26651102.json)).
  The NOX proxy account is read from the state root, and its ERC-1967
  implementation slot holds `0x961d...d409`, the implementation
  `nonos_nox_config` pins. A slot never written is zero, and an address with
  nothing at it is the empty account, both by proof.
- [`tests/hostile.rs`](tests/hostile.rs): what a lying node can send.
  Every single byte changed in any node is refused; a node dropped, added
  or swapped is refused; the proof of one key gives no value for any key
  one nibble away; another root is refused; an over-long proof is refused
  before any hashing.
- [`tests/rlp.rs`](tests/rlp.rs): second encodings of the same value and
  lengths past the end are refused.
- [`tests/slots.rs`](tests/slots.rs): the slot helpers against the slots an
  EVM wrote for a Vyper 0.4.3 contract.
- [`tests/empty_trie.rs`](tests/empty_trie.rs): the two proofs of the empty
  trie, and `0x80` refused under any other root.

`cargo test` ran 26 host tests, all passed, on 2026-12-24.

Each check was confirmed to matter by removing it and seeing these tests
fail: the hash check, the every-node-used rule, the node cap and the path
match.

Fuzz: `cargo fuzz run eth_proof` in `fuzz/` feeds any root, key and nodes
to the checker; see [`fuzz/README.md`](fuzz/README.md). The corpus is kept
in `fuzz/corpus/eth_proof`.
