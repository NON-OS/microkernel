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
import socket
import sys
import threading
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import cases  # noqa: E402
import fork  # noqa: E402
import image_steps  # noqa: E402
import row_node  # noqa: E402

FRONT, BACK = 8545, 8555
NOX = "0x0a26c80Be4E060e688d7C23aDdB92cBb5D2C9eCA"
NOX_HOLDER = "0x07CE5889D2EB681Af3bD61db24Ab2602c502Bd1B"
USDC = "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48"
TRANSFER = "a9059cbb"


def rpc(method, *params, port=None):
    """One JSON-RPC call to the local fork (fork.post); its result."""
    return fork.post(fork.local(port or BACK), method, *params)


class Relay:
    """127.0.0.1:FRONT to the fork on BACK, each chunk held `delay` seconds.
    Given `heard` (row_node.Heard), what the image asks is cut into its
    requests there (row_node.Stream) on the way to the node, and what the
    node answers into its answers (row_node.Answers) once carried back."""

    def __init__(self, front=FRONT, back=BACK, heard=None):
        self.back, self.delay, self.up, self.heard = back, 0.0, True, heard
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
            try:
                node = socket.create_connection(("127.0.0.1", self.back), timeout=5)
            except OSError:
                peer.close()  # the node is down: this one fails, the next is tried
                continue
            node.settimeout(None)
            asked = row_node.Stream(self.heard) if self.heard is not None else None
            answers = row_node.Answers(asked) if asked else None
            for a, b, cut in ((peer, node, asked), (node, peer, answers)):
                threading.Thread(target=self._pipe, args=(a, b, cut, asked), daemon=True).start()

    def _pipe(self, src, dst, cut=None, asked=None):
        """`src` to `dst`, each chunk held `delay` and fed to `cut`: a request
        as it comes (row_node.Stream), an answer once it went on, so a review
        counts as answered only when the image has its answer."""
        answers = isinstance(cut, row_node.Answers)
        try:
            while chunk := src.recv(65536):
                if cut and not answers:
                    cut.feed(chunk)
                time.sleep(self.delay)
                dst.sendall(chunk)
                if answers:
                    cut.feed(chunk)
        except OSError:
            pass
        finally:
            # A close alone from this thread leaves the other blocked in its
            # read and sends no FIN, so the image never heard that the node
            # ended its answer; a shutdown carries the end on and wakes it.
            for s in (src, dst):
                try:
                    s.shutdown(socket.SHUT_RDWR)
                except OSError:
                    pass
                try:
                    s.close()
                except OSError:
                    pass
            if asked:
                asked.over()

    def close(self):
        self.server.close()


class Silent(RuntimeError):
    """The image did not answer through its QMP socket."""


def screendump(qmp, path, timeout=10):
    """Have QEMU write the window to `path` through its QMP socket; Silent
    when the guest's monitor does not answer within `timeout` seconds."""
    try:
        _screendump(qmp, path, timeout)
    except (OSError, ValueError) as e:
        raise Silent(f"the image did not answer ({e.__class__.__name__})") from e


def _screendump(qmp, path, timeout):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
        s.settimeout(timeout)
        s.connect(qmp)
        stream = s.makefile("rwb")
        stream.readline()
        for command in ({"execute": "qmp_capabilities"},
                        {"execute": "screendump",
                         "arguments": {"filename": path, "format": "png"}}):
            stream.write(json.dumps(command).encode() + b"\n")
            stream.flush()
            while True:
                line = stream.readline()
                if not line:
                    raise ValueError("monitor closed")
                reply = json.loads(line)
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


