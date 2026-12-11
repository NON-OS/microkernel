#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
"""The runbook of docs/nox/mainnet-deploy.md, run whole against a local
anvil fork of the chain: every command of the runbook as it is written
there, the thirteen creations sent by the cast lines deploy_commands.py
prints, and the checks on each side.

  anvil --port 8547 --chain-id 31337 --fork-url <mainnet RPC> [--fork-block-number N]
  python3 -I nox/vyper/tools/deploy_rehearsal.py http://127.0.0.1:8547 DIR [CONFIG.json]

Every transaction goes to that node at 127.0.0.1 and nowhere else: the
tool refuses any other URL and any node that is not anvil. No key is read
or made: the deployer is impersonated on the node (`cast send --unlocked`
in place of SIGNER, and `--json` added so the receipt can be read), so no
signed transaction exists that another chain could take.

Without CONFIG.json the configuration is the devnet one with a fresh
stand-in deployer and team. With the mainnet CONFIG.json the rehearsal
gives the mainnet addresses, since they follow from the deployer and its
nonce alone, and shows that the plan lands as planned on the state of the
fork block.

In order: `verify_deployment.py plan` writes DIR/PLAN.json;
`mainnet_dossier.py` writes DIR/DOSSIER.txt; `deploy_commands.py` writes
DIR/send; `verify_deployment.py before` must pass; each line of
DIR/send/COMMANDS.sh is run in order and its receipt must have status 1
and the planned address; `verify_deployment.py after` writes
DIR/AFTER.json and each pin in it must be the keccak-256 of the code the
node returns. The summary is printed as JSON and written to
DIR/REHEARSAL.json."""

import json
import os
import subprocess
import sys

from eth_utils import keccak, to_checksum_address

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import devnet  # noqa: E402

TOOLS = os.path.dirname(os.path.abspath(__file__))
E18 = 10**18


def tool(name, *args, out=None):
    """One runbook command, as the runbook writes it; its standard output."""
    p = subprocess.run([sys.executable, "-I", os.path.join(TOOLS, name), *args], capture_output=True, text=True)
    if p.returncode != 0:
        raise SystemExit(f"{name} {args[0]}: {p.stderr.strip() or p.stdout.strip()}")
    if out:
        with open(out, "w") as f:
            f.write(p.stdout)
    return p.stdout


def stand_in():
    """The devnet values from a deployer and a team no one holds a key of."""
    cfg = devnet.config()
    cfg["deployer"] = to_checksum_address(keccak(b"rehearsal deployer")[12:])
    cfg["team"] = to_checksum_address(keccak(b"rehearsal team")[12:])
    return cfg


def send(line, url, cwd):
    """One line of COMMANDS.sh with the deployer unlocked on the node: the
    receipt cast prints."""
    if line.count("SIGNER") != 1:
        raise SystemExit(f"not a runbook line: {line}")
    cmd = line.replace("SIGNER", "--unlocked").replace("cast send", "cast send --json", 1)
    p = subprocess.run(["bash", "-c", cmd], cwd=cwd, env=dict(os.environ, RPC_URL=url), capture_output=True, text=True)
    if p.returncode != 0:
        raise SystemExit(f"{line.split('#')[-1].strip()}: {p.stderr.strip()}")
    return json.loads(p.stdout)


def run(url, out, config=None):
    if not url.startswith("http://127.0.0.1:"):
        raise SystemExit("only a local node at 127.0.0.1")
    node = devnet.Node(url)
    info = node("anvil_nodeInfo")
    if not (info.get("forkConfig") or {}).get("forkUrl"):
        raise SystemExit("the node is not an anvil fork")
    os.makedirs(out, exist_ok=True)

    def path(name):
        return os.path.join(out, name)

    cfg_path = config or path("CONFIG.json")
    if not config:
        with open(cfg_path, "w") as f:
            json.dump(stand_in(), f, indent=1)
    chain = int(node("eth_chainId"), 16)

    tool("verify_deployment.py", "plan", cfg_path, url, out=path("PLAN.json"))
    tool("mainnet_dossier.py", cfg_path, str(chain), out=path("DOSSIER.txt"))
    os.makedirs(path("send"), exist_ok=True)
    tool("deploy_commands.py", path("PLAN.json"), path("send"), out=path("send/COMMANDS.sh"))
    before = json.loads(tool("verify_deployment.py", "before", path("PLAN.json"), url))

    with open(path("PLAN.json")) as f:
        plan = json.load(f)
    me = plan["deployer"]
    node("anvil_impersonateAccount", me)
    node("anvil_setBalance", me, hex(10 * E18))
    with open(path("send/COMMANDS.sh")) as f:
        lines = [x for x in f.read().splitlines() if x.strip()]
    if len(lines) != len(plan["transactions"]):
        raise SystemExit(f"{len(lines)} command lines for {len(plan['transactions'])} transactions")
    gas, blocks = 0, {}
    for line, tx in zip(lines, plan["transactions"]):
        rc = send(line, url, path("send"))
        landed = to_checksum_address(rc["contractAddress"])
        if int(rc["status"], 16) != 1 or landed != tx["address"]:
            raise SystemExit(f"{tx['contract']}: status {rc['status']} at {landed}, planned {tx['address']}")
        gas += int(rc["gasUsed"], 16)
        blocks[tx["contract"]] = int(rc["blockNumber"], 16)
    node("anvil_stopImpersonatingAccount", me)

    after = json.loads(tool("verify_deployment.py", "after", path("PLAN.json"), url, out=path("AFTER.json")))
    for pin in after["pins"]:
        code = bytes.fromhex(node("eth_getCode", pin["address"], "latest")[2:])
        if "0x" + keccak(code).hex() != pin["deployed_runtime_keccak"] or len(code) != pin["bytes"]:
            raise SystemExit(f"{pin['contract']}: the pin is not the code the node returns")
    summary = {"chain_id": chain, "fork_block": info["forkConfig"].get("forkBlockNumber"),
               "stand_in_config": not config, "deployer": me, "first_nonce": plan["transactions"][0]["nonce"],
               "before": before, "transactions": len(lines), "gas_used": gas, "blocks": blocks,
               "self_check": after["self_check"], "pins": len(after["pins"]),
               "addresses": {tx["contract"]: tx["address"] for tx in plan["transactions"]}}
    with open(path("REHEARSAL.json"), "w") as f:
        json.dump(summary, f, indent=1)
        f.write("\n")
    return summary


def main(argv):
    if len(argv) not in (3, 4):
        raise SystemExit("usage: deploy_rehearsal.py http://127.0.0.1:PORT DIR [CONFIG.json]")
    print(json.dumps(run(argv[1], argv[2], argv[3] if len(argv) == 4 else None), indent=1))


if __name__ == "__main__":
    main(sys.argv)
