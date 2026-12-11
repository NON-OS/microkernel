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
"""The two sides held together, and the lines that say so."""


def compare(lin, non):
    paths = sorted(set(lin) | set(non))
    ok = lambda side, p: side.get(p, {}).get("status") == "ok"
    lost_pkgs = [(p, non.get(p, {}).get("status", "not run")) for p in paths if ok(lin, p) and not ok(non, p)]
    lost_tests = []
    for p in paths:
        if p in lin and p in non:
            lost_tests += [(p, t) for t in sorted(non[p]["fail"] & lin[p]["pass"])]
    count = lambda side, k: sum(len(v[k]) if isinstance(v[k], set) else v[k] for v in side.values())
    return {
        "packages": len(paths),
        "ok": {"nonos": sum(ok(non, p) for p in paths), "linux": sum(ok(lin, p) for p in paths)},
        "tests_pass": {"nonos": count(non, "pass"), "linux": count(lin, "pass")},
        "tests_fail": {"nonos": count(non, "fail"), "linux": count(lin, "fail")},
        "not_run_on_nonos": [p for p in paths if p not in non],
        "lost_packages": lost_pkgs,
        "lost_tests": lost_tests,
    }


def lines(r):
    out = [f"go test std: packages ok NONOS {r['ok']['nonos']} of {r['packages']}, Linux {r['ok']['linux']}; "
           f"tests pass NONOS {r['tests_pass']['nonos']}, Linux {r['tests_pass']['linux']}; "
           f"ok on Linux and not on NONOS {len(r['lost_packages'])}; "
           f"tests passing on Linux and failing on NONOS {len(r['lost_tests'])}"]
    out += [f"  package {p}: {why}" for p, why in r["lost_packages"]]
    out += [f"  test {p} {t}" for p, t in r["lost_tests"]]
    return out
