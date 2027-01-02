#!/usr/bin/env python3
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The wallet-fork row: the cases of image.py walked on the test image
against a fork of mainnet, with no person asked, one line per case.

    python3 -I tools/wallet_e2e/row.py [--image IMG] [--out DIR] \\
        [--node URL ...] [--dry-run]

anvil (NOX_ANVIL or anvil on PATH) forks mainnet on 127.0.0.1:8555
through public nodes (row_public.NODES, or each --node), one request
through any that answers it; none answering fails the row by that name.
The fork is of block fork.FORK_BLOCK, past the depth 26 pool's first
block, and holds what the wallet of a development image reads there:
mainnet's NOX and USDC and that pool, which its Local dev chain names
(chain_nets.rs); the relay of image.py serves it on 8545. Before any
machine starts the fork is held to it (ready): the pool has code and the
holders the fund case pays from hold enough, or the row is red by name. The machine is installed from the sealed stick
to a kept disk (kept/install.steps), then boots from that disk with
--dev-chain, so a restart keeps the wallet. Each case of row_steps.STEPS
first makes the node do what the case needs, takes its keys and waits
through nonos_drive, keeps a screendump, and is judged by what it left:
the accounts the wallet read through the relay, the transactions those
accounts sent and their receipts, the balances, read from the fork, and
the lines of the serial log. DIR/results.txt and DIR/results.md are
written whole after each case.

