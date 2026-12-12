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
"""Which cases erlang-test runs, from the listing of
userland/nonos_erlang/suite/erlang_test_list.erl: a case runs unless a
function it reaches by name meets a rule of RULES, in order, or lies in a
module erlang-test does not carry, or is a function of ct or test_server
the runner does not give (suite/ct.erl, suite/test_server.erl). The
reason of the first rule met is the reason of the skip. A call made
through apply or a variable module is not seen by the listing; such a
case runs, and fails if the call fails."""

import argparse
import re
import sys

from .given import GIVEN, SHIMS

# (reason, pattern over M:F/A), in order.
RULES = (
    ("ends or restarts the emulator the runner is in",
     r"^(erlang:halt/\d|init:(stop|restart|reboot)/\d)$"),
    ("starts or reaches another node: no distribution and no epmd",
     r"^((peer|slave|net_kernel|net_adm|rpc|erpc|global|global_group|erl_epmd|auth|dist_util"
     r"|ct_rpc|ct_slave):.*|test_server:(start_peer|start_node|stop_node|peer_name|node_name)/\d"
     r"|erlang:(spawn/[24]|spawn_link/[24]|spawn_opt/[35]|monitor_node/[23]|set_cookie/\d"
     r"|disconnect_node/1))$"),
    ("starts a program or a port: NONOS starts no process from here",
     r"^(os:cmd/\d|erlang:open_port/2|open_port/2|inet_gethost_native:.*)$"),
    ("uses the network",
     r"^(gen_tcp|gen_udp|gen_sctp|socket|inet_res|inet_tcp|inet6_tcp|inet_udp|inet_sctp"
     r"|httpc|ssl):.*$"),
    ("loads a shared object: NONOS has no dynamic loader",
     r"^(erl_ddll:.*|erlang:load_nif/2)$"),
)


# SUITE/CASE or SUITE/GROUP/.../CASE, as suite/erlang_test_cases.erl reads it.
NAME = re.compile(r"^[^\s:/]+(/[^\s:/]+)+$")


class Malformed(Exception):
    pass


def reason(calls, modules):
    """Why a case that reaches `calls` is left out, or None when it runs."""
    for why, pattern in RULES:
        for c in calls:
            if re.match(pattern, c):
                return f"{why} ({c})"
    for c in calls:
        mod = c.split(":", 1)[0]
        if mod in SHIMS and c not in GIVEN:
            return f"calls {c}, which the runner does not give"
        if mod not in modules and mod not in SHIMS:
            return f"calls {c}, of a module erlang-test does not carry"
    return None


def cases(listing, modules):
    """The lines of cases.txt of the lines of a listing, with `modules`
    the set of the modules erlang-test carries."""
    out = []
    for line in listing:
        words = line.split()
        if not words:
            continue
        if words[0] == "broken" and len(words) >= 2:
            raise Malformed(f"the suite {words[1]} does not list its cases: {' '.join(words[2:])}")
        if words[0] != "case" or len(words) < 2 or not NAME.match(words[1]):
            raise Malformed(f"not a line of the listing: {line.rstrip()}")
        why = reason(words[2:], modules)
        out.append(f"skip {words[1]}: {why}" if why else f"run {words[1]}")
    if not any(o.startswith("run ") for o in out):
        raise Malformed("the listing gives no case to run")
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_erlang.select", description=__doc__.split("\n\n")[0])
    ap.add_argument("listing", help="the listing of suite/erlang_test_list.erl")
    ap.add_argument("modules", help="the modules erlang-test carries, one a line")
    a = ap.parse_args(argv)
    with open(a.modules, encoding="utf-8") as f:
        modules = set(f.read().split())
    with open(a.listing, encoding="utf-8") as f:
        try:
            lines = cases(f, modules)
        except Malformed as e:
            print(f"nonos_erlang.select: {e}", file=sys.stderr)
            return 1
    print("# Made by python3 -m nonos_erlang.select (tools/nonos_erlang/select.py).")
    print("\n".join(lines))
    return 0


if __name__ == "__main__":
    sys.exit(main())
