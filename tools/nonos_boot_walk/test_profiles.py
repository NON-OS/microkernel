# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The profile walks: each profile's verdicts on a walk that went through,
on each fault planted in one, and on a boot that never started or a walk
that stopped early, which run nothing after; the [IMAGE] line held to the
features of the profile's own twin; Direct chosen for the server walk; the
machines the walks boot; and the host's ask of a port."""

import socket
import sys
import threading
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))

from nonos_boot_walk import profile_verdicts as pv  # noqa: E402
from nonos_boot_walk import profiles, verdict, walk  # noqa: E402
from nonos_own_image import started  # noqa: E402

FEATS = ["kernel", "microkernel-core", "nonos-capsule-ramfs"]
OTHER = FEATS + ["nonos-capsule-driver-bt-usb"]


def image_line(names):
    return f"[IMAGE] features {len(names)} sha256 {pv.digest(names)}\n"


KERNEL = "[NONOS] Handoff OK\n" + image_line(FEATS)
SETUP = "".join(f"[SETUP] screen {i} of 14: {n}\n" for i, n in enumerate(verdict.SCREENS, 1))
DESKTOP = (SETUP + "[SPAWN] name=desktop_shell pid=0x1 caps=0x0 entry=0x0\n[SHELL] lock screen up\n"
           "[SHELL] lock screen: unlocked\n")
OFF = "[SHELL] power off asked: Power Off or Cancel\n[POWER] leave: driver.virtio_blk0 done\n"
CORE = (KERNEL + "[SPAWN] name=ramfs pid=0x2 caps=0x0 entry=0x0\n[SPAWN] name=keyring pid=0x3 caps=0x0 entry=0x0\n"
        "[INIT] Capsules spawned\n[ACPI] power button pressed, no desktop to ask: powering off; _PTS(5) not run\n")
CARD = "[PCI] 0:5.0 Ethernet (0x0000000000001AF4:0x0000000000001041)\n"
AIR = KERNEL + CARD + DESKTOP + OFF
ENFORCED = "[IOMMU] intel-vt-d present, enforcing=1, unconfined grants=0, identity devices=0\n"
HARD = KERNEL + ENFORCED + DESKTOP + OFF
BARE = (KERNEL + "[IOMMU] posture=refused reason=no-remapping-hardware-described profile=Standard built=0 "
        "consent=0; every bus-master claim is refused\n"
        "No IOMMU is confining device DMA. Enable it in firmware to boot this image.\n")
SERVER = KERNEL + DESKTOP + "[NSH-FRONT] turned away: not enrolled, /nonos/nsh holds no enrol roles\n" + OFF


def bad(states):
    return [w for w, s in states if s != verdict.OK]


def state(states, part):
    return next(s for w, s in states if part in w)


class Core(unittest.TestCase):
    def test_a_core_walk_that_went_through_holds(self):
        self.assertEqual(bad(pv.core(CORE, FEATS, True)), [])

    def test_each_fault_fails_its_verdict(self):
        cases = [
            (CORE.replace(image_line(FEATS), image_line(OTHER)), True, "is core"),
            (CORE.replace(image_line(FEATS), image_line(["kernel", "microkernel-core", "nonos-capsule-keyring"])),
             True, "is core"),
            (CORE.replace("[SPAWN] name=keyring pid=0x3 caps=0x0 entry=0x0\n", ""), True, "base capsules"),
            (CORE.replace("[INIT] Capsules spawned", "[SPAWN] name=compositor pid=0x4 caps=0x0 entry=0x0\n"
                                                      "[INIT] Capsules spawned"), True, "no desktop"),
            (CORE.replace("[ACPI] power button pressed, no desktop to ask", "[ACPI] x"), True, "power button"),
            (CORE, False, "powered itself off"),
        ]
        for log, off, want in cases:
            with self.subTest(want=want):
                self.assertIn(want, bad(pv.core(log, FEATS, off))[0])

    def test_a_core_that_never_started_runs_nothing(self):
        self.assertEqual({s for _, s in pv.core("", FEATS, True)}, {verdict.NOT_RUN})
        no_image = CORE.replace(image_line(FEATS), "")
        self.assertEqual({s for _, s in pv.core(no_image, FEATS, True)}, {verdict.NOT_RUN})


