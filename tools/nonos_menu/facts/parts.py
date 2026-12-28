# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The rows of components: the apps, the parts of the system, the drivers by
what they are for, the network and the AI; and what the panel and the details
say of one."""

from dataclasses import replace

from nonos_config import capsules
from nonos_config.capsules import built_size, size_words
from nonos_config.capabilities import brief, held

from nonos_dev_image import medium

from . import Page, Row, Side

KINDS = ("Screens", "Keyboards and mice", "Disks and cards", "Wi-Fi", "Wired network", "USB ports", "Sound", capsules.OTHER_DRIVERS)
# The names of the kinds on the screen, and what having none means.
DEVICES = {"Screens": ("Screens", "nothing appears on the screen"), "Keyboards and mice": ("Keyboards and mice", "nobody can type"),
           "Disks and cards": ("Disks", "files are gone at power off"), "Wi-Fi": ("Wi-Fi", "no wireless network"),
           "Wired network": ("Wired network", "no cable network"), "USB ports": ("USB", "nothing plugged in works"),
           "Sound": ("Sound", "no sound"), capsules.OTHER_DRIVERS: ("Other devices", "none is needed to start")}


def label(app, slug):
    return app.cat.metas[slug].label


def names(app, slugs, most=99):
    """Names in a sentence: A, B and 3 more."""
    some = [label(app, s) for s in slugs]
    rest = len(some) - most
    if rest > 0:
        return ", ".join(some[:most]) + f" and {rest} more"
    return " and ".join([", ".join(some[:-1])] * (len(some) > 1) + some[-1:])


def said(text):
    """A sentence of a Capsule.mk as a list shows it: with the name of the
    system as it is written, and no full stop, since it stands alone."""
    return text.replace("NONOS", "NØNOS").rstrip(".")


def part(app, slug):
    """The row of one component."""
    m, on = app.cat.metas[slug], app.choice.on
    if slug in app.cat.mandatory:
        value, tone = "Always on", "plain"
    elif slug not in on:
        value, tone = "Off", "off"
    elif app.cat.idle(slug, on):
        value, tone = "On, not used", "off"
    else:
        value, tone = ("Does not work", "weak") if app.cat.lacks(slug, on) else ("On", "on")
    return Row(slug, m.label, value, said(m.about), tone, ("turn", slug), slug=slug)


def by_name(app, slugs):
    return [part(app, s) for s in sorted(slugs, key=lambda s: label(app, s).lower())]


def count(rows):
    """18 of 21 on, of the rows that are components."""
    some = [r for r in rows if r.slug]
    return f"{sum(r.value != 'Off' for r in some)} of {len(some)} on" if some else ""


def listed(app, title, slugs, more=()):
    rows = by_name(app, slugs)
    rows = [r for r in rows if r.value != "Always on"] + [r for r in rows if r.value == "Always on"] + list(more)
    return Page(title, rows, count(rows))


def apps(app):
    return listed(app, "Apps", app.cat.group("app"))


def group(app, key, name, slugs, about):
    """A row that opens a list of its own."""
    on = sum(s in app.choice.on for s in slugs)
    return Row(key, name, f"{on} of {len(slugs)} on", about, "on" if on else "off", ("open", key))


def system(app):
    cat = app.cat
    mine = [s for s in cat.group("system") if s not in REMOTE]
    page = listed(app, "System", mine)
    more = []
    if cat.group("test"):
        more.append(group(app, "tests", "Tests and probes", cat.group("test"), "For work on NØNOS. A person has no use for them"))
    page.rows += more
    return page


def size_of(app, slug):
    """How large make built a program, as a sentence: 4.1 MB, or Not built yet."""
    words = size_words(built_size(app.cat.root, app.cat.metas[slug]))
    return words[:1].upper() + words[1:]


def programs(app):
    """Python, each tool of the Terminal and the other runtimes, each on or
    off; its details say how large make built it."""
    cat = app.cat
    mine = sorted(cat.group("runtime"), key=lambda s: label(app, s).lower())
    rows = [replace(part(app, s), more=f"{said(cat.metas[s].about)}. {size_of(app, s)}, as make built it last.")
            if cat.metas[s].registry else part(app, s) for s in mine]
    rows += [Row(s, m.label, "App drive", said(m.about), "plain", (), "It is not in the image. It comes with an app drive beside it.")
             for s, m in cat.beside_image.items()]
    rows += [Row(f"language:{p}", what, f"{size / 1e6:.0f} MB",
                 f"Typed in the Terminal as {words}; version {version}", "plain", (),
                 f"Its image, {size / 1e6:.1f} MB, is on the stick of make full and installs from it the first time "
                 "a word of it is typed. On a live start what it unpacks stays in memory until power off.")
             for p, what, words, version, size in medium.languages(cat.root)]
    return Page("Programs and languages", rows, count(rows))


def tests(app):
    return listed(app, "Tests and probes", app.cat.group("test"))


REMOTE = ("nsh-front", "nsh-attest", "socks5", "prove-fetch")


def hardware(app):
    """The drivers by what they are for, and what this computer has."""
    rows, found = [], app.machine.devices
    if found is not None:
        need = [d for d in found if d.slugs]
        rows.append(Row("computer", "Only what this computer has", f"{len(need)} devices" if len(need) != 1 else "1 device",
                        "Reads the devices of this computer and picks their drivers", "plain", ("open", "computer")))
    for kind in KINDS:
        slugs = [s for s in app.cat.group("driver") if app.cat.metas[s].section == kind]
        if not slugs:
            continue
        name, none = DEVICES[kind]
        on = [s for s in slugs if s in app.choice.on]
        about = names(app, on, 2) if on else f"None on: {none}"
        rows.append(Row(kind, name, f"{len(on)} of {len(slugs)} on", about, "on" if on else "off", ("open", "drivers:" + kind)))
    drivers = app.cat.group("driver")
    return Page("Hardware", rows, f"{sum(s in app.choice.on for s in drivers)} of {len(drivers)} drivers on")


def drivers(app, kind):
    return listed(app, DEVICES[kind][0], [s for s in app.cat.group("driver") if app.cat.metas[s].section == kind])


def computer(app):
    """The devices of this computer, each with the driver that serves it."""
    rows, missing = [], 0
    for d in app.machine.devices or ():
        if not d.slugs:
            missing += 1
            rows.append(Row(d.where, d.what, "No driver", f"NØNOS has none for {d.ids}", "weak"))
            continue
        on = [s for s in d.slugs if s in app.choice.on]
        rows.append(Row(d.where, d.what, "On" if on else "Off", f"{names(app, on or d.slugs[:1])}, for {d.ids}", "on" if on else "off",
                        ("some", d.slugs[:1])))
    if rows:
        rows.insert(0, Row("only", "Turn on only these drivers", "", "Every other driver goes off, those of QEMU stay", "plain", ("do", "computer")))
    return Page("This computer", rows, f"{missing} without a driver" if missing else "", bool(missing),
                "This computer does not say which devices it has.")


def network(app):
    cat = app.cat
    alone = [s for s in cat.group("network") if s in cat.metas and cat.metas[s].idle_beside]
    mine = [s for s in cat.group("network") if s not in alone] + [s for s in REMOTE if s in cat.metas]
    page = listed(app, "Network", mine)
    for kind in ("Wi-Fi", "Wired network"):
        slugs = [s for s in cat.group("driver") if cat.metas[s].section == kind]
        if slugs:
            page.rows.append(group(app, "drivers:" + kind, {"Wi-Fi": "Wi-Fi cards", "Wired network": "Network cards"}[kind], slugs,
                                   names(app, [s for s in slugs if s in app.choice.on], 2) or "None on"))
    if alone:
        page.rows.append(group(app, "alone", "Single parts", alone, "Each does one piece of what Network does whole"))
    return page


def single(app):
    return listed(app, "Single parts", [s for s in app.cat.group("network") if app.cat.metas[s].idle_beside])


def side(app, slug):
    """What a component may do, what it needs and what the kernel refuses it."""
    cat, on = app.cat, app.choice.on
    m = cat.metas[slug]
    may, cannot = brief(m.caps, cat.caps, m.optional_caps)
    parts = []
    if may:
        more = [(f"and {len(may) - 4} more", False)] if len(may) > 4 else []
        parts.append(("It may", may[:4] + more))
    needs = needed(app, slug)
    if needs:
        off = [n for n, there in needs if not there]
        state = f"Off: {', '.join(off[:2])}" if off else "It is on." if len(needs) == 1 else "Both are on." if len(needs) == 2 else "All are on."
        parts.append(("It needs", [(", ".join(n for n, _ in needs[:3]) + (f" and {len(needs) - 3} more" if len(needs) > 3 else ""), False),
                                   (state, bool(off) and slug in on)]))
    if cannot:
        parts.append(("It cannot", [(words, False) for words in cannot[:3]]))
    return Side(m.label, parts)


def needed(app, slug):
    """[(name, whether it is on)] of what a component cannot work without."""
    cat, on, out = app.cat, app.choice.on, []
    for need in [(cat.metas[n].handle,) for n in cat.needs[slug]] + list(cat.metas[slug].needs):
        given = [s for s in cat.meets(need) if s in on]
        first = given or cat.first(need) or cat.meets(need)
        if first and label(app, first[0]) not in [n for n, _ in out]:
            out.append((label(app, first[0]), bool(given)))
    return out


def details(app, slug):
    """Everything the tree says of one component."""
    cat, m = app.cat, app.cat.metas[slug]
    users = [] if slug in cat.mandatory else cat.needed_by(slug, set(cat.metas) - set(m.idle_beside))
    sure, asked = held(m.caps, cat.caps), held(m.optional_caps, cat.caps)
    may = [words for some in sure for words in some]
    may += [words + ", in a build that allows it" for some in asked for words in some if words not in may]
    row = part(app, slug)
    text = [(said(m.about) + ".", "soft"), ("Now", "dim"), (row.value + (". Every image has it" if slug in cat.mandatory else ""), "soft"),
            ("It needs", "dim"), (", ".join(n for n, _ in needed(app, slug)) or "Nothing beyond the kernel", "soft")]
    if m.registry:
        text += [("Its size", "dim"), (f"{size_of(app, slug)}, the program make built last", "soft")]
    if m.without:
        text += [("Without it", "dim"), (m.without[:1].upper() + m.without[1:], "soft")]
    text += [("Needed by", "dim"), (names(app, users) if users else "Nothing else in this list", "soft"), ("It may", "dim")]
    text += [(words[:1].upper() + words[1:], "soft") for words in may] or [("Only run, and talk to the parts it needs", "soft")]
    text += [("For work on the source", "dim"), (f"Id {slug}. Service {m.handle}. Kernel feature {m.feature}. Rights {m.caps or 'none'}.", "soft"),
             (m.source, "soft")]
    return Page(m.label, text=text, act=("turn", slug))
