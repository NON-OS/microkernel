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
"""What a person does at the keyboard for two of the figures, sent as key
events over the monitor socket of QEMU, as tools/nonos-drive sends them.

A Linux program starts the way a user starts one: the Terminal `linux
true`, typed and entered. The Terminal runs it through MkToolRun
(capsule_terminal tool_spawn.rs), which starts tool.linux, the Linux
personality, and it runs the built-in BusyBox `true`. An nsh session does
not reach that path: the shell of nsh.front is the shared nonos_shell, which has
no `linux` command, and the Terminal takes a command only from its keyboard
and from the Launchpad tiles of the desktop shell.

The install figure takes setup with Install chosen, then the installer
screens. Both walks follow setup fourteen steps as
tools/nonos_zero_state/steps/setup.steps takes them (the setup wizard
server/order.rs)."""

import sys
import time

from nonos_records import launch
from nonos_records.boot import QMP, ROOT

sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))
from qmp import Qmp  # noqa: E402
from nonos_drive.step import run  # noqa: E402

# The name, the computer name and the lock passphrase: lower-case letters,
# which every layout setup offers types alike, past the lock eight-character
# floor (userland/nonos_lock/src/rules.rs).
WORD = "recordsprobe"
# What Confirm asks for: the last four characters of the serial of the target,
# NONOS-TARGET (tools/nonos_qemu/machine.py), in lower case.
CONFIRM = "rget"


def setup(mode, first_wait):
    """Enter on each step default but `mode` on the Mode step; the name,
    the computer name and the lock passphrase (twice) typed."""
    rest = ["key:ret", "wait:15"] * 7  # network, route, privacy, look, Qwen, apps, software
    return ["until:[SETUP-WIZARD] capsule spawned:1800", f"wait:{first_wait}", "key:ret",
            "wait:20", f"type:{WORD}", "key:ret", "wait:20", "key:ret", "wait:20", *mode,
            "wait:20", *rest, *[f"type:{WORD}", "key:ret", "wait:20"] * 3, "key:ret"]


# After the review, the boot lock screen, the live-session offer, a Terminal.
DESKTOP = [*setup(["key:ret"], 60), "until:name=desktop_shell:1800", "wait:150",
           f"type:{WORD}", "key:ret", "wait:40", "key:esc", "wait:5", "key:ctrl+alt+t", "wait:40"]

# After the review the installer takes the screen: Welcome, Proofs, Disks
# (Enter on the first row, the blank target), Confirm. One Enter more than
# the screens need lands on Confirm, where Enter does nothing until the word
# matches, so a screen that comes up late never has the word typed into it.
INSTALL = [*setup(["key:end", "wait:3", "key:ret"], 360), "wait:60", "key:ret", "wait:20",
           "key:ret", "wait:30", "key:ret", "wait:20", "key:ret", "wait:5",
           f"type:{CONFIRM}", "key:ret", "until:[INSTALL] :3600"]


def walk(steps, log):
    """Take `steps` on the machine; whether every one happened."""
    q = Qmp(str(QMP), wait=600)
    try:
        return all(run(q, s, log.parent, str(log)) for s in steps), q
    except (OSError, ConnectionError) as e:
        print(f"nonos-records: the machine went away during the steps: {e}", flush=True)
        return False, q


def linux_true(runs, secs=300):
    """An act for boot(): to a Terminal, then `linux true` typed `runs`
    times, each once the exit line of the last one is on the serial log."""
    def act(log):
        ok, q = walk(DESKTOP, log)
        for done in range(runs if ok else 0):
            q.type_text("linux true")
            q.key("ret")
            end = time.monotonic() + secs
            while len(launch.ended(log.read_text(errors="replace"))) <= done:
                if time.monotonic() > end:
                    return print(f"nonos-records: linux true {done + 1} never ended", flush=True)
                time.sleep(0.5)
            time.sleep(1)
    return act


def installer(log):
    """An act for boot(): setup with Install, then the installer to its line."""
    walk(INSTALL, log)
