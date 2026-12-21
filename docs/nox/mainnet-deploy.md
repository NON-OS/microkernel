# Deploying the NOX set on mainnet

The steps that put the thirteen NOX contracts on Ethereum mainnet, in order,
with the command for each. The deployer sends them; every tool here only
reads the chain or writes files, and none reads a key. What each contract
is, its parameters and the evidence behind them are in the
[mainnet dossier](mainnet-dossier.md).

## Parts

- [The addresses NONOS reads, and source verification](mainnet-deploy-addresses.md)
- [The rehearsal](mainnet-deploy-rehearsal.md)

## Before the day

1. Every NOX row of [`docs/release/0.9.4/privacy.md`](../release/0.9.4/privacy.md)
   has passed, and row E-10 records the decision to deploy.
2. The owner decisions are taken and written into one configuration file,
   `CONFIG.json`, with the keys the dossier lists under "Inputs the
   deployment needs": the deployer and its next nonce, `token`, `team`,
   `genesis_images` and the fee, bond and cap values. A
   configuration that names a treasury is refused ([deploy_plan.py](../../nox/vyper/tools/deploy_plan.py#L154 "treasury")).
3. The deployer is a fresh account: it sends nothing but these thirteen
   transactions, in order, so its nonces give the addresses.
4. The tree is the commit that passed the chain gate, built with the
   pinned compiler: `pip install --require-hashes -r nox/vyper/compiler.lock`
   (vyper 0.4.3, [compiler.lock](../../nox/vyper/compiler.lock#L161 "vyper==0.4.3")).

## The plan

From `nox/vyper`, against a node that serves mainnet state:

```sh
python3 -I tools/verify_deployment.py plan CONFIG.json "$RPC_URL" > PLAN.json
python3 -I tools/mainnet_dossier.py CONFIG.json 1 > DOSSIER.txt
python3 -I tools/deploy_commands.py PLAN.json send/ > send/COMMANDS.sh
```

`plan` ([deploy_plan.plan](../../nox/vyper/tools/deploy_plan.py#L146 "plan")) reads $NOX on the chain and refuses unless it runs its final
implementation with the upgrade path closed ([token_ok](../../nox/vyper/tools/deploy_plan.py#L223 "token_ok")), then deploys the thirteen
contracts in a local fork only and checks every pairing and parameter.
`PLAN.json` holds, per nonce, the contract, its predicted address and the
initcode to send. `DOSSIER.txt` holds the hashes anyone can recompute from
the tree. `send/` holds one initcode file per transaction, `SHA3SUMS` with
the keccak-256 of each, and one `cast send --create` line per transaction,
in nonce order, each pinned to its nonce ([deploy_commands.py](../../nox/vyper/tools/deploy_commands.py#L31 "lines"), [SHA3SUMS](../../nox/vyper/tools/deploy_commands.py#L34 "SHA3SUMS")).

## Right before sending

```sh
python3 -I tools/verify_deployment.py before PLAN.json "$RPC_URL"
```

It refuses ([before](../../nox/vyper/tools/verify_deployment.py#L34 "before")) unless the deployer has sent exactly the nonces before the
plan, every planned address is empty and $NOX still passes its final
checks.

## Sending

Run the thirteen lines of `send/COMMANDS.sh` one at a time, in order, with
`SIGNER` replaced by the signer option of the deployer (a hardware wallet,
for example `--ledger`). After each, check that the receipt has status 1
and that `contractAddress` is the address on its line; any other address
stops the deployment. Keep each receipt: its block number is the block the
OS reads logs from.

## After sending

```sh
python3 -I tools/verify_deployment.py after PLAN.json "$RPC_URL" > AFTER.json
```

It refuses ([after](../../nox/vyper/tools/verify_deployment.py#L49 "after")) unless every planned address holds the planned runtime and its
immutables and every one of the 45 checks of `deploy_plan.self_check`
passes ([self_check](../../nox/vyper/tools/deploy_plan.py#L278 "self_check"), [the list](../../nox/vyper/tools/deploy_plan.py#L299 "checks")): each contract names the others it pairs with, every fee, stake,
cap and team address is the configured one, the jury serves only the
release registry, the proof bounty and the TPM challenge, the bond names
that challenge and makes it no client, and the listing registry signs
under the OS domain. None of the thirteen has an owner, admin, pause, setter
or upgrade path ([check_no_privilege.py](../../nox/vyper/tools/check_no_privilege.py#L5 "privileged")), so there is nothing to
hand over or renounce. `AFTER.json` gives, per contract, the keccak-256 of
its deployed code.

## Checklist

- [ ] Every NOX row of the 0.9.4 privacy page passed; E-10 decided.
- [ ] Each row of "Open before deployment" in `nox/vyper/docs/review/README.md` decided or accepted as stated.
- [ ] `CONFIG.json` holds the decided values; no treasury.
- [ ] Fresh deployer, funded for about 34 million gas.
- [ ] `plan` passed; `PLAN.json`, `DOSSIER.txt` and `send/` kept with the commit.
- [ ] The rehearsal passed with `CONFIG.json` on a fork of that day; its addresses are those of `PLAN.json`.
- [ ] `before` passed within the hour before sending.
- [ ] Thirteen transactions sent in order; each receipt status 1 at its planned address.
- [ ] `after` passed; `AFTER.json` kept.
- [ ] `mainnet.rs` filled from `PLAN.json`, the receipts and `AFTER.json`; the OS builds.
- [ ] Sources verified publicly.
