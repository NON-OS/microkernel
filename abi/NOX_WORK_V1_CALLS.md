# NOX work contracts: calls, events and structs

The external interface of each work contract in `nox/vyper/src`, as Vyper
0.4.3 compiles it, with each selector. The identifiers, typed data and quote
these calls use are on [NOX_WORK_V1.md](NOX_WORK_V1.md). Every selector and
event below is reproduced by

    vyper -f abi,method_identifiers nox/vyper/src/<Contract>.vy

Tuples are written by their struct names; the structs follow each contract.
Bracketed notes name who may call. A call without one is open to anyone.

## NoxWorkSettlement

Its calls, events, structs, fees and pools are on
[NOX_WORK_V1_SETTLE_CALLS.md](NOX_WORK_V1_SETTLE_CALLS.md).

## Events the OS decodes

| Event | Reader |
|---|---|
| ChannelOpened | `settle_proto/src/opened_log.rs`: three indexed topics, five data words |
| Purchased | `settle_proto/src/purchased.rs`, `nonos_nox_receipt` `verify/purchase.rs`: three indexed topics, two data words |
| Listed, Delisted, OrderClosed, FeeTaken, BountyPosted, BountyClosed, JuryOpened, JuryDrawn, Verdict, JuryFailed, VerdictFinal, Registered, Slashed, ExitRequested, BondChanged | `settle_proto/src/market` ([market_feed.md](market_feed.md)) |

`nox/vyper/tests/test_os_abi.py` holds the market readers' events to the
compiled contracts: signature, topic0 and indexed parameters.

## Parts

- [NoxMachineBond](NOX_WORK_V1_CALLS_BOND.md)
- [NoxJury](NOX_WORK_V1_CALLS_JURY.md)
- [NoxReleaseRegistry and NoxTpmChallenge](NOX_WORK_V1_CALLS_RELEASE.md)
