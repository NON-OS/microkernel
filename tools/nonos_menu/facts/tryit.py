# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The machine a start of the image in a window gets: one row for each field
of nonos_config/boots.py, with the words a person reads for each value."""

from nonos_config import boots
from nonos_config.jobs import starts

from . import Page, Row
from .build import started

# {field: (name, {value: (words, what it means)})}; "" is what nonos-qemu takes by itself.
FIELDS = {
    "smp": ("Processors", {"": ("Up to 8", "As many as this computer has free, 8 at most"),
                           "1": ("1", "The slowest, and the easiest to follow"), "2": ("2", ""), "4": ("4", ""), "8": ("8", "")}),
    "mem": ("Memory", {"": ("8 GB", "Enough for the desktop and a small AI model"), "4G": ("4 GB", "The desktop without an AI model"),
                       "8G": ("8 GB", "Enough for the desktop and a small AI model"), "16G": ("16 GB", "For a middle-sized AI model"),
                       "32G": ("32 GB", "For a large AI model")}),
    "tpm": ("Security chip", {"crb": ("TPM 2.0", "Keeps secrets and refuses older images"), "tis": ("TPM 2.0, older", "The same chip on its older connection"),
                              "none": ("None", "A machine without a TPM")}),
    "iommu": ("Device protection", {"intel": ("Intel", "An IOMMU as Intel machines have it"), "amd": ("AMD", "An IOMMU as AMD machines have it"),
                                    "off": ("None", "NØNOS stops, unless the boot menu may go on without")}),
    "gpu": ("Graphics card", {"virtio-gpu": ("Virtual", "The fastest in a window"), "bga": ("Simple", "The older card of QEMU"),
                              "gop": ("Firmware only", "The text of the start and no desktop")}),
    "screen": ("Screen size", {"": ("1920 by 1080", "The size of the window"), "1280x800": ("1280 by 800", "For a small screen"),
                               "1920x1080": ("1920 by 1080", "The size of the window"), "2560x1440": ("2560 by 1440", "For a large screen")}),
    "net": ("Internet", {"nat": ("Through this computer", "The guest reaches the internet"), "isolated": ("Cut off", "A network card with nothing behind it"),
                         "off": ("No card", "The machine has no network card")}),
    "capture": ("Record the traffic", {"off": ("No", ""), "on": ("Yes", "Every packet of the guest goes into a file under target")}),
    "data": ("Disk", {"virtio": ("Virtual", "The fastest in a window"), "nvme": ("NVMe", "As in most machines since 2017"),
                      "ahci": ("SATA", "As in older machines")}),
    "blank": ("Empty second disk", {"": ("None", "Add one to try the installer"), "16": ("16 GB", "The installer can write NØNOS to it"),
                                    "64": ("64 GB", "The installer can write NØNOS to it"), "256": ("256 GB", "Room for AI models too")}),
    "packages": ("App drive", {"": ("None", "The file of a drive with more apps and languages")}),
    "models": ("Model drive", {"": ("None", "The file of a drive with AI models")}),
}
FREE = {"smp": "How many processors, 1 to 256:", "mem": "Memory, such as 12G or 6144M:", "screen": "Screen size, such as 1600x900:",
        "blank": "Size of the disk in GB, 3 to 2048:", "packages": "File of the app drive:", "models": "File of the model drive:"}


def words(field, value):
    """(value, meaning) in words; a value typed by hand reads as it is."""
    known = FIELDS[field][1]
    if value in known:
        return known[value]
    return value, {"packages": "A drive with more apps and languages", "models": "A drive with AI models"}.get(field, "Your own value")


def values(field):
    """The values Space goes through, each that reads the same once."""
    seen, out = set(), []
    for value, (shown, _) in FIELDS[field][1].items():
        if shown not in seen:
            seen.add(shown)
            out.append(value)
    return out


def row(app, field):
    value = getattr(app.choice, field)
    shown, about = words(field, value)
    if len(shown) > 30:
        shown = "…" + shown[-29:]
    return Row(field, FIELDS[field][0], shown, about, "plain", ("pick", field), help_of(field))


def help_of(field):
    return ("This changes the machine of every start in a window on this computer, from the menu or from make, "
            "once saved. A real machine has what it has. In make: ") + boots.BY_NAME[field].make + "="


def rows(app):
    stops = [b for b in starts(app.choice, app.cat) if b.whole]
    first = started(app, "boot-image")
    if stops:
        first = Row("boot-image", "Start the image", "Would not start", "Enter says why", "weak", ("problem", "start"))
    out = [first] + [row(app, f.name) for f in boots.FIELDS]
    out.append(Row("starts", "Other starts", "", "The installer, the development image, the full system", "plain", ("open", "starts")))
    return Page("Try it", out, "Runs in a window here")


def starts_page(app):
    return Page("Other starts", [started(app, n) for n in ("boot-install", "boot-installed", "dev-boot", "boot-full", "boot")])


def picks(app, field):
    """The values of one field, one a row."""
    now = getattr(app.choice, field)
    known = FIELDS[field][1]
    seen, out = set(), []
    for value, (shown, about) in known.items():
        if shown in seen:
            continue
        seen.add(shown)
        mine = words(field, now)[0] == shown
        out.append(Row(value, shown, "Chosen" if mine else "", about, "on" if mine else "plain", ("set", field, value)))
    if now not in known:
        out.append(Row(now, words(field, now)[0], "Chosen", "Your own value", "on", ("set", field, now)))
    if field in FREE:
        out.append(Row("other", "Something else", "", "Type it", "plain", ("type", field)))
    return Page(FIELDS[field][0], out)