class Airgapped(unittest.TestCase):
    def test_an_airgapped_walk_that_went_through_holds(self):
        self.assertEqual(bad(pv.airgapped(AIR, FEATS, True)), [])

    def test_each_fault_fails_its_verdict(self):
        spawn = "[SPAWN] name={} pid=0x9 caps=0x0 entry=0x0\n"
        cases = [
            (AIR.replace(CARD, ""), "network card"),
            (AIR + "[HW] 1af4:1041 02/00 driven by driver_virtio_net\n", "nothing drove"),
            (AIR + spawn.format("net.core"), "no network stack"),
            (AIR + spawn.format("driver.virtio_net0"), "no network stack"),
            (AIR + spawn.format("driver.bt_usb0"), "no network stack"),
            (AIR.replace("[SHELL] lock screen: unlocked\n", ""), "desktop opened"),
        ]
        for log, want in cases:
            with self.subTest(want=want):
                self.assertIn(want, bad(pv.airgapped(log, FEATS, True))[0])

    def test_a_walk_that_stopped_at_setup_does_not_claim_the_network_is_absent(self):
        got = pv.airgapped(KERNEL + CARD + SETUP[:200], FEATS, False)
        self.assertEqual(state(got, "setup walked"), verdict.FAIL)
        self.assertEqual(state(got, "nothing drove"), verdict.NOT_RUN)
        self.assertEqual(state(got, "no network stack"), verdict.NOT_RUN)


class Hardened(unittest.TestCase):
    def test_a_hardened_walk_that_went_through_holds(self):
        self.assertEqual(bad(pv.hardened(HARD, FEATS, True, BARE)), [])

    def test_each_fault_fails_its_verdict(self):
        cases = [
            (HARD.replace("unconfined grants=0", "unconfined grants=1"), BARE, "IOMMU enforced"),
            (HARD + "[SPAWN] name=driver.bt_usb0 pid=0x9 caps=0x0 entry=0x0\n", BARE, "Bluetooth"),
            (HARD, BARE.replace("built=0", "built=1"), "built=0"),
            (HARD, BARE.replace("Enable it in firmware to boot this image.", "x"), "enable it in firmware"),
            (HARD, BARE + "[INIT] Starting\n", "no process started"),
            (HARD, BARE.replace(image_line(FEATS), image_line(OTHER)), "with no IOMMU the image"),
        ]
        for log, bare, want in cases:
            with self.subTest(want=want):
                self.assertIn(want, bad(pv.hardened(log, FEATS, True, bare))[0])

    def test_a_bare_boot_that_never_started_is_not_run_not_proof(self):
        got = pv.hardened(HARD, FEATS, True, "")
        self.assertEqual([s for w, s in got if w.startswith("with no IOMMU")], [verdict.NOT_RUN] * 4)
        self.assertFalse(verdict.passed(got))


class Server(unittest.TestCase):
    def test_a_server_walk_that_went_through_holds(self):
        self.assertEqual(bad(pv.server(SERVER, FEATS, True, b"\x00\x01")), [])

    def test_each_fault_fails_its_verdict(self):
        cases = [
            (SERVER, b"", "answered on TCP 2222"),
            (SERVER.replace("[NSH-FRONT] turned away: not enrolled", "[NSH-FRONT] x"), b"x", "turned the client"),
            (SERVER.replace("[SHELL] power off asked", "[SHELL] x"), b"x", "Power key"),
        ]
        for log, answer, want in cases:
            with self.subTest(want=want):
                self.assertIn(want, bad(pv.server(log, FEATS, True, answer))[0])

    def test_a_port_never_asked_is_not_run(self):
        got = pv.server(SERVER, FEATS, True, None)
        self.assertEqual(state(got, "answered on TCP 2222"), verdict.NOT_RUN)
        self.assertEqual(state(got, "machine powered itself off"), verdict.NOT_RUN)


class Twin(unittest.TestCase):
    def test_the_digest_is_the_one_the_kernel_and_make_image_compute(self):
        for name in profiles.NAMES:
            with self.subTest(name=name):
                feats = profiles.features(ROOT, name)
                self.assertEqual(pv.digest(feats), started.digest(started.enabled(ROOT, feats)))

    def test_each_profile_names_its_own_features(self):
        digests = {name: pv.digest(profiles.features(ROOT, name)) for name in profiles.NAMES}
        self.assertEqual(len({digests[n] for n in ("core", "airgapped", "hardened")}), 3)
        self.assertNotIn("nonos-capsule-driver-virtio-net", profiles.features(ROOT, "airgapped"))
        self.assertNotIn("nonos-capsule-driver-bt-usb", profiles.features(ROOT, "hardened"))
        self.assertIn("nonos-capsule-nsh-front", profiles.features(ROOT, "server"))

    def test_the_image_is_where_the_dev_image_leaves_it(self):
        self.assertEqual(profiles.image(ROOT, "core"), ROOT / "target/dev/tree/target/release/core-dev/nonos.img")


