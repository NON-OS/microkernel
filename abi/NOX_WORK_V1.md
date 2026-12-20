# NOX work contracts ABI

This page is the interface between the OS and the NOX work contracts in
`nox/vyper/src` (Vyper 0.4.3, not deployed): the contracts and their config
slots, the token behaviour they rely on, the identifiers, the typed data and
the TPM quote. The calls, events and structs of each contract are on
[NOX_WORK_V1_CALLS.md](NOX_WORK_V1_CALLS.md). The Vyper sources are the
source of truth. Where the tables of the OS (`userland/settle_proto/src/kinds.rs`,
`views.rs`, `market/topics.rs`) disagree with them, the differences are
listed once, in `docs/nox/os-contracts.md`, "OS and Vyper ABI differences",
and `nox/vyper/tests/test_os_abi.py` fails on any other.
Versions [1.1](NOX_WORK_V1_1.md) and [1.2](NOX_WORK_V1_2.md) are superseded;
their additions are part of this page.

## Parts

- [1 to 3. Contracts and config slots, token behaviour, identifiers](NOX_WORK_V1_CONTRACTS.md)
- [4 and 5. Typed data and the TPM quote](NOX_WORK_V1_DATA.md)
