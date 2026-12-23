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
capability mask, development only), the first sentence of the Role of its
README, the capsules its Cargo feature turns on, and the bus a driver sits
on; and the build profiles of the flake. Nothing here is guessed: a field the
tree does not hold is empty."""

import os
import re

FIELD = re.compile(r"^(CAPSULE_[A-Z_]+)\s*:?=\s*(.*?)\s*$")

# The bus each driver capsule sits on, by its slug, and what a device on that
# bus needs before it can do anything: a host controller of the bus. The kernel
# refuses the device driver without one ("no USB host present",
# src/userspace/init/spawn_plan/drivers_usb.rs; "no SPI host to ask",
# drivers_spi.rs). A driver not listed sits on PCI or the platform.
BUSES = (
    ("USB host controllers", ("driver-xhci", "driver-ehci", "driver-ohci", "driver-uhci")),
    ("USB devices", ("driver-usb-hub", "driver-usb-hid", "driver-usb-msc", "driver-usb-audio",
                     "driver-usb-mic", "driver-uvc", "driver-bt-usb", "driver-ccid", "driver-fido",
                     "driver-cdc-acm", "driver-cdc-ecm", "driver-cdc-ncm", "driver-rndis",
                     "driver-ax88179", "driver-rtl8153")),
    ("VirtIO", ("driver-virtio-blk", "driver-virtio-net", "driver-virtio-gpu", "driver-virtio-input",
                "driver-virtio-rng", "driver-virtio-scsi")),
    ("Hypervisor devices", ("driver-vmbus", "driver-netvsc", "driver-storvsc", "driver-vmmdev",
                            "driver-vmmouse", "driver-vmware-svga", "driver-vmxnet3", "driver-pvscsi")),
    ("I2C, SPI, GPIO, SMBus", ("driver-i2c-pci", "driver-i2c-hid", "driver-spi", "driver-spi-hid",
                               "driver-gpio", "driver-smbus")),
    ("Display", ("driver-bga", "driver-bootfb", "driver-intel-display")),
    ("Platform", ("driver-ps2-input",)),
)
OTHER_BUS = "PCI devices"
# A device driver of these buses needs one host of the bus on, the first by default.
NEEDS_HOST = {
    "USB devices": ("USB host controllers", ("driver-xhci", "driver-ehci", "driver-ohci", "driver-uhci")),
}
NEEDS_ONE_OF = {"driver-i2c-hid": ("driver-i2c-pci",), "driver-spi-hid": ("driver-spi",)}


def bus_of(slug):
    for name, slugs in BUSES:
        if slug in slugs:
            return name
    return OTHER_BUS


def needs_one_of(slug):
    """The capsules one of which `slug` needs on, by its bus, or ()."""
    host = NEEDS_HOST.get(bus_of(slug))
    if host and slug not in host[1]:
        return host[1]
    return NEEDS_ONE_OF.get(slug, ())


class Meta:
    """One capsule as its directory states it. `about` may be a function, so
    that a README is read only when its text is asked for."""

    def __init__(self, slug, directory, fields, about=""):
        self.slug = slug
        self.dir = directory
        self.feature = fields.get("CAPSULE_FEATURE", "")
        self.handle = fields.get("CAPSULE_HANDLE", "")
        self.caps = fields.get("CAPSULE_REQUIRED_CAPS", "")
        self.dev_only = fields.get("CAPSULE_DEV_ONLY", "") == "1"
        self._about = fields.get("CAPSULE_METADATA") or about
        self.source = f"{directory}/Capsule.mk"

    @property
    def about(self):
        if callable(self._about):
            self._about = self._about()
        return self._about

    @property
    def group(self):
        """system, driver, network or app, by its handle and its slug."""
        if self.handle.startswith("app."):
            return "app"
        return "driver" if self.slug.startswith("driver-") else "network" if self.slug.startswith("net-") else "system"


LINK = r'\((?:[^()"]|"[^"]*")*\)'


def unlinked(text):
    """Prose without its links: a citation of a line goes, other text stays."""
    text = re.sub(r",?\s*\[[^\]]*:\d[\d-]*\]" + LINK, "", text)
    return re.sub(r"\s*\(\s*\)", "", re.sub(r"\[([^\]]*)\]" + LINK, r"\1", text))


def role_sentence(readme):
    """The first sentence of the Role section of a README, or ''."""
    try:
        with open(readme, encoding="utf-8") as f:
            text = f.read()
    except OSError:
        return ""
    m = re.search(r"^## Role\s*\n(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not m:
        return ""
    # The first paragraph of prose: no code block, table, list or heading.
    section = re.sub(r"```.*?```", "", m.group(1), flags=re.S)
    for block in re.split(r"\n\s*\n", section):
        block = block.strip()
        if block and not block.startswith(("|", "-", "*", "#", "<", ">")):
            para = unlinked(" ".join(block.replace("`", "").split()))
            end = re.search(r"(?<=[a-z0-9)\]])\.(\s|$)", para)
            sentence = para[:end.start() + 1] if end else para
            if len(sentence) > 240:
                sentence = sentence[:240].rsplit(" ", 1)[0].rstrip(",;:(") + " \u2026"
            return sentence
    return ""


def read_capsules(root):
    """{slug: Meta} for every userland/*/Capsule.mk with a slug."""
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
        slug = fields.get("CAPSULE_SLUG")
        if slug and "$" not in slug:
            readme = os.path.join(base, d, "README.md")
            out[slug] = Meta(slug, f"userland/{d}", fields, lambda readme=readme: role_sentence(readme))
    return out


def version(root):
    try:
        with open(os.path.join(root, "VERSION"), encoding="utf-8") as f:
            return f.read().strip()
    except OSError:
        return ""


def nix_profiles(root):
    """The profiles of tools/nix/config.nix: [(name, about, loader, kernel
    features, features it drops)]."""
    try:
        with open(os.path.join(root, "tools/nix/config.nix"), encoding="utf-8") as f:
            text = f.read()
        body = text[text.index("  profiles = {"):text.index("  defaults = {")]
    except (OSError, ValueError):
        return []
    quoted = lambda s: re.findall(r'"([^"]+)"', s)
    lists = {m.group(1): quoted(m.group(2)) for m in re.finditer(r"^  (\w+Features) =[^;]*?\[(.*?)\]", text, re.M | re.S)}
    out = []
    for m in re.finditer(r"^    ([a-z][a-z0-9-]*) = \{(.*?)^    \};", body, re.M | re.S):
        blk = m.group(2)
        about = re.search(r'about = "([^"]*)"', blk)
        loader = re.search(r'loader = "([^"]*)"', blk)
        kernel = re.search(r"kernel = \[([^\]]*)\]", blk)
        drop = re.search(r"drop = ([^;]*);", blk)
        if about and loader and kernel and drop:
            dropped = quoted(drop.group(1)) + [f for w in re.findall(r"\w+Features", drop.group(1)) for f in lists.get(w, ())]
            out.append((m.group(1), about.group(1), loader.group(1), quoted(kernel.group(1)), dropped))
    return out