# What agent prints of a run that ships, as its serial copy holds it
# (userland/tool_agent print.rs and drive.rs, agent_run run.rs).
AGENT_RUN = (
    "engine: coder-1.5b: held in memory\n"
    "engine: coder-1.5b is the coder; engine.tide holds 1 models, 0 sessions, 1065 MiB of models, 0 MiB of caches\n"
    "run: the files of this run go in /home/agent/1a2b3c4d\n"
    "planner: plans the goal: add two numbers\n"
    "planner writes:\nTASK calc.py\nFILE: test_calc.py\n```python\nimport unittest\nimport calc\n```\n"
    "planner: the sealed test of calc.py: test_calc.py\n    import unittest\n    import calc\n"
    "run: type yes to have the coder write calc.py against these tests; anything else stops here\n"
    "tester: runs test_calc.py before any code; it must fail\n"
    "tester: test_calc.py: 0 passed, 1 failed, 812 ms, before any code\n"
    "    ModuleNotFoundError: No module named 'calc'\n"
    "coder: writes calc.py (try 1)\n"
    "coder writes:\nFILE: calc.py\n```python\ndef add(a, b):\n    return a + b\n```\n"
    "coder: calc.py written, 31 bytes; the change\n    +def add(a, b):\n    +    return a + b\n"
    "tester: runs test_calc.py in the box\n"
    "tester: test_calc.py: 1 passed, 0 failed, 640 ms\n    test_add (test_calc.T.test_add) ... ok\n"
    "reviewer: reads calc.py\nreviewer writes:\nAPPROVE\nreviewer: approves it\n"
    "run: shipped calc.py\n    def add(a, b):\n        return a + b\n"
    "run: calc.py: shipped, sha256 " + "ab" * 32 + "\n"
    "run: the City reads this run from /home/.city/00112233445566778899aabbccddeeff.nevl\n"
)


