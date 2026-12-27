# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""nonos-config: choose what a NONOS image of your own carries.

usage: nonos-config [START] [CHANGE...] [ACTION] [--json]

With no option it asks, component by component. With any it asks nothing.

START, what the changes are made to:
  --goal GOAL              a goal of make menu: Desktop, "Private laptop",
                           Server, Air-gapped, "Small system", Everything
  --seed SEED              full, minimal, everything (what make full
                           builds), a profile of make profiles, or a
                           microkernel-* feature of Cargo.toml
  --components A,B         exactly these components and the required ones
  --keep                   the saved file
  --import NAME|PATH|-     a named choice, a file, or standard input
  Without one: the saved file for an action that only reads, the required
  components for --add, and full for any other change.

CHANGE:
  --add A,B                turn components on
  --remove A,B             turn components off
  --with-needs             turn on what the components on need, too
  --attest 0|1             kept for old scripts: every image attests its
  --kernel-attest 0|1      capsules and its kernel, whatever these say
  --rollback N             anti-rollback index
  --name NAME              what you call it; no build reads it
  --boot-smp N             CPUs a boot gives the machine, 1 to 256
  --boot-iommu intel|amd|off   no image starts with it off, unless it
                           carries nonos-dma-unconfined-posture
  --boot-gpu virtio-gpu|gop|bga
  --boot-mem SIZE          memory, such as 8G or 4096M
  --boot-tpm crb|tis|none  how the software TPM is reached
  --boot-net nat|isolated|off  isolated reaches nothing past this machine
  --boot-capture on|off    write each frame to target/boot-net.pcap
  --boot-data virtio|nvme|ahci  the bus of the data disk
  --boot-blank N           a second, empty disk of N GiB, for the installer
  --boot-screen WxH        the screen virtio-gpu offers, such as 1280x800
  --boot-package-drive PATH  a packages drive image, read as /pkg
  --boot-model-drive PATH  a models drive image, for Tide
  --options A,B            exactly these kernel options, or none:
                           nonos-tool-capsules, nonos-log-tail,
                           nonos-dma-unconfined-posture, nonos-agentproof,
                           capsule-serial-debug, nonos-shared-group-posture
  --loader NAME            standard-qemu, standard or production; production
                           starts only with Secure Boot and a TPM
  --dev-optin A,B          development IOMMU opt-ins, for make dev-image

ACTION, instead of writing the saved file:
  --show                   the choice, in words
  --check [FILE]           whether make image can build it, and why not
  --diff NAME|PATH|SEED|-  what changes from that to the choice
  --export NAME|PATH|-     write it under a name, to a file or to standard output
  --dry-run                print the file and write nothing
  --print-features         the kernel features, on one line
  --list                   every component of the tree
  --names                  the named choices of this checkout
  -h, --help               this help

--json prints list, show, check, diff, names and every error as JSON.

The saved file is .nonos-config, or the one NONOS_CONFIG_FILE names. Named
choices are kept in .nonos-configs/. The same choice gives the same bytes.

