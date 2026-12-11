# nonos_nox_work

What the OS sends to the NOX work contracts (`abi/NOX_WORK_V1.md`), built
in one place for the wallet, app.store and the agents. `no_std`, pure,
with keccak injected through `nonos_marketplace_abi::Keccak` and SHA-256
from `nonos_hash`.

- `Listing`: the nine words of the tuple, the body a LISTING Statement signs,
  and the listing id.
- `Registration`: the seven words of the tuple, the machine id (one per EK), the
  enrolment leaf, and the quote nonce the TPM must put in `extraData`.
- `Statement`: the seven words the keyring typed-data entry 4 signs and a
  call carries.
- `calls`: calldata for `list`, `claimBounty`, `buy`, `buyEscrowed` and
  `register`, with the selectors settle_proto kinds 21, 22, 25 and 27
  admit.
- `abi`: the head and tail encoding those calls need.

## Tests

`tests/parity.rs` computes every id and call for fixed inputs and holds
them equal to `tests/fixtures/work_calls.txt`.
`contracts/nox-work/test/unit/WorkParity.t.sol` holds the contracts' own
`Ids` and `abi.encodeCall` to the same file, so a drift on either side
fails a test.

```sh
cd userland/nonos_nox_work
cargo test
cargo build --release -Zbuild-std=core,alloc --target ../x86_64-nonos-user.json
```
