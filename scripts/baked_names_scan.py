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
"""What check_baked_names.py reads: spawn site names, the kernel's tables,
and each capsule's signed namespace from its Capsule.mk."""

import re
from pathlib import Path

LOAD = "src/kernel_core/process_spawn/capsule_spawn/from_vfs/load"
SERVES = "src/services/registry"
LITERAL = r'\bname: "([^"]+)"|const SERVICE_NAME: &str = "([^"]+)"|pub const JOB: &str = "([^"]+)"'


def spawn_names(root: Path) -> set:
    """Every name a baked spawn site declares: its spec, its Linux roles,
    its tool table; and the names the kernel serves for a Linux run."""
    names = set()
    for p in (root / "src").rglob("*.rs"):
        rel, text = str(p.relative_to(root)), p.read_text(errors="ignore")
        if rel.startswith(LOAD):
            continue
        tools = "tool_capsules" in rel
        if not ("CapsuleSpecVerified" in text or tools or ("capsule_linux" in rel and "roles" in rel)):
            continue
        names |= {next(g for g in m.groups() if g) for m in re.finditer(LITERAL, text)}
        if tools:
            names |= set(re.findall(r'b?"(tool\.[a-z0-9._-]+)"', text))
    names |= served_names(root)
    return names | store_children(root, names)


def store_children(root: Path, baked: set) -> set:
    """The capsules a baked capsule starts from the store by path
    (std::process on /capsules/<name>.elf), as spawn_proof starts std_tests:
    the parent is the spawn site, and the child's name is held for it."""
    services = {}
    for mk in (root / "userland").glob("*/Capsule.mk"):
        svc = re.search(r"CAPSULE_SERVICE_ENDPOINT\s*:=\s*service:\d+:(\S+)", mk.read_text())
        if svc:
            services[mk.parent] = svc.group(1)
    known = set(services.values())
    out = set()
    for d, name in services.items():
        if name not in baked or not (d / "src").is_dir():
            continue
        for p in (d / "src").rglob("*.rs"):
            out |= set(re.findall(r'"/capsules/([a-z0-9_]+)\.elf"', p.read_text(errors="ignore"))) & known
    return out


def served_names(root: Path) -> set:
    """The root of the endpoints the kernel registers for a Linux run that
    asks (MkServeOne), and the capsules it holds them to: no spawn site
    declares either, and no load may take either (serve_rule.rs, serves.rs)."""
    rule, table = root / SERVES / "serve_rule.rs", root / SERVES / "serves.rs"
    if not (rule.exists() and table.exists()):
        return set()
    names = set(re.findall(r'^\s*\("([a-z0-9._-]+)", \w+\),', table.read_text(), re.M))
    root_name = re.search(r'SERVE_PREFIX: &str = "([^"]+)\.";', rule.read_text())
    return names | ({root_name.group(1)} if root_name else set())


def table(root: Path) -> dict:
    text = "".join((root / LOAD / f).read_text() for f in ("baked_names.rs", "baked_apps.rs"))
    return dict(re.findall(r'\("([^"]+)", "([^"]*)"\)', text))


def families(root: Path) -> list:
    m = re.search(r"FAMILIES: &\[&str\] = &\[([^\]]*)\]", (root / LOAD / "baked_names.rs").read_text())
    return re.findall(r'"([^"]+)"', m.group(1)) if m else []


def namespaces(root: Path) -> dict:
    owned = {}
    for mk in (root / "userland").glob("*/Capsule.mk"):
        t = mk.read_text()
        ns = re.search(r"CAPSULE_NAMESPACE\s*:=\s*(\S+)", t)
        svc = re.search(r"CAPSULE_SERVICE_ENDPOINT\s*:=\s*service:\d+:(\S+)", t)
        if ns and svc:
            owned[svc.group(1)] = ns.group(1)
    return owned
