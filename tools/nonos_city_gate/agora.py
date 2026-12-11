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
"""The Agora gate: two booted images on one host, each with the network
(--net nat), meet and one visits the other over the Nym mixnet. The first
the address of city, from its own [CITY-AGORA] line, is typed into the second
guest Terminal and copied, and the second city pastes it."""

import re
import time
from contextlib import ExitStack

from .run import City, stop

TAG = "[CITY-AGORA] "
ADDRESS = re.compile(r"address ([0-9a-f]{192})$")
VISIT = re.compile(r"visit (served|made) peer ([0-9a-f]{16}) city ([0-9a-f]{32}) through record (\d+)$")
MIXNET = 900


def said(text):
    """The [CITY-AGORA] lines' words, in order."""
    return [l.split(TAG, 1)[1].strip() for l in text.splitlines() if TAG in l]


def address(text):
    """The address of the city, once net.nym gave it."""
    found = [m.group(1) for m in map(ADDRESS.match, said(text)) if m]
    return found[-1] if found else None


def peers(text):
    """The last peers line, as {address prefix: log id}."""
    lines = [l for l in said(text) if l == "peers" or l.startswith("peers ")]
    if not lines:
        return {}
    return dict(p.split(":", 1) for p in lines[-1].split()[1:])


def visits(text, way):
    """The visits `way` (served or made), each as a dict."""
    out = []
    for m in map(VISIT.match, said(text)):
        if m and m.group(1) == way:
            out.append({"peer": m.group(2), "city": m.group(3), "through_record": int(m.group(4))})
    return out


def wait(city, ready, what, seconds):
    city.serial.wait(lambda t: ready(t), 5, seconds // 5, what)


def run_agora(args):
    if args.net != "nat":
        raise ValueError("the Agora gate needs the network: --net nat")
    with ExitStack() as stack:
        host = City(args)
        peer = City(args, out=args.out + ".peer", at=args.peer_at)
        stack.callback(stop, peer.qemu)
        host = stack.enter_context(host)
        wait(host, address, "the first city's address", MIXNET)
        me = address(host.serial.text())
        host.qmp.key("a", 2)
        host.qmp.key("o", 2)
        peer.clip = me
        peer = stack.enter_context(peer)
        wait(peer, address, "the second city's address", MIXNET)
        peer.qmp.key("a", 2)
        peer.qmp.key("p", 2)
        prefix = me[:16]
        wait(peer, lambda t: prefix in peers(t), "the first city among the second's peers", 120)
        peer.qmp.key("g", 2)
        wait(host, lambda t: peers(t), "the second city's greeting", MIXNET)
        host.qmp.key("g", 2)
        named = lambda t: peers(t).get(prefix, "0" * 32) != "0" * 32
        wait(peer, named, "the first city's greeting", MIXNET)
        peer.qmp.key("v", 2)
        wait(peer, lambda t: visits(t, "made"), "the visit", MIXNET)
        h, p = host.serial.text(), peer.serial.text()
        out = {"size": args.size, "host_address": me, "peer_address": address(p),
               "served": visits(h, "served"), "made": visits(p, "made")}
        if not out["served"] or out["made"][-1]["city"] != peers(p)[prefix]:
            host.keep(out, TAG.strip())
            peer.keep(out, TAG.strip())
            raise ValueError(f"the visit is not the first city's log served: {out}")
        peer.keep(out, TAG.strip())
        return host.keep(out, TAG.strip())
