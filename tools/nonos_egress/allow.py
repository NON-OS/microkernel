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
"""The allow-list: the names the image may send in the clear, and the
(address, port) pairs it pins, versioned. The committed file is the one a
reviewer read; scrape.py fails the run when the sources say otherwise."""

import json
from dataclasses import dataclass, field, replace

FORMAT = "nonos-egress-allow/1"
# The modes a boot is judged on: any (the whole list, every route at once),
# off (nothing at all), or the one route the person chose.
MODES = ("any", "off", "nym", "tor")
# The words each route's pinned peers are listed under (scrape.py).
ROUTE_PEERS = {"nym": "Nym ", "tor": "Tor "}


class BadAllowList(Exception):
    pass


@dataclass(frozen=True)
class Allow:
    names: frozenset = frozenset()
    peers: frozenset = frozenset()  # {(ip, port)} the image pins
    authorities: frozenset = frozenset()  # the peers whose consensus names relays
    what: dict = field(default_factory=dict, compare=False)


def parse(doc):
    if not isinstance(doc, dict) or doc.get("format") != FORMAT:
        raise BadAllowList(f"not {FORMAT}")
    try:
        names = frozenset(str(n) for n in doc["names"])
        rows = [(str(p["ip"]), int(p["port"]), str(p["what"]), bool(p.get("authority"))) for p in doc["peers"]]
    except (KeyError, TypeError, ValueError) as e:
        raise BadAllowList(f"malformed: {e}") from e
    peers = frozenset((ip, port) for ip, port, _, _ in rows)
    auth = frozenset((ip, port) for ip, port, _, a in rows if a)
    return Allow(names, peers, auth, {(ip, port): w for ip, port, w, _ in rows})


def load(path):
    with open(path) as f:
        return parse(json.load(f))


def for_mode(allow, mode):
    """What a boot on `mode` may send: on a route, only the peers listed
    under that route's name; Nym's TLS names only for Nym, and relays only
    from Tor's authorities, so only for Tor. off allows nothing, any the whole
    list. A peer listed under neither route is allowed only on any."""
    if mode not in MODES:
        raise ValueError(f"no mode {mode!r}: one of {', '.join(MODES)}")
    if mode == "any":
        return allow
    if mode == "off":
        return Allow()
    words = ROUTE_PEERS[mode]
    peers = frozenset(p for p in allow.peers if allow.what.get(p, "").startswith(words))
    names = allow.names if mode == "nym" else frozenset()
    authorities = allow.authorities & peers if mode == "tor" else frozenset()
    what = {p: w for p, w in allow.what.items() if p in peers}
    return replace(allow, names=names, peers=peers, authorities=authorities, what=what)
