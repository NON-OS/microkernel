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
"""The head of summary.md: what a CMP-NET run ran, on what and when, so
its table can be read and repeated. Each client's version is what the
binary run printed, never what the pins are meant to hold."""

import os
import re
import subprocess
import time


def output(argv, env=None):
    return subprocess.run(argv, capture_output=True, text=True, env=env).stdout


def head(root, pins, arti, exits, tor=False, **run):
    """Markdown lines, one fact each: the commit, the date, the version of
    each client that ran (`tor` says whether C Tor did), and the run's own
    settings in `run`."""
    facts = {"commit": output(["git", "-C", root, "rev-parse", "HEAD"]).strip(),
             "date": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime())}
    tor_dir = os.path.join(pins, "tor")
    if tor:
        printed = output([os.path.join(tor_dir, "tor"), "--version"], dict(os.environ, LD_LIBRARY_PATH=tor_dir))
        facts["tor"] = (printed.splitlines() or ["no version printed"])[0]
    if arti:
        facts["arti"] = output([arti, "--version"]).strip()
    if exits:
        nym = output([os.path.join(pins, "nym-socks5-client"), "--version"])
        facts["nym"] = " ".join(re.findall(r"^(?:Build Version|Commit SHA):\s+(\S+)", nym, re.M))
        facts["nym exits listed"] = len(exits)
    else:
        run.pop("seed", None)
    facts.update(run)
    return "".join(f"- {k}: {v}\n" for k, v in facts.items())
