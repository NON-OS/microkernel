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
"""What the lane proves, judged from command output so a test can read the
rules without a machine: the client namespace has no default route and no
address but its lane address, the bridge has no address on the host, an
outside address cannot be reached, and nsh says what it should of an honest
and of a tampered vault."""

from .plan import Lane

NS = lambda l: ["ip", "netns", "exec", l.netns]
# An address outside the lane, which must be unreachable from the namespace.
OUTSIDE = ("1.1.1.1", 443)


def probes(l=Lane()):
    """The commands whose output `judge` reads, by name."""
    connect = ("import socket,sys;s=socket.socket();s.settimeout(3);"
               f"sys.exit(0 if s.connect_ex({OUTSIDE!r})==0 else 1)")
    return {
        "routes4": NS(l) + ["ip", "-4", "route", "show"],
        "routes6": NS(l) + ["ip", "-6", "route", "show"],
        "addrs": NS(l) + ["ip", "-br", "addr", "show"],
        "bridge": ["ip", "-br", "addr", "show", "dev", l.bridge],
        "outside": NS(l) + ["python3", "-I", "-c", connect],
    }


def judge(out, l=Lane()):
    """The broken isolation rules, from `out`: the stdout of each probe and,
    for `outside`, its exit status. Empty when the lane is sealed."""
    bad = []
    for fam in ("routes4", "routes6"):
        for line in out[fam].splitlines():
            if line.startswith("default") or " via " in line:
                bad.append(f"{fam}: a route out: {line.strip()}")
    for line in out["addrs"].splitlines():
        name, _, *addrs = line.split() or [""]
        for a in addrs:
            if not (a.startswith(f"{l.client_ip}/") or a.startswith("127.0.0.1/")
                    or a.startswith("::1/") or a.startswith("fe80:")):
                bad.append(f"addrs: {name} holds {a}")
    if len(out["bridge"].split()) > 2:
        bad.append(f"bridge: the host holds an address on it: {out['bridge'].strip()}")
    if out["outside"] == 0:
        bad.append(f"outside: {OUTSIDE[0]}:{OUTSIDE[1]} answered from the namespace")
    return bad


def client(nsh, files, l=Lane(), handshake=300):
    """nsh in the namespace, for vault. `files` are the flags of nsh itself.
    With `--policy`, `--anchor` and `--state` among them, nsh dials the
    address the signed client policy names and resolves no name at all;
    otherwise the loose files (fleet, authority, releases, their
    --files-sha256, key, grant, as
    nsh-vps-runbook.md gives them) and vault by the name only the hosts file
    of the namespace knows."""
    signed = "--policy" in files
    dial = [] if signed else ["--connect", f"{l.vault_name}:{l.port}"]
    return NS(l) + [nsh] + dial + ["--host", l.vault_name,
                                   "--handshake", str(handshake)] + list(files)


# The refusal names nsh prints in brackets (nsh-v1-refusals.md). An honest
# development twin passes every check up to PCR 14 and is refused there by
# design; an unenrolled one is turned away before its proof. A tampered vault
# must be refused at a check before PCR 14.
HONEST = ("[Host(Attest(PathOnly))]", "[Aborted(Unenrolled)]")
EARLIER = ("ReleasePcrs", "Log", "Replay", "BootApplication", "Loader", "Quote", "Challenge",
           "Parse", "Version", "HostSig")


def verdict(kind, status, stderr):
    """Whether nsh said what it should of an `honest` or `tampered` vault."""
    if status != 255:
        return f"{kind}: nsh exited {status}, not 255"
    if kind == "honest":
        return None if any(h in stderr for h in HONEST) else f"honest: {stderr.strip()[-200:]}"
    if "PathOnly" in stderr or "Unenrolled" in stderr:
        return f"tampered: refused only where an honest vault is: {stderr.strip()[-200:]}"
    return None if any(e in stderr for e in EARLIER) else f"tampered: {stderr.strip()[-200:]}"
