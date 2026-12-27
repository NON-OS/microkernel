# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Building the choice, what came out of it, and every other target of make."""

import os
import shlex

from nonos_need import NIX
from nonos_need.install import ADDRESS

from . import Page, Row
from .problem import less, problems, refused

ESP = "target/esp"
STICK = "target/nonos.img"
KERNEL = ESP + "/EFI/nonos/kernel.bin"
# {target: (name, one sentence)}; the order is that of the pages below.
TARGETS = {
    "image": ("Build the image", "Compiles, signs and checks it"),
    "boot-image": ("Start the image", "The image you built, in a window"),
    "boot-install": ("Try the installer", "The release image beside an empty disk"),
    "boot-installed": ("Start what was installed", "The disk the installer wrote, alone"),
    "dev-boot": ("Start the development image", "The one with Tide and the City"),
    "boot-full": ("Start every app", "The make full image, with a TPM"),
    "boot": ("Start the release image", "The image sealed with the release keys"),
    "dev-image": ("Development image", "The desktop with Tide and the City, to work on"),
    "full": ("Every app", "Every app and service, with throwaway keys"),
    "test-image": ("Test image", "The one all start tests run on"),
    "build": ("Everything, unsigned", "Kernel, apps, drivers and the loader"),
    "seal": ("Release image", "Only the maintainers hold the keys for it"),
    "check": ("Check the source", "Every proof and every check of the source"),
    "selftest": ("Attack it", "Three starts that try to break in"),
    "selftest-capsule": ("Attack it as an app", "One of the three starts"),
    "selftest-attest": ("Attack its proofs", "One of the three starts"),
    "selftest-linux": ("Attack it from Linux programs", "One of the three starts"),
    "test-rows": ("Run the start tests", "Every test that needs a started system"),
    "twice": ("Compare two builds", "The same source gives the same bytes"),
    "gate": ("Release check", "All a release has to pass, on a machine with KVM"),
    "clean": ("Clean up", "Deletes target and the links to results"),
    "doctor": ("Check this computer", "What it can build, and what is missing"),
    "profiles": ("Ready-made systems", "What each profile is for"),
    "shell": ("Work by hand", "A shell with the tools of the build"),
    "usb": ("Write to a USB stick", "Asks for the disk twice"),
}
# What make help lists and the menu does not start, and why.
ELSEWHERE = {"menu": "this menu", "help": "the list this menu is checked against", "qemu": "an older name of boot, without a TPM",
             "qemu-tpm": "an older name of boot", "qemu-install": "an older name of boot-install",
             "qemu-installed": "an older name of boot-installed",
             "copyleft-sources": "files to keep beside a release, not an image to build or start",
             "test": "the word for check, which this menu starts by that name",
             "release": "the word for seal, which no menu starts",
             "run": "the word that starts the newest image; this menu starts each image by its own target",
             "status": "what is built here, which the Build page says itself",
             "inspect": "the code of one named program, which this menu opens from the program itself",
             "all": "a word of make help all, which lists the targets"}
SAVES = ("image", "boot-image")     # these read the saved choice
# These read the machine of the saved choice (its NONOS_BOOT_* fields, Makefile).
BOOTS = ("boot", "boot-install", "boot-installed", "dev-boot", "boot-full")
TESTS = ("check", "selftest", "selftest-capsule", "selftest-attest", "selftest-linux", "test-image", "test-rows", "twice", "gate")
OTHERS = ("dev-image", "full", "build", "seal")
TOOLS = ("doctor", "profiles", "shell")


def started(app, target):
    """The row of a target: what stands in its way, or how its last run ended."""
    name, about = TARGETS[target]
    m, tone, value = app.machine, "plain", ""
    state = m.state(target)
    if target in app.results:
        status = app.results[target]
        value, tone = ("Done", "on") if status == 0 else (f"Ended with {status}", "weak")
    elif target == "seal":
        value, tone = "Not here", "off"
    elif state == "no":
        value, tone = "Not here", "off"
    elif state == "first":
        value, tone = "Not yet", "off"
    said = m.says(target)
    more = " ".join([about + "."] + [s[:1].upper() + s[1:] + ("" if s.endswith(".") else ".") for s in said] + [f"In a shell: make {target}"])
    return Row(target, name, value, about, tone, ("run", target), more)


def size(path):
    try:
        return os.path.getsize(path)
    except OSError:
        return 0


def of_image(app):
    """The row of the image this checkout holds."""
    n = size(os.path.join(app.root, KERNEL))
    if not n:
        return Row("result", "The image", "None here", "It goes into " + ESP, "off", ("open", "result"))
    same = app.same_image()
    return Row("result", "The image", "This choice" if same else "An older choice", f"In {ESP}, kernel {n // 10 ** 6} MB", "on" if same else "weak",
               ("open", "result"))


