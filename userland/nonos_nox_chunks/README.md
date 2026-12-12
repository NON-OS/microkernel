# nonos_nox_chunks

The fair delivery of Escrow as the plan defines it, shared by the OS side of the buyer,
the installer pin and the host tool of the seller (`marketplace-index
escrow-serve`), so the three cannot drift. `no_std`, alloc only; keccak comes
from the caller through marketplace_abi `Keccak`.

- Chunks (`chunk`, `chunk_count`): exactly 1024 bytes, the last zero-padded
  and hashed padded. Since padding hides the true length, contentLen is
  committed beside chunk_root.
- Leaves (`leaf`): keccak256(abi.encode(uint8 tree, uint64 i, bytes32 h)),
  tree 0 plain and 1 cipher.
- Trees (`root`, `proof`, `verify`): leaves in index order, pairs hashed
  sorted as the MerkleProof of OpenZeppelin does, the last node of an odd level
  promoted unpaired.
- Roots (`chunk_root`, `cipher_root`, `plain_hashes`, `root_of_hashes`).
- Cipher (`keystream_word`, `xor_chunk`, `key_commit`): word j of chunk i is
  keccak256(abi.encode(K, uint64 i, uint32 j)); the same XOR decrypts.
- The checks of the buyer: `check_offer` before funding (the hash list makes
  chunk_root for content_len, the ciphertext makes cipherRoot, no key
  needed); `open_delivery` once K is revealed (K against keyCommit, every
  decrypted chunk against its hash, else the first bad index); `dispute`
  builds dispute() arguments for that index.
- Deposit addresses (`deposit_address`, `create2`, `clone_initcode_hash`):
  CREATE2 by the escrow, salt orderId, of an EIP-1167 clone of the
  DepositForwarder; `create2` meets the examples of EIP-1014.
- The agent of the seller (`reveal_ok`, `may_send`, `Mine`): the plan step 4.
- The terms of the buyer (`buyer_terms`, `Sale`, `Buyer`): token NOX, refundTo
  behind refundCommit, a deadline in [now + ORDER_MIN_LEAD, now +
  MAX_DELIVERY - DELIVER_MARGIN]; a test shows the seller `reveal_ok`
  accepts what the buyer writes.
- The escrow calls as calldata (`fund`, `fund_from`, `release`, `refund`,
  `dispute_call`), each taken by settle_proto `kind_of` as its kind.
- Orders (`OrderTerms`, `order_id`, `refund_commit`): the fourteen-word
  terms tuple settle_proto names for fund(T), under ORDER_TAG and REFUND_TAG
  from nonos_nox_config.

Tests check each piece against an independent derivation: a recursive
reference tree, hand-built ABI words, and keccak from sha3.

`fuzz/` runs two targets, each corpus kept beside it. `readers` takes any
bytes as an offer, an escrow pin, a proof of work field, a sealed answer, a
vault wrap, a delivery or a dispute: each is read or refused, never a panic,
a record read writes back to its own bytes, and a dispute proves its chunk
under the roots of what it was given. `escrow` takes any content, key and
secrets through the whole sale: the sealed offer opens to itself and never
for another release, check_offer passes it, the key delivers the very
content, a wrong key and one flipped cipher byte are refused as such, and a
vault wrap opens for its own bounty and panel only.