class Full(unittest.TestCase):
    """The walk of the image of make full: the apps init starts, nothing it
    does not carry, the Terminal and the Power key; the tools not run."""

    @classmethod
    def setUpClass(cls):
        from nonos_config import full
        from nonos_own_image import started as own
        cls.apps = full.APPS
        cls.feats = profiles.features(ROOT, profiles.FULL)
        cls.carried, cls.catalogue = own.handles(ROOT, cls.feats), own.handles(ROOT)
        spawn = "".join(f"[SPAWN] name={n} pid=0x9 caps=0x0 entry=0x0\n" for n in pv.FULL_AT_BOOT.values())
        cls.log = ("[NONOS] Handoff OK\n" + image_line(cls.feats) + SETUP + spawn
                   + DESKTOP[len(SETUP):] + "[LOG] [NONOS] Handoff OK\n" + AGENT_RUN + OFF)

    def judge(self, log, off=True):
        return pv.full(log, self.feats, off, self.carried, self.catalogue, self.apps)

    def test_a_full_walk_that_went_through_holds_all_but_the_tools_it_starts_none_of(self):
        got = self.judge(self.log)
        self.assertEqual([w for w, s in got if s == verdict.FAIL], [])
        nrun = [w for w, s in got if s == verdict.NOT_RUN]
        self.assertEqual(nrun, ["The Linux box started on demand, as app.linux.box",
                                "The WebAssembly runtime started on demand, as tool.wasm"])
        self.assertEqual(len([s for _, s in got if s == verdict.OK]), len(got) - 2)
        self.assertFalse(verdict.passed(got), "a line not run proves nothing, so the walk does not pass")

    def test_each_fault_fails_its_verdict(self):
        stray = sorted(self.catalogue - self.carried)[0]
        cases = [
            (self.log.replace(image_line(self.feats), image_line(FEATS)), True, "is the full image"),
            (self.log.replace("[SHELL] lock screen: unlocked\n", ""), True, "desktop opened"),
            (self.log.replace("[LOG] [NONOS] Handoff OK\n", ""), True, "Terminal ran"),
            (self.log.replace("[SHELL] power off asked", "[SHELL] x"), True, "Power key"),
            (self.log.replace("[POWER] leave:", "[POWER] x"), True, "leave phase"),
            (self.log, False, "powered itself off"),
            (self.log.replace("[LOG]", f"[SPAWN] name={stray} pid=0x9\n[LOG]", 1), True, "does not carry"),
        ]
        for slug, name in pv.FULL_AT_BOOT.items():
            cases.append((self.log.replace(f"name={name} pid", "name=x pid"), True, f"as {name}"))
        for log, off, want in cases:
            with self.subTest(want=want):
                failed = [w for w, s in self.judge(log, off) if s == verdict.FAIL]
                self.assertEqual(len(failed), 1, failed)
                self.assertIn(want, failed[0])

    def test_a_full_walk_that_never_started_runs_nothing(self):
        self.assertEqual({s for _, s in self.judge("", False)}, {verdict.NOT_RUN})

    def test_every_app_of_make_full_is_walked_by_the_name_it_spawns_as(self):
        self.assertEqual(set(pv.FULL_AT_BOOT) | set(pv.FULL_ON_DEMAND), set(self.apps))
        self.assertFalse(set(pv.FULL_AT_BOOT) & set(pv.FULL_ON_DEMAND))
        from nonos_config import catalogue
        cat = catalogue.read(ROOT)
        for slug, name in [*pv.FULL_AT_BOOT.items(), *pv.FULL_ON_DEMAND.items()]:
            self.assertIn(name, cat.metas[slug].serves, f"{slug} serves {name}")
            self.assertIn(cat.metas[slug].feature, self.feats, f"{slug} is built into the full image")

    def test_the_features_are_the_twin_of_standard_and_the_apps(self):
        from nonos_config import catalogue, full
        twin = set(profiles.features(ROOT, full.BASE))
        adds = set(full.features(catalogue.read(ROOT)))
        self.assertTrue(twin < set(self.feats) and adds <= set(self.feats))
        self.assertEqual(pv.digest(self.feats), started.digest(started.enabled(ROOT, sorted(twin | adds))))
        self.assertEqual(profiles.image(ROOT, profiles.FULL), ROOT / "target/dev/tree/target/release/standard-dev/nonos.img")
        self.assertEqual(profiles.build_hint(profiles.FULL), "make full")
        self.assertEqual(profiles.build_hint("core"), "tools/nonos-dev-image --profile core --offline")


class Plans(unittest.TestCase):
    def test_direct_is_chosen_on_the_route_screen_and_nowhere_else(self):
        first = walk.steps_of(walk.FIRST)
        got = profiles.direct(first)
        at = got.index("then:[SETUP] screen 8 of 14: route:300")
        self.assertEqual(got[at + 1:at + 4], ["key:down", "key:down", "key:ret"])
        self.assertEqual(len(got), len(first) + 2)
        self.assertEqual([s for s in got if s != "key:down"], [s for s in first if s != "key:down"])

    def boots(self, name):
        calls = []

        def boot(img, state, out, path, then=None, machine=walk.MACHINE):
            calls.append((out.name, path, machine))
            return True, True, ""
        real = walk.boot
        walk.boot = boot
        try:
            import tempfile
            with tempfile.TemporaryDirectory() as d:
                profiles.run(ROOT, name, Path("/i/nonos.img"), Path(d))
        finally:
            walk.boot = real
        return calls

    def test_each_walk_boots_the_machine_its_promise_needs(self):
        core = self.boots("core")
        self.assertEqual(len(core), 1)
        self.assertIn("off", core[0][2])
        air = self.boots("airgapped")[0][2]
        self.assertEqual(air[air.index("--net") + 1], "nat", "airgapped is given a network card")
        hard = self.boots("hardened")
        self.assertEqual([c[0] for c in hard], ["first", "bare"])
        self.assertIn("iommu=intel", hard[0][2])
        self.assertIn("iommu=none", hard[1][2])
        server = self.boots("server")[0]
        self.assertIn(f"{profiles.FORWARD}:2222", server[2])
        self.assertEqual(server[2][server[2].index("--net") + 1], "nat")
        steps = [s for stage, _ in server[1] for s in walk.steps_of(stage)]
        self.assertIn("key:down", steps)
        full = self.boots(profiles.FULL)
        self.assertEqual(len(full), 1)
        self.assertEqual(full[0][2][full[0][2].index("--net") + 1], "nat")
        self.assertIn("iommu=intel", full[0][2])
        first, terminal, off = walk.STAGES[walk.FIRST]
        self.assertEqual(full[0][1], (first, terminal, (walk.AGENT, 1), off),
                         "to the desktop, the Terminal, the agent run, the Power key")
        for name in (*profiles.NAMES, profiles.FULL):
            with self.subTest(name=name):
                self.assertIn("hold-at-off", self.boots(name)[0][2])


