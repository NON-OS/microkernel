# NOX work contracts: settlement calls, events and structs

The external interface of NoxWorkSettlement in `nox/vyper/src`, as Vyper
0.4.3 compiles it, with each selector; the other work contracts are on
[NOX_WORK_V1_CALLS.md](NOX_WORK_V1_CALLS.md), which also gives the
conventions this page follows. Every selector and event below is reproduced
by

    vyper -f abi,method_identifiers nox/vyper/src/NoxWorkSettlement.vy

## Parts

- [Listings, orders, channels, bounties, credits and views](NOX_WORK_V1_SETTLE_ORDERS.md)
- [Events, structs, fees and pools](NOX_WORK_V1_SETTLE_EVENTS.md)
