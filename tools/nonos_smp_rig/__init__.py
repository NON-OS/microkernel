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
"""The SimpleX rig's SMP server: the simplexmq release the core's own
simplexmq line serves (the core, simplex-chat v7.0.3, is built on simplexmq
7.0.0.6), fetched once from its release and held to the sha256 pinned here,
since that release publishes no checksum file. It is set up in a folder of
its own, never /etc/opt or /var/opt, answers only on 127.0.0.1, where a
NONOS machine reaches it over live Tor through a new onion service in
front of it (onion.py), takes queues from anyone who reaches it and keeps
nothing past the run. Each setup makes a new server
key and fingerprint, and the address the guests are given names it.

  tools/nonos-smp-rig serve [--port PORT] [--dir DIR]
  tools/nonos-smp-rig pair --core SIMPLEX_CHAT"""

import hashlib
import os
import re
import subprocess
import urllib.request
from pathlib import Path

VERSION = "v7.0.1"
URL = f"https://github.com/simplex-chat/simplexmq/releases/download/{VERSION}/smp-server-ubuntu-22_04-x86-64"
SHA256 = "e70a6d11312a91246e7c70ff42c7b7ab5c0f18f3905f4ef9d1bb33f810b5daa4"
SIZE = 49635416
# Where the fetched server is kept between runs.
CACHE = Path(os.environ.get("NONOS_SMP_RIG_CACHE", Path.home() / ".cache/nonos/smp-rig"))
# The ports the server is set up with, one line of its ini.
PORT_LINE = re.compile(r"^port = .*$", re.M)
FINGERPRINT = re.compile(r"[A-Za-z0-9_+/=-]{43,44}")


def get(url):
    with urllib.request.urlopen(url, timeout=600) as r:
        return r.read()


def fetched(cache=CACHE, fetch=get):
    """The server program, from `cache` or its release, held to SHA256; a
    kept file that does not hold it is fetched again. ValueError naming the
    bytes when the release gives others: nothing is kept then."""
    at = Path(cache) / f"smp-server-{SHA256}"
    if at.is_file() and hashlib.sha256(at.read_bytes()).hexdigest() == SHA256:
        return at
    body = fetch(URL)
    got = hashlib.sha256(body).hexdigest()
    if got != SHA256 or len(body) != SIZE:
        raise ValueError(f"{URL}: {len(body)} bytes with sha256 {got}, pinned {SIZE} bytes with {SHA256}; nothing kept")
    at.parent.mkdir(parents=True, exist_ok=True)
    part = at.with_name(at.name + ".part")
    part.write_bytes(body)
    part.chmod(0o755)
    part.replace(at)
    return at


def env(folder):
    """The server's own folders, inside `folder`."""
    folder = Path(folder)
    return dict(os.environ, SMP_SERVER_CFG_PATH=str(folder / "cfg"), SMP_SERVER_LOG_PATH=str(folder / "log"))


def init_args(host):
    """`smp-server init`: an address naming `host`, queues for anyone, no
    web pages, no questions."""
    return ["init", "--ip", host, "--no-password", "--disable-web", "-y"]


def on_port(ini, port):
    """The ini text with the server on `port` alone: the release's default
    also takes 443, which the rig has no use for. ValueError when the ini
    has not exactly one port line."""
    if len(PORT_LINE.findall(ini)) != 1:
        raise ValueError("the server's ini has not exactly one port line")
    return PORT_LINE.sub(f"port = {int(port)}", ini)


def address(folder, host, port):
    """The address a guest is given: the setup's fingerprint at `host`."""
    fp = (Path(folder) / "cfg/fingerprint").read_text().strip()
    if not FINGERPRINT.fullmatch(fp):
        raise ValueError("the server's fingerprint is not one")
    return f"smp://{fp}@{host}:{int(port)}"


def set_up(program, folder, listen, host, at, run=subprocess.run):
    """A new server in `folder` on port `listen`; the address it is reached
    by at `host`, port `at`."""
    folder = Path(folder)
    for d in ("cfg", "log"):
        (folder / d).mkdir(parents=True, exist_ok=True)
    run([str(program), *init_args(host)], env=env(folder), check=True, capture_output=True)
    ini = folder / "cfg/smp-server.ini"
    ini.write_text(on_port(ini.read_text(), listen))
    return address(folder, host, at)


def start(program, folder, log):
    """The server running from `folder`, its lines into `log`."""
    return subprocess.Popen([str(program), "start"], env=env(folder), stdin=subprocess.DEVNULL,
                            stdout=log, stderr=subprocess.STDOUT)
