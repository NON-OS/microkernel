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
"""The bytes between vttest and the terminals of a walk: vttest on a pty
of its own, what it writes fed to vt-session, the framed process around
nonos_vt, and to a reference terminal when a Tee is set, the answers of
one terminal alone written back, and the screen read when vttest has been
quiet. drive.py decides the keys; this only carries and reads."""

import fcntl
import os
import select
import struct
import subprocess
import termios
import time

QUIET_S = 0.4


class Session:
    """vt-session over pipes: feed(bytes) -> replies, screen() -> text."""

    def __init__(self, binary):
        self.p = subprocess.Popen([binary, "80", "24"], stdin=subprocess.PIPE, stdout=subprocess.PIPE)

    def _answer(self, tag):
        head = self.p.stdout.readline().decode().split()
        if len(head) != 2 or head[0] != tag:
            raise RuntimeError(f"vt-session answered {head!r}, not {tag}")
        return self.p.stdout.read(int(head[1]))

    def feed(self, data):
        self.p.stdin.write(b"D %d\n" % len(data) + data)
        self.p.stdin.flush()
        return self._answer("R")

    def screen(self):
        self.p.stdin.write(b"S\n")
        self.p.stdin.flush()
        return self._answer("T").decode(errors="replace")

    def close(self):
        self.p.stdin.close()
        self.p.wait()
        self.p.stdout.close()


def spawn(vttest):
    """vttest on a new pty of 80 by 24, its controlling terminal; (process, master fd)."""
    master, slave = os.openpty()
    fcntl.ioctl(slave, termios.TIOCSWINSZ, struct.pack("HHHH", 24, 80, 0, 0))

    def own_tty():
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)

    p = subprocess.Popen([vttest, "24x80.80"], stdin=slave, stdout=slave, stderr=slave,
                         env=dict(os.environ, TERM="xterm"), preexec_fn=own_tty, close_fds=True)
    os.close(slave)
    return p, master


def settle(master, session, limit):
    """Relay until vttest has been quiet QUIET_S on a screen that is not
    blank, or `limit` s pass; the screen. A reset test clears the screen and
    waits before it draws again, and a blank screen is never a step."""
    end = time.monotonic() + limit
    while True:
        screen = _quiet(master, session, end)
        if screen.strip() or time.monotonic() >= end:
            return screen


class Tee:
    """Another terminal shown the same walk: what vttest writes goes to it
    too, and its replies, not those of vt-session, go back to vttest, so
    vttest talks to that terminal alone. vt-session still reads the screen,
    only to decide the next key of the walk."""

    def __init__(self, to_term, from_term):
        self.to_term, self.from_term = to_term, from_term


# Set by a walk shown to another terminal (xterm_walk.py); None otherwise.
TEE = None


def _quiet(master, session, end):
    last = time.monotonic()
    while time.monotonic() < end and time.monotonic() - last < QUIET_S:
        fds = [master] + ([TEE.from_term] if TEE else [])
        ready, _, _ = select.select(fds, [], [], 0.05)
        if TEE and TEE.from_term in ready:
            answer = os.read(TEE.from_term, 65536)
            if answer:
                os.write(master, answer)
        if master in ready:
            try:
                data = os.read(master, 65536)
            except OSError:
                break
            if not data:
                break
            if TEE:
                os.write(TEE.to_term, data)
            reply = session.feed(data)
            if reply and not TEE:
                os.write(master, reply)
            last = time.monotonic()
    return session.screen()
