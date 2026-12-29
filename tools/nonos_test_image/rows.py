# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The rows that wait for a boot of the test image, and the fewest boots
that run them all.

A row is a steps file of tools/nonos-drive. Most begin with the same walk
from power-on to the Terminal's console: setup, the unlock, the Terminal,
Ctrl+` (userland/nonos_musl/test/libc-test.steps). That walk, up to its
first Ctrl+` and the wait after it, is the row's prelude, and what follows
is its body, which starts and ends at the console. Rows whose preludes and
machines are the same share one boot: the prelude runs once, then each body
in turn. A row that never opens the console is all prelude and takes a boot
of its own, as does a row on a machine no other row asks for.

In a shared boot the serial log holds what the rows before printed, so an
`until:` of a body, which looks at the whole log, would be met by another
row's line. Each body's `until:` becomes `expect:`, which looks only at what
was printed since the row began, with the same bound.

The registry (rows.toml) lists every row and every steps file left out, with
why; a steps file under userland/ that is in neither is an error, so a new
runner cannot be missed. The features a row needs are those its header
names, so the test image is made from the rows and cannot fall behind them.
Each row says what it prints when its tests pass (`pass`, judge.py); a row
without it is refused, so no row passes because its steps only waited. A row
marked `alone` gets a boot of its own: what it leaves behind would reach the
rows after it."""

import re
import tomllib
from dataclasses import dataclass, field
from pathlib import Path

from .judge import JudgeError, check

CONSOLE = "key:ctrl+grave_accent"
# What the Terminal says once the step through its door has put the shell in
# front (capsule_terminal world/work/note.rs): the end of a prelude, waited
# for in place of a fixed time.
IN_FRONT = "then:[WORLD] stepped: the shell in front:"
# Before every body but the first of a boot: the Terminal raised with
# Ctrl+Alt+T and its line waited for, which it says once it has the keys, so a
# window the row before left in front takes none of them; then Ctrl-C, which
# ends a run still going and is nothing at a prompt. The passphrase is never
# typed blind: the walk reads from the log whether the lock screen is up
# before each row (walk.ready), and a row that finds it up says so.
RAISE_TERMINAL = ("key:ctrl+alt+t", "then:[APP] Terminal: window raised:60")
CTRL_C = ("key:ctrl+c", "wait:5")
BETWEEN = RAISE_TERMINAL + CTRL_C
# The passphrase of the shared walk (libc-test.steps), typed only once the
# log says the lock screen is up, so the rows after a lock find the desktop.
PASSPHRASE = "libctest1"
UNLOCK = (f"type:{PASSPHRASE}", "key:ret", "then:[SHELL] lock screen: unlocked:120", "wait:5")
# Auto-lock off through Settings, once at the end of a shared prelude, so no
# idle lock screen comes up under a long row and takes the keys of the next:
# Security is the fifth tab and auto-lock its second row (capsule_settings
# section.rs, schema/blocks/security.rs); six Lefts take the default of 5
# minutes to 0, which Settings says as auto-lock never. Esc closes Settings
# and leaves the console, as the Settings rows end.
AUTO_LOCK_OFF = ("type:run settings", "key:ret", "until:Settings: first frame at:60", "wait:5",
                 *("key:tab", "wait:2") * 4, "key:home", "wait:2", "key:down", "wait:2",
                 *("key:left", "wait:1") * 6, "logged:[SETTINGS] auto-lock never:30", "key:esc", "wait:10")
# When turning auto-lock off did not get through, Esc closes Settings if it
# came up, as the steps above end, and the rows go on with auto-lock on: one
# that finds the lock screen up says so (walk.ready).
LEAVE_SETTINGS = ("key:esc", "wait:10")
# A Linux program started on every boot of the default machine once its
# prelude is done: the python3 of the defaults (userland/linux_userland) in
# an offline box, whose report reaches the serial log as one [BOX] line
# ending ` started=yes exit=C source=capsule_linux`
# (userland/capsule_linux/src/linux/boxed/line.rs). A program the kernel refuses says
# started=no, and the walk records LINUX_START failed (walk.linux_start).
LINUX_START = "linux-start"
LINUX_EXIT = 43
LINUX_STEPS = (f'type:linux --box offline python3 -c "raise SystemExit({LINUX_EXIT})"', "key:ret",
               "until: source=capsule_linux:180")
FEATURE = re.compile(r"\bnonos-capsule-[a-z0-9-]+")
# The app images a row installs from the stick, named in its steps file's
# header: `# Medium: telegram-desktop`, each a listing of
# nonos-data/market/images that the image lays at /toolchains/linux.
MEDIUM_LINE = re.compile(r"^#\s*Medium:(.*)$", re.M)
# The Qwen tiers a row asks engine.tide to open, named in the header of its
# steps file: `# Models: coder-1.5b`, each a tier the pins of nonos_qwen_tier name. The
# test image job packs their files on a models drive, and the boots of such
# rows are given it (nonos_test_image.models_drive).
MODELS_LINE = re.compile(r"^#\s*Models:(.*)$", re.M)
PACKAGE = re.compile(r"[a-z0-9][a-z0-9._+-]{0,63}\Z")
ID = re.compile(r"[a-z0-9][a-z0-9._-]{0,63}\Z")
GLOBS = ("userland/**/*.steps",)
# What the walk itself chooses for every boot (nonos_test_image.BOOT): the
# medium it boots and where its machine keeps state. A row that named one
# would boot something other than the sealed stick.
MEDIUM = ("--esp", "--data-disk", "--image", "--stick", "--installed", "--install-target",
          "--keep-machine", "--state", "--profile", "--arch")
# What moves the data disk or holds it to a rate. The sealed stick keeps its
# store on itself and has no data disk, so nonos-qemu refuses these beside
# --stick (nonos_qemu/x86.py) and the boot never comes up.
NO_DATA_DISK = ("--usb-data", "--data-throttle")


class RegistryError(ValueError):
    pass


# The kept disk, in the order its boots come (walk.walk_kept): made by the
# installer from the sealed stick, started once, and started again.
KEPT = ("install", "first", "second")


SCREENS = ("time zone", "name", "host", "lock", "mode", "network", "route", "privacy", "appearance",
           "qwen", "apps", "local software", "review")
DESKTOP = ("name=desktop_shell", "[SHELL] lock screen up", "shot:desktop")


def blind_setup(steps):
    """Why a row that walks setup through to the desktop walks it blind, or
    None. Such a row must wait for each screen by its line ([SETUP] screen N
    of 14, server/screen_said.rs) and type a passphrase twice on the lock
    screen: Enter on an empty lock screen opens the mode first, and the mode
    sends setup back to the lock screen (server/navigation.rs), so a walk of
    fixed waits and Enters swings between screens 5 and 6 and the keys after
    it land in the wrong screen."""
    end = next((i for i, s in enumerate(steps) if any(d in s for d in DESKTOP)), None)
    if end is None or not any(s.split(":", 1)[0] in ("key", "type") for s in steps[:end]):
        return None
    waited = [s for s in steps[:end] if s.split(":", 1)[0] in ("then", "until")]
    for i, name in enumerate(SCREENS, 2):
        line = f"[SETUP] screen {i} of 14: {name}"
        if not any(line in s for s in waited):
            return f"it presses keys in setup but never waits for {line!r}"
    lock = next(i for i, s in enumerate(steps) if "[SETUP] screen 5 of 14: lock" in s)
    mode = next(i for i, s in enumerate(steps) if "[SETUP] screen 6 of 14: mode" in s)
    if sum(s.startswith("type:") for s in steps[lock:mode]) < 2:
        return "it types no passphrase twice on the lock screen"
    return None


OPENED = re.compile(r"\[(?:TERM|WIN)-OPEN\] (.+?) opened")
WAITED = ("then", "until", "expect", "logged")


def left_open(body):
    """The programs a row's `body` waits to see opened and never waits to
    see closed ([WIN-CLOSE] <name> closed, server/close_line.rs): in a boot
    shared with the rows after it, a program left open holds the screen and
    the keys they meet."""
    out = []
    for i, step in enumerate(body):
        m = OPENED.search(step) if step.split(":", 1)[0] in WAITED else None
        if m and not any(f"[WIN-CLOSE] {m.group(1)} closed" in s for s in body[i + 1:]):
            out.append(m.group(1))
    return out


@dataclass
class Row:
    id: str
    steps: str
    machine: tuple = ()
    prelude: tuple = ()
    body: tuple = ()
    features: tuple = ()
    drive: bool = False
    judge: tuple = ()
    alone: bool = False
    kept: str = ""
    images: tuple = ()
    models: tuple = ()


@dataclass
class Boot:
    prelude: tuple
    machine: tuple
    rows: list = field(default_factory=list)
    # The stage of the kept disk this boot is, or "": its machine is taken as
    # it is, with no sealed stick or new TPM added (nonos_test_image.KEPT_MACHINE).
    kept: str = ""


def lines(text):
    """The steps of a steps file: no blank lines, no comments."""
    return [l.strip() for l in text.splitlines() if l.strip() and not l.strip().startswith("#")]


def header(text):
    return "\n".join(l for l in text.splitlines() if l.strip().startswith("#"))


def medium_images(head):
    """The packages the Medium lines of a header name, sorted, each once."""
    return tuple(sorted({w for m in MEDIUM_LINE.findall(head) for w in m.split()}))


def class_members(name):
    """The tiers class `name` of engine.tide holds in memory, or None when
    abi/engine.toml has no such class."""
    from nonos_tide_ladder.table import classes
    for cls, _free, _agents, members in classes():
        if cls == name:
            return tuple(t for t, _role, mode in members if mode == "held")
    return None


def model_tiers(head):
    """The tiers the Models lines of a header name, sorted, each once."""
    return tuple(sorted({w for m in MODELS_LINE.findall(head) for w in m.split()}))


def scoped(step):
    """A body step as it runs in a shared boot: until becomes expect."""
    kind, colon, arg = step.partition(":")
    return f"expect:{arg}" if kind == "until" and colon else step


def split(steps):
    """(prelude, body) of a row's steps; the body is () when the row never
    opens the console, and the whole row then runs as its own prelude."""
    if CONSOLE not in steps:
        return tuple(steps), ()
    at = steps.index(CONSOLE) + 1
    if at < len(steps) and steps[at].startswith(("wait:", IN_FRONT)):
        at += 1
    return tuple(steps[:at]), tuple(scoped(s) for s in steps[at:])


def load(root, text):
    """The rows of a registry, and the steps files it leaves out."""
    try:
        reg = tomllib.loads(text)
    except tomllib.TOMLDecodeError as e:
        raise RegistryError(f"rows.toml: {e}") from None
    rows, seen, out = [], set(), {}
    for n, entry in enumerate(reg.get("row", []), 1):
        if not isinstance(entry, dict):
            raise RegistryError(f"row {n}: not a table")
        rid, steps = entry.get("id"), entry.get("steps")
        if not isinstance(rid, str) or not ID.match(rid):
            raise RegistryError(f"row {n}: {rid!r} is not a row id")
        if rid == "prelude":
            raise RegistryError(f"row {n}: prelude is the name of each boot's shared walk")
        if rid == LINUX_START:
            raise RegistryError(f"row {n}: {LINUX_START} is the name of the Linux program each boot starts")
        if rid in seen:
            raise RegistryError(f"row {rid}: named twice")
        seen.add(rid)
        if not isinstance(steps, str) or not steps.endswith(".steps") or ".." in steps.split("/"):
            raise RegistryError(f"row {rid}: {steps!r} is not a steps file of the tree")
        machine = entry.get("machine", [])
        if not isinstance(machine, list) or not all(isinstance(a, str) and a and not re.search(r"\s", a) for a in machine) \
                or (machine and not machine[0].startswith("--")):
            raise RegistryError(f"row {rid}: machine is not a list of QEMU app options")
        chosen = [a for a in machine if a.split("=", 1)[0] in MEDIUM]
        if chosen:
            raise RegistryError(f"row {rid}: machine names {chosen[0]}, which the walk chooses: every boot "
                                "is the sealed stick")
        moved = [a for a in machine if a.split("=", 1)[0] in NO_DATA_DISK]
        if moved:
            raise RegistryError(f"row {rid}: machine names {moved[0]}, which moves the data disk: the sealed "
                                "stick every boot is has none")
        judge = entry.get("pass")
        if not isinstance(judge, list) or not judge or not all(isinstance(c, str) for c in judge):
            raise RegistryError(f"row {rid}: no pass list, so nothing says its tests passed")
        for c in judge:
            try:
                check(c)
            except JudgeError as e:
                raise RegistryError(f"row {rid}: pass: {e}") from None
        alone = entry.get("alone", False)
        if not isinstance(alone, bool):
            raise RegistryError(f"row {rid}: alone is true or false")
        kept = entry.get("kept", "")
        if kept not in ("",) + KEPT:
            raise RegistryError(f"row {rid}: kept is one of {', '.join(KEPT)}")
        if kept and (machine or alone):
            raise RegistryError(f"row {rid}: a row of the kept disk takes the machine the walk gives its stage")
        path = Path(root) / steps
        if not path.is_file():
            raise RegistryError(f"row {rid}: no {steps}")
        body_text = path.read_text()
        blind = blind_setup(lines(body_text))
        if blind:
            raise RegistryError(f"row {rid}: {steps} walks setup blind: {blind}")
        # A row of the kept disk is a boot of its own, taken whole.
        prelude, body = (tuple(lines(body_text)), ()) if kept else split(lines(body_text))
        if not prelude:
            raise RegistryError(f"row {rid}: {steps} has no steps")
        opened = [] if alone or kept else left_open(body)
        if opened:
            raise RegistryError(f"row {rid}: {steps} leaves {', '.join(opened)} open in a boot it shares")
        head = header(body_text)
        images = medium_images(head)
        bad = [p for p in images if not PACKAGE.match(p)]
        if bad:
            raise RegistryError(f"row {rid}: {steps} names {bad[0]!r} on its Medium line, which is no package name")
        models = model_tiers(head)
        if models:
            from nonos_qwen_tier.pins import pins
            known = pins()
            unknown = [t for t in models if t not in known]
            if unknown:
                raise RegistryError(f"row {rid}: {steps} names {unknown[0]!r} on its Models line, which is no "
                                    "Qwen tier (python3 tools/nonos-qwen-tier.py list)")
            if kept:
                raise RegistryError(f"row {rid}: a row of the kept disk boots the disk alone, with no models drive")
            mem = [machine[i + 1] for i in range(len(machine) - 1) if machine[i] == "--mem"]
            held = class_members(mem[-1][len("class-"):]) if mem and mem[-1].startswith("class-") else None
            if held is None:
                raise RegistryError(f"row {rid}: names a model and no --mem class-<name>: the guest is the "
                                    "memory of a class of engine.tide (abi/engine.toml)")
            not_held = [t for t in models if t not in held]
            if not_held:
                raise RegistryError(f"row {rid}: {not_held[0]} is not held in memory in the {mem[-1]} guest "
                                    f"(abi/engine.toml holds {', '.join(held) or 'none'} there)")
        rows.append(Row(rid, steps, tuple(machine), prelude, body,
                        tuple(sorted(set(FEATURE.findall(head)))), "--rust-drive" in head, tuple(judge), alone, kept,
                        images, models))
    for n, entry in enumerate(reg.get("skip", []), 1):
        if not isinstance(entry, dict) or not isinstance(entry.get("steps"), str) \
                or not isinstance(entry.get("why"), str) or not entry["why"].strip():
            raise RegistryError(f"skip {n}: needs steps and why")
        out[entry["steps"]] = entry["why"]
    for r in rows:
        if r.steps in out:
            raise RegistryError(f"row {r.id}: {r.steps} is also left out")
    stages = [r.kept for r in rows if r.kept]
    if stages and sorted(stages, key=KEPT.index) != list(KEPT):
        raise RegistryError(f"the kept disk needs one row of each stage, {', '.join(KEPT)}: "
                            f"the registry has {', '.join(stages) or 'none'}")
    return rows, out


def kept_chain(rows):
    """The rows of the kept disk in the order of KEPT; [] when there are none."""
    by = {r.kept: r for r in rows if r.kept}
    return [by[k] for k in KEPT if k in by]


def walked(root):
    """The steps files the pair rows walk on two machines (pairs.toml), none
    in a tree without that registry."""
    from . import pairs
    reg = Path(root) / pairs.REGISTRY
    return [p.steps for p in pairs.load(reg.read_text())] if reg.is_file() else []


def unlisted(root, rows, skipped):
    """Steps files under userland/ that the registry neither runs nor leaves
    out, and no pair row walks."""
    named = {r.steps for r in rows} | set(skipped) | set(walked(root))
    found = {str(p.relative_to(root)) for g in GLOBS for p in Path(root).glob(g)}
    return sorted(found - named)


def plan(rows):
    """The boots: rows that open the console and have the same prelude and
    machine share a boot, in registry order; every other row, and every row
    marked alone, has its own. The rows of the kept disk are none of them:
    they take their own boots in turn (kept_chain)."""
    boots, shared = [], {}
    for r in rows:
        if r.kept:
            continue
        if not r.body or r.alone:
            boots.append(Boot(r.prelude, r.machine, [r]))
            continue
        key = (r.prelude, r.machine)
        if key not in shared:
            shared[key] = Boot(r.prelude, r.machine, [])
            boots.append(shared[key])
        shared[key].rows.append(r)
    return boots


def shared_rows(rows):
    """The rows of the boots several rows share, in registry order: what a
    quick walk takes, leaving out every row with a boot of its own and the
    rows of the kept disk."""
    keep = {r.id for b in plan(rows) if len(b.rows) > 1 for r in b.rows}
    return [r for r in rows if r.id in keep]


def lead(boot, i):
    """How many steps before row i's own: the Terminal raised and the Ctrl-C
    typed before every body but the first of a boot."""
    return len(BETWEEN) if i and boot.rows[i].body else 0


def bodies(boot):
    """(row id, steps) for each row of a boot, as the walker runs them."""
    out = []
    for i, r in enumerate(boot.rows):
        if not r.body:
            out.append((r.id, list(r.prelude)))
        else:
            out.append((r.id, list(BETWEEN[:lead(boot, i)]) + list(r.body)))
    return out
