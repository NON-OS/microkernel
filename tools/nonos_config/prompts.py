# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The choice as numbered questions, for a terminal without full-screen
support: five short steps, each with its present answer in brackets, which
Enter keeps. Nothing is written before the last one."""

import os

from . import store
from .catalogue import GROUPS, read
from .choice import DEV_OPTINS, Choice, faults, notes, of_seed
from .diff import NAMES, shown
from .file import ConfigError, load, render, write

STARTS = (("full", "Every component", "every capsule, driver and app but the tests"),
          ("qemu", "Desktop", "the desktop to try under QEMU, not to install"),
          ("minimal", "Minimal", "core system only, no desktop or drivers"),
          ("microkernel-terminal-only", "Terminal", "core plus a single full-screen terminal"),
          ("everything", "Every app", "every app and service a person can use, as make full builds"))


class Asker:
    """Asks through input(). Once the input ends, every answer is its default."""

    def __init__(self, read_line=input, say=print):
        self.read_line, self.say = read_line, say
        self.answers, self.ended = 0, False

    def ask(self, question, default=""):
        if not self.ended:
            try:
                reply = self.read_line(f"{question} [{default}]: ").strip()
                self.answers += 1
                return reply or default
            except EOFError:
                self.ended = True
                self.say("")
        return default

    def title(self, n, text):
        self.say(f"\nStep {n} of 5  {text}\n" + "-" * (len(text) + 13))


def start(q, cat, saved):
    q.title(1, "Starting point")
    if saved:
        q.say("  0) Saved choice       what is there now")
    # Everything is offered where its base profile is (catalogue.seeds).
    named = {n for n, _ in cat.seeds()}
    starts = [s for s in STARTS if s[0] in named or s[0] != "everything"]
    for n, (_, name, about) in enumerate(starts, 1):
        q.say(f"  {n}) {name:<18} {about}")
    reply = q.ask("Start from", "0" if saved else "1")
    if reply == "0" and saved:
        return saved
    if reply not in [str(n) for n in range(1, len(starts) + 1)]:
        raise ConfigError(f"not a starting point: {reply}")
    return of_seed(cat, starts[int(reply) - 1][0])


def components(q, cat, c):
    q.title(2, "Components")
    q.say("Turn components on or off by number. A required one stays on. What a")
    q.say("component needs comes on with it.")
    # Four questions, as ever, so that a file of answers keeps its lines.
    programs = cat.programs()
    for group, title in GROUPS[:4]:
        # Programs come after the applications, so the numbers a file of
        # answers holds for the questions before stay where they were.
        slugs = cat.group(group) + ([s for s in cat.group("runtime") if s not in programs] + cat.group("test")
                                    if group == "system" else programs if group == "app" else [])
        title += ", then programs and languages" if group == "app" and programs else ""
        while True:
            q.say(f"\n{title}:")
            for n, s in enumerate(slugs, 1):
                mark, lock = "x" if s in c.on else " ", " (required)" if s in cat.mandatory else ""
                m = cat.metas[s]
                q.say(f"  {n:>2}) [{mark}] {s:<20} {m.about if m.registry else m.handle}{lock}")
            reply = q.ask("Numbers to turn on or off, or Enter to go on")
            if not reply:
                break
            for word in reply.replace(",", " ").split():
                if not (word.isascii() and word.isdigit() and 1 <= int(word) <= len(slugs)):
                    q.say(f"  no such number: {word}")
                    continue
                c = turn(q, cat, c, slugs[int(word) - 1])
    return c


def turn(q, cat, c, s):
    if s in cat.mandatory:
        q.say(f"  {s} is required")
        return c
    if s in c.on:
        others = cat.needed_by(s, c.on)
        if others:
            q.say(f"  off: {s}; these need it: {', '.join(others)}")
        return c.but(on=c.on - {s})
    also = cat.wanted(s, c.on)
    if also:
        q.say(f"  on: {s}, and what it needs: {', '.join(also)}")
    return c.but(on=c.on | {s, *also})


def questions(q, cat, saved):
    c = components(q, cat, start(q, cat, saved))
    q.title(3, "Security")
    q.say("Attestation is always on: a capsule starts only on a post-quantum STARK")
    q.say("proof that it is enrolled under the policy root, and the loader checks the")
    q.say("proof of the kernel itself before it jumps to it.")
    q.say("The anti-rollback index is the floor a signed image must meet: the TPM")
    q.say("counter refuses anything older. Raising it retires older images for good.")
    c = c.but(rollback=q.ask("Anti-rollback index", c.rollback))
    q.title(4, "The machine a boot starts")
    smp = q.ask("CPUs, 1 to 256, or default", c.smp or "default")
    c = c.but(smp="" if smp == "default" else smp, iommu=q.ask("Emulated IOMMU: off, intel or amd", c.iommu),
              gpu=q.ask("Display: virtio-gpu, gop or bga", c.gpu))
    q.say(f"Development opt-ins ({', '.join(DEV_OPTINS)}) go into make dev-image only.")
    dev = q.ask("Development opt-ins, space separated, or none", " ".join(sorted(c.dev)) or "none")
    return c.but(dev=frozenset() if dev == "none" else frozenset(dev.replace(",", " ").split()))


def ask(root, q=None):
    """Ask, then write the saved file; 1 when nothing was answered at all."""
    q, cat, path = q or Asker(), read(root), store.saved(root)
    saved = None
    if os.path.exists(path):
        saved, bad, stale = load(path, cat)
        for line in bad + stale:
            q.say(f"{store.shown(root, path)}: {line}")
    q.say("The components of a NONOS image of your own")
    c = questions(q, cat, saved)
    if not q.answers:
        raise ConfigError("no answers on standard input, so nothing is written; nonos-config --help has the options")
    bad = faults(c, cat)
    if bad:
        raise ConfigError(bad)
    q.title(5, "Review")
    q.say(f"  {'components':<26} {len(c.on)} of {len(cat.metas)}")
    for field, name in NAMES.items():
        q.say(f"  {name:<26} {shown(field, getattr(c, field))}")
    q.say(f"  {'development opt-ins':<26} {' '.join(sorted(c.dev)) or 'none'}")
    for line in notes(c, cat):
        q.say(f"  note: {line}")
    if q.ask("Write it? (y/n)", "y")[:1] not in ("y", "Y"):
        q.say("Nothing written.")
        return 1
    wrote = write(path, render(c, cat))
    q.say(f"{'Wrote' if wrote else 'No change to'} {store.shown(root, path)} ({len(c.on)} components).")
    q.say("Build it with:  make image")
    return 0
