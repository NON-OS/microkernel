# Devnet flows

`nox/vyper/tools/devnet_flows.py` runs every flow of the set, end to end, on one
local anvil node, and checks the books after each. It is the repeatable
proof that the thirteen contracts work together as deployed: nothing is
mocked on the chain side. The token is the live $NOX as mainnet held it
at block 26,578,595, P256VERIFY is the precompile of the node (hardfork
osaka, EIP-7951), and the TPM is a real TPM 2.0 implementation (swtpm)
driven with tpm2-tools.

```sh
anvil --port 8545 --chain-id 31337 --hardfork osaka \
    --number 26578595 --timestamp 1796649587
python3 -I nox/vyper/tools/devnet_flows.py http://127.0.0.1:8545 [--out FILE]
```

The tool takes only a node on this host and refuses any other URL. On
this plain node `$NOX` is copied in from `nox/vyper/tools/nox_seed.json`
first, as `nox/vyper/tools/devnet.py` does, and nothing leaves the host.
A fork of mainnet at that block (`--fork-url`, `--fork-block-number`) is
also accepted: its endpoint is read, never written. The run needs `anvil`, `swtpm`, `swtpm_setup` and the tpm2-tools on `PATH`
and takes two to three minutes.

## What is deployed

The plan of `devnet.config()`, sent as `nox/vyper/tools/devnet.py` sends it, with
two changes: every jury fee is 50 NOX and 3 wei, so that five equal
shares leave a remainder and the burn path runs; and a second genesis
image is added, the PCR state of the TPM of the run. `self_check` runs
against the node after the thirteenth transaction.

The block hash history (EIP-2935) and beacon root (EIP-4788) system
contracts are emptied on the node. Every block writes a slot of each,
which a fork would first read from its endpoint; no contract of the set calls
either, and with both empty an epoch of 7,200 blocks is mined in seconds.

## The flows

| # | Flow | What must hold |
|---|---|---|
| 1 | 27 machines register on quotes signed by software P-256 keys; a fake registers the endorsement key hash of the TPM under a software key | the TPM itself is refused, "already registered" |
| 2 | anyone challenges the fake; five drawn jurors run the juror check | every juror votes not genuine, the fake is slashed, the challenger withdraws half the bond, `machineIdOf` of the key gives the generation 1 id |
| 3 | the TPM registers under that id on a quote it made, and is challenged | the TPM answers TPM2_ActivateCredential for each juror, five genuine votes, the bond intact, the fee spent, a juror withdraws its share |
| 4 | a paid listing is bought | the seller withdraws the price less the fee |
| 5 | an escrowed listing is bought three times: confirmed; contested and upheld; contested and refused | orders end paid, paid, refunded; the machine is slashed on the refusal; seller, buyer and prize amounts are exact |
| 6 | a bounty is posted, claimed by two machines and judged; a sealed bounty has its vault key wrapped to the five drawn jurors | no claimant sits on its own jury; the first claimant withdraws the reward; each juror opens its own wrap and the opened key matches the commitment; a machine off the panel opens nothing |
| 7 | a release is anchored and attested by three machines; the TPM, its PCRs extended, attests again under it; a listing release is published, anchored and withdrawn | not reproduced before the window, reproduced after; the machine carries the release id and counts two attestations |
| 8 | the audit of an epoch | opened with no fee on the machine the epoch seed draws; a second audit of the epoch is refused; the jury clears the machine |
| 9 | a channel is opened, a signed voucher settled, the channel closed after expiry | the channel id is the derived one; payee and payer withdraw exact amounts |
| 10 | a machine asks to exit and withdraws after the delay; a machine that stayed claims rewards | an early withdrawal is refused; the bond comes back whole; the reward is not zero |

## The books

After the deployment and after every flow:

- `NoxMachineBond.solvent()` is true;
- each of the six ledgers (work settlement, chunk escrow, jury, release
  registry, proof bounty, TPM challenge) holds in $NOX what its views say
  it owes, exactly, the settlement at least;
- the supply of $NOX fell by exactly the sum of the transfers to the zero
  address since the fork block, every one of them sent by a contract of
  the set;
- the $NOX of every account the run touched, plus what was burned, is
  the amount the run started with: nothing left the closed system.

At the end the run burned 12 wei, the remainder of four jury fees, and
sent 6 wei to the dead address, the remainder of the two contested
orders.

## The juror check

`nox/vyper/tools/devnet_tpm.py` is the juror side of
`specification-tpm-challenge.md` on the host: the endorsement certificate
chains to the pinned root and certifies the key shown; the BLAKE3 of the
public area of that key is the key hash the machine id was derived from;
the attestation key shown is the one the bond holds; and a credential
made to the endorsement key for the name of that attestation key comes
back opened. The fake of flow 2 shows the public key and certificate of
the TPM with its own attestation key; the TPM refuses the credential,
the name in it being no key it holds. `tests/test_devnet_tpm.py` holds
each refusal one at a time, and checks a quote the TPM made against the
compiled `NoxQuoteCheck`.

## Limits

- The 27 software machines have no TPM: their quotes are laid out and
  signed in software, and a juror of the audit clears one without a
  credential. Only the two challenges of flows 2 and 3 are judged by
  real credentials.
- swtpm is a software TPM with a local certificate authority made for the
  run. The pinned vendor roots and a hardware TPM are not exercised here.
- The jurors are this script, not the OS: the OS side of the juror check
  is `userland/nsh_ek`, proven by its own tests.
- The windows are crossed by setting block timestamps, and epochs by
  mining empty blocks.

`tests/test_devnet_flows.py` runs the whole script on a devnet it starts
on a free local port; `release-check.md` records its runs.
