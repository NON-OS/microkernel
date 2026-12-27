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

"""Each capsule as the tree states it: its Capsule.mk (feature, handle,
capability mask, what a person gets from it, the services it needs and what
it gives); and the build profiles of the flake. Nothing here is guessed: a
field the tree does not hold is empty."""

import os
import re

FIELD = re.compile(r"^(CAPSULE_[A-Z_]+)\s*:?=\s*(.*?)\s*$")
# A driver by the first thing it gives, in the order of the lists.
DRIVERS = (("display", "Screens"), ("keyboard", "Keyboards and mice"), ("pointer", "Keyboards and mice"),
           ("disk", "Disks and cards"), ("wifi", "Wi-Fi"), ("nic", "Wired network"), ("usb-host", "USB ports"), ("sound", "Sound"))
OTHER_DRIVERS = "Buses and other devices"
KINDS = ("test", "runtime", "tool", "app", "ai")


class Meta:
    """One capsule as its Capsule.mk declares it."""

    def __init__(self, slug, directory, fields):
        self.slug = slug
        self.dir = directory
        self.feature = fields.get("CAPSULE_FEATURE", "")
        self.program = fields.get("CAPSULE_BIN_NAME", "")
        self.handle = fields.get("CAPSULE_HANDLE", "")
        self.caps = fields.get("CAPSULE_REQUIRED_CAPS", "")
        self.optional_caps = fields.get("CAPSULE_OPTIONAL_CAPS", "")
        self.dev_only = fields.get("CAPSULE_DEV_ONLY", "") == "1"
        self.label = fields.get("CAPSULE_LABEL", "") or slug
        self.about = fields.get("CAPSULE_SUMMARY", "")
        self.without = fields.get("CAPSULE_WITHOUT", "")
        self.kind = fields.get("CAPSULE_KIND", "")
        # Each need as the names of which one will do.
        self.needs = tuple(tuple(n.split("|")) for n in fields.get("CAPSULE_NEEDS", "").split())
        self.wants = tuple(tuple(n.split("|")) for n in fields.get("CAPSULE_WANTS", "").split())
        self.provides = tuple(fields.get("CAPSULE_PROVIDES", "").split())
        ports = [fields.get("CAPSULE_SERVICE_ENDPOINT", "")] + fields.get("CAPSULE_INSTANCE_ENDPOINTS", "").split()
        self.serves = tuple(dict.fromkeys([self.handle] + [p.split(":")[2] for p in ports if p.startswith("service:")]))
        self.idle_beside = tuple(fields.get("CAPSULE_IDLE_BESIDE", "").split())
        self.peers = tuple(fields.get("CAPSULE_IPC_PEERS", "").split())
        self.source = f"{directory}/Capsule.mk"
        # A tool of the registry of the Terminal (userland/apps.list).
        self.registry = False
        # The file make builds of a program it does not compile from the tree.
        self.prebuilt = fields.get("CAPSULE_PREBUILT_BIN", "")

    @property
    def group(self):
        """test, runtime, app or ai as declared, and runtime for a tool: the
        group of programs and languages; else app, driver, network or system,
        by the handle and the slug."""
        if self.kind in ("test", "runtime", "app", "ai"):
            return self.kind
        if self.kind == "tool":
            return "runtime"
        if self.handle.startswith("app."):
            return "app"
        return "driver" if self.slug.startswith("driver-") else "network" if self.slug.startswith("net-") else "system"

    @property
    def reach(self):
        """Whether a person can use the machine through it: a window, or a login from afar."""
        return "remote-login" in self.provides or self.group in ("app", "ai") and ("compositor",) in self.needs

    @property
    def section(self):
        """The part of its group a driver is listed in."""
        gives = "wifi" if "wifi" in self.provides else next(iter(self.provides), "")
        return dict(DRIVERS).get(gives, OTHER_DRIVERS)


def declared(root):
    """{directory under userland: its CAPSULE_* fields, the first value of each}
    of every userland/*/Capsule.mk."""
    out = {}
    base = os.path.join(root, "userland")
    for d in sorted(os.listdir(base)):
        mk = os.path.join(base, d, "Capsule.mk")
        if not os.path.isfile(mk):
            continue
        fields = {}
        with open(mk, encoding="utf-8") as f:
            for line in f:
                m = FIELD.match(line)
                if m and m.group(1) not in fields:
                    fields[m.group(1)] = m.group(2)
        out[d] = fields
    return out