class Ask(unittest.TestCase):
    def serve(self, answer):
        srv = socket.socket()
        srv.bind(("127.0.0.1", 0))
        srv.listen(1)

        def one():
            c, _ = srv.accept()
            if answer:
                c.sendall(answer)
            c.close()
            srv.close()
        threading.Thread(target=one, daemon=True).start()
        return srv.getsockname()[1]

    def test_the_host_reads_what_the_port_answers(self):
        self.assertEqual(profiles.ask(self.serve(b"ABORT"), secs=5), b"ABORT")

    def test_a_port_that_closes_unanswered_reads_empty(self):
        self.assertEqual(profiles.ask(self.serve(b""), secs=5), b"")

    def test_a_port_nobody_opens_reads_none(self):
        s = socket.socket()
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
        s.close()
        self.assertIsNone(profiles.ask(port, secs=2))


if __name__ == "__main__":
    unittest.main()


def shipped_first(run):
    """`run` with its shipped line moved before its first test: a line of an
    earlier run, which proves nothing of this one."""
    line = next(l for l in run.splitlines(keepends=True) if ": shipped, sha256" in l)
    return line + run.replace(line, "")


class AgentLive(unittest.TestCase):
    """The agent row of the walk of make full: it holds only on a run whose
    sealed test the box failed before any code and passed after it."""

    def judge(self, run):
        return [(w, h) for w, h in pv.agent_live("[LOG] [NONOS] Handoff OK\n" + run, 0)]

    def test_a_run_that_went_red_then_green_and_shipped_holds_every_line(self):
        self.assertTrue(all(h for _, h in self.judge(AGENT_RUN)), self.judge(AGENT_RUN))
        tagged = AGENT_RUN.replace("tester: test_calc.py", "tester 1: test_calc.py")
        self.assertTrue(all(h for _, h in self.judge(tagged)), "a goal of two tasks names its worker")

    def test_each_missing_step_fails_its_line(self):
        red = "tester: test_calc.py: 0 passed, 1 failed, 812 ms, before any code"
        green = "tester: test_calc.py: 1 passed, 0 failed, 640 ms"
        cases = [
            (AGENT_RUN.replace("coder-1.5b: held", "coder-7b: held"), "opened coder-1.5b"),
            (AGENT_RUN.replace("run: type yes", "run: x"), "asked for a yes"),
            (AGENT_RUN.replace(red, ""), "before any code"),
            (AGENT_RUN.replace(red, red.replace("0 passed, 1 failed", "1 passed, 0 failed")), "before any code"),
            (AGENT_RUN.replace(green, ""), "after the coder wrote"),
            (AGENT_RUN.replace(green, green.replace("test_calc.py", "test_other.py")), "after the coder wrote"),
            (AGENT_RUN.replace(green, green.replace("1 passed, 0 failed", "0 passed, 1 failed")), "after the coder wrote"),
            (green + "\n" + AGENT_RUN.replace(green, ""), "after the coder wrote"),
            (AGENT_RUN.replace(": shipped, sha256", ": not shipped: no"), "shipped with its digest"),
            (shipped_first(AGENT_RUN), "shipped with its digest"),
        ]
        for run, want in cases:
            failed = [w for w, h in self.judge(run) if not h]
            self.assertTrue(failed and want in failed[0], (want, failed))

    def test_the_walk_types_the_goal_and_yes_and_nothing_else(self):
        typed = [l for l in (HERE / "agent-live.steps").read_text().splitlines()
                 if l.startswith(("type:", "reply:"))]
        self.assertEqual(typed, ["type:agent --model coder-1.5b add two numbers",
                                 "reply:run: type yes to have the coder write|run: not started:|agent: :yes"])
        self.assertEqual(profiles.full_stages()[2], (walk.AGENT, 1))
