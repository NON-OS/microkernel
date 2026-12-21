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
"""Each browser started headless on one URL, with a profile directory of
its own so no cache, history or warm state carries over from a load
before: a load is always cold. Chromium as root needs its sandbox off,
which only a root runner asks for. Chromium keeps its cookie key in a
plain file, not the desktop keyring: asked over D-Bus, a keyring that
never answers holds every load until its 25 s timeout."""

import os
import subprocess

BIN = {"firefox": ("firefox", "firefox"), "chromium": ("chrome-linux64", "chrome")}
SIZE = (1920, 1080)


def command(browser, pins, profile, url):
    path = os.path.join(pins, *BIN[browser])
    w, h = SIZE
    if browser == "firefox":
        return [path, "--headless", "--no-remote", "--profile", profile, f"--width={w}", f"--height={h}", url]
    argv = [path, "--headless=new", f"--user-data-dir={profile}", f"--window-size={w},{h}",
            "--no-first-run", "--no-default-browser-check", "--password-store=basic", url]
    if os.geteuid() == 0:
        argv.insert(1, "--no-sandbox")
    return argv


def version(browser, pins):
    r = subprocess.run([os.path.join(pins, *BIN[browser]), "--version"], capture_output=True, text=True)
    return (r.stdout or r.stderr).strip().splitlines()[-1] if (r.stdout or r.stderr) else "unknown"


def stop(p):
    p.terminate()
    try:
        p.wait(timeout=20)
    except subprocess.TimeoutExpired:
        p.kill()
        p.wait()
