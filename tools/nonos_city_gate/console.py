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
"""The Terminal console in front before a gate types into it. A Terminal
opens on its street (the world) unless it was last left in the console;
Ctrl+` steps between the two, and once a step ends the Terminal writes
`[WORLD] stepped: the shell in front` or `... the street in front` to the
serial log. Typed text reaches the shell only with the shell in front."""

from .stages import Stopped

STEP = "ctrl+grave_accent"
SHELL = "[WORLD] stepped: the shell in front"
STREET = "[WORLD] stepped: the street in front"
STEP_WAIT = 30


def in_front(log):
    """What the last step left in front, "shell" or "street"; the street
    when no step has ended yet, since a Terminal opens on it."""
    shell, street = log.rfind(SHELL), log.rfind(STREET)
    return "shell" if shell > street else "street"


def steps(log):
    """How many steps have ended in `log`."""
    return log.count(SHELL) + log.count(STREET)


def to_console(qmp, serial):
    """Press Ctrl+` until the shell is in front, at most twice; raises
    Stopped when no step ends or the shell never comes to the front."""
    for _ in range(2):
        if in_front(serial.text()) == "shell":
            return
        before = steps(serial.text())
        qmp.key(STEP, 1)
        serial.wait(lambda t: steps(t) > before, 1, STEP_WAIT, "the Terminal stepping into its console")
    if in_front(serial.text()) != "shell":
        raise Stopped("the Terminal console never came to the front")
