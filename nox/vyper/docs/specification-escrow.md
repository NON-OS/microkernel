# Chunk escrow

This page specifies `NoxChunkEscrow` and `NoxDepositForwarder`. The rules common to every
contract, and the deployment order, are in
[`specification.md`](specification.md).

## NoxChunkEscrow

Purpose: encrypted package escrow with chunk disputes and refunds, over
the settlement ledger (`settle_ledger.vy`, `settle_pools.vy`) and the fee
split (`fee_split.vy`); `formal/Formal/Nox/Escrow.lean`,
`EscrowInv.lean`, `EscrowRun.lean`. It serves the Escrow slot of the OS.

An order is its terms, the fourteen-word `OrderTerms` tuple of
`userland/settle_proto/src/kinds.rs` (listing, release and bond ids,
payee, token, amount, delivery deadline, dispute window, chunk root,
content length, cipher root, key commitment, refund commitment, salt). Its
id is `keccak256(abi_encode(ORDER_TAG, chainid, escrow, terms))`, so
every call takes the terms and no terms are stored. The refund address is
committed as `keccak256(abi_encode(REFUND_TAG, refundTo, refundSalt))`.

State: per order its state, funding and delivery times, amount and the
delivered key; the ledger credit, held, pools and weights. Immutables:
token, team, genesis, cap start and ceiling, forwarder,
`FORWARDER_INITCODE_HASH`. Order states: 0 none, 1 funded, 2 delivered, 3
disputed, 4 released, 5 refunded.

| Function | Caller | Effect |
|---|---|---|
| `fund(terms) -> bytes32` | anyone | Requires the token to be NOX, a nonzero amount and payee, `disputeWindow == DISPUTE_WINDOW`, `now <= deliveryDeadline <= now + MAX_DELIVERY`, a new order and room under the cap; holds and pulls the amount. |
| `fundFrom(terms, amount) -> bytes32` | anyone | The same with `amount` equal to the terms' amount, pulled from the deposit address of the order, whose clone is deployed first if it has none. NOX beyond the amount stays at the address. |
| `deliver(terms, key)` | the terms' payee | For a funded order, up to its deadline, with `keccak256(key) == keyCommit`: stores the key, starts the dispute window, emits `Delivered(orderId, key)`. |
| `dispute(terms, i, c, plainHash, cipherProof, leafProof)` | anyone | Inside the window, proves chunk `i` bad (below); the order becomes disputed. |
| `release(terms)` | anyone | After the window, settles the order: the payee is credited the amount less the fee, the team its part, and both pools their parts weighted to the payee. |
| `refund(terms, refundTo, refundSalt)` | anyone | With the opening of the refund commitment: a disputed order, or a funded order past its deadline, is credited whole to `refundTo`; then NOX at the deposit address is swept to the same credit. Refused for a delivered order and, before its deadline, for a funded or never funded one. |
| `withdrawCredit(to)` | credit holder | Sends all of the credit of the caller. |
| `claim_pool(pool, epoch, to)`, `roll_pool(pool, epoch)` | weighted account, anyone | As in the settlement. |

A chunk is proven bad when its 1024-byte cipher chunk leaf
`keccak256(abi_encode(uint8 1, uint64 i, keccak256(c)))` is under
`cipherRoot` by `cipherProof`, the leaf `keccak256(abi_encode(uint8 0,
uint64 i, plainHash))` is under `chunkRoot` by `leafProof` (pairs hashed
sorted), `i * 1024 < contentLen`, and `c` XOR the keystream words
`keccak256(abi_encode(key, uint64 i, uint32 j))` does not hash to
`plainHash` (`nox/vyper/src/escrow_chunk.vy`).

The deposit address of an order is `CREATE2(escrow, orderId,
FORWARDER_INITCODE_HASH)`, where the hash is of Vyper
`create_minimal_proxy_to` initcode for the forwarder:
`602d3d8160093d39f3 363d3d373d3d3d363d73 <forwarder> 5af43d82803e903d91602b57fd5bf3`.

Views: `orderOf` (state, funded amount, extra, funding time, delivery
time; extra is always zero), `keyOf`, `orderId`, `depositAddress`,
`MAX_DELIVERY`, `DISPUTE_WINDOW`, `feeBps`, `eip712Domain` ("NONOS
Escrow", version 1; the escrow verifies no signature), `forwarder`,
`FORWARDER_INITCODE_HASH`, and the ledger and pools' getters.

Events: `Funded`, `Delivered`, `Disputed`, `Released`, `Refunded`,
`Swept`, `CreditWithdrawn`, and the ledger and pools' `FeeTaken`,
`PoolClaimed`, `PoolRolled`.

Reverts: `"forwarder code"`, `"not paired"`, `"zero address"`, `"bad
cap"`, `"wrong token"`, `"zero amount"`, `"wrong window"`, `"bad
deadline"`, `"order exists"`, `"over cap"`, `"wrong amount"`, `"deposit
address"`, `"not payee"`, `"wrong state"`, `"too late"`, `"too early"`,
`"wrong key"`, `"not a chunk"`, `"no such chunk"`, `"not the cipher"`,
`"not the listing"`, `"chunk is good"`, `"not refundTo"`, `"nothing to
refund"`, `"nothing to withdraw"`, the pools' reasons, and `nox_flow`
reasons.

| Constant | Value |
|---|---|
| `MAX_DELIVERY` | 604,800 s |
| `DISPUTE_WINDOW` | 259,200 s |
| chunk | 1024 bytes |
| Merkle path | at most 40 nodes |
| fee | 1000 basis points, `fee_split.vy` |

## NoxDepositForwarder

Purpose: the code behind every deposit address of `NoxChunkEscrow`
(`formal/Formal/Nox/Forwarder.lean`). The escrow deploys an EIP-1167
clone of it by CREATE2 with the order id as salt.

State: none. Immutable: `escrow`.

| Function | Caller | Effect |
|---|---|---|
| `allow(token, amount)` | escrow | Approves the escrow for exactly `amount` of `token` from this address. |

Views: `escrow`. Events: none. Reverts: `"zero address"`, `"not
escrow"`, `"approve failed"`.
