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
"""The rig server brought to the route NONOS takes. NONOS sends every
stream over Tor or Nym and never straight (userland/capsule_linux
net/connect/out.rs, NET_ANON), so a guest reaches the rig as a person
would: as a v3 onion service on live Tor, through net.anon.

The pinned C Tor (benchmarks/anon-network/fetch_pins.sh names its bundle
and sha256; read from there, so there is one pin) runs on this machine in
a folder of its own. Once it has bootstrapped, its control port makes a
new onion service in front of the server with ADD_ONION NEW:ED25519-V3
and Flags=DiscardPK,Detach: Tor keeps the key in memory for this run only,
never writes it and never hands it back, so no folder, log or artifact
holds it, and keeps the service until Tor itself ends: without Detach it
ends with the control connection that made it, which up() lets go.
The rig waits until every upload of its descriptor has been answered, or,
once a directory has taken it, SETTLE_S more: an upload whose circuit ends
before the directory answers is never answered at all. It then reaches the
service once through Tor itself, and says how long each of the three took.
Tor that does not bootstrap says so by name (Unreachable)."""

import hashlib
import os
import re
import socket
import struct
import subprocess
import tarfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PINS = ROOT / "benchmarks/anon-network/fetch_pins.sh"
# The port a guest dials: the one an SMP address names when it names none.
PORT = 5223
# How long each part may take. Chosen above what a hosted runner is seen
# to take; each run records what it took (times()).
BOOTSTRAP_S = 300
DESCRIPTOR_S = 300
FIRST_S = 300
# How long uploads still unanswered are waited for once one is taken.
SETTLE_S = 60
SERVICE_ID = re.compile(r"[a-z2-7]{56}")


class Unreachable(Exception):
    """Tor cannot be reached from this machine, or the service through it."""


def pin(text=None):
    """(bundle file name, its sha256, its URL) as fetch_pins.sh names them;
    ValueError when that script no longer says them."""
    text = PINS.read_text() if text is None else text
    name = re.search(r"^tor=(\S+)$", text, re.M)
    sha = re.search(r"^tor_sha=([0-9a-f]{64})$", text, re.M)
    url = re.search(r'"(https://dist\.torproject\.org/\S+/)\$tor"', text)
    if not (name and sha and url):
        raise ValueError(f"{PINS.relative_to(ROOT)} no longer names the Tor bundle, its sha256 and its URL")
    return name.group(1), sha.group(1), url.group(1) + name.group(1)


def fetched(cache, fetch):
    """The tor program of the pinned bundle, from `cache` or its release,
    held to the pin; ValueError naming the bytes when the release gives
    others: nothing is kept then."""
    name, sha, url = pin()
    home = Path(cache) / f"tor-{sha}"
    program = home / "tor/tor"
    if program.is_file():
        return program
    body = fetch(url)
    got = hashlib.sha256(body).hexdigest()
    if got != sha:
        raise ValueError(f"{url}: {len(body)} bytes with sha256 {got}, pinned {sha}; nothing kept")
    part = home.with_name(home.name + ".part")
    part.mkdir(parents=True, exist_ok=True)
    (part / name).write_bytes(body)
    with tarfile.open(part / name) as t:
        t.extractall(part, members=[m for m in t.getmembers() if m.name.startswith("tor/")], filter="data")
    (part / name).unlink()
    part.replace(home)
    return program


def torrc(folder):
    """Tor as the rig runs it: a client with a SOCKS port and a control port
    on 127.0.0.1 alone, picked free and written to files in `folder`, a
    cookie for the control port, and no onion service of its own: the
    service is made over the control port and its key never written."""
    folder = Path(folder)
    return "\n".join([
        f"DataDirectory {folder / 'data'}",
        "SocksPort 127.0.0.1:auto",
        "ControlPort 127.0.0.1:auto",
        f"ControlPortWriteToFile {folder / 'control'}",
        "CookieAuthentication 1",
        f"CookieAuthFile {folder / 'cookie'}",
        f"Log notice file {folder / 'tor.log'}",
        "AvoidDiskWrites 1",
        "",
    ])


def start_tor(program, folder):
    """Tor running from `folder` (torrc())."""
    folder = Path(folder)
    (folder / "data").mkdir(parents=True, exist_ok=True, mode=0o700)
    (folder / "torrc").write_text(torrc(folder))
    env = dict(os.environ, LD_LIBRARY_PATH=str(Path(program).parent))
    return subprocess.Popen([str(program), "-f", str(folder / "torrc"), "--defaults-torrc", os.devnull],
                            env=env, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT)


