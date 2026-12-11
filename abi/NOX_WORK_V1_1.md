# NOX work payment ABI, version 1.1 (additive)

Status: DRAFT. Version 1 (`abi/NOX_WORK_V1.md`) is frozen. This page lists
only what the built contracts add to it. Nothing in version 1 changes
meaning or encoding: every version-1 call, event, id and typed struct keeps
its exact form.

## Public additions

NoxMachineBond:

    struct Posture { bytes32 registryRoot; uint8 dmaVendor; bool dmaEnforcing;
                     uint32 unconfinedGrants; uint32 identityDevices; }
    registerBound(Registration r, Posture p, bytes quoteInfo, bytes32 sigR,
                  bytes32 sigS, bytes32[] enrolProof, uint256 amount)
                  -> bytes32 machineId                       [0x27ca3f77]
    reattestBound(bytes32 machineId, bytes32 release, uint64 refBlock,
                  Posture p, bytes quoteInfo, bytes32 sigR, bytes32 sigS)
                                                             [0x911b1a07]
    PostureAttested(bytes32 indexed machineId, uint32 attestation,
                    bytes32 registryRoot, uint8 dmaVendor, bool dmaEnforcing,
                    uint32 unconfinedGrants, uint32 identityDevices)

These take the quote a NØNOS kernel actually signs. Its extraData is
BLAKE3 of the nonce, the capsule registry root and the DMA posture
(spec/TPM-QUOTE.md, "Two forms of extraData"). The version-1 `register`
cannot accept that quote, because it requires the raw nonce, so
`registerBound` is how a NØNOS machine registers. settle_proto kind 27
admits both.

    claimRewards(bytes32 machineId)          [anyone; credits the owner of the machine]
    pendingRewards(bytes32 machineId) -> uint256
    ownerOf(bytes32 machineId) -> address
    operatorOf(bytes32 machineId) -> address
    seatLock() -> uint256                    [minBond / 10]
    verifyStatement(Statement s, bytes sig) -> bool
    MinBondSet(uint256)  CapSet(uint256)  Paused(address)  Unpaused()

`claimRewards` moves a machine accrued share of other machines' slashes
into the credit of its owner. Credit is then withdrawn with `withdrawCredit`.

NoxWorkSettlement:

    channelOf(bytes32 channelId) -> Channel
    poolShare(uint8 pool, uint64 epoch, address account) -> uint256
    poolClaimed(uint64 epoch, uint8 pool, address account) -> bool
    epochNow() -> uint64
    held() pooled() totalCredit() -> uint256
    ChannelToppedUp(bytes32 indexed channelId, uint256 deposited)
    ScoreChallenged(bytes32 indexed listingId, address indexed challenger,
                    bytes32 juryId)
    PoolClaimed(uint8 indexed pool, uint64 indexed epoch,
                address indexed account, uint256 amount)
    FeeBpsSet(uint16)  JuryFeeSet(uint256)  CapSet(uint256)

NoxJury:

    panelOf(bytes32 juryId) -> Panel
    JuryFailed(bytes32 indexed juryId)

## Calls between the three contracts

None of these is callable by anyone else. They are part of the interface
so that auditors and the OS can read the events they cause.

| Caller | Callee | Call |
|---|---|---|
| settlement, jury | bond | `lock(bytes32,uint256)`, `unlock(bytes32,uint256)` |
| settlement, jury | bond | `slashFor(bytes32 machineId, address prover)` |
| jury | bond | `sample(uint256)`, `drawWeight()`, `isActive`, `freeBond` |
| settlement | jury | `open(uint8 subjectKind, bytes32 subjectId, bytes32[] exclude)` |
| jury | settlement | `onVerdict(bytes32 juryId, uint256 outcome, bool failed, address[] winners)` |

Subject kinds: 1 bounty, 2 escrowed order, 3 score. `winners` are the owners
of the jurors whose revealed vote equals the outcome.

## Config slots

Version 1, section 1, said the `listing_registry` slot would name
NoxWorkSettlement. That slot means the calls of the old registry to the OS
(`publish`, `releaseOf`, the "NONOS Listing" domain), and the settlement
serves none of them. If it named the settlement, settle domain check
would refuse it. So:
- `listing_registry` stays `None` wherever the work contracts are
  deployed;
- listings are reached through the `settlement` slot;
- `nonos_nox_config` gains a `Jury` slot (`Contract::Jury`, last in
  `CONTRACTS`) for NoxJury. Settle does not ask it for fee exemption,
  because it holds no funds.

## Clarifications of version 1 behaviour

- `settle` accepts a voucher until `expiry + GRACE`, the same moment `close`
  becomes possible. The meter day-long `CHARGE_MARGIN` means it signs
  nothing that close to expiry, so the drain of the payee always lands first.
- The jury id is fixed when the panel opens (round 0). A redraw keeps the
  id and sets `round` to 1 in the panel.
- Whoever opens a dispute pays the jury fee, and the jurors who agree with
  the outcome share it. The bond of the losing machine pays the winner through
  the slash: half the bond to the disputer as prover. A failed jury refunds
  the fee.
