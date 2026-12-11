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
    def test_idle_expects_silence_and_active_does_not(self):
        self.assertIn("--expect-silence", capture.judge_cmd("/o", idle=True))
        self.assertNotIn("--expect-silence", capture.judge_cmd("/o", idle=False))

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
                                   dry_run=True, row="PV1", idle=True)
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
                                   dry_run=False, row="PV1", idle=True)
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
                                               dry_run=False, row="PV1", idle=True)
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
                                   dry_run=False, row="PV1", idle=True)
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
                                   dry_run=False, row="PV1", idle=True)

            def failed_boot(*_args, **_kwargs):
                (output / "egress.pcap").touch()
                return SimpleNamespace(returncode=1)

            with patch.object(capture.subprocess, "run", side_effect=failed_boot) as run, \
                    patch.object(capture.evidence, "record") as record:
                self.assertEqual(capture.run(opts), 1)
                run.assert_called_once()
                self.assertEqual(record.call_args.args[2], "FAIL")
                self.assertEqual(record.call_args.kwargs["boot_exit"], 1)
