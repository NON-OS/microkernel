# Deep fuzz grid results

The seven stateful suites of `nox/vyper/tests`, run at the nightly deep
depth as a grid of small chunks (`nox/vyper/tools/fuzz_grid.py`). A suite of the
nightly profile runs 1,250 sequences on each of the four seeds 101, 202,
303 and 404. The grid runs each base as thirteen chunks with `NOX_DEEP=100`
and `--hypothesis-seed=B*100+c` for c in 0 to 12, one pytest process a
chunk, three chunks at a time, each under a 3 GiB address space cap. The
Solidity reference was built and required (`NOX_REQUIRE_REFERENCE=1`), so
the differential suite compares every sequence against it.

Raw logs are not kept in the repository. Each log is named by its sha256 in
`nox/vyper/docs/fuzz-logs.sha256` (the full grid) and `nox/vyper/docs/fuzz-logs-market.sha256`
(the market rerun). Every log starts with its own replay line.

## Full grid, 7 suites

Commit `99568e288`. 364 chunks, 364 passed, 0 failed: 52,000 passing test
cases, 1,326 invalid (drawn and rejected by Hypothesis), about 13.7 h
of chunk wall time.

| Suite | Chunks | Pass | Test cases | Invalid | Peak |
|---|---|---|---|---|---|
| `market_invariant` | 52 | 52 | 5,200 | 49 | 464 MB |
| `bond_invariant` | 52 | 52 | 5,200 | 154 | 269 MB |
| `registry` | 52 | 52 | 5,200 | 124 | 163 MB |
| `bond_reward` | 52 | 52 | 5,200 | 80 | 109 MB |
| `bond_draw` | 52 | 52 | 5,200 | 65 | 100 MB |
| `ledger_invariant` | 52 | 52 | 15,600 | 163 | 141 MB |
| `differential` | 52 | 52 | 10,400 | 691 | 328 MB |

A test case is one random sequence of rule calls (up to 60 in the market
suite, 40 in the ledger suite, 30 in the differential suite). A suite runs
the larger of its own count and `NOX_DEEP` (`tests/conftest.py`), so a
chunk of `ledger_invariant` runs 300 cases and of `differential` 200.

Per base, sha256 over the chunk log hashes in table order:

| Base | Aggregate |
|---|---|
| 101 | `c84f7d8516a2ea8b9ea71107aa552ced1f38f080d105482bcba279a13bde60f6` |
| 202 | `69c1c847ead0145dd918ba215163618227b1b7c1946dfe604443abc1262a29c8` |
| 303 | `6dd0a0305a35a5c721e593b08f1590cdae416bdf8f5cf6e32bc87fb017994cd2` |
| 404 | `fc2f636eb46ee2f6fdbdea039bd3a67c383a9ded673fbb48ce0e104857009b9f` |

`sha256sum fuzz-logs.sha256` is
`5b5e4bf2a0e0dfb6b222cbeda31637841ae1db3df7c885d13239746236bbe100`.

## Market suite rerun

Between `99568e288` and `c295fc810` the source changed only in
`block_mix.vy`, `jury_draw.vy`, `jury_verdict.vy` and `tpm_audit.vy`: the
jury and audit seed moved from the block hash to the RANDAO mix proved
against the block hash. The Solidity reference did not change. Of the seven
suites only `market_invariant` reaches that code: its `bounty_and_jury`
rule draws a jury panel and resolves it. So the market suite was run again,
the whole grid of it, on `c295fc810`, which also makes the invariant
suites skip only a contract refusal (`boa.BoaError`) and fail on any other
error.

52 chunks, 52 passed, 0 failed: 5,200 passing test cases, 49 invalid,
about 4.5 h of chunk wall time, peak 545 MB.

| Base | Pass | Aggregate |
|---|---|---|
| 101 | 13 of 13 | `9d40d7a6e81ba0098b814db563f69206c783c3a2ce9a77c55426cc8f564f3178` |
| 202 | 13 of 13 | `b54da628d39674f08abefa6eeac8cf3d5043693337f7bca764481c7b6320f01f` |
| 303 | 13 of 13 | `3b73e44626524e86a67b6917f26f34d52da033b84150dee2645bdcbe0ca53c1a` |
| 404 | 13 of 13 | `7571074d5eaf746a02053229576c4589a1e463e291959760b8799dd202e857de` |

`sha256sum fuzz-logs-market.sha256` is
`c8e785663cb523944d4ca5f3c7373409898f6c0565318f562bd5e9c3e65417c1`.

## One nightly slice, whole

The grid splits a nightly slice into chunks. To show one slice also runs
whole, `test_market_invariant.py` ran once with `NOX_DEEP=1250` and
`--hypothesis-seed=101` on `c295fc810`: 1 passed in 3,953 s (1,250
sequences), resident memory rising from 337 MB to a peak of 807 MB, disk
use flat.

## Replay

From `nox/vyper`, with the reference built under `nox/package/contracts`:

```
python3 tools/fuzz_grid.py run DIR 101 202 303 404 --jobs 3
python3 tools/fuzz_grid.py run DIR 101 202 303 404 --suites market_invariant
python3 tools/fuzz_grid.py table DIR
(cd DIR && sha256sum -c PATH/docs/fuzz-logs.sha256)
```

One chunk alone, as its log names it:

```
NOX_DEEP=100 NOX_REQUIRE_REFERENCE=1 python3 -m pytest -q -p no:cacheprovider \
  -rs --hypothesis-seed=10105 --hypothesis-show-statistics tests/test_registry.py
```

Hypothesis output for a fixed seed, test version and package set is
repeatable, so a replay on the same commit and `tests/requirements.txt`
runs the same sequences. Timing and memory differ by machine, so a log
hash matches only where the log text does.

## What this is not

A pass here is host evidence of the contracts under random sequences. It
is not a release row pass on a booted image, and it does not replace the
symbolic checks of `nox/vyper/tools/run_halmos.sh` or the Lean proofs.
