# The market feed

The Agora of the City is the NOX market: its stalls are listings, its bounty
board holds bounties and their rewards, its jury hall shows panels drawn and
verdicts, and the bond of a machine is the licence of its city to trade
(docs/roadmap/city.md and docs/roadmap/nox-agora.md). This page is how those
facts reach the City. Every one of them is read from the five work
contracts' logs and views, read-only. In development the chain is a local
anvil fork of mainnet (`nox/package/contracts/tools/devnet.sh`). Nothing
here writes to a chain.

Status. The readers are **built**: `settle_proto::market`, held to the
contracts' own logs by a fixture they write. **To build next:** the scan
that pages the logs from a node, and the City records below. Neither is
written yet.

## 1. Where each fact comes from

The contracts' addresses and their deployment blocks are the OS
deployment table (`nonos_nox_config`, `DEVNET` on the local fork). A feed
scans the logs of each contract from its deployment block onward, by address and
topic0, in pages (`settle_proto::log_pages`). It reads each log with
`Record::from_log`, which names the contract it is reading, because a
topic0 is one event only on the contract that declares it.

| Agora | Records | Contract |
|---|---|---|
| stalls | `Listed`, `Delisted`; `listingOf` (view 80) for the state of a stall now | settlement |
| sales | `Purchased` (its own reader), `OrderClosed`, `FeeTaken` | settlement |
| bounty board, work | `BountyPosted`, `BountyClosed` | settlement |
| bounty board, proofs | `ProofPosted`, `ProofWon`, `ProofUnmet` | proof bounty |
| jury hall | `JuryOpened`, `JuryDrawn`, `Verdict`, `JuryFailed`, `VerdictFinal` | jury |
| licences | `Registered`, `BondChanged`, `ExitRequested`, `Slashed`; `machineOf` (view 81) for a bond now | bond |

A stall seal and its capabilities are not on chain. Its seal is the
receipt the City is handed for the program, checked by
`nonos_receipt_check` (`receipt_chain.md`). Its capabilities are in the
the package manifest of listing, named by the listing `contentHash`.

## 2. The records

Each record is the fields of the event, in the order the contract declares them.
Amounts are wei of NOX, read as at most 128 bits; a log whose amount does
not fit is no record. Times are Unix seconds, and `draw_block` is a block
number. The Rust type is `settle_proto::market::Record`, and each field
there has the name below in snake case.

- **Listed**: listingId, machineId, kind, priceModel, price, payout.
- **Delisted**: listingId.
- **OrderClosed**: orderId, outcome.
- **BountyPosted**: bountyId, poster, reward, claimEnd, revealEnd.
- **BountyClosed**: bountyId, outcome, winner.
- **FeeTaken**: subject, fee, epoch.
- **JuryOpened**: juryId, subjectKind, subjectId, drawBlock.
- **JuryDrawn**: juryId, jurors[5].
- **Verdict**: juryId, outcome, majority.
- **JuryFailed**: juryId.
- **VerdictFinal**: juryId, outcome, reversed.
- **Registered**: machineId, operator, owner, release, amount.
- **Slashed**: machineId, reason, prover, amount.
- **ExitRequested**: machineId, withdrawableAt.
- **BondChanged**: machineId, bond, locked.
- **ProofPosted**: bountyId, poster, statement, reward, commitEnd,
  revealEnd.
- **ProofWon**: bountyId, machineId, proofHash.
- **ProofUnmet**: bountyId, reason.

The closed values are the contracts' own:
- a listing kind and price model, and an order and a bounty outcome
  (`NOX_WORK_V1.md` section 7);
- a subject kind and a slash reason (sections 6 and 9);
- the reason of an unmet proof bounty (`NOX_WORK_V1_2.md`).

## 3. What holds the readers to the contracts

- `nox/package/contracts/test/unit/MarketFeedFixture.t.sol` runs one market
  through all eighteen events and records their logs, as emitted, in
  `userland/settle_proto/tests/fixtures/market_logs.txt`. It fails when the
  committed file is not what the contracts emit now.
- `userland/settle_proto/tests/market.rs` reads every log in that file and
  writes it back with its own encoder, byte for byte. It also:
  - checks that every kind is seen;
  - pins each topic to keccak256 of its signature;
  - refuses a log a word or topic off, from another contract, or with a
    high byte.

