# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""Following a headless or shown boot on its serial console."""

import os
import re
import subprocess
import time


def file_state(stat):
    """Return the identity and write state used to recognize an old log."""
    return stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns


def launch(cmd, serial, timeout, expect, capture=None):
    """Snapshot the old log and reap the child started for this boot."""
    previous = None
    if timeout:
        try:
            previous = file_state(os.stat(serial))
        except FileNotFoundError:
            pass
    proc = subprocess.Popen(cmd)
    try:
        return watch(proc, serial, timeout, expect, previous, capture) if timeout else proc.wait()
    finally:
        if proc.poll() is None:
            proc.terminate()
            try:
                proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                proc.kill()
                proc.wait()


def watch(proc, serial, timeout, expect, previous=None, capture=None):
    """Wait for live boot markers and, when requested, a full capture window."""
    deadline = time.monotonic() + timeout
    pending = [re.compile(p) for p in expect]
    waiting_to_capture = capture is not None
    while (remaining := deadline - time.monotonic()) > 0:
        time.sleep(min(2, remaining))
        try:
            with open(serial, errors="replace") as log:
                text = "" if file_state(os.fstat(log.fileno())) == previous else log.read()
        except FileNotFoundError:
            text = ""
        if "[INIT] capsule spawn incomplete" in text:
            return print("the serial console says [INIT] capsule spawn incomplete") or 1
        pending = [p for p in pending if not p.search(text)]
        if proc.poll() is not None:
            print(f"QEMU stopped (exit {proc.returncode}) before the boot finished")
            return 1
        if expect and not pending:
            if capture is None:
                return 0
            if not waiting_to_capture:
                try:
                    capture.tick()
                except (OSError, ValueError) as error:
                    print(f"cannot change the link: {error}")
                    return 1
            if waiting_to_capture:
                if time.monotonic() > deadline:
                    break
                try:
                    capture.start()
                except (OSError, ValueError) as error:
                    print(f"cannot start capture: {error}")
                    return 1
                deadline = time.monotonic() + capture.seconds
                waiting_to_capture = False
    if pending or waiting_to_capture:
        print("not on the serial console after %ds: %s" % (timeout, ", ".join(p.pattern for p in pending)))
        return 1
    if proc.poll() is not None:
        print(f"QEMU stopped (exit {proc.returncode}) before the boot finished")
        return 1
    if capture is not None and not capture.complete():
        print("the capture ended before every link change was made")
        return 1
    return 0
