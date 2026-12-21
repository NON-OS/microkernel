# capsule_nox_probe

`nox_probe` is a development image check that `nox_settle` reads the NOX set
on the local chain of the `--dev-chain` lane (chain 31337,
`tools/nonos_qemu/dev_chain.py`). At boot it waits for `nox_settle` to answer
HEALTHCHECK, then asks one READ of each contract of the view table of
`userland/settle_proto/src/views.rs`, then the four views `nox_settle`
proves from storage (`userland/capsule_nox_settle/src/handlers/proven.rs`),
prints each result on the serial line and exits. It serves nothing on its
port.

`nox_settle` answers a READ only after the runtime it fetched for the target
matched the pin `userland/nonos_nox_config` holds for it on that chain
(`userland/capsule_nox_settle/src/chain/read_pins.rs`). A READ answered is a
pin held on the chain the booted image reached; a refused one names the
status. A proven view answered is also a storage proof walked from the
state root of the anchor block to a record nobody wrote, shown absent.

## What it reports

Each line starts with `[NOX-PROBE]`:

- `start: chain 31337, 14 contracts`.
- `pin held: <contract> (view <id>, <n> words)` for each READ answered.
- `refused: <contract> (view <id>): status <s>` for each READ refused.
- `absent: <contract> (view <id>): not deployed here` for a READ refused
  ENOENT of a contract the local chain does not deploy: the shield pool and
  the amount policy, whose slots `userland/nonos_nox_config/src/deploy/devnet.rs`
  leaves empty. Any other status for them is still `refused`.
- `done: <k> of <n> read with their pins held, <a> not deployed`, where `n`
  is 14 less the `a` absent, then it exits 0.

It says `done: nox_settle did not answer` and exits 2 when `nox_settle` does
not answer HEALTHCHECK within ten minutes.

## What it reads

| Contract | View |
|---|---|
| token | `noxVersion()` |
| settlement | `GRACE()` |
| escrow | `MAX_DELIVERY()` |
| bond | `MIN_BOND()` |
| listing registry | `eip712Domain()` |
| proof anchor | `anchoredAt(0, 1, 0)` |
| TPM challenge | `challengeOf(0)` |
| release registry | `claimOf(0)` |
| shield pool | `amountPolicy()` |
| amount policy | `bps()` |
| escrow, proven | `orderOf(0)` |
| escrow, proven | `credit(0)` |
| listing registry, proven | `releaseOf(0, 0)` |
| release registry, proven | `reproduced(0, 0)` |

The jury, the proof bounty, the deposit forwarder, the quote check and the
verifier have no view in the table: no OS component reads them, so the probe
does not either.

## Authority

`CAPSULE_REQUIRED_CAPS := 0x19`: CoreExec, IPC and Memory.
`CAPSULE_OPTIONAL_CAPS := 0x100`, Debug, for its serial lines. It holds no
network capability: every chain read is made by `nox_settle`. It calls
`nox_settle` alone. `CAPSULE_IPC_PEERS` lists every service name its code
holds, as `nonos-ci/ipc_peers.py` requires, and the caller tables of
`settle_proto` it links bring `payment`, `installer`, `market.index`,
`power`, `tool.tokei` and `app.*` with them. `nox_settle` answers its READ
because `CHAIN_READERS` in `userland/settle_proto/src/callers.rs` names it;
that list serves READ alone, so every other op refuses the probe
(`userland/settle_proto/tests/callers.rs`).

## Where it runs

Only in the `nox` profile (`tools/nix/config.nix`), a development image;
`CAPSULE_DEV_ONLY := 1` keeps it out of every release output.