## 4. For the City: the records, as the contracts revise the City proposal

The event log of the City proposed a `market` source, `0x09xx`, in
`abi/event_log.md` and `nonos_eventlog`, with five kinds. The contracts keep
its numbers and shape. They
change the fields to what the contracts hold, and name the source of
each field that is not on chain. A field with no source yet is written as
zeros or an empty text, never filled in.

Encoding is that of NEVL: integers little-endian, text a u16 length and then
UTF-8. Ids and hashes are 32 bytes, addresses 20.

**listing 0x0901.** One per listing, updated by `Listed`, `Delisted` and
`listingOf`. Fields:
- listing [32];
- machine [32], the bonded machine that lists it;
- kind u8: the values of the contract, 1 app, 2 skill pack, 3 model pack,
  4 service;
- price_model u8: 0 free, 1 paid, 2 per use, 3 escrowed;
- price u128;
- payout [20], the proposal "publisher";
- content [32], the listing `contentHash`;
- active u8;
- name text, receipt [32] and caps u64. These are not on chain. They are
  read from the package that `content` names: the name of its manifest and
  capability words, and its receipt as `nonos_receipt_check` passes it.
  Until the package of a listing is resolved, they are empty, zeros and 0.

**bounty 0x0902.** One per bounty of either board. Fields:
- bounty [32];
- board u8: 0 for the work bounties of the settlement, 1 for the proof bounty;
- reward u128;
- state u8: the contract, 1 open, 2 judging, 3 closed;
- outcome u8, once closed. For the settlement: 1 won, 2 unmet, 3 lapsed,
  4 void. For the proof bounty, 1 won, or `Unmet` reason plus 1;
- claims u8;
- winner [32], the winning machine, or zeros;
- title text. This is not on chain: the chain holds only the vault
  commitment, or the statement hash for a proof bounty. It comes from the agents'
  task graph when the bounty is its own, and is empty otherwise.

The proposal "taker" address does not exist: bounties are claimed by machines, up
to eight per bounty.

**jury 0x0903.** One per seat, from `JuryOpened`, `JuryDrawn`, the vote
logs, `Verdict`, `JuryFailed` and `VerdictFinal`. Fields:
- jury [32];
- subject [32];
- subject_kind u8: 1 bounty, 2 order, 3 score, 4 release, 5 proof;
- seat u8, 0 to 4;
- juror [32], a machine id;
- vote_state u8: 0 drawn, 1 committed, 2 revealed;
- vote u128, the revealed outcome bits (for a bounty, bit i means claim i
  passed);
- verdict u8: 0 pending, 1 decided, 2 final, 3 failed.

The proposal tests and passed counts are not on chain. Jurors run the hidden tests
off chain and commit only the outcome bits. Those counts are the agents'
`test_run` records, not this kind. The vote logs, `VoteCommitted` and
`VoteRevealed`, join the readers of the feed before this kind is written.

**settlement 0x0904.** One per paid order, from `Purchased` and
`OrderClosed`. Fields:
- order [32];
- listing [32];
- buyer [20];
- amount u128;
- escrowed u8;
- state u8: the OrderState of the contract, 1 held, 2 contested, 3 paid,
  4 refunded;
- tx [32], the hash of the fork transaction.

**bond 0x0905.** One per machine, from `Registered`, `BondChanged`,
`ExitRequested`, `Slashed` and `machineOf`. Fields:
- machine [32], a machine id, not an address;
- owner [20];
- bonded u128;
- locked u128;
- state u8: the Status of the contract, 1 active, 2 exiting, 3 closed,
  4 slashed.

**Who writes them.** `capsule_nox_settle`, which already holds the RPC
route and the deployment table, answers one more read-only operation. It
returns these bodies, a page at a time, from its scan of the logs from each
the deployment block of the contract. The writer of the City appends them to its NEVL log
with its own sequence and time, as it does every other kind. Nothing
reaches the kernel log.

**Who lands it.** Whoever lands first adds the kinds, with round-trip
tests, to `abi/event_log.md`, `event_log.toml` and `nonos_eventlog`.
`settle_proto::market` is the reader these records are built from (§2).