def node(what, relay, args, ask=input):
    """Make the node do what a case needs; what to undo after, or a reason
    the case cannot run here."""
    if what == "fund":
        to = ask("0x address of the wallet to fund: ").strip()
        rpc("anvil_setBalance", to, hex(10**18))
        pay(NOX, NOX_HOLDER, to, 10 * 10**18)
        if args.usdc_holder:
            pay(USDC, args.usdc_holder, to, 10 * 10**6)
        settle = ask("0x of the Private side's account (blank to skip): ").strip()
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
        ask("Press Enter once the review is on the screen: ")
        rpc("anvil_setNextBlockBaseFeePerGas", hex(500 * 10**9))
        rpc("evm_mine")
        return None, None
    if what == "fork_apart":
        return None, "the development image reaches one node (dev_chain.py)"
    return None, None


def walk(relay, args, ask=input, dump=screendump, say=print):
    """Every case in turn, one line each, written whole to DIR/results.txt
    after each: a node that dies or an image that hangs fails its case and
    the walk goes on; a cut run leaves the lines of the cases done."""
    lines, results = [], os.path.join(args.out, "results.txt")
    for i, case in enumerate(cases.CASES, 1):
        step = image_steps.STEPS[case["case"]]
        try:
            undo, why = node(step.get("node"), relay, args, ask)
        except fork.Down as e:
            undo, why = None, None
            lines.append(f"FAIL    {case['case']} ({e})")
            fork.write_whole(results, lines)
            continue
        if why:
            lines.append(f"NOT RUN {case['case']} ({why})")
            fork.write_whole(results, lines)
            continue
        say(f"\n{i}. {case['case']}\n   do: {step['do']}\n   expect: {step['expect']}")
        ask("   Press Enter when done: ")
        shot = os.path.abspath(os.path.join(args.out, f"{i:02}.png"))
        try:
            dump(args.qmp, shot)
            seen = ask("   Did the screen show that? [y/n] ").strip().lower() == "y"
            line = f"{'PASS' if seen else 'FAIL':7} {case['case']} ({shot})"
        except Silent as e:
            line = f"FAIL    {case['case']} ({e})"
        try:
            if undo:
                undo()
        except fork.Down as e:
            line += f"; the node did not come back ({e})"
        lines.append(line)
        fork.write_whole(results, lines)
    return lines


def dry_run(args, say=print):
    """Each step the walk would take; no node, no image, no question."""
    say(f"node    anvil on {fork.local(BACK)}, chain 31337, fork block {fork.FORK_BLOCK}")
    say(f"relay   {fork.local(FRONT)} to {fork.local(BACK)}")
    for i, case in enumerate(cases.CASES, 1):
        step = image_steps.STEPS[case["case"]]
        say(f"{i:02}      {case['case']}: node {step.get('node') or 'as is'}; "
            f"do: {step['do']} expect: {step['expect']}; screendump {args.qmp}")


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--fork", metavar="URL", required=True)
    ap.add_argument("--qmp", required=True, help="the image's QMP socket")
    ap.add_argument("--usdc-holder", help="a mainnet account that holds USDC")
    ap.add_argument("--out", default="wallet_e2e_image")
    ap.add_argument("--dry-run", action="store_true", help="print each step, run none")
    args = ap.parse_args(argv)
    missing = [c["case"] for c in cases.CASES if c["case"] not in image_steps.STEPS]
    if missing:
        raise SystemExit(f"no image steps for: {'; '.join(missing)}")
    if args.dry_run:
        dry_run(args)
        return 0
    os.makedirs(args.out, exist_ok=True)
    node, why = fork.anvil_up(args.fork, BACK)
    if node is None:
        raise SystemExit(why)
    relay = None
    try:
        if not fork.port_free(FRONT):
            raise SystemExit(f"port {FRONT} is taken")
        relay = Relay()
        input("Start the image with --dev-chain, then press Enter: ")
        lines = walk(relay, args)
    finally:
        if relay:
            relay.close()
        fork.stop(node)
    print("\n".join(lines))
    return 1 if any(not l.startswith(("PASS", "NOT RUN")) for l in lines) else 0


if __name__ == "__main__":
    sys.exit(main())