Nothing is sent to mainnet and no real key is used: the phrases typed are
the published test phrases of nonos_hd/tests/lonewolf_accounts.rs, the
fork is stopped at the end, and every call goes to 127.0.0.1."""

import argparse
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))
import cases  # noqa: E402
import fork  # noqa: E402
import image  # noqa: E402
import row_node  # noqa: E402
import row_public  # noqa: E402
import row_steps  # noqa: E402
from nonos_drive.step import KEEP_AWAKE_S  # noqa: E402

FRONT, BACK = image.FRONT, image.BACK
NET_LANE = ("--lane", "iommu=intel")
INSTALL_STEPS = ROOT / "tools/nonos_test_image/kept/install.steps"
OFF_WAIT_S = 180
QUIET_S = 15
STILL_S = 60
# send/sent.rs CONFIRMATIONS: the blocks that make a payment of the wallet done.
DEEP = 12
# Payments from outside the wallet, made on the fork with anvil methods.
FUND_ETH = 10**18
FUND_NOX = 10 * 10**18
FUND_USDC = 10 * 10**6
# A mainnet contract that holds USDC, acted for on the fork only.
USDC_HOLDER = "0x98C23E9d8f34FEFb1B7BD6a91B7FF122F4e16F5c"


class Walk:
    """What the cases have learned so far, for the cases after them."""

    def __init__(self, heard, relay=None, port=BACK):
        self.heard, self.relay, self.port = heard, relay, port
        self.created = None
        self.marks, self.serial_marks = [], []
        self.serial_at = 0
        self.buried = 0


def segments(steps):
    """The steps of a case cut at each step the row takes itself: (steps
    for the drive, the row's step after them or None)."""
    out, seg = [], []
    for s in steps:
        if s.startswith("row:") and s != row_steps.RESTART:
            out.append((seg, s))
            seg = []
        else:
            seg.append(s)
    return [*out, (seg, None)]


def was_read(w, since, wait_s, rest=None):
    """Whether the wallet reads an account past the first `since` within
    `wait_s`."""
    for _ in range(wait_s):
        if w.heard.mark()[0] > since:
            return True
        (rest or time.sleep)(1)
    return False


def again(w, since, wait_s, rest=None):
    """Whether the wallet reads the account it was created with past the
    first `since` within `wait_s`. A restored wallet looks for further
    accounts first, and its own account comes after the batch under way."""
    for _ in range(wait_s):
        if w.created in w.heard.reads[since:]:
            return True
        (rest or time.sleep)(1)
    return False


def still(w, wait_s, rest=None):
    """Whether the wallet reads no further account for STILL_S within
    `wait_s`, with no answer of the node owed: a fork takes minutes over a
    batch of addresses it never read. A look for further accounts asks about
    the next ones a second after the last were answered
    (accounts/scan_run.rs). Only what was read from here on counts as known:
    a wallet restored a second time looks at the accounts the first restore
    did."""
    start = w.heard.mark()[0]
    at, since = 0, 0
    for _ in range(wait_s):
        now = w.heard.known(start)
        at, since = now, since + 1 if now == at and not w.heard.waits() else 0
        if since > STILL_S:
            return True
        (rest or time.sleep)(1)
    return False


def looked(w, drive, since, wait_s, rest=None):
    """Whether the look for accounts read the settle account past the first
    `since` within `wait_s`. Its button is pressed each time no account was
    read for STILL_S and no answer is owed: it begins a look, or goes on
    with one that stopped."""
    at, quiet_for = w.heard.known(since), 0
    for _ in range(wait_s):
        if row_steps.SETTLE in w.heard.reads[since:]:
            return True
        now = w.heard.known(since)
        at, quiet_for = now, quiet_for + 1 if now == at and not w.heard.waits() else 0
        if quiet_for > STILL_S:
            drive(row_steps.last())
            quiet_for = 0
        (rest or time.sleep)(1)
    return False


def reviewed(w, since, wait_s, rest=None):
    """Whether the answer to a review's batch went back to the wallet past
    the first `since` within `wait_s`: the review is on screen then, and a
    hold before it signs nothing (screen/shield/pool_form.rs)."""
    for _ in range(wait_s):
        if w.heard.mark()[2] > since:
            return True
        (rest or time.sleep)(1)
    return False


def all_mined(w):
    """Whether the node holds nothing unmined and owes the wallet no answer."""
    waiting = image.rpc("txpool_status", port=w.port)
    return bool(waiting) and int(waiting["pending"], 16) == 0 and not w.heard.waits()


def buried(w, wait_s, rest=None):
    """Whether the wallet sent a transaction past the last one buried and the
    node mined it, within `wait_s`; then DEEP further blocks are mined. A
    fork mines only what it is sent, and the wallet holds a payment to be
    done once that many blocks hold it, as mainnet adds them by itself."""
    for _ in range(wait_s):
        sent = w.heard.mark()[1]
        if sent > w.buried and all_mined(w):
            w.buried = sent
            deeper(w.port)
            return True
        (rest or time.sleep)(1)
    return False


def deeper(port):
    for _ in range(DEEP):
        image.rpc("evm_mine", port=port)


def deep(w, wait_s, rest=None):
    """Whether the node holds nothing unmined within `wait_s`; then DEEP
    further blocks are mined, so every payment of the cases before is done."""
    for _ in range(wait_s):
        if all_mined(w):
            deeper(w.port)
            return True
        (rest or time.sleep)(1)
    return False


class Awake:
    """The sleep between two looks of a wait. The looks send no key, and a
    desktop left alone for its auto-lock time locks, so a lone Shift goes in
    every KEEP_AWAKE_S, as the drive's own waits send one."""

    def __init__(self, drive):
        self.drive, self.slept = drive, 0

    def __call__(self, secs):
        time.sleep(secs)
        self.slept += secs
        if self.slept >= KEEP_AWAKE_S:
            self.slept = 0
            self.drive(["key:shift"])


JOB = re.compile(r"\] job ([^:\n]+): (starting|done|failed|no thread)\n")


def quiet(drive, wait_s, rest=None):
    """Whether the shield stays QUIET_S without a job within `wait_s`: one
    that ended is often followed by the next."""
    still = 0
    for _ in range(wait_s):
        said = JOB.findall(drive([])[1])
        still = still + 1 if not said or said[-1][1] != "starting" else 0
        if still > QUIET_S:
            return True
        (rest or time.sleep)(1)
    return False


def lines_md(lines):
    out = ["| case | result | why |", "|---|---|---|"]
    for line in lines:
        verdict, rest = line[:7].strip(), line[8:]
        case, _, why = rest.partition(" (")
        out.append(f"| {case} | {verdict} | {why[:-1] if why.endswith(')') else why} |")
    return "\n".join(out) + "\n"


def write(out, lines):
    fork.write_whole(str(out / "results.txt"), lines)
    fork.write_whole(str(out / "results.md"), lines_md(lines).splitlines())


def balance_of(token, holder, port):
    """`holder`'s units of `token` on the fork."""
    data = "0x" + row_node.BALANCE_OF + holder[2:].lower().rjust(64, "0")
    return int(image.rpc("eth_call", {"to": token, "data": data}, "latest", port=port) or "0x0", 16)


def ready(port=BACK):
    """None when the fork holds what the cases read, before any machine
    starts: the pool the wallet opens, with code, and holders with enough
    NOX and USDC for every payment the fund case makes; or why not, named
    as the rig's."""
    pool, _ = row_node.pool_pin()
    code = image.rpc("eth_getCode", pool, "latest", port=port)
    if not isinstance(code, str) or len(code) <= 2:
        return f"the fork holds no code at the pool {pool} (fork block {fork.FORK_BLOCK})"
    want = len(row_steps.funded(None))
    for name, token, holder, units in (("NOX", image.NOX, image.NOX_HOLDER, FUND_NOX),
                                       ("USDC", image.USDC, USDC_HOLDER, FUND_USDC)):
        held = balance_of(token, holder, port)
        if held < want * units:
            return f"{name} holder {holder} holds {held} units at fork block {fork.FORK_BLOCK}, " \
                   f"less than the {want * units} the fund case pays"
    for payee in (row_steps.THIRD, row_steps.FOURTH):
        if image.rpc("eth_getCode", payee, "latest", port=port) != "0x":
            return f"the payee {payee} has code at fork block {fork.FORK_BLOCK}, " \
                   "which the gas of a payout need not run"
    return None


def say_own(step, done):
    print(f"  {step}: {'so' if done else 'NOT SO'}", flush=True)


def one_case(i, name, step, w, drive):
    """The verdict of one case and why, once its steps are done and the
    node is as it was."""
    if step.get("not_here"):
        return "NOT RUN", step["not_here"]
    undo = None
    try:
        undo = node_before(step.get("node"), w)
        block = row_node.head(w.port)
        w.marks, w.serial_marks, mark = [], [], w.heard.mark()
        w.buried = mark[1]
        _, text = drive([])
        rest = Awake(drive)
        w.serial_at = 0 if step["steps"][:1] == [row_steps.RESTART] else len(text)
        done = True
        for seg, own in segments(step["steps"]):
            if seg:
                done, text = drive(seg)
                if not done:
                    break
            if own == row_steps.MARK:
                w.marks.append(w.heard.mark())
                w.serial_marks.append(len(text))
            elif own:
                kind, wait_s = own.split(":")[1], int(own.rpartition(":")[2])
                at = w.marks[-1] if w.marks else mark
                if kind == "quiet":
                    done = quiet(drive, wait_s, rest)
                elif kind == "again":
                    done = again(w, at[0], wait_s, rest)
                elif kind == "still":
                    done = still(w, wait_s, rest)
                elif kind == "looked":
                    done = looked(w, drive, at[0], wait_s, rest)
                elif kind == "review":
                    done = reviewed(w, at[2], wait_s, rest)
                elif kind == "buried":
                    done = buried(w, wait_s, rest)
                elif kind == "deep":
                    done = deep(w, wait_s, rest)
                else:
                    done = was_read(w, at[0], wait_s, rest)
                say_own(own, done)
                if not done:
                    break
        # The drive stops at a step that fails, so the shot goes on its own:
        # a case cut short keeps the shot its verdict points at.
        shot_done, shot_text = drive([f"shot:case-{i:02}"])
        if done:
            done, text = shot_done, shot_text
        if undo:
            undo, it = None, undo
            it()
        if not done:
            return "FAIL", "a step did not happen (see the walk log and its shot)"
        return step["proof"](w, mark, block, text)
    except fork.Down as e:
        return "FAIL", f"the fork did not answer: {e}"
    finally:
        if undo:
            try:
                undo()
            except fork.Down:
                pass


def walk(w, drive, out, say=print):
    """Every case of cases.CASES in turn, each judged, the lines so far
    written whole after each. `drive(steps)` takes nonos_drive steps and
    gives (done, the serial log of this boot so far). A case held by a
    later one (LATER) takes that verdict once it is known."""
    lines, later = [], []
    for i, case in enumerate(cases.CASES, 1):
        name = case["case"]
        step = row_steps.STEPS.get(name)
        say(f"{i:02} {name}")
        verdict, why = ("FAIL", "row_steps has no steps for it") if step is None \
            else one_case(i, name, step, w, drive)
        if verdict == "LATER":
            later.append((len(lines), name, why))
            lines.append(f"FAIL    {name} (waiting for the case that holds it)")
        else:
            for at, held, said in later:
                lines[at] = f"{verdict:7} {held} ({said})"
            later = []
            lines.append(f"{verdict:7} {name}" + (f" ({why})" if why else ""))
        write(out, lines)
    return lines


def node_before(what, w):
    """Make the node do what a case needs; what to undo after."""
    if what == "fund":
        for account in row_steps.funded(w):
            image.rpc("anvil_setBalance", account, hex(FUND_ETH), port=w.port)
            pay(image.NOX, image.NOX_HOLDER, account, FUND_NOX, w.port)
            pay(image.USDC, USDC_HOLDER, account, FUND_USDC, w.port)
        return None
    if what == "stop":
        w.relay.up = False
        return lambda: setattr(w.relay, "up", True)
    if what == "slow":
        w.relay.delay = 4.0
        return lambda: setattr(w.relay, "delay", 0.0)
    if what == "stall":
        image.rpc("evm_setAutomine", False, port=w.port)
        return lambda: (image.rpc("evm_mine", port=w.port),
                        image.rpc("evm_setAutomine", True, port=w.port))
    return None


def pay(token, holder, to, units, port):
    """Move `units` of `token` from `holder` to `to` on the fork, and mine it."""
    image.rpc("anvil_impersonateAccount", holder, port=port)
    image.rpc("anvil_setBalance", holder, hex(10**18), port=port)
    data = "0x" + image.TRANSFER + to[2:].lower().rjust(64, "0") + format(units, "064x")
    h = image.rpc("eth_sendTransaction", {"from": holder, "to": token, "data": data}, port=port)
    image.rpc("anvil_stopImpersonatingAccount", holder, port=port)
    receipt = row_node.mined(port, h)
    if receipt.get("status") != "0x1":
        raise fork.Down(f"the fund payment of {units} units from {holder} did not run on the fork")


class Machine:
    """The kept machine of the walk, its boots and their logs under DIR."""

    def __init__(self, img, out):
        self.img, self.out = img, out
        self.state = Path(tempfile.mkdtemp(prefix="wallet-row-state-"))
        self.qemu = self.q = None
        self.boots = 0
        self.serial = None

    def boot(self, args, name):
        from qmp import Qmp
        from nonos_drive import machine
        self.serial = self.out / name
        self.serial.write_text("")
        self.qemu = machine.start(ROOT, self.img, self.out, self.serial,
                                  [*args, "--state", str(self.state)])
        self.q = Qmp(str(self.state / "qmp.sock"), wait=600)
        self.boots += 1

    def steps(self, steps):
        from nonos_drive.step import run
        done = all(run(self.q, s, self.out, str(self.serial)) for s in steps)
        return done, self.serial.read_text(errors="replace")

    def end(self, wait_s=30):
        from nonos_drive import machine
        if self.qemu is None:
            return
        try:
            self.q and self.q.quit()
        except Exception:
            pass
        machine.stop(self.qemu)
        self.qemu = self.q = None

    def off(self):
        """Whether the machine powered off by itself within OFF_WAIT_S."""
        try:
            self.qemu.wait(timeout=OFF_WAIT_S)
        except subprocess.TimeoutExpired:
            return False
        self.qemu = self.q = None
        return True

    def gone(self):
        self.end()
        shutil.rmtree(self.state, ignore_errors=True)


def dry_run(a, say=print):
    say(f"node    anvil on {fork.local(BACK)}, chain 31337, fork block {fork.FORK_BLOCK}, "
        f"through any of: {', '.join(row_public.host(u) for u in a.node)}")
    say(f"pool    {row_node.pool_pin()[0]} with code on the fork, holders that cover the fund case")
    say(f"relay   {fork.local(FRONT)} to {fork.local(BACK)}")
    say(f"install {INSTALL_STEPS.relative_to(ROOT)} on {a.image}")
    for i, case in enumerate(cases.CASES, 1):
        step = row_steps.STEPS.get(case["case"], {})
        what = step.get("not_here") or f"{len(step.get('steps', []))} steps, node {step.get('node') or 'as is'}"
        say(f"{i:02}      {case['case']}: {what}")


def main(argv=None):
    import nonos_test_image as ti
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--image", default=ti.IMAGE)
    ap.add_argument("--out", type=Path, default=Path("target/rows/wallet-fork"))
    ap.add_argument("--node", action="append", metavar="URL",
                    help="a public mainnet node to fork through, asked in the order given")
    ap.add_argument("--dry-run", action="store_true", help="print each step, run none")
    a = ap.parse_args(argv)
    a.node = a.node or list(row_public.NODES)
    missing = [c["case"] for c in cases.CASES if c["case"] not in row_steps.STEPS]
    if missing:
        raise SystemExit(f"row.py: no row steps for: {'; '.join(missing)}")
    if a.dry_run:
        dry_run(a)
        return 0
    a.out.mkdir(parents=True, exist_ok=True)
    if not fork.port_free(FRONT):
        return say_red(a.out, f"port {FRONT} is taken")
    public = row_public.Public(a.node)
    try:
        node = row_node.fork_from(public, BACK, unfit=ready)
    except row_node.NoNode as e:
        public.close()
        return say_red(a.out, str(e))
    relay, box = None, Machine(a.image, a.out)
    try:
        heard = row_node.Heard()
        relay = image.Relay(FRONT, BACK, heard)
        state = Walk(heard, relay)
        box.boot(ti.KEPT_MACHINE["install"], "install.log")
        done, _ = box.steps(_lines(INSTALL_STEPS))
        if not done:
            return say_red(a.out, "the kept disk was not written: an install step did not happen")
        box.end()
        box.boot((*ti.KEPT_MACHINE["first"], *NET_LANE, "--dev-chain", str(FRONT)), "serial.log")
        done, _ = box.steps(row_steps.FIRST)
        if not done:
            return say_red(a.out, "the installed machine did not reach its desktop and the wallet")

        def drive(steps):
            if steps and steps[0] == row_steps.RESTART:
                box.steps(row_steps.OFF)
                if not box.off():
                    return False, box.serial.read_text(errors="replace")
                box.boot((*ti.KEPT_MACHINE["second"], *NET_LANE, "--dev-chain", str(FRONT)),
                         f"serial-{box.boots}.log")
                steps = steps[1:]
            return box.steps(steps)

        lines = walk(state, drive, a.out)
    finally:
        box.gone()
        if relay:
            relay.close()
        fork.stop(node)
        public.close()
        print(f"row.py: the fork read mainnet through {public.counts()}", flush=True)
    print("\n".join(lines))
    return 1 if any(not l.startswith(("PASS", "NOT RUN")) for l in lines) else 0


def _lines(path):
    from nonos_test_image.rows import lines
    return lines(path.read_text())


def say_red(out, why):
    """The row red by one reason, written where its table goes."""
    lines = [f"FAIL    wallet-fork ({why})"]
    write(out, lines)
    print(f"row.py: {why}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
