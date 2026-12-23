# Operations: devnet, release check and continuous integration

This page covers the local devnet, the dev chain in a development image, the
release check and the continuous integration jobs.

## The local devnet

`nox/vyper/tools/devnet.py` brings up the devnet the OS development builds use
(chain 31337, `userland/nonos_nox_config/src/deploy/devnet.rs`) and
re-records the userland fixtures read on it. From the repository root,
on a fresh plain anvil node whose genesis is mainnet block 26,578,595 at
its time:

```sh
anvil --port 8545 --chain-id 31337 --hardfork osaka \
    --number 26578595 --timestamp 1796649587
python3 -I nox/vyper/tools/devnet.py http://127.0.0.1:8545
```

A plain node computes the state root of each block, so `nox_settle` can
prove storage against it; a fork of mainnet at that block (`--fork-url`
and `--fork-block-number 26578595`) is still accepted, but writes a zero
state root, so every proven read fails closed on it. On a plain node the
tool first copies `$NOX` in at its own address from
`nox/vyper/tools/nox_seed.json`: the proxy, its final implementation and
the six slots the devnet reads, which `nox/vyper/tools/nox_seed.py`
records from a fork and `--check`s. Every address, block and code pin is
the same on either node.

The tool refuses a node with another chain id or fork block, or one that
is not at block 26,578,595. It sets the first anvil account to nonce
0 and sends the thirteen planned transactions from it, runs `self_check`
against the node, registers and warms one machine on a quote from a fixed
P-256 key, lists a 25 NOX paid install and buys it, and sends the meter
channel calls. NOX comes from the listed Uniswap V2 pair, impersonated on
the node only. It then writes `devnet_buy.json` (nonos_nox_receipt),
`devnet_work_reads.txt` (market_proofs) and `meter_devnet.txt`
(nonos_nox_meter), and prints each address and block for `devnet.rs`.
`--out DIR` writes the fixtures under DIR instead. Every key, timestamp
and fee is fixed, so two runs on fresh nodes write the same bytes. After
a change to the set, rerun it, copy the printed addresses and blocks
into `devnet.rs` and its test and the order and listing ids of the buy
into `userland/settle_proto/tests/purchased.rs`, then run the tests of
market_proofs, nonos_nox_receipt, nonos_nox_meter, settle_proto and
nonos_nox_config (with `--features devnet`).

`nox/vyper/tools/escrow_pins.py` deploys the same set from the same inputs
(`devnet.config()`, the first anvil account at nonce 0) in a local
titanoboa EVM, with the test token at the $NOX address, and writes the
escrow `FORWARDER_INITCODE_HASH()` into
`userland/nonos_nox_config/src/escrow_pins.rs`; `--check` compares
instead and exits 1 on any difference. `tests/test_escrow_pins.py` runs
that comparison, then funds through `fundFrom` the devnet order of
`userland/nonos_nox_meter/tests/fixtures/escrow_order_devnet.txt` at the
deposit address the OS derived for it.

`nox/vyper/tools/devnet_flows.py` runs every flow of the set on the same kind of
node, with a swtpm as the TPM of one machine, and checks the books after
each flow (`devnet-flows.md`). It writes no fixture and leaves
`devnet.rs` alone; the node it ran on is not the devnet of the OS builds
afterwards, so start a fresh one for `nox/vyper/tools/devnet.py`.

## Local dev chain in a development image

A development or lab image reads the devnet: its wallet lists it as Local
dev chain (chain 31337), and its nox_settle reads and broadcasts there.
Only the development capsule set builds them so
(`CAPSULE_DEV_CARGO_FEATURES`: `dev-chain` for the wallet, `devnet` for
nox_settle). A release image has neither:
`scripts/check_devnet_feature.py` fails a release feature set that names
either, and `tools/nix/release_names.nix` fails a release capsule that
holds the network name, the RPC name or the address. From the repository
root:

1. Start anvil on the host as `nox/vyper/tools/devnet.py` requires (above), on port
   8545, the port the boot lane reaches unless told otherwise.
2. Run `python3 -I nox/vyper/tools/devnet.py http://127.0.0.1:8545`.
3. Optionally, deploy the shielded pool test kit on the same node, from
   `nox/vyper`:
   `NOX_SHIELD_NODE=http://127.0.0.1:8545 python3 -m pytest -q tests/test_shield_fork.py`.
   The kit takes only a node at 127.0.0.1, as `nox/vyper/tools/devnet.py` does. The
   wallet does not read that kit. On Local dev chain it reads the mainnet
   pool at its address, which a fork at block 26,578,595 does not hold yet:
   for the pool start `tools/nonos_qemu/pool_run.sh --hold 0xADDRESS`
   instead of steps 1 and 2.
4. Seal a development image (`nix run .#seal -- --profile dev`) and boot
   it with the lane flag: `nix run .#qemu -- --profile dev --dev-chain`,
   or `--dev-chain PORT` for a node on another port.
5. In the wallet, Settings lists Local dev chain beside Ethereum mainnet
   and Sepolia; picking it reads the devnet.

The lane: the image dials `rpc.devnet.nonos.test` at 10.0.2.100, port
443, on the QEMU user network (`userland/nonos_route_link/src/devnet.rs`).
`--dev-chain` forwards that one address and port to
`tools/nonos_qemu/dev_chain.py`, one run per connection, which answers TLS
1.3 under the throwaway devnet chain (`tools/devnet/tls`) and carries the
plain stream to 127.0.0.1:PORT. Without the flag nothing answers there.
The wallet reaches the node on the path it takes for every network
(`nonos_eth_rpc` requests over `nonos_tls`), with a direct connection for
this one name in place of Nym or Tor. No screen shows the address or the
port: the network list, the status line and Settings say Local dev chain.

## Release check

`nox/vyper/tools/run_tests.sh` runs every test file in its own process. The suites
that need a node skip without one; a release requires each to have run,
with the result recorded in `release-check.md`.

## Continuous integration

`.github/workflows/nox-vyper.yml` installs the compiler from
`compiler.lock`, installs swtpm and the tpm2-tools for
`tests/test_devnet_tpm.py`, builds the Solidity reference for the
differential tests (`forge build --no-lint`), checks the bytecode of the symbolic
suite (`tools/gen_bytecode.py --check`) and the OS forwarder initcode
hashes (`tools/escrow_pins.py --check`), runs
`nox/vyper/tools/run_halmos.sh`, both checkers and `nox/vyper/tools/run_tests.sh` with
`NOX_REQUIRE_REFERENCE=1`, and fails on any skip other than the node-gated
suites. `.github/workflows/nox-vyper-deep.yml` runs the stateful suites
nightly as four seeded slices each, with `NOX_DEEP=1250`.