def result(app):
    """Where the image is, its size and its sum; the sums are of the last build."""
    esp = os.path.join(app.root, ESP)
    found = [os.path.join(d, f) for d, _, names in os.walk(esp) for f in names]
    if not found:
        return Page("The image", text=[("Nothing is built yet.", "soft"), (f"The build writes it to {ESP}.", "dim")])
    proof = app.proof()
    text = [("The folder", "dim"), (ESP, "soft"), ("Its size", "dim"), (f"{sum(map(size, found)) / 1e6:.1f} MB in {len(found)} files", "soft")]
    if proof.get("kernel_sha256"):
        text += [("The kernel in it, SHA-256", "dim"), (proof["kernel_sha256"], "soft")]
    text += [("Built from", "dim"), ("This choice" if app.same_image() else "Another choice than the one on the screen", "soft"),
             ("Tested", "dim"), (app.tested() or "Never opened from this menu", "soft")]
    stick = size(os.path.join(app.root, STICK))
    if stick:
        text += [("The file for a USB stick", "dim"), (f"{STICK}, {stick / 1e6:.1f} MB", "soft")]
    return Page("The image", text=text)


def lacking(app, target):
    """The page of what this computer lacks for a target, each with its way out."""
    text = []
    for line in app.machine.says(target)[:app.machine.lacking(target)]:
        if line == NIX:
            command, why = app.machine.install
            text.append(("Every tool of the build comes from Nix. " + ("Type this in a terminal, then open a new one." if command else "Install it from:"), "dim"))
            text += [(part, "soft") for part in command]
            text += [(why, "dim")] * bool(why) + [(ADDRESS, "soft" if not command else "dim")]
        else:
            text.append((line[:1].upper() + line[1:] + ("" if line.endswith(".") else "."), "soft"))
    return Page("This computer is not ready", text=text)


def verdict(app):
    """The first row: whether the choice builds and works."""
    said = app.refusals()
    if said is None:
        return Row("verdict", "Your choice", "Checking", "Reading the rules of the kernel", "off")
    if refused(app):
        return Row("verdict", "Your choice", "Cannot be built", "The kernel refuses it. Enter says why", "weak", ("problem", "build"))
    found = problems(app)
    if found and app.choice.loader == "production" and len(found) == 1:
        return Row("verdict", "Your choice", "Needs a signature", "Sign the loader with a key your firmware trusts", "weak", ("problem", "build"))
    if found:
        return Row("verdict", "Your choice", "Does not work yet", found[0].lead, "weak", ("problem", "build"))
    some = less(app)
    if some:
        return Row("verdict", "Your choice", "Works, with less", f"{len(some)} thing{'s do' if len(some) > 1 else ' does'} less than it could", "plain",
                   ("open", "less"))
    return Row("verdict", "Your choice", "Works", f"All {len(app.choice.on)} parts have what they need", "on")


def rows(app):
    v = verdict(app)
    out = [v, started(app, "image"), of_image(app), started(app, "usb"),
           Row("save", "Save it", "" if app.unsaved else "Saved", app.file, "plain" if app.unsaved else "on", ("do", "save")),
           Row("name", "Save it under a name", "", "To have more than one", "plain", ("do", "save-as")),
           Row("compare", "Compare", "", "With a ready-made or a saved one", "plain", ("open", "compare")),
           Row("command", "As a command", "", "The same choice without this menu", "plain", ("open", "command")),
           Row("tests", "Tests", "", "Checks, attacks and two builds compared", "plain", ("open", "checks")),
           Row("others", "Other images", "", "For work on NØNOS, the full system, a release", "plain", ("open", "others")),
           Row("tools", "Tools", "", "This computer, the profiles, a shell", "plain", ("open", "tools")), started(app, "clean")]
    return Page("Build", out, app.tested() or "Never built", False)


def listed(app, title, targets):
    return Page(title, [started(app, t) for t in targets])


def works_less(app):
    return Page("Works, with less", text=[(s[:1].upper() + s[1:] + ("" if s.endswith(".") else "."), "soft") for s in less(app)])


def command(app):
    from nonos_config.flags import words
    return Page("As a command", text=[("These two lines make the same image.", "dim"),
                                      (shlex.join(["tools/nonos-config", *words(app.choice, app.cat)]), "soft"), ("make image", "soft"),
                                      ("The choice is in this file.", "dim"), (app.file, "soft")])