class Control:
    """The control port of Tor: commands out, replies and events in."""

    def __init__(self, folder, secs=60, clock=time):
        end = clock.time() + secs
        while not (Path(folder) / "control").is_file() or not (Path(folder) / "cookie").is_file():
            if clock.time() > end:
                raise Unreachable(f"Tor wrote no control port in {secs} s; its log is {Path(folder) / 'tor.log'}")
            clock.sleep(0.5)
        host, port = (Path(folder) / "control").read_text().strip().split("=", 1)[1].rsplit(":", 1)
        self.s = socket.create_connection((host, int(port)), 10)
        self.buf = b""
        self.events = []
        self.call("AUTHENTICATE " + (Path(folder) / "cookie").read_bytes().hex())

    def line(self, secs=None):
        self.s.settimeout(secs)
        while b"\r\n" not in self.buf:
            got = self.s.recv(4096)
            if not got:
                raise Unreachable("Tor closed its control port")
            self.buf += got
        out, self.buf = self.buf.split(b"\r\n", 1)
        return out.decode("utf-8", "replace")

    def call(self, cmd):
        """The reply lines of `cmd`; an event that comes first is kept for
        event(). Unreachable naming the reply when Tor refuses it."""
        self.s.sendall(cmd.encode() + b"\r\n")
        lines = []
        while True:
            got = self.line(60)
            if got.startswith("650"):
                self.events.append(got)
                continue
            lines.append(got)
            if len(got) >= 4 and got[3] == " ":
                break
        if not lines[-1].startswith("250"):
            raise Unreachable(f"Tor refused {cmd.split(' ', 1)[0]}: {lines[-1]}")
        return lines

    def event(self, secs):
        """The next event line within `secs`, or None."""
        if self.events:
            return self.events.pop(0)
        try:
            got = self.line(max(secs, 0.01))
        except socket.timeout:
            return None
        return got if got.startswith("650") else None


def phase(reply):
    """(percent, summary) of a status/bootstrap-phase reply."""
    text = " ".join(reply)
    n = re.search(r"PROGRESS=(\d+)", text)
    said = re.search(r'SUMMARY="([^"]*)"', text)
    return (int(n.group(1)) if n else 0), (said.group(1) if said else "no summary")


def bootstrapped(ctl, tor, secs=BOOTSTRAP_S, clock=time):
    """Seconds Tor took to bootstrap; Unreachable naming where it stopped."""
    began = clock.time()
    n, said = 0, "not started"
    while clock.time() - began < secs:
        if tor.poll() is not None:
            raise Unreachable(f"Tor ended with {tor.returncode} at {n}% of its bootstrap ({said})")
        n, said = phase(ctl.call("GETINFO status/bootstrap-phase"))
        if n >= 100:
            return clock.time() - began
        clock.sleep(2)
    raise Unreachable(f"Tor cannot be reached from this machine: its bootstrap stopped at {n}% ({said}) in {secs} s")


def add_onion(ctl, listen):
    """A new onion service on PORT in front of 127.0.0.1:`listen`, its key
    kept by Tor alone (DiscardPK), up until Tor ends (Detach); its service id, the 56 letters before
    .onion. ValueError when Tor hands back a key all the same."""
    ctl.call("SETEVENTS HS_DESC")
    reply = ctl.call(f"ADD_ONION NEW:ED25519-V3 Flags=DiscardPK,Detach Port={PORT},127.0.0.1:{int(listen)}")
    if any("PrivateKey" in r for r in reply):
        raise ValueError("Tor handed back the key of the onion service; it is never to leave Tor")
    sid = [r.split("=", 1)[1] for r in reply if r[4:].startswith("ServiceID=")]
    if len(sid) != 1 or not SERVICE_ID.fullmatch(sid[0]):
        raise Unreachable(f"Tor gave no v3 service id: {reply[-1]}")
    return sid[0]


def published(ctl, sid, secs=DESCRIPTOR_S, settle=SETTLE_S, clock=time):
    """Seconds until every upload of the descriptor of `sid` is answered, at
    least one of them taken, or until `settle` seconds after the first was
    taken; Unreachable saying what the directories did when none took it in
    `secs`."""
    began = clock.time()
    asked, uploads, taken, failed, first = {}, 0, 0, [], None
    while clock.time() - began < secs:
        left = secs - (clock.time() - began)
        if first is not None:
            left = min(left, first + settle - clock.time())
            if left <= 0:
                return clock.time() - began
        got = ctl.event(left)
        if got is None:
            continue
        words = got.split()
        if len(words) < 6 or words[1] != "HS_DESC" or words[3] != sid:
            continue
        what, hsdir = words[2], words[5]
        if what == "UPLOAD":
            asked[hsdir] = asked.get(hsdir, 0) + 1
            uploads += 1
        elif what in ("UPLOADED", "FAILED") and asked.get(hsdir):
            asked[hsdir] -= 1
            if what == "UPLOADED":
                taken += 1
                first = clock.time() if first is None else first
            else:
                failed.append(" ".join(w for w in words[6:] if w.startswith("REASON=")) or "no reason")
        if taken and not any(asked.values()):
            return clock.time() - began
    if taken:
        return clock.time() - began
    said = f"; {uploads} uploads to {len(asked)} directories, {len(failed)} refused, " \
           f"{sum(asked.values())} never answered" if asked else "; Tor asked no directory to take it"
    why = f" ({', '.join(sorted(set(failed)))})" if failed else ""
    raise Unreachable(f"no hidden-service directory took the descriptor of the rig in {secs} s{said}{why}")


