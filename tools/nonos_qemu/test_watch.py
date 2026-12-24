# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""A console marker counts only while the guest is running."""

from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, call, patch

from nonos_qemu import arm
from nonos_qemu.watch import watch


class BootWatchTests(unittest.TestCase):
    def test_matching_marker_from_exited_guest_is_refused(self):
        proc = Mock(returncode=1)
        proc.poll.return_value = 1
        with TemporaryDirectory() as work, patch("nonos_qemu.watch.time.sleep"):
            serial = Path(work) / "serial.log"
            serial.write_text("workspace ready\n")
            self.assertEqual(watch(proc, serial, 1, ["workspace ready"]), 1)

    def test_matching_marker_from_running_guest_passes(self):
        proc = Mock()
        proc.poll.return_value = None
        with TemporaryDirectory() as work, patch("nonos_qemu.watch.time.sleep"):
            serial = Path(work) / "serial.log"
            serial.write_text("workspace ready\n")
            self.assertEqual(watch(proc, serial, 1, ["workspace ready"]), 0)

    def test_guest_exit_before_time_limit_is_refused_without_patterns(self):
        proc = Mock(returncode=1)
        proc.poll.side_effect = [None, 1]
        with TemporaryDirectory() as work, patch("nonos_qemu.watch.time.sleep"), \
                patch("nonos_qemu.watch.time.monotonic", side_effect=[0, 0, 2]):
            self.assertEqual(watch(proc, Path(work) / "serial.log", 1, []), 1)

    def test_deadline_uses_monotonic_time(self):
        proc = Mock()
        proc.poll.return_value = None
        with TemporaryDirectory() as work, patch("nonos_qemu.watch.time.sleep") as sleep, \
                patch("nonos_qemu.watch.time.monotonic", side_effect=[0, 0.75, 1]), \
                patch("nonos_qemu.watch.time.time", side_effect=AssertionError("wall clock used")):
            self.assertEqual(watch(proc, Path(work) / "serial.log", 1, []), 0)
        sleep.assert_called_once_with(0.25)

    def test_gate_reaps_only_the_child_it_started(self):
        from nonos_qemu.watch import launch

        proc = Mock()
        proc.poll.return_value = None
        proc.wait.side_effect = [subprocess.TimeoutExpired("guest", 5), -9]
        with TemporaryDirectory() as work, patch("subprocess.Popen", return_value=proc) as start, \
                patch("nonos_qemu.watch.watch", return_value=1):
            self.assertEqual(launch(["guest"], Path(work) / "serial.log", 1, []), 1)
        start.assert_called_once_with(["guest"])
        self.assertEqual(proc.method_calls, [call.poll(), call.terminate(), call.wait(timeout=5),
                                             call.kill(), call.wait()])

    def test_capture_time_starts_after_boot_readiness(self):
        proc, capture = Mock(), Mock(seconds=30)
        proc.poll.return_value = None
        with TemporaryDirectory() as work, patch("nonos_qemu.watch.time.sleep") as sleep, \
                patch("nonos_qemu.watch.time.monotonic", side_effect=[0, 0, 0.75, 2, 30, 32]):
            serial = Path(work) / "serial.log"
            serial.write_text("workspace ready\n")
            self.assertEqual(watch(proc, serial, 1, ["workspace ready"], capture=capture), 0)
        capture.start.assert_called_once_with()
        self.assertEqual(sleep.call_args_list, [call(1), call(2)])

    def test_capture_is_never_started_without_readiness(self):
        proc, capture = Mock(), Mock(seconds=30)
        proc.poll.return_value = None
        with TemporaryDirectory() as work, patch("nonos_qemu.watch.time.sleep"), \
                patch("nonos_qemu.watch.time.monotonic", side_effect=[0, 0, 1]):
            self.assertEqual(watch(proc, Path(work) / "serial.log", 1,
                                   ["workspace ready"], capture=capture), 1)
        capture.start.assert_not_called()

    def test_running_guest_cannot_use_an_old_serial_marker(self):
        self.assertEqual(self.run_arm_with_serial(replace=False), 1)

    def test_running_guest_can_use_a_new_serial_marker(self):
        self.assertEqual(self.run_arm_with_serial(replace=True), 0)

    def run_arm_with_serial(self, replace):
        proc = Mock()
        proc.poll.return_value = None
        with TemporaryDirectory() as work:
            serial = Path(work) / "serial.log"
            serial.write_text("workspace ready\n")
            options = SimpleNamespace(tpm=False, headless=True, shown=False, vnc=None, smp=1,
                                      image="esp", mem="8G", serial=serial, timeout=1,
                                      expect=["workspace ready"], store_disk=None, lane=[])

            def spawn(_command):
                if replace:
                    serial.write_text("new boot\nworkspace ready\n")
                return proc

            with patch.object(arm, "command", return_value=["qemu-system-aarch64"]), \
                    patch("subprocess.Popen", side_effect=spawn), \
                    patch("nonos_qemu.watch.time.sleep"), \
                    patch("nonos_qemu.watch.time.monotonic", side_effect=[0, 0, 2]):
                return arm.run(options, work, (1920, 1080))
