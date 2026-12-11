#!/usr/bin/env python3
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
"""The probes of the attest lane ask only for what reaches the attestation gate.

src/userspace/attest_refusal/probe.rs spawns proof_io tampered variants
with the caps `base` and the extra-cap fixture with `with_extra`. A request
outside the grant of the manifest is refused as GrantOutsideManifest, and an
install outside the image ceiling as [CEILING], each before the gate, so
the lane then proves nothing about the gate. Held here, with no make:
base inside the grant of proof_io and covering its required caps; with_extra
covering the caps of the fixture (mk/25-attest-refusal.mk ATTEST_REFUSAL_CAPS),
which add a bit to those of proof_io; and every install inside the committed
ceiling a make-built kernel bakes."""

import json
import re
import struct
import sys
from pathlib import Path

DEFS = "src/capabilities/types/defs.rs"
PROBE = "src/userspace/attest_refusal/probe.rs"
MK = "mk/25-attest-refusal.mk"
CAPSULES = "tools/nix/capsules.json"
CEILING = "nonos-data/trust/policy/image_capability_ceiling.bin"


def bits(defs_text):
    return {m.group(1): 1 << int(m.group(2)) for m in re.finditer(r"\b(\w+) = 1 << (\d+)", defs_text)}


def probe_caps(probe_text, names):
    """(base, with_extra) as probe.rs builds them from Capability bits."""
    def word(expr, known):
        total = 0
        for part in (p.strip() for p in expr.split("|")):
            m = re.fullmatch(r"Capability::(\w+)\.bit\(\)", part)
            if m:
                total |= names[m.group(1)]
            elif part in known:
                total |= known[part]
            else:
                raise ValueError(f"{PROBE}: cannot read {part!r}")
        return total
    got = {}
    for name in ("base", "with_extra"):
        m = re.search(rf"let {name} = ([^;]+);", probe_text)
        if not m:
            raise ValueError(f"{PROBE}: no `let {name}`")
        got[name] = word(m.group(1), got)
    return got["base"], got["with_extra"]


def problems(base, extra, req, opt, fixture, ceiling):
    install = lambda r, o, asked: r | (o & asked)
    if base & ~(req | opt) or req & ~base:
        yield f"base {base:#x} is not proof_io's grant {req:#x}/{opt:#x}: GrantOutsideManifest before the gate"
    if extra & ~(fixture | opt) or fixture & ~extra:
        yield f"with_extra {extra:#x} is not the fixture's {fixture:#x}: GrantOutsideManifest before the gate"
    if not fixture & ~req:
        yield f"the fixture's caps {fixture:#x} add nothing to proof_io's {req:#x}"
    for what, word in (("proof_io", install(req, opt, base)), ("the fixture", install(fixture, opt, extra))):
        if word & ~ceiling:
            yield f"{what} installs {word:#x}, outside the image ceiling {ceiling:#x}: [CEILING] before the gate"


def self_test():
    ok = list(problems(0x18, 0x19, 0x18, 0x100, 0x19, 0x7D))
    assert ok == [], ok
    assert any("GrantOutsideManifest" in p for p in problems(0x19, 0x19, 0x18, 0x100, 0x19, 0x7D))
    assert any("CEILING" in p for p in problems(0x18, 0x1A, 0x18, 0x100, 0x1A, 0x7D))
    assert any("add nothing" in p for p in problems(0x18, 0x18, 0x18, 0x100, 0x18, 0x7D))
    names = {"IPC": 8, "Memory": 16, "CoreExec": 1}
    text = "let base = Capability::IPC.bit() | Capability::Memory.bit();\nlet with_extra = base | Capability::CoreExec.bit();"
    assert probe_caps(text, names) == (0x18, 0x19)
    print("check_attest_probe_caps: self-test passed")
    return 0


def main(argv):
    if "--self-test" in argv:
        return self_test()
    root = Path(__file__).resolve().parent.parent
    try:
        base, extra = probe_caps((root / PROBE).read_text(), bits((root / DEFS).read_text()))
        m = re.search(r"(?m)^ATTEST_REFUSAL_CAPS := (\S+)", (root / MK).read_text())
        fixture = int(m.group(1), 0)
        io = next(e for e in json.loads((root / CAPSULES).read_text()) if e["slug"] == "proof-io")
        ceiling = struct.unpack("<Q", (root / CEILING).read_bytes())[0]
    except (ValueError, AttributeError, StopIteration, OSError) as e:
        print(f"attest-probe-caps: cannot read the lane: {e}", file=sys.stderr)
        return 1
    found = list(problems(base, extra, int(io["required_caps"], 16), int(io["optional_caps"], 16),
                          fixture, ceiling))
    for p in found:
        print(f"attest-probe-caps: {p}", file=sys.stderr)
    if not found:
        print(f"attest-probe-caps: base {base:#x}, with_extra {extra:#x}, fixture {fixture:#x}, "
              f"all inside the ceiling {ceiling:#x}")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
