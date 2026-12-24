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
"""lines.py over the tree as it stands, then over copies with one leak
planted each: a line that formats a host or an SSID, an address written
out as text, a line writer that handles a MAC, and an allowed writer
that starts handling an address too. Each must be named."""

import shutil
from pathlib import Path
from tempfile import TemporaryDirectory

from .lines import AREA, problems

ROOT = Path(__file__).resolve().parents[2]


def copy(work):
    dst = Path(work)
    for pattern in AREA:
        for d in (ROOT / "userland").glob(pattern):
            if (d / "src").is_dir():
                shutil.copytree(d / "src", dst / "userland" / d.name / "src")
    return dst


def plant(root, rel, text):
    p = root / "userland" / rel
    p.write_text(p.read_text() + text)


def edit(root, rel, old, new):
    p = root / "userland" / rel
    s = p.read_text()
    assert old in s, f"{rel}: {old!r}"
    p.write_text(s.replace(old, new, 1))


def caught(leak, kind, why):
    with TemporaryDirectory() as work:
        root = copy(work)
        assert problems(root) == [], "a clean copy is clean"
        leak(root)
        found = problems(root)
        assert any(f.startswith(kind + ":") for f in found), f"{why} not caught: {found}"


DNS = "capsule_net_dns/src/server/route_chosen.rs"
LEASE = "capsule_net_core/src/iface/dhcp/emit_lease_marker.rs"


def line_rules():
    assert problems(ROOT) == [], problems(ROOT)
    caught(lambda r: plant(r, DNS, '\nfn f(host: &str) -> String { format!("[DNS] asked {host}\\n") }\n'),
           "tagged", "a line naming the host asked")
    caught(lambda r: plant(r, DNS, '\nfn f(ssid: &str) -> String { format!("[DNS] on {ssid}\\n") }\n'),
           "tagged", "a line naming the network joined")
    caught(lambda r: plant(r, DNS, '\nfn f(a: [u8; 4]) -> String { format!("{}.{}.{}.{}", a[0], a[1], a[2], a[3]) }\n'),
           "formatter", "an address made into text")
    caught(lambda r: plant(r, DNS, "\nfn write_octet_quad(b: &mut [u8], at: usize, q: [u8; 4]) -> usize { 0 }\n"),
           "formatter", "an address writer")
    caught(lambda r: plant(r, DNS, "\nfn f(mac: [u8; 6]) { let _ = debug_line(&mac); }\n"),
           "emitter", "a line writer handling a MAC")
    caught(lambda r: edit(r, LEASE, "pub fn emit_lease_marker(gw: [u8; 4]) {",
                          "pub fn emit_lease_marker(gw: [u8; 4], ip: [u8; 4]) {"),
           "emitter", "the lease line handling the address again")