def registry_tools(root):
    """The slugs of userland/apps.list, the tools of the registry of the
    Terminal (tools/nonos-app), in its order."""
    try:
        with open(os.path.join(root, "userland/apps.list"), encoding="utf-8") as f:
            return [line.split()[0] for line in f if line.strip() and not line.lstrip().startswith("#")]
    except OSError:
        return []


def read_capsules(root):
    """{slug: Meta} for every userland/*/Capsule.mk with a slug, but those that
    say no image takes them: make has no rule for their program. Nor those for
    another processor (CAPSULE_ARCH): the images chosen here are for x86_64.
    A tool of the registry names no feature in its Capsule.mk: its feature is
    the one nonos-mk/capsule.mk gives it, nonos-capsule-<slug>, which turns on
    its entry of the registry (src/userspace/tool_capsules/apps.rs). A test
    among them is offered nowhere, as every test."""
    out = {}
    tools = set(registry_tools(root))
    for d, fields in declared(root).items():
        slug = fields.get("CAPSULE_SLUG")
        if slug in tools and not fields.get("CAPSULE_FEATURE") and fields.get("CAPSULE_KIND") != "test":
            fields = {**fields, "CAPSULE_FEATURE": f"nonos-capsule-{slug}"}
        registry = slug in tools
        if slug and "$" not in slug and not fields.get("CAPSULE_NOT_IN_IMAGE") \
                and fields.get("CAPSULE_ARCH", "x86_64") == "x86_64":
            out[slug] = Meta(slug, f"userland/{d}", fields)
            out[slug].registry = registry
    return out


def version(root):
    try:
        with open(os.path.join(root, "VERSION"), encoding="utf-8") as f:
            return f.read().strip()
    except OSError:
        return ""


def _nix(root):
    try:
        with open(os.path.join(root, "tools/nix/config.nix"), encoding="utf-8") as f:
            return f.read()
    except OSError:
        return ""


def nix_markers(root):
    """The kernel features the source tests by name, so that turning their
    members on alone does not do what they do (tools/nix/config.nix, markers)."""
    m = re.search(r"^  markers = \[([^\]]*)\]", _nix(root), re.M)
    return re.findall(r'"([^"]+)"', m.group(1)) if m else []


def nix_profiles(root):
    """The profiles of tools/nix/config.nix: [(name, about, loader, kernel
    features, features it drops)]."""
    text = _nix(root)
    try:
        body = text[text.index("  profiles = {"):text.index("  defaults = {")]
    except ValueError:
        return []
    quoted = lambda s: re.findall(r'"([^"]+)"', s)
    lists = {m.group(1): m.group(2) for m in re.finditer(r"^  (\w+Features) = ([^;]*);", text, re.M)}

    def named(words):
        """The features of a list expression: its own and those of the lists it adds."""
        return quoted(words) + [f for w in re.findall(r"\w+Features", words) if w in lists for f in named(lists[w])]
    out = []
    for m in re.finditer(r"^    ([a-z][a-z0-9-]*) = \{(.*?)^    \};", body, re.M | re.S):
        blk = m.group(2)
        about = re.search(r'about = "([^"]*)"', blk)
        loader = re.search(r'loader = "([^"]*)"', blk)
        kernel = re.search(r"kernel = \[([^\]]*)\]", blk)
        drop = re.search(r"drop = ([^;]*);", blk)
        if about and loader and kernel and drop:
            out.append((m.group(1), about.group(1), loader.group(1), quoted(kernel.group(1)), named(drop.group(1))))
    return out


def built_size(root, meta):
    """The bytes of the program make built for `meta`, or None while it has
    built none: its prebuilt file, the one the kernel embeds."""
    path = meta.prebuilt
    if not path or "$" in path:
        path = f"target/upstream-{meta.slug}/bin/{meta.slug}" if meta.registry else ""
    try:
        return os.path.getsize(os.path.join(root, path)) if path else None
    except OSError:
        return None


def size_words(n):
    """Bytes as a person reads them: 1.4 MB, 320 KB, or not built yet."""
    if n is None:
        return "not built yet"
    return f"{n / 1e6:.1f} MB" if n >= 1e6 else f"{max(1, round(n / 1e3))} KB"
