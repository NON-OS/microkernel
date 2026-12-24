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
"""What the log lines of the network, DNS, Wi-Fi and browser capsules may
carry, read from their sources: never a URL, a host a person visited, an
SSID, an IP or MAC address, or cookie data. A capsule's line reaches the
serial console only in a build that echoes capsule lines (the kernel's
capsule-serial-debug, which no release image keeps), and every build
keeps it in the capsule's output inbox, so the line itself holds none.

  tagged     a "[TAG] ..." line formats no value whose name is one of those,
             but where TAGGED says the log is given a copy without it
  formatter  text of an address ("{}.{}.{}.{}", a MAC) is made only where
             FORMATTERS says it goes to a protocol, never to a line
  emitter    a function that writes a line and also handles one of those
             values is one EMITTERS says keeps the value out of the line,
             and handles no other of them"""

import re
from pathlib import Path

AREA = ("capsule_net_*", "capsule_browser", "capsule_socks5", "nonos_wifi_core", "capsule_driver_iwlwifi",
        "capsule_driver_mt7921", "capsule_driver_rtl88*", "nonos_route_link", "nonos_socket", "nonos_tls")
SENSITIVE = r"ssid|bssid|host|url|cookie|yiaddr|router|server_id|gw|mac|ip|ipv4|addr|address|dst|peer|domain|name"
TAGGED = {
    ("capsule_browser/src/browser/fetch/tick.rs", "host"): "kept whole at about:loads; the log is given load_log::log_copy",
}
FORMATTERS = {
    "capsule_net_sockets/src/tunnel/open.rs": "the address a tunnel asks its proxy for, in the SOCKS request",
    "capsule_net_anon/src/server/socks/request.rs": "the address of a SOCKS request, put to Tor's exit",
}
EMITTERS = {
    ("capsule_browser/src/browser/fetch/tick.rs", "styles_lapsed"):
        ({"host"}, "the log is given load_log::log_copy, the site put as a site"),
    ("capsule_driver_iwlwifi/src/setup/announce.rs", "announce"): ({"name"}, "the name of the card's model"),
    ("capsule_net_core/src/iface/dhcp/emit_lease_marker.rs", "emit_lease_marker"):
        ({"gw"}, "whether the lease named a gateway"),
    ("capsule_net_core/src/register.rs", "one"): ({"name"}, "the name of a service net.core serves"),
    ("capsule_net_core/src/server/handlers/dns/resolve_a.rs", "handle"):
        ({"name"}, "its line is fixed; the name asked is not in it"),
    ("capsule_net_core/src/setup/log.rs", "probe_log"): ({"name"}, "the name of a card's driver"),
    ("capsule_net_dhcp/src/dora/announce.rs", "lease"):
        ({"router", "server_id"}, "whether the lease named a gateway and a server"),
    ("capsule_net_sockets/src/server/handlers/connect/handle_host.rs", "connect_host"):
        ({"host", "ip", "name"}, "its line is fixed"),
    ("capsule_net_sockets/src/server/handlers/route_chosen.rs", "connect_way"): ({"ip"}, "its lines are fixed"),
    ("capsule_net_sockets/src/tunnel/open.rs", "begin"): ({"host", "ip", "name"}, "its lines are fixed"),
}
TAG = re.compile(r'"\[[A-Z][A-Za-z0-9 _-]{1,23}\][^"]*"')
HOLE = re.compile(r"\{([a-z_][a-z0-9_.]*)(?::[^}]*)?\}")
WORD = re.compile(rf"\b({SENSITIVE})\b", re.I)
PART = re.compile(rf"(^|[._])({SENSITIVE})($|[._])", re.I)
ADDRESS = re.compile(r'"\{\}\.\{\}\.\{\}\.\{\}"|\{:02[xX]\}:\{:02[xX]\}'
                     r"|\bfn\s+(write_octet_quad|\w*dotted\w*|ip_text|mac_text|write_ip|write_mac)\s*[<(]")
FN = re.compile(r"\bfn\s+([a-z_][a-z0-9_]*)\s*[<(]")
EMIT = re.compile(r"\b(debug_line_if_held|debug_line)\s*\(")
STRING = re.compile(r'b?"(?:\\.|[^"\\])*"')


def sources(root):
    base = Path(root) / "userland"
    for pattern in AREA:
        for d in sorted(base.glob(pattern)):
            for p in sorted((d / "src").rglob("*.rs")) if (d / "src").is_dir() else []:
                if p.name == "tests.rs" or p.name.endswith("_tests.rs") or "tests" in p.parent.parts:
                    continue
                yield p.relative_to(base).as_posix(), p.read_text()


def code(text):
    lines = (l for l in text.splitlines() if not l.strip().startswith("//"))
    return STRING.sub('""', "\n".join(lines))


def problems(root):
    out = []
    for rel, text in sources(root):
        for m in TAG.finditer(text):
            named = [n for n in HOLE.findall(m.group(0)) if PART.search(n) and (rel, n) not in TAGGED]
            if named:
                out.append(f"tagged: {rel} line {m.group(0)[:60]} formats {', '.join(named)}")
        if ADDRESS.search(text) and rel not in FORMATTERS:
            out.append(f"formatter: {rel} makes the text of an address and no one has said where it goes")
        starts = [m.start() for m in FN.finditer(text)] + [len(text)]
        for a, b in zip(starts, starts[1:]):
            body = text[a:b]
            if not EMIT.search(body):
                continue
            words = sorted({w.lower() for w in WORD.findall(code(body))})
            name = FN.match(body).group(1)
            allowed = EMITTERS.get((rel, name), (set(), ""))[0]
            if set(words) - allowed:
                out.append(f"emitter: {rel} {name} writes a line and handles {', '.join(sorted(set(words) - allowed))}")
    return out
