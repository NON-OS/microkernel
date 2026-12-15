# Internal review: NoxListingRegistry

Internal code review. See `nox/vyper/docs/audit-scope.md` for the scope of an
independent audit. The contracts have received no third-party audit.

## Scope

| Item | Value |
|---|---|
| Pass | the first pass, on the sources before this tree was published |
| Files | `nox/vyper/src/NoxListingRegistry.vy` (178 lines) |
| Compiler | Vyper 0.4.3, `compiler.lock` |
| Tests | `tests/test_listing_registry.py` (23), `tests/test_listing_invariant.py` |

## Surface

| Function | Caller | Effect |
|---|---|---|
| `publish(publisherKey, appIdHash, releaseId, releaseHash, bondId, uri)` | the operator of an active machine `bondId` | a release row bound to that machine on first publish; subsequent publishes by the same machine update hash and URI |
| `withdraw(listingId, releaseId)` | the operator of the bound machine, while active | the row withdrawn for good |
| `listingIdOf`, `releaseOf`, `eip712Domain` | views | what the wallet and settle read |

No funds, no owner, no setter. The only external calls are views of the
bond fixed at construction.

## Findings

### L1 (Low, documented) A first publish by another machine blocks a pair

The registry cannot verify the Ed25519 or ML-DSA-65 release signature,
so any active machine may publish first under any publisher key, and
binds the `(listingId, releaseId)` pair to itself; the publisher is then
refused for that pair ("other bond"), and a withdrawal by the squatter
is final. Release ids follow from predictable version strings, so pairs
can be taken before the publisher publishes. `nox/vyper/docs/threat-model.md`
states this and the rule readers apply: a row counts only when its hash
matches a document the publisher signed and, for a Work sale, its
machine is the one the work listing commits to. For other settle modes a
taken pair blocks the publisher from that version; the publisher
publishes under another version string. Tests:
`test_a_row_bound_to_one_machine_refuses_another`,
`test_a_withdrawn_release_is_never_published_again`.

### L2 (Note) Only the bound machine changes a row

`publish` again and `withdraw` need the operator of the machine the row
is bound to, while that machine is active; an exiting machine stops
publishing. Tests: `test_only_the_machines_operator_publishes`,
`test_only_the_publishing_machines_operator_withdraws`,
`test_on_the_machine_bond_an_exiting_machine_stops_publishing`.

### L3 (Note) Input bounds

A zero release hash, an empty URI and a URI past 256 bytes are refused;
no function takes value (`test_no_call_takes_value`).

## Residual assumptions

- Readers apply the rule of L1 before they trust a row.
