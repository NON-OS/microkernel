# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The saved choice, .nonos-config: a Make fragment of one NAME := VALUE a
line. The same choice always gives the same bytes. A line that is no
variable, a variable this file does not have and one given twice are refused
by their line, so a slip of the hand never builds something else."""

import os
import re
import tempfile

from . import boots
from .catalogue import BASE_FEATURES
from .choice import Choice, faults, features, near
from .options import ALL_TOOLS, DEFAULT as USUAL, NAMES

DEFAULT = ".nonos-config"
KEYS = ("NONOS_PROFILE", "NONOS_CUSTOM_SLUGS", "NONOS_CUSTOM_FEATURES", "NONOS_ATTEST", "NONOS_STARK_KERNEL_ATTEST",
        "NONOS_ROLLBACK_INDEX", *(f.config for f in boots.FIELDS), "NONOS_DEV_FEATURES",
        "BOOTLOADER_POLICY", "NONOS_NAME")
LINE = re.compile(r"([A-Za-z_][A-Za-z0-9_]*)\s*(?::|\?)?=\s*(.*?)\s*\Z")
DEV = "nonos-dev-"
HEAD = """# The components of a NONOS image of your own, written by make menu or
# tools/nonos-config. make image builds it; tools/nonos-config --check reads
# it back and says what is wrong with it. Each value is a plain Make variable.
"""


class ConfigError(ValueError):
    """A file or a value that is refused; one line for each reason."""

    def __init__(self, lines):
        self.lines = [lines] if isinstance(lines, str) else list(lines)
        super().__init__("\n".join(self.lines))


def values(text):
    """{NAME: value} of the text of a file, or ConfigError naming each bad line."""
    out, bad = {}, []
    for n, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        m = LINE.match(line.strip())
        if not m:
            bad.append(f"line {n}: not NAME := VALUE: {line.strip()[:60]}")
        elif m.group(1) not in KEYS:
            bad.append(f"line {n}: no such setting: {m.group(1)}{near(m.group(1), KEYS)}")
        elif m.group(1) in out:
            bad.append(f"line {n}: {m.group(1)} is there twice")
        elif "$" in m.group(2):
            bad.append(f"line {n}: {m.group(1)} is taken as written, so it holds no $")
        else:
            out[m.group(1)] = m.group(2)
    if bad:
        raise ConfigError(bad)
    return out


def choice_of(cfg, cat):
    """(the choice the values `cfg` make, what is wrong with them, what is
    stale). A wrong value is left out of the choice, so that a menu can still
    open the file; saving the choice puts right what is stale."""
    bad, profile = [], cfg.get("NONOS_PROFILE", "") or "custom"
    asked = [f.strip() for f in cfg.get("NONOS_CUSTOM_FEATURES", "").split(",") if f.strip()]
    if "NONOS_CUSTOM_SLUGS" in cfg or profile == "custom":
        on = frozenset(cfg.get("NONOS_CUSTOM_SLUGS", "").split())
        if not on and asked:
            on = frozenset(cat.by_feature[f] for f in asked if f in cat.by_feature)
        if not on and not asked:
            bad.append("no components: NONOS_CUSTOM_SLUGS is empty")
    else:
        on = frozenset()
    if profile != "custom":
        try:
            on |= cat.seed(profile)
        except KeyError:
            bad.append(f"no such profile: {profile}; name one make profiles lists, or choose again with make menu")
    if ALL_TOOLS in asked:
        # Once the option of every tool at once: each of them, on as a program.
        on |= {s for s, m in cat.metas.items() if m.registry}
    dev = cfg.get("NONOS_DEV_FEATURES", "").split()
    gone = sorted(on & cat.store_only)
    on -= cat.store_only
    bad += [f"no such development opt-in: {f}" for f in dev if not f.startswith(DEV)]
    known = {m.feature for m in cat.metas.values()} | {"nonos-capsule-" + s for s in gone} | set(BASE_FEATURES) | set(NAMES)
    known.add(ALL_TOOLS)
    known |= {m for some in cat.markers.values() for m in some}
    options, loader = cat.seed_with(profile) if profile != "custom" and not bad else (USUAL, "")
    if profile == "custom" and "NONOS_CUSTOM_FEATURES" in cfg:
        options = frozenset(asked) & set(NAMES)
    c = Choice(on | cat.mandatory, cfg.get("NONOS_ATTEST") or "1", cfg.get("NONOS_STARK_KERNEL_ATTEST") or "1",
               cfg.get("NONOS_ROLLBACK_INDEX") or "1",
               dev=frozenset(f[len(DEV):] for f in dev if f.startswith(DEV)),
               extra=tuple(dict.fromkeys(f for f in asked if f not in known)), options=options,
               loader=cfg.get("BOOTLOADER_POLICY") or loader or "standard-qemu", name=cfg.get("NONOS_NAME", ""), **boots.of_file(cfg))
    bad += faults(c, cat)
    clean = Choice(c.on & set(cat.metas))
    for field in ("attest", "kernel_attest", "rollback", *boots.BY_NAME, "dev", "extra", "options", "loader", "name"):
        with_it = clean.but(**{field: getattr(c, field)})
        if not faults(with_it, cat):
            clean = with_it
    stale = [f"{s} is left out: no kernel feature turns it on, the store of an image carries it" for s in gone]
    if profile == "custom" and not stale and set(asked) != set(features(clean, cat)):
        # make image builds the features, so a list edited alone would lie.
        off = " ".join(sorted(set(asked) ^ set(features(clean, cat))))
        stale.append(f"NONOS_CUSTOM_FEATURES does not match NONOS_CUSTOM_SLUGS ({off})")
    return clean.but(attest=int(clean.attest), kernel_attest=int(clean.kernel_attest)), bad, stale


def render(choice, cat):
    """The bytes of the file for `choice`, as text."""
    cells = ("custom", " ".join(sorted(choice.on)), ",".join(features(choice, cat)), str(int(choice.attest)),
             str(int(choice.kernel_attest)), choice.rollback, *(getattr(choice, name) for name in boots.BY_NAME),
             " ".join(DEV + o for o in sorted(choice.dev)), choice.loader, choice.name)
    return HEAD + "".join(f"{k} := {v}".rstrip() + "\n" for k, v in zip(KEYS, cells))


def read_text(path):
    try:
        with open(path, encoding="utf-8") as f:
            return f.read()
    except (OSError, UnicodeDecodeError) as e:
        raise ConfigError(f"cannot read {path}: {getattr(e, 'strerror', None) or 'not UTF-8 text'}") from e


def load(path, cat):
    """choice_of the file at `path`; ConfigError when it is no such file at all."""
    return choice_of(values(read_text(path)), cat)


def write(path, text):
    """Write `text` to `path` whole or not at all; the file is not touched
    when it holds the text already. A file marked read-only is left alone."""
    path = os.path.realpath(path)
    try:
        if os.path.exists(path):
            if read_text(path) == text:
                return False
            if not os.stat(path).st_mode & 0o222 or not os.access(path, os.W_OK):
                raise ConfigError(f"{path} is read-only: chmod u+w it, or save under another name")
            mode = os.stat(path).st_mode & 0o777
        else:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            mode = 0o666 & ~_umask()
        fd, tmp = tempfile.mkstemp(prefix=".nonos-config.", dir=os.path.dirname(path))
        try:
            with os.fdopen(fd, "w", encoding="utf-8", newline="\n") as f:
                f.write(text)
            os.chmod(tmp, mode)
            os.replace(tmp, path)
        except BaseException:
            os.unlink(tmp)
            raise
    except OSError as e:
        raise ConfigError(f"cannot write {path}: {e.strerror}") from e
    return True


def _umask():
    now = os.umask(0)
    os.umask(now)
    return now