exit status: 0 done, or: can be built, no difference
             1 refused: an unknown component or setting, a value out of
               range, a file that cannot be read or written, or a choice the
               kernel does not build
             3 --diff found a difference
             64 an option this command does not have

  nonos-config --seed qemu --remove calculator,browser --add driver-nvme
  nonos-config --keep --boot-smp 8 --boot-iommu intel
  nonos-config --check --json"""

import os
import sys

from . import boots, show, store
from .catalogue import read
from .choice import Choice, faults, features, near, notes, of_seed
from .diff import changes
from .goals import GOALS
from .goals import choice_of as goal_choice
from .file import ConfigError, choice_of, read_text, render, values, write
from .verdict import refused

FIELDS = {"--attest": "attest", "--kernel-attest": "kernel_attest", "--rollback": "rollback", "--name": "name",
          "--dev-optin": "dev", "--options": "options", "--loader": "loader", **{f.flag: f.name for f in boots.FIELDS}}
LISTS = ("--dev-optin", "--options")
SETS = ("--goal", "--seed", "--components", "--import", "--add", "--remove")
READS = ("--show", "--check", "--diff", "--export", "--dry-run", "--print-features")
ACTIONS = READS + ("--list", "--names")
FLAGS = ("--keep", "--with-needs", "--json", "--show", "--dry-run", "--print-features", "--list", "--names")
VALUED = tuple(FIELDS) + SETS + ("--diff", "--export")


class Usage(Exception):
    pass


def words(text):
    return [] if text == "none" else [w for w in text.replace(",", " ").split() if w]


def options(argv):
    """[(option, value)] in the order given."""
    out, todo = [], list(argv)
    while todo:
        word = todo.pop(0)
        name, eq, value = word.partition("=")
        if name == "--check":
            out.append((name, value if eq else todo.pop(0) if todo and not todo[0].startswith("--") else None))
        elif name in VALUED:
            if not eq and not todo:
                raise Usage(f"{name} wants a value")
            out.append((name, value if eq else todo.pop(0)))
        elif name in FLAGS and not eq:
            out.append((name, None))
        else:
            raise Usage(f"unknown option: {word}{near(name, FLAGS + VALUED + ('--check',))}")
    acts = [n for n, _ in out if n in ACTIONS]
    if len(acts) > 1:
        raise Usage(f"one action at a time: {' and '.join(acts)}")
    return out


class Run:
    """One command: its options, the tree, and the choice they make."""

    def __init__(self, root, argv, stdin=None):
        self.root, self.stdin = root, stdin
        self.opts = options(argv)
        self.names = [n for n, _ in self.opts]
        self.json = "--json" in self.names
        self.action = next((o for o in self.opts if o[0] in ACTIONS), None)
        self.cat = read(root)
        self.source = "the choice"
        self.stale = []

    def of_text(self, text, source):
        try:
            c, bad, self.stale = choice_of(values(text), self.cat)
        except ConfigError as e:
            c, bad = None, e.lines
        if bad:
            raise ConfigError([f"{source}: {line}" for line in bad])
        self.source = source
        return c

    def named(self, word):
        try:
            return self.of_text(store.text_of(self.root, word, self.stdin), "standard input" if word == "-" else word)
        except ConfigError as e:
            if word == "-" or os.path.exists(store.path_of(self.root, word)) or not store.NAME.match(word):
                raise
            known = store.names(self.root) + [n for n, _ in self.cat.seeds()]
            raise ConfigError(f"no choice of that name: {word}{near(word, known)}") from e

    def saved(self):
        path = store.saved(self.root)
        shown = store.shown(self.root, path)
        if not os.path.exists(path):
            raise ConfigError(f"no {shown}: run make menu, or start with --seed")
        return self.of_text(read_text(path), shown)

    def seed(self, name):
        alone = self.cat.desktop_named(name)
        if alone:
            raise ConfigError(f"{name} is a desktop of {len(self.cat.seed(name))} components, not {alone} alone: --seed minimal --add {alone}")
        try:
            return self.cat.seed(name)
        except KeyError:
            raise ConfigError(f"no such seed: {name}{near(name, [n for n, _ in self.cat.seeds()])}") from None

    def goal(self, name):
        """The choice of the goal of that name, as make menu makes it."""
        found = next((g for g in GOALS if g.name.lower() == name.strip().lower()), None)
        c = found and goal_choice(found, self.cat)
        if c is None:
            there = [g.name for g in GOALS if goal_choice(g, self.cat) is not None]
            raise ConfigError(f"no such goal: {name}; the goals of this tree are {', '.join(there)}")
        return c

    def start(self):
        """The choice the changes begin from."""
        for name, value in self.opts:
            if name == "--import":
                return self.named(value)
            if name in ("--check",) and value:
                return self.named(value)
        reads = self.action and self.action[0] in READS
        changed = [n for n in self.names if n in SETS or n in FIELDS]
        if "--keep" in self.names or (reads and not changed):
            return self.saved()
        if any(n in ("--goal", "--seed", "--components", "--add") for n in self.names):
            return Choice(self.cat.mandatory)
        return of_seed(self.cat, "full")

    def choice(self):
        c = self.start()
        on, unknown = set(c.on), []
        for name, value in self.opts:
            if name in ("--components", "--add", "--remove"):
                unknown += [w for w in words(value) if w not in self.cat.metas]
            if name == "--goal":
                c = self.goal(value)
                on = set(c.on)
            elif name == "--seed":
                on, seeded = set(self.seed(value)), of_seed(self.cat, value)
                c = c.but(options=seeded.options, loader=seeded.loader)
            elif name == "--components":
                on = set(words(value))
            elif name == "--add":
                on |= set(words(value))
            elif name == "--remove":
                held = sorted(set(words(value)) & self.cat.mandatory)
                if held:
                    raise ConfigError(f"required, so never off: {' '.join(held)}; every image has it, so leave it on")
                on -= set(words(value))
            elif name in FIELDS:
                c = c.but(**{FIELDS[name]: frozenset(words(value)) if name in LISTS else value.strip()})
        c = c.but(on=frozenset(on) | self.cat.mandatory)
        bad = [f"no such component: {w}{near(w, self.cat.metas)}" for w in dict.fromkeys(unknown)]
        bad += [f for f in faults(c, self.cat) if not (f.startswith("no such component") and bad)]
        if bad:
            raise ConfigError(bad)
        c = boots.tidy(c.but(attest=int(c.attest), kernel_attest=int(c.kernel_attest), rollback=str(int(c.rollback))))
        if "--with-needs" in self.names:
            for slug in sorted(c.on):
                c = c.but(on=c.on | set(self.cat.wanted(slug, c.on)))
        return c


def act(run, out):
    name, value = run.action or ("write", None)
    cat = run.cat
    if name == "--list":
        out(show.list_json(cat) if run.json else show.list_text(cat))
        return 0
    if name == "--names":
        found = store.names(run.root)
        out(show.dumps(names=found) if run.json else "\n".join(found) or "no named choices: --export NAME makes one")
        return 0
    c = run.choice()
    if name != "--check":
        for line in run.stale:
            print(f"nonos-config: {run.source}: {line}", file=sys.stderr)
    if name == "--show":
        out(show.show_json(c, cat, run.source) if run.json else show.show_text(c, cat, run.source))
    elif name == "--print-features":
        out(",".join(features(c, cat)))
    elif name == "--check":
        stale = [f"{s}: nonos-config --keep writes it anew" for s in run.stale]
        lines, said = stale + refused(run.root, c, cat), notes(c, cat)
        out((show.check_json if run.json else show.check_text)(run.source, lines, said))
        return 1 if lines else 0
    elif name == "--diff":
        now, seeds = run.source, [n for n, _ in cat.seeds()]
        is_seed = (value in seeds or value.startswith("microkernel-")) and value not in store.names(run.root)
        was = of_seed(cat, value) if is_seed else run.named(value)
        found = changes(was, c)
        out((show.diff_json if run.json else show.diff_text)(value, now, found))
        return 3 if found else 0
    elif name == "--dry-run" or value == "-":
        out(render(c, cat).rstrip("\n"))
    else:
        save(run, c, store.path_of(run.root, value) if name == "--export" else store.saved(run.root), out)
    return 0


def save(run, c, path, out):
    wrote = write(path, render(c, run.cat))
    shown = store.shown(run.root, path)
    if run.json:
        out(show.dumps(file=shown, written=wrote, config=show.config(c, run.cat), notes=notes(c, run.cat)))
        return
    out(f"{'Wrote' if wrote else 'No change to'} {shown} ({len(c.on)} components).")
    for line in notes(c, run.cat):
        out(f"note: {line}")
    if path == store.saved(run.root):
        out("Build it with:  make image")


def main(argv=None, root=None, stdin=None):
    argv = sys.argv[1:] if argv is None else argv
    root = root or os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    if "-h" in argv or "--help" in argv:
        print(__doc__)
        return 0
    try:
        if not argv:
            from .prompts import ask
            return ask(root)
        return act(Run(root, argv, stdin), print)
    except Usage as e:
        return fail(argv, [str(e) + " (see --help)"], 64)
    except ConfigError as e:
        return fail(argv, e.lines, 1)


def fail(argv, lines, code):
    if "--json" in argv:
        print(show.dumps(error=lines, status=code))
    for line in lines:
        print(f"nonos-config: {line}", file=sys.stderr)
    return code
