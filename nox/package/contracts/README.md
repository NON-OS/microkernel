# nox-work

The NOX work contracts: how NØNOS machines pay each other for what they
built and learned, and how a machine puts collateral behind what it signs.
The interface is `abi/NOX_WORK_V1.md`. The design is in `spec/`.

| Contract | State |
|---|---|
| NoxMachineBond | EXISTS in this tree, tested; not deployed anywhere |
| NoxWorkSettlement | EXISTS in this tree, tested; not deployed anywhere |
| NoxJury | EXISTS in this tree, tested; not deployed anywhere |

Nothing here is deployed on any network, and nothing here has been audited.

## Layout

- `src/lib`: pure pieces with no storage of their own:
  - tags and ids;
  - the TPMS_ATTEST parser;
  - the P-256 precompile call;
  - the Fenwick draw tree;
  - Statement hashing;
  - the fee split;
  - NOX transfers under the rules of V3_1.
- `src/common`: the timelock and guardian roles.
- `src/settlement`, `src/jury`: NoxWorkSettlement (state, admin,
  listings, orders, disputes, bounties, channels, pools) and NoxJury
  (state, draw, votes, resolve), composed in `src/`.
- `src/bond`: NoxMachineBond by responsibility. `BondState` holds all
  storage. The admin, register, exit, lock and slash modules build on it,
  and `src/NoxMachineBond.sol` composes them.
- `test/lib`, `test/unit`: unit and fuzz tests on a mock NOX that refuses
  zero transfers, as V3_1 does.
- `test/invariant`: stateful fuzzing of INVARIANTS.md I1, I2, I8, I11 and
  I13 through a handler that buys, escrows, opens and settles channels,
  posts and lapses bounties, withdraws and moves time.
- `test/symbolic`: properties halmos proves for every input.
- `test/helpers`: a TPMS_ATTEST builder, the mock tokens, the bond and
  work fixtures with TPM-backed test machines, Statement and Voucher
  signing, and a jury driver.

## Dependencies

`deps.lock` pins OpenZeppelin Contracts and forge-std by tag, commit and
tree hash. `tools/fetch_deps.py` clones them into `lib/`, which is not
committed. It refuses a clone whose commit or tree differs from the pin.

## Running

Foundry 1.7.1 and solc 0.8.31 are used, targeting the `osaka` EVM so that
P256VERIFY at `0x100` exists in tests as it does on mainnet.

```sh
cd nox/package/contracts
./tools/check.sh                              # what CI runs
NOX_FORK_RPC=<mainnet https url> ./tools/check.sh   # also the fork suite
```

`tools/check.sh` also runs the halmos proofs when halmos is installed
(`pip install halmos`).
