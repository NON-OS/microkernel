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

"""What the menu says about each capsule, read from the tree: its Capsule.mk
(feature, handle, capability mask, development only), the first sentence of
the Role of its README, the capsules its Cargo feature turns on, and the bus
a driver sits on. Nothing here is guessed: a field the tree does not hold is
left out of the help pane."""

import os
import re

try:
    import tomllib
except ImportError:  # Python before 3.11: no feature graph, no Cargo needs.
    tomllib = None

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
    """One capsule as its directory states it."""

    def __init__(self, slug, directory, fields, about):
        self.slug = slug
        self.dir = directory
        self.feature = fields.get("CAPSULE_FEATURE", "")
        self.handle = fields.get("CAPSULE_HANDLE", "")
        self.caps = fields.get("CAPSULE_REQUIRED_CAPS", "")
        self.dev_only = fields.get("CAPSULE_DEV_ONLY", "") == "1"
        self.about = fields.get("CAPSULE_METADATA") or about
        self.source = f"{directory}/Capsule.mk"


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
            para = " ".join(block.replace("`", "").split())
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
            out[slug] = Meta(slug, f"userland/{d}", fields, role_sentence(os.path.join(base, d, "README.md")))
    return out


def cargo_needs(root, features):
    """{feature: [features it turns on]} among `features`, from Cargo.toml."""
    if tomllib is None:
        return {}
    with open(os.path.join(root, "Cargo.toml"), "rb") as f:
        table = tomllib.load(f).get("features", {})
    want = set(features)
    return {f: [d for d in table.get(f, []) if d in want] for f in features}


def version(root):
    try:
        with open(os.path.join(root, "VERSION"), encoding="utf-8") as f:
            return f.read().strip()
    except OSError:
        return ""


def nix_profiles(root):
    """The profiles of tools/nix/config.nix: [(name, about, loader, kernel features)]."""
    try:
        with open(os.path.join(root, "tools/nix/config.nix"), encoding="utf-8") as f:
            text = f.read()
        body = text[text.index("  profiles = {"):text.index("  defaults = {")]
    except (OSError, ValueError):
        return []
    out = []
    for m in re.finditer(r"^    ([a-z][a-z0-9-]*) = \{(.*?)^    \};", body, re.M | re.S):
        blk = m.group(2)
        about = re.search(r'about = "([^"]*)"', blk)
        loader = re.search(r'loader = "([^"]*)"', blk)
        kernel = re.search(r"kernel = \[([^\]]*)\]", blk)
        if about and loader and kernel:
            out.append((m.group(1), about.group(1), loader.group(1), re.findall(r'"([^"]+)"', kernel.group(1))))
    return out
