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
"""The self-test of scripts/check_dev_scope.py: data as the flake gives it on
the tree, held clean, and each alteration of it refused: the carried set by
features alone, carried for every dev_only capsule, storeNames by manifest
alone, a closure building a capsule not carried, a release with devCapsules,
a release kernel guard that lets tide in or refuses standard, and a store
file under the target directory of echo that is not its ELF."""

import json


def sample(rows, groups, rule):
    """Data as the flake gives it on the tree, for the self-test."""
    case = lambda name, enabled: {"name": name, "release": False, "store": {}, "enabled": enabled}
    cases = [case("dev", []), case("java", ["nonos-capsule-java-test"]),
             case("r", ["nonos-capsule-r-test"])]
    for c in cases:
        c["list"] = sorted(rule.expected(c, rows, groups))
    guard = {"standard": {"embedded": True, "ready": True}, "added": [dict(feature=f, embedded=False, ready=False) for f in rule.ADDED]}
    return ({"outputs": cases[:1], "synthetic": cases[1:], "releases": [{"name": "standard", "devCapsules": False}],
             "guard": guard, "closure": cases[0]["list"]}, ["/nix/store/" + "a" * 32 + "-nonos-capsule-echo-dev.drv\n"])


def self_test(rows, groups, rule):
    (data, graphs), dev = sample(rows, groups, rule), sorted(e["slug"] for e in rows if e["dev_only"])
    e = next(r for r in rows if r["slug"] == "echo")
    echo = f"{e['dir']}/target/{e['target']}/release/{e['bin']}"
    alter = {
        "carried by features alone": lambda d, g, s: d["outputs"][0].update(list=[]),
        "carried for every dev_only": lambda d, g, s: d["outputs"][0].update(list=dev),
        "storeNames by manifest alone": lambda d, g, s: d["synthetic"][0]["list"].remove("java-test"),
        "a closure building cc-test": lambda d, g, s: g.append("/nix/store/" + "b" * 32 + "-nonos-capsule-cc-test-dev.drv"),
        "a release with devCapsules": lambda d, g, s: d["releases"][0].update(devCapsules=True),
        "a guard that lets tide in": lambda d, g, s: d["guard"]["added"][0].update(embedded=True),
        "a guard that refuses standard": lambda d, g, s: d["guard"]["standard"].update(ready=False),
        "a store file beside the ELF of echo": lambda d, g, s: s["dev"].append({"path": "/x", "file": echo + ".d"}),
    }
    missed = []
    for what, change in alter.items():
        d, g, s = json.loads(json.dumps(data)), list(graphs), json.loads(json.dumps(groups))
        missed += [] if change(d, g, s) or rule.failures(d, g, rows, s) else [what]
    base = rule.failures(data, graphs, rows, groups)
    print(f"dev-scope: self-test {'failed' if missed or base else 'passed'}: the sample held {base or 'clean'}, "
          f"{len(alter) - len(missed)} of {len(alter)} alterations refused {missed or ''}")
    return 1 if missed or base else 0
