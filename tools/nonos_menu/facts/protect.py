# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What protects the image, the signing key of the checkout, what each app may
do and the options for work on NØNOS itself."""

from nonos_config.options import OPTIONS
from nonos_config.protection import holders, opt_ins, protections
from nonos_own_keys import FOLDER
from nonos_own_keys import there as made

from . import Page, Row

LOADERS = {"standard-qemu": ("Standard", "Checks every signature and proof, and starts in a window too"),
           "standard": ("Standard, real machines", "Checks every signature and proof"),
           "production": ("Production", "Also asks for Secure Boot and a TPM")}
DEVELOPMENT = ("capsule-serial-debug", "nonos-log-tail", "nonos-shared-group-posture")


def act(p):
    kind, _, name = p.change.partition(":")
    if kind == "opt":
        return ("option", name)
    return {"loader": ("pick", "loader"), "rollback": ("type", "rollback")}.get(kind, ())


def rows(app):
    found = protections(app.choice, app.cat)
    out = [Row(p.name, p.label, p.state, p.about, "weak" if p.weaker else "plain", act(p), p.more) for p in found
           if p.name not in ("serial", "log", "group")]
    key = next(i for i, r in enumerate(out) if r.key == "signature")
    out[key] = Row("signature", "Signature", "Development key", "Made on this computer; a release has the release keys", "weak", ("open", "key"), found[0].more)
    out.append(Row("rights", "What each app may do", "", "Who can use keys, disks and the network", "plain", ("open", "rights")))
    out.append(Row("development", "For development", "", "Options that help to find faults", "plain", ("open", "development")))
    n = sum(p.weaker for p in found)
    return Page("Security", out, f"{n} weaker than a release" if n else "As strong as a release", bool(n))


def loaders(app):
    now = app.choice.loader
    return Page("Loader", [Row(k, name, "Chosen" if k == now else "", about, "on" if k == now else "plain", ("set", "loader", k))
                           for k, (name, about) in LOADERS.items()])


def development(app):
    c, out = app.choice, []
    state = {p.name: p for p in protections(c, app.cat)}
    for name, feature in (("serial", DEVELOPMENT[0]), ("log", DEVELOPMENT[1]), ("group", DEVELOPMENT[2])):
        p = state[name]
        out.append(Row(feature, p.label, p.state, p.about, "weak" if p.weaker else "plain", ("option", feature), p.more))
    for p in opt_ins(c):
        out.append(Row(p.name, p.label, p.state, p.about, "weak" if p.weaker else "off", ("dev", p.name), p.more))
    return Page("For development", out)


def tools(app):
    """The option that is no matter of safety."""
    o = next(o for o in OPTIONS if o.feature == "nonos-tool-capsules")
    on = o.feature in app.choice.options
    return Row(o.feature, "Command-line tools", "On" if on else "Off", "Counts code, writes patterns, shows colours",
               "on" if on else "off", ("option", o.feature), o.about)


def rights(app):
    from .parts import names
    out = [Row(word, word[:1].upper() + word[1:], f"{len(who)} part{'s' * (len(who) != 1)}", names(app, who, 2), "plain",
               ("words", word[:1].upper() + word[1:], names(app, who)), names(app, who))
           for word, who in holders(app.choice, app.cat)]
    return Page("What each app may do", out)


def key(app):
    """Where the keys of the checkout are; their bytes are never read."""
    there = made(app.root)
    out = [Row("where", "Development keys", "There" if there else "Not made yet",
               f"In {FOLDER}, readable by you alone" if there else "The first build makes them", "on" if there else "off", (),
               "Your images are signed with these keys. They are made on this computer and stay here. No release is signed with them.")]
    if there:
        out.append(Row("backup", "Copy it somewhere safe", "", "Asks for a place; the menu never shows a key", "plain", ("do", "backup"),
                       "Without these keys you cannot sign an update for a machine that trusts them."))
    else:
        out.append(Row("make", "Make them now", "", "Made here, and they stay on this computer", "plain", ("do", "make-key")))
    return Page("Development keys", out)
