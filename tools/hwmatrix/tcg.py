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

"""The emulator of What QEMU leaves out of a CPU model, asked of QEMU itself:
a paused machine with the model, and the warnings it prints for each
feature TCG cannot give."""

import re
import subprocess

WARNING = re.compile(r"TCG doesn't support requested feature: CPUID\.[0-9A-F]+H:E[A-D]X\.(\S+) \[bit \d+\]")
PROBE_SECONDS = 5


class ProbeError(RuntimeError):
    pass


def dropped(stderr):
    """The features named in the warnings of QEMU, once each, in order."""
    return tuple(dict.fromkeys(WARNING.findall(stderr)))


def probe(qemu, cpu):
    """The features TCG drops from `cpu` on q35. A model QEMU does not know
    is an error with the words of QEMU, never an empty set."""
    if not cpu:
        return ()
    argv = [qemu, "-accel", "tcg", "-cpu", cpu, "-machine", "q35", "-display", "none",
            "-nodefaults", "-S", "-monitor", "none"]
    try:
        proc = subprocess.run(argv, capture_output=True, text=True, timeout=PROBE_SECONDS)
        err = proc.stderr
        if proc.returncode != 0:
            raise ProbeError(f"{cpu}: qemu exited {proc.returncode}: {err.strip()[:200]}")
    except subprocess.TimeoutExpired as e:
        # A paused machine runs until stopped; the warnings come at start.
        err = e.stderr.decode(errors="replace") if isinstance(e.stderr, bytes) else (e.stderr or "")
    except OSError as e:
        raise ProbeError(f"{cpu}: {qemu} did not start: {e}") from e
    return dropped(err)