def warnings(folder, n=5):
    """The last `n` warnings of Tor's log in `folder`, as one line."""
    try:
        lines = (Path(folder) / "tor.log").read_text(errors="replace").splitlines()
    except OSError:
        return ""
    said = [l.split("] ", 1)[-1] for l in lines if "[warn]" in l or "[err]" in l][-n:]
    return f"; Tor warned: {' | '.join(said)}" if said else ""


def socks_port(ctl):
    """The SOCKS port Tor listens on."""
    reply = ctl.call("GETINFO net/listeners/socks")
    m = re.search(r'"127\.0\.0\.1:(\d+)"', " ".join(reply))
    if not m:
        raise Unreachable("Tor names no SOCKS port")
    return int(m.group(1))


def socks_connect(port, host, to, secs):
    """A stream to `host`:`to` through the SOCKS5 port `port`; the reply
    code of the proxy, 0 when it is open."""
    s = socket.create_connection(("127.0.0.1", port), secs)
    try:
        s.settimeout(secs)
        s.sendall(b"\x05\x01\x00")
        if s.recv(2) != b"\x05\x00":
            return -1
        name = host.encode()
        s.sendall(b"\x05\x01\x00\x03" + bytes([len(name)]) + name + struct.pack(">H", to))
        head = s.recv(2)
        return head[1] if len(head) == 2 else -1
    finally:
        s.close()


def first_connection(port, onion, secs=FIRST_S, clock=time):
    """Seconds until a stream to `onion` on PORT opens through Tor, as a
    guest would open it; Unreachable with the last SOCKS reply when none
    does in `secs`."""
    began, code = clock.time(), None
    while clock.time() - began < secs:
        try:
            code = socks_connect(port, onion, PORT, max(secs - (clock.time() - began), 1))
        except OSError as e:
            code = str(e)
        if code == 0:
            return clock.time() - began
        clock.sleep(3)
    raise Unreachable(f"the onion service of the rig was published but not reached through Tor in {secs} s "
                      f"(last SOCKS reply {code})")


def times(t):
    """The line that says how long each part took."""
    return (f"the rig over Tor: bootstrap {t['bootstrap']:.1f} s, descriptor {t['descriptor']:.1f} s, "
            f"first connection {t['first']:.1f} s")


class Rig:
    """The server of the rig behind a new onion service, in `folder`:
    up() gives the address a guest is given, smp://FINGERPRINT@ID.onion,
    once its descriptor is published and a first stream has reached it;
    down() ends Tor and the server. `took` holds the seconds of each part."""

    def __init__(self, server, tor, folder, listen, clock=time):
        self.server_program, self.tor_program = server, tor
        self.folder, self.listen, self.clock = Path(folder), listen, clock
        self.tor = self.server = None
        self.took = {}

    def up(self, set_up, start):
        """`set_up(program, folder, listen, host, at)` and `start(program,
        folder, log)` are those of nonos_smp_rig."""
        tor_dir = self.folder / "tor"
        tor_dir.mkdir(parents=True, exist_ok=True, mode=0o700)
        self.tor = start_tor(self.tor_program, tor_dir)
        ctl = Control(tor_dir, clock=self.clock)
        try:
            self.took["bootstrap"] = bootstrapped(ctl, self.tor, clock=self.clock)
            sid = add_onion(ctl, self.listen)
            return self.serve(ctl, sid, set_up, start)
        except Unreachable as why:
            raise Unreachable(f"{why}{warnings(tor_dir)}") from None

    def serve(self, ctl, sid, set_up, start):
        """The server behind `sid`, its descriptor published and reached."""
        onion = f"{sid}.onion"
        smp_dir = self.folder / "smp"
        address = set_up(self.server_program, smp_dir, self.listen, "127.0.0.1", PORT)
        address = address.replace("@127.0.0.1:", f"@{onion}:", 1)
        self.server = start(self.server_program, smp_dir, open(self.folder / "server.out", "w"))
        self.took["descriptor"] = published(ctl, sid, clock=self.clock)
        if self.server.poll() is not None:
            raise Unreachable(f"the server of the rig ended: {(self.folder / 'server.out').read_text()[-300:]}")
        self.took["first"] = first_connection(socks_port(ctl), onion, clock=self.clock)
        return address

    def down(self):
        for p in (self.server, self.tor):
            if p is None:
                continue
            p.terminate()
            try:
                p.wait(timeout=30)
            except subprocess.TimeoutExpired:
                p.kill()
