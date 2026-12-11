# The market feed

The market feed is the set of readers that turn the work contracts' logs
into records: listings, sales, bounties, juries and machine bonds. It is
`settle_proto::market`. It only reads; nothing in it writes to a chain. No
component outside `settle_proto` calls it, and no NEVL kind carries its
records.

## 1. Where each record comes from

A log is read with `Record::from_log(from, topics, data)`, where `from`
names the contract (`Bond`, `Settlement`, `Jury` or `ProofBounty`), because a
topic0 is one event only on the contract that declares it. Logs are paged by
address and topic0 with `settle_proto::log_pages`, from the contract
deployment block in `nonos_nox_config`.

| Records | Contract |
|---|---|
| `Listed`, `Delisted`, `OrderClosed`, `FeeTaken`, `BountyPosted`, `BountyClosed` | NoxWorkSettlement |
| `JuryOpened`, `JuryDrawn`, `Verdict`, `JuryFailed`, `VerdictFinal` | NoxJury |
| `Registered`, `Slashed`, `ExitRequested`, `BondChanged` | NoxMachineBond |
| `ProofPosted`, `ProofWon`, `ProofUnmet` (events `Posted`, `Won`, `Unmet`) | NoxProofBounty, Solidity reference only |

`Purchased` and `ChannelOpened` have readers of their own
(`settle_proto/src/purchased.rs`, `opened_log.rs`). The state of a listing now is
`listingOf` (view 80); a bond is `machineOf` (view 81).

## 2. The records

Each record is the fields of the event in the order the reader signature
declares them (`settle_proto/src/market/topics.rs`). Amounts are wei of
NOX, read as at most 128 bits; a log whose amount does not fit, or with a
topic or data word more or fewer than its event has, or a narrow field with
high bytes set, is no record. The Rust type is `settle_proto::market::Record`,
with each field below in snake case.

- `Listed`: listingId, machineId, kind, priceModel, price, payout.
- `Delisted`: listingId.
- `OrderClosed`: orderId, outcome.
- `BountyPosted`: bountyId, poster, reward, claimEnd, revealEnd.
- `BountyClosed`: bountyId, outcome, winner.
- `FeeTaken`: subject, fee, epoch.
- `JuryOpened`: juryId, subjectKind, subjectId, drawBlock.
- `JuryDrawn`: juryId, jurors[5].
- `Verdict`: juryId, outcome, majority.
- `JuryFailed`: juryId.
- `VerdictFinal`: juryId, outcome, reversed.
- `Registered`: machineId, operator, owner, release, amount.
- `Slashed`: machineId, reason, prover, amount.
- `ExitRequested`: machineId, withdrawableAt.
- `BondChanged`: machineId, bond, locked.
- `ProofPosted`: bountyId, poster, statement, reward, commitEnd, revealEnd.
- `ProofWon`: bountyId, machineId, proofHash.
- `ProofUnmet`: bountyId, reason.

The closed values (listing kind and price model, order and bounty outcomes,
subject kinds, slash reasons) are listed in
[NOX_WORK_V1_SETTLE_CALLS.md](NOX_WORK_V1_SETTLE_CALLS.md) and
[NOX_WORK_V1_CALLS.md](NOX_WORK_V1_CALLS.md).

`FeeTaken` `epoch` is a `uint256`, read as at most 64 bits. `Slashed`
indexes `machineId` and `prover`, not `reason`: three topics and two data
words, `reason` then `amount`.

## 3. What holds the readers to the contracts

- `nox/package/contracts/test/unit/MarketFeedFixture.t.sol` runs one market
  through all eighteen events of the Solidity reference and records their
  logs in `userland/settle_proto/tests/fixtures/market_logs.txt`, `FeeTaken`
  and `Slashed` rewritten in the layout of the Vyper set. It fails when the
  committed file is not what those contracts emit.
- `userland/settle_proto/tests/market.rs` reads every log in that file and
  writes it back with its own encoder, byte for byte. It also checks that
  every kind is seen, pins each topic to keccak256 of its signature, checks
  each log has one topic per indexed parameter of `market::SIGNATURES`, and
  refuses a log a word or topic off, from another contract, or with a high
  byte.
- `nox/vyper/tests/test_os_abi.py` compiles the Vyper set and requires each
  of the fifteen settlement, jury and bond events in `market::SIGNATURES`
  to be an event of the contract whose reader takes it, with the same
  signature, topic0 and indexed parameters.
