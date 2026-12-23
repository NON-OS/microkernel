#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The cases of cases.CASES on a started development image, for the build
machine, one result line per case.

    python3 -I tools/wallet_e2e/image.py --fork URL --qmp TARGET/qmp.sock \\
        [--usdc-holder 0x...] [--out DIR]

Start anvil through this runner, then the image with
`nix run .#qemu -- --dev-chain`, whose wallet lists the node as Local dev
chain (tools/nonos_qemu/dev_chain.py). The runner forks mainnet at the
block of nox/vyper/tools/devnet.py on 127.0.0.1:8555 and serves it on
8545, where the image dials, through a relay it can slow. For each case it
first makes the node do what the case needs (NODE), says what to do in the
wallet and what the screen must show (image_steps.STEPS), keeps a
screendump of the window under DIR, and asks whether the screen showed it.
Nothing is sent to mainnet and no real key is used: payments to and from
the wallet's accounts are made on the fork with anvil's own methods."""

import argparse
import json
import os
import signal
import socket
import sys
import threading
import time
import urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cases  # noqa: E402
import image_steps  # noqa: E402
import run  # noqa: E402

FRONT, BACK = 8545, 8555
NOX = "0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA"
NOX_HOLDER = "0x07CE5889D2EB681Af3bD61db24Ab2602c502Bd1B"
USDC = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
TRANSFER = "a9059cbb"


def rpc(method, *params, port=BACK):
    """One JSON-RPC call to the fork; its result."""
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method,
                       "params": list(params)}).encode()
    ask = urllib.request.Request(f"http://127.0.0.1:{port}", body,
                                 {"content-type": "application/json"})
    answer = json.loads(urllib.request.urlopen(ask, timeout=30).read())
    if "error" in answer:
        raise RuntimeError(f"{method}: {answer['error']}")
    return answer.get("result")


class Relay:
    """127.0.0.1:FRONT to the fork on BACK, each chunk held `delay` seconds."""

    def __init__(self, front=FRONT, back=BACK):
        self.back, self.delay, self.up = back, 0.0, True
        self.server = socket.create_server(("127.0.0.1", front))
        threading.Thread(target=self._accept, daemon=True).start()

    def _accept(self):
        while True:
            try:
                peer, _ = self.server.accept()
            except OSError:
                return
            if not self.up:
                peer.close()
                continue
            node = socket.create_connection(("127.0.0.1", self.back))
            for a, b in ((peer, node), (node, peer)):
                threading.Thread(target=self._pipe, args=(a, b), daemon=True).start()

    def _pipe(self, src, dst):
        try:
            while chunk := src.recv(65536):
                time.sleep(self.delay)
                dst.sendall(chunk)
        except OSError:
            pass
        finally:
            for s in (src, dst):
                try:
                    s.close()
                except OSError:
                    pass

    def close(self):
        self.server.close()


def screendump(qmp, path):
    """Have QEMU write the window to `path` through its QMP socket."""
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(10)
        s.connect(qmp)
        stream = s.makefile("rwb")
        stream.readline()
        for command in ({"execute": "qmp_capabilities"},
                        {"execute": "screendump",
                         "arguments": {"filename": path, "format": "png"}}):
            stream.write(json.dumps(command).encode() + b"\n")
            stream.flush()
            while True:
                reply = json.loads(stream.readline())
                if "return" in reply:
                    break
                if "error" in reply:
                    raise RuntimeError(reply["error"].get("desc", "screendump refused"))


def pay(token, holder, to, units):
    """Move `units` of `token` from `holder` to `to` on the fork."""
    rpc("anvil_impersonateAccount", holder)
    rpc("anvil_setBalance", holder, hex(10**18))
    data = "0x" + TRANSFER + to[2:].lower().rjust(64, "0") + format(units, "064x")
    rpc("eth_sendTransaction", {"from": holder, "to": token, "data": data})
    rpc("anvil_stopImpersonatingAccount", holder)


def node(what, relay, args):
    """Make the node do what a case needs; what to undo after, or a reason
    the case cannot run here."""
    if what == "fund":
        to = input("0x address of the wallet to fund: ").strip()
        rpc("anvil_setBalance", to, hex(10**18))
        pay(NOX, NOX_HOLDER, to, 10 * 10**18)
        if args.usdc_holder:
            pay(USDC, args.usdc_holder, to, 10 * 10**6)
        settle = input("0x of the Private side's account (blank to skip): ").strip()
        if settle:
            rpc("anvil_setBalance", settle, hex(10**17))
        return None, None
    if what == "stop":
        relay.up = False
        return lambda: setattr(relay, "up", True), None
    if what == "slow":
        relay.delay = 4.0
        return lambda: setattr(relay, "delay", 0.0), None
    if what == "stall":
        rpc("evm_setAutomine", False)
        return lambda: (rpc("evm_mine"), rpc("evm_setAutomine", True)), None
    if what == "fee":
        input("Press Enter once the review is on the screen: ")
        rpc("anvil_setNextBlockBaseFeePerGas", hex(500 * 10**9))
        rpc("evm_mine")
        return None, None
    if what == "fork_apart":
        return None, "the development image reaches one node (dev_chain.py)"
    return None, None


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--fork", metavar="URL", required=True)
    ap.add_argument("--qmp", required=True, help="the image's QMP socket")
    ap.add_argument("--usdc-holder", help="a mainnet account that holds USDC")
    ap.add_argument("--out", default="wallet_e2e_image")
    args = ap.parse_args()
    missing = [c["case"] for c in cases.CASES if c["case"] not in image_steps.STEPS]
    if missing:
        raise SystemExit(f"no image steps for: {'; '.join(missing)}")
    os.makedirs(args.out, exist_ok=True)
    fork = run.anvil_up(args.fork, BACK)
    if fork is None:
        raise SystemExit("anvil not found, or the fork did not start")
    relay = Relay()
    lines, failed = [], False
    try:
        input("Start the image with --dev-chain, then press Enter: ")
        for i, case in enumerate(cases.CASES, 1):
            step = image_steps.STEPS[case["case"]]
            undo, why = node(step.get("node"), relay, args)
            if why:
                lines.append(f"NOT RUN {case['case']} ({why})")
                continue
            print(f"\n{i}. {case['case']}\n   do: {step['do']}\n   expect: {step['expect']}")
            input("   Press Enter when done: ")
            shot = os.path.abspath(os.path.join(args.out, f"{i:02}.png"))
            screendump(args.qmp, shot)
            seen = input("   Did the screen show that? [y/n] ").strip().lower() == "y"
            if undo:
                undo()
            failed |= not seen
            lines.append(f"{'PASS' if seen else 'FAIL':7} {case['case']} ({shot})")
    finally:
        relay.close()
        fork.send_signal(signal.SIGTERM)
        fork.wait()
    with open(os.path.join(args.out, "results.txt"), "w") as f:
        f.write("\n".join(lines) + "\n")
    print("\n".join(lines))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
