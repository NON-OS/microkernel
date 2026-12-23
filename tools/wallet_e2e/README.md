# wallet_e2e

The wallet end to end with one command, one result line per case.

```
python3 -I tools/wallet_e2e/run.py                 # host tests only
python3 -I tools/wallet_e2e/run.py --fork URL      # and a local mainnet fork
```

`cases.py` lists the cases in the order a person meets them: create, back
up, restore from the file and from the words, receive, send ETH, NOX and
USDC, deposit, a private payment to a second wallet and its arrival there,
withdraw, Activity after a restart, then the bad days: node down, two
nodes that disagree, a slow node, a stuck payment and its replacement, a
fee rise between review and send, and the app closed at each step.

Each case names the host tests of the wallet's own code that hold it
(`wallet_proofs`, `wallet_screen_proofs`, `nonos_backup`, each run once in
release). A case passes only when every name it gives matches at least one
test and all of them passed; a name that matches nothing fails the case.
`WAITING` marks a case whose change is not in this tree yet.

With `--fork URL`, anvil (`NOX_ANVIL` or `anvil` on `PATH`) is started on
127.0.0.1:8545 as chain 31337, a fork of mainnet at block 26,578,595 read
through URL, and the cases with fork steps also run them:

- `devnet`: `nox/vyper/tools/devnet.py` signs and sends the deployment,
  the $NOX payments, a purchase and a metered channel on the fork.
- `shield`: `nox/vyper/tests/test_shield_fork.py` deposits ETH and NOX,
  transfers privately and withdraws both to accounts that hold nothing.

Nothing is sent to mainnet and no real key is used: the keys are anvil's
published development keys, and the node is stopped at the end. Without
anvil, a fork step reads `SKIP`.

What the host cannot show is said on each line after `image only:`: the
keyring and shield capsules over IPC, the route to a node, the disk under
`/data`, and the window itself.
