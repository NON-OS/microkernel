# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The privacy capture starts with fresh, booted evidence."""

from contextlib import chdir, redirect_stdout
from io import StringIO
from pathlib import Path
import tempfile
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from nonos_privacy import capture


class Capture(unittest.TestCase):
    def test_each_idle_mode_is_judged_on_what_it_may_send_and_active_on_no_mode(self):
        for mode, held in (("setup", "off"), ("off", "off"), ("nym", "nym"), ("tor", "tor")):
            cmd = capture.judge_cmd("/o", idle=True, mode=mode)
            self.assertEqual(cmd[cmd.index("--mode") + 1], held, mode)
        self.assertNotIn("--mode", capture.judge_cmd("/o", idle=False))

    def test_a_walked_mode_drives_its_steps_and_then_waits(self):
        for mode in ("off", "nym", "tor"):
            steps = capture.walk(mode, 86400).splitlines()
            self.assertEqual(steps[-1], "wait:86400", mode)
            self.assertEqual(steps[:-1], (capture.STEPS / f"pv1-{mode}.steps").read_text().splitlines())
        cmd = capture.drive_cmd("/i.img", "/o", "/o/walk.steps")
        self.assertIn("tools/nonos-drive", cmd[1])
        self.assertEqual(cmd[cmd.index("--steps") + 1], "/o/walk.steps")
        for arg in ("--fresh", "nat", "iommu=intel", "/o/egress.pcap"):
            self.assertIn(f"--qemu-arg={arg}", cmd)

    def test_the_walks_choose_their_mode(self):
        read = lambda mode: [l for l in (capture.STEPS / f"pv1-{mode}.steps").read_text().splitlines()
                             if l and not l.startswith("#")]
        off, nym, tor = read("off"), read("nym"), read("tor")
        self.assertEqual(off[:6], ["wait:3", "key:spc", "wait:3", "key:4", "wait:2", "key:ret"])
        self.assertTrue(any(l.startswith("until:[PROFILE] Air-Gapped: not started: net.core") for l in off))
        self.assertNotIn("key:down", nym)
        # Tor is Nym's walk with one row down on the route screen: after the
        # fourth passphrase line its Return, then Mode's, Network's, and the
        # route's.
        fourth = [i for i, l in enumerate(nym) if l == "type:pv1quiet1"][3]
        route = [i for i, l in enumerate(nym) if l == "key:ret" and i > fourth][3]
        self.assertEqual(tor, nym[:route] + ["key:down", "wait:3"] + nym[route:])

    def test_the_boot_captures_the_nic_for_the_whole_run(self):
        cmd = capture.boot_cmd("/i.img", "/o", 86400)
        self.assertEqual(cmd[cmd.index("--capture") + 1], "/o/egress.pcap")
        self.assertEqual(cmd[cmd.index("--timeout") + 1], "86400")
        self.assertEqual(cmd[cmd.index("--net") + 1], "nat")
        self.assertIn("iommu=intel", cmd)

    def test_idle_deadline_starts_after_boot_readiness(self):
        with tempfile.TemporaryDirectory() as work, redirect_stdout(StringIO()) as output:
            image = Path(work) / "image.img"
            image.touch()
            opts = SimpleNamespace(image=str(image), out=work, hours=24,
                                   dry_run=True, row="PV1", idle=True, mode="setup")
            self.assertEqual(capture.run(opts), 0)
        cmd = output.getvalue().splitlines()[0].split()
        self.assertIn("--expect", cmd)
        self.assertEqual(cmd[cmd.index("--expect") + 1], r"\[INIT\]")
        self.assertEqual(cmd[cmd.index("--capture-seconds") + 1], "86400")
        self.assertEqual(cmd[cmd.index("--timeout") + 1], "300")
        self.assertIn("--stick", cmd)
        self.assertIn("iommu=intel", cmd)

    def test_runner_uses_absolute_paths_under_the_launcher_working_directory(self):
        with tempfile.TemporaryDirectory() as work, chdir(work):
            Path("image.img").touch()
            opts = SimpleNamespace(image="image.img", out="capture", hours=24,
                                   dry_run=False, row="PV1", idle=True, mode="setup")
            with patch.object(capture.evidence, "record"), \
                    patch.object(capture.subprocess, "run", return_value=SimpleNamespace(returncode=1)) as run:
                self.assertEqual(capture.run(opts), 1)
            cmd = run.call_args.args[0]
            self.assertEqual(cmd[cmd.index("--image") + 1], str(Path("image.img").resolve()))
            self.assertEqual(cmd[cmd.index("--capture") + 1], str(Path("capture/egress.pcap").resolve()))

    def test_short_and_nonfinite_idle_runs_cannot_record_a_verdict(self):
        with tempfile.TemporaryDirectory() as work:
            image = Path(work) / "image.img"
            image.touch()
            out = str(Path(work) / "capture")
            with patch.object(capture.subprocess, "run") as run, \
                    patch.object(capture.evidence, "record") as record:
                for hours in (23.99999, float("nan"), float("inf")):
                    with self.subTest(hours=hours):
                        opts = SimpleNamespace(image=str(image), out=out, hours=hours,
                                               dry_run=False, row="PV1", idle=True, mode="setup")
                        self.assertEqual(capture.run(opts), 2)
                run.assert_not_called()
                record.assert_not_called()

    def test_stale_output_is_refused_before_boot(self):
        with tempfile.TemporaryDirectory() as work:
            out = Path(work)
            image = out / "image.img"
            image.touch()
            (out / "serial.log").write_text("[INIT] Capsules spawned\n")
            (out / "egress.pcap").touch()
            opts = SimpleNamespace(image=str(image), out=work, hours=24,
                                   dry_run=False, row="PV1", idle=True, mode="setup")
            failed = SimpleNamespace(returncode=1)
            with patch.object(capture.subprocess, "run", return_value=failed) as run, \
                    patch.object(capture.evidence, "record"):
                self.assertEqual(capture.run(opts), 2)
                run.assert_not_called()

    def test_failed_boot_cannot_pass_even_if_it_left_a_capture(self):
        with tempfile.TemporaryDirectory() as work:
            out = Path(work)
            image = out / "image.img"
            image.touch()
            output = out / "capture"
            opts = SimpleNamespace(image=str(image), out=str(output), hours=24,
                                   dry_run=False, row="PV1", idle=True, mode="setup")

            def failed_boot(*_args, **_kwargs):
                (output / "egress.pcap").touch()
                return SimpleNamespace(returncode=1)

            with patch.object(capture.subprocess, "run", side_effect=failed_boot) as run, \
                    patch.object(capture.evidence, "record") as record:
                self.assertEqual(capture.run(opts), 1)
                run.assert_called_once()
                self.assertEqual(record.call_args.args[2], "FAIL")
                self.assertEqual(record.call_args.kwargs["boot_exit"], 1)

    def test_a_walked_mode_writes_its_walk_and_a_failed_step_fails_the_row(self):
        with tempfile.TemporaryDirectory() as work:
            image = Path(work) / "image.img"
            image.touch()
            out = Path(work) / "capture"
            opts = SimpleNamespace(image=str(image), out=str(out), hours=24,
                                   dry_run=False, row="PV1", idle=True, mode="nym")
            with patch.object(capture.subprocess, "run", return_value=SimpleNamespace(returncode=1)) as run, \
                    patch.object(capture.evidence, "record") as record:
                self.assertEqual(capture.run(opts), 1)
            self.assertIn("tools/nonos-drive", run.call_args.args[0][1])
            self.assertEqual((out / "walk.steps").read_text(), capture.walk("nym", 86400))
            self.assertEqual(record.call_args.args[2], "FAIL")
