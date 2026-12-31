# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The fork paths of run.py and image.py on a fake anvil (fake_anvil.py)
and a fake QEMU monitor: anvil that will not start, a port already taken,
a node that dies in the middle or garbles, a guest that hangs, a run cut
half way, the dry runs, and no RPC to anything but the local fork.

    python3 -I tools/wallet_e2e/test_fork.py"""

import argparse
import os
import socket
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest import mock

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import cases  # noqa: E402
import fork  # noqa: E402
import image  # noqa: E402
import run  # noqa: E402

FAKE = os.path.join(HERE, "fake_anvil.py")


def read(path):
    with open(path) as f:
        return f.read()


def free_port():
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


class FakeAnvil:
    """fake_anvil.py in `mode` on a free port, through fork.anvil_up."""

    def __init__(self, mode, wait_s=10.0, port=None):
        self.dir = tempfile.TemporaryDirectory()
        self.log = os.path.join(self.dir.name, "calls")
        # Started by this Python: a build sandbox has no /usr/bin/env.
        anvil = os.path.join(self.dir.name, "anvil")
        with open(anvil, "w") as f:
            f.write(f"#!{sys.executable}\nimport runpy\n"
                    f"runpy.run_path({FAKE!r}, run_name='__main__')\n")
        os.chmod(anvil, 0o755)
        self.port = port or free_port()
        env = {"FAKE_ANVIL": mode, "FAKE_ANVIL_LOG": self.log}
        with mock.patch.dict(os.environ, env):
            self.node, self.why = fork.anvil_up("https://fork.invalid", self.port,
                                                wait_s=wait_s, anvil=anvil)

    def calls(self):
        if not os.path.exists(self.log):
            return []
        return read(self.log).split()

    def close(self):
        fork.stop(self.node)
        self.dir.cleanup()


ROOT = os.path.dirname(os.path.dirname(HERE))
POOL_PIN = os.path.join(ROOT, "userland/nonos_nox_config/src/deploy/mainnet.rs")
POOL_RUN = os.path.join(ROOT, "tools/nonos_qemu/pool_run.sh")


class ForkHoldsThePool(unittest.TestCase):
    """The pool cases read the depth 26 shield pool of mainnet: a fork of a
    block before its deployment has no pool at its address."""

    def pinned_block(self):
        pin = read(POOL_PIN).split("pub const MAINNET_SHIELD_POOL", 1)[1]
        return int(pin.split("block:", 1)[1].split(",", 1)[0].strip().replace("_", ""))

    def test_the_fork_is_past_the_first_block_of_the_pool(self):
        self.assertGreater(int(fork.FORK_BLOCK), self.pinned_block())

    def test_the_fork_is_the_block_the_pool_was_checked_at(self):
        checked = read(POOL_PIN).split("read at finalized block ", 1)[1].split()[0]
        self.assertEqual(int(fork.FORK_BLOCK), int(checked.replace(",", "")))
        self.assertIn(f"block=${{FORK_BLOCK:-{fork.FORK_BLOCK}}}", read(POOL_RUN))

    def test_anvil_is_started_at_that_block(self):
        argv = []

        def popen(args, **_):
            argv.extend(args)
            raise OSError("not started")

        with mock.patch.object(fork.subprocess, "Popen", side_effect=popen), \
                mock.patch.object(fork, "port_free", return_value=True):
            with self.assertRaises(OSError):
                fork.anvil_up("http://unused", 1, wait_s=0, anvil="anvil")
        self.assertEqual(argv[argv.index("--fork-block-number") + 1], fork.FORK_BLOCK)


class OnlyTheLocalFork(unittest.TestCase):
    def test_any_other_url_is_refused_before_a_socket_opens(self):
        with mock.patch.object(fork.urllib.request, "urlopen",
                               side_effect=AssertionError("a socket was opened")):
            for url in ["https://ethereum-rpc.publicnode.com",
                        "http://127.0.0.1.attacker.example:8545",
                        "http://localhost:8545", "http://127.0.0.1:8545@example.com",
                        "http://127.0.0.1:8545/path", "http://10.0.0.1:8545",
                        "http://127.0.0.1:0", "http://127.0.0.1:70000",
                        "file:///etc/passwd", "http://127.0.0.1"]:
                with self.assertRaises(fork.NotLocal, msg=url):
                    fork.post(url, "eth_chainId")

    def test_the_runners_build_only_local_urls(self):
        self.assertEqual(fork.refuse_unless_local(fork.local(8545)), 8545)
        cmd, env = run.step_command("shield", 8545)
        self.assertEqual(env["NOX_SHIELD_NODE"], "http://127.0.0.1:8545")
        self.assertIn("http://127.0.0.1:8545", run.step_command("devnet", 8545)[0])
        with mock.patch.object(fork, "post") as post:
            image.rpc("eth_blockNumber")
        self.assertEqual(post.call_args[0][0], "http://127.0.0.1:8555")


class Anvil(unittest.TestCase):
    def test_an_anvil_that_will_not_start_is_given_up_at_once(self):
        began = time.monotonic()
        a = FakeAnvil("exit")
        self.assertIsNone(a.node)
        self.assertIn("anvil exited (3)", a.why)
        self.assertLess(time.monotonic() - began, 5)
        a.close()

    def test_a_taken_port_starts_nothing(self):
        holder = socket.create_server(("127.0.0.1", 0))
        port = holder.getsockname()[1]
        a = FakeAnvil("ok", port=port)
        self.assertIsNone(a.node)
        self.assertEqual(a.why, f"port {port} is taken")
        self.assertEqual(a.calls(), [], "nothing was asked of what holds the port")
        holder.close()
        a.close()

    def test_another_chain_on_the_port_is_not_taken_for_the_fork(self):
        a = FakeAnvil("wrong_chain")
        self.assertIsNone(a.node)
        self.assertIn("chain 0x1, not 31337", a.why)
        a.close()

    def test_a_node_that_never_answers_is_given_up_and_stopped(self):
        a = FakeAnvil("hang", wait_s=3)
        self.assertIsNone(a.node)
        self.assertIn("did not answer within 3 s", a.why)
        a.close()

    def test_a_node_that_answers_is_taken_and_stopped_at_the_end(self):
        a = FakeAnvil("ok")
        self.assertIsNotNone(a.node, a.why)
        self.assertEqual(fork.post(fork.local(a.port), "eth_chainId"), "0x7a69")
        fork.stop(a.node)
        self.assertIsNotNone(a.node.poll(), "stopped")
        a.close()

    def test_garbled_or_gone_answers_are_down_not_a_hang(self):
        a = FakeAnvil("ok")
        port = a.port
        a.close()
        began = time.monotonic()
        with self.assertRaises(fork.Down):
            fork.post(fork.local(port), "eth_chainId", timeout=2)
        self.assertLess(time.monotonic() - began, 3)
        env = {"FAKE_ANVIL": "garbled"}
        p = free_port()
        with mock.patch.dict(os.environ, env):
            proc = subprocess.Popen([sys.executable, FAKE, "--port", str(p)])
        try:
            for _ in range(50):
                if not fork.port_free(p):
                    break
                time.sleep(0.1)
            with self.assertRaises(fork.Down):
                fork.post(fork.local(p), "eth_chainId", timeout=2)
        finally:
            fork.stop(proc)


def args_for(out, qmp="/nonexistent/qmp.sock"):
    return argparse.Namespace(out=out, qmp=qmp, usdc_holder=None)


def answers(prompt):
    if "0x" in prompt:
        return "0x" + "11" * 20
    return "y" if "[y/n]" in prompt else ""


class Walk(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.out = self.dir.name

    def tearDown(self):
        self.dir.cleanup()

    def walk(self, node_mode, dump, ask=answers):
        a = FakeAnvil(node_mode)
        self.assertIsNotNone(a.node, a.why)
        relay = image.Relay(free_port(), a.port)
        try:
            with mock.patch.object(image, "BACK", a.port):
                return image.walk(relay, args_for(self.out), ask=ask, dump=dump,
                                  say=lambda *_: None)
        finally:
            relay.close()
            a.close()

    def test_a_node_dying_in_the_middle_fails_its_cases_and_the_walk_goes_on(self):
        lines = self.walk("die_after:1", dump=lambda q, p: None)
        self.assertEqual(len(lines), len(cases.CASES))
        fund = next(l for l in lines if "send ETH, NOX and USDC" in l)
        self.assertTrue(fund.startswith("FAIL"), fund)
        self.assertIn("did not answer", fund)
        stall = next(l for l in lines if "stuck payment" in l)
        self.assertTrue(stall.startswith("FAIL"), stall)
        self.assertTrue(lines[0].startswith("PASS"), "cases before it stand")
        saved = read(os.path.join(self.out, "results.txt")).splitlines()
        self.assertEqual(saved, lines)

    def test_a_hung_guest_fails_each_case_within_the_timeout(self):
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "qmp.sock")
            server = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            server.bind(path)
            server.listen(8)
            held = []

            def greet_then_hang():
                while True:
                    try:
                        peer, _ = server.accept()
                    except OSError:
                        return
                    held.append(peer)
                    peer.sendall(b'{"QMP": {}}\n')

            threading.Thread(target=greet_then_hang, daemon=True).start()
            began = time.monotonic()
            with self.assertRaises(image.Silent):
                image.screendump(path, "/out/01.png", timeout=1)
            self.assertLess(time.monotonic() - began, 3)
            dump = lambda q, p: image.screendump(path, p, timeout=0.2)  # noqa: E731
            lines = self.walk("ok", dump=dump)
            server.close()
        shown = [l for l in lines if not l.startswith("NOT RUN")]
        self.assertTrue(shown and all(l.startswith("FAIL") for l in shown), lines)
        self.assertTrue(all("the image did not answer" in l for l in shown))

    def test_a_missing_monitor_is_silent_not_a_crash(self):
        with self.assertRaises(image.Silent):
            image.screendump("/nonexistent/qmp.sock", "/out/01.png", timeout=1)

    def test_a_run_cut_half_way_leaves_whole_lines(self):
        asked = {"n": 0}

        def cut(prompt):
            if "[y/n]" in prompt:
                asked["n"] += 1
                if asked["n"] == 3:
                    raise KeyboardInterrupt
            return answers(prompt)

        with self.assertRaises(KeyboardInterrupt):
            self.walk("ok", dump=lambda q, p: None, ask=cut)
        saved = read(os.path.join(self.out, "results.txt"))
        self.assertTrue(saved.endswith("\n"))
        self.assertEqual(len(saved.splitlines()), 2, "the two cases done, whole")

    def test_a_write_cut_keeps_the_last_whole_file(self):
        path = os.path.join(self.out, "results.txt")
        fork.write_whole(path, ["PASS    one"])
        with mock.patch.object(fork.os, "replace", side_effect=OSError("cut")):
            with self.assertRaises(OSError):
                fork.write_whole(path, ["PASS    one", "PASS    two"])
        self.assertEqual(read(path), "PASS    one\n")


class Relay(unittest.TestCase):
    def test_the_relay_outlives_a_node_that_goes_and_comes_back(self):
        back, front = free_port(), free_port()
        relay = image.Relay(front, back)
        try:
            with socket.create_connection(("127.0.0.1", front), timeout=5) as s:
                s.sendall(b"ping")
                try:
                    self.assertEqual(s.recv(16), b"")
                except ConnectionResetError:
                    pass
            node = socket.create_server(("127.0.0.1", back))
            threading.Thread(target=lambda: _echo_once(node), daemon=True).start()
            with socket.create_connection(("127.0.0.1", front), timeout=5) as s:
                s.sendall(b"ping")
                self.assertEqual(s.recv(16), b"ping")
            node.close()
        finally:
            relay.close()


def _echo_once(server):
    peer, _ = server.accept()
    with peer:
        peer.sendall(peer.recv(16))


class DryRuns(unittest.TestCase):
    def test_a_dry_run_starts_nothing_and_asks_nothing(self):
        nothing = mock.Mock(side_effect=AssertionError("something was started"))
        with mock.patch.object(subprocess, "Popen", nothing), \
                mock.patch.object(subprocess, "run", nothing), \
                mock.patch.object(fork, "anvil_up", nothing), \
                mock.patch("builtins.input", nothing), \
                mock.patch("sys.stdout"):
            self.assertEqual(run.main(["--dry-run", "--fork", "https://fork.invalid"]), 0)
            self.assertEqual(image.main(["--dry-run", "--fork", "https://fork.invalid",
                                         "--qmp", "/q"]), 0)

    def test_the_dry_runs_say_every_case(self):
        said = []
        image.dry_run(args_for("/o", "/q"), say=said.append)
        self.assertEqual(len(said), 2 + len(cases.CASES))
        self.assertIn("http://127.0.0.1:8555", said[0])


class RunLines(unittest.TestCase):
    def results(self):
        names = {c: {} for c in cases.CRATES}
        for case in cases.CASES:
            for crate, part in case["tests"]:
                if not case.get("needs"):
                    names[crate][f"x::{part}::t"] = True
        return names

    def test_no_node_skips_with_the_reason_and_runs_no_step(self):
        step = mock.Mock(side_effect=AssertionError("a step ran"))
        out = run.lines(self.results(), True, "port 8545 is taken", step)
        skipped = [l for v, l in out if v == "SKIP"]
        self.assertTrue(skipped and all("port 8545 is taken" in l for l in skipped))

    def test_a_failed_step_fails_its_cases_and_runs_once(self):
        step = mock.Mock(return_value=(False, "fork step shield: x"))
        out = run.lines(self.results(), True, None, step)
        self.assertTrue(any(v == "FAIL" and "fork step shield" in l for v, l in out))
        self.assertEqual(sorted(c.args[0] for c in step.call_args_list), ["devnet", "shield"])

    def test_a_step_that_hangs_is_cut_at_its_limit(self):
        with mock.patch.object(run, "step_command",
                               return_value=([sys.executable, "-c", "import time; time.sleep(30)"],
                                             dict(os.environ))):
            began = time.monotonic()
            held, why = run.fork_step("shield", limit_s=1)
        self.assertFalse(held)
        self.assertIn("took over 1 s", why)
        self.assertLess(time.monotonic() - began, 5)


class Port(unittest.TestCase):
    def test_a_port_is_free_once_its_listener_is_gone_and_not_before(self):
        with socket.socket() as heard:
            heard.setsockopt(socket.SOL_SOCKET, socket.SO_REUSEADDR, 1)
            heard.bind(("127.0.0.1", 0))
            heard.listen()
            port = heard.getsockname()[1]
            self.assertFalse(fork.port_free(port))
            asker = socket.create_connection(("127.0.0.1", port))
            heard.accept()[0].close()
            asker.recv(1)
            asker.close()
        self.assertTrue(fork.port_free(port), "its last connection still closes")


if __name__ == "__main__":
    unittest.main()
