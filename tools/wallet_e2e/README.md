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
a node, a fork step reads `SKIP` with the reason.

Every call either runner makes goes through `fork.py`, which refuses any
URL but `http://127.0.0.1:PORT` before a socket opens. anvil is started
only on a free port, given up as soon as it exits or after 60 seconds
without an answer, and taken only once it answers chain 31337; a node
that dies or garbles an answer fails the case it was in, and a fork step
is cut after 30 minutes. `--dry-run` on either runner prints each step
and starts nothing.

What the host cannot show is said on each line after `image only:`: the
keyring and shield capsules over IPC, the route to a node, the disk under
`/data`, and the window itself.

## On a started image

```
python3 -I tools/wallet_e2e/image.py --fork URL --qmp TARGET/qmp.sock \
    [--usdc-holder 0x...] [--out DIR]
```

`image.py` walks the same cases on a development image, for the build
machine. It forks mainnet on port 8555 and serves the fork on 8545, where
`nix run .#qemu -- --dev-chain` dials, through a relay it can stop or
slow. Before each case it makes the node do what the case needs (fund the
wallet's accounts with ETH, NOX and, given a holder, USDC; stop; slow;
stop mining; raise the base fee), says what to do in the wallet and what
the screen must show (`image_steps.py`), keeps a screendump of the window
through the QMP socket, and asks whether the screen showed it. It writes
one line per case to `DIR/results.txt`. Two nodes that disagree are not
run there: the development image reaches one node.

The results file is written whole after each case, so a cut run keeps
the lines of the cases done; a guest whose monitor does not answer within
ten seconds fails its case, and the relay survives a node that goes and
comes back.

`python3 -I tools/wallet_e2e/test_image.py` checks the relay, the
screendump and that every case has its steps, and
`python3 -I tools/wallet_e2e/test_fork.py` drives both runners on
`fake_anvil.py` and a fake monitor: an anvil that will not start, a port
already taken, another chain on the port, a node that never answers, dies
in the middle or garbles, a hung guest, a run or a write cut half way,
the dry runs, and URLs that are not the local fork. Neither needs an image
or anvil.
