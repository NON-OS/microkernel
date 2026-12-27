# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The images built here, whichever command built them: where each is, when
it was made, from which commit, for what, how big, and with which keys. Each
build writes a record of its own beside the others (record()); an image
from before the records shows what its files say, and says so."""

import glob
import json
import os
import subprocess
import time
from dataclasses import dataclass

RECORDS = "target/images"
OWN_KERNEL = "target/esp/EFI/nonos/kernel.bin"
OWN_ESP = "target/esp"
DEV = "target/dev/tree/target/release"
FULL = f"{DEV}/standard-dev/nonos.img"
SEALED = "target/release"
# Who signed each kind, in words.
SIGNER = {"image": "the development keys of this checkout (.nonos-keys)",
          "full": "throwaway keys, as a development image",
          "dev": "throwaway keys, as a development image",
          "release": "the release keys"}
# What each kind is not, against a release image, in words; About says the same
# on the machine (Development image, and Programs proved at boot).
NOT_RELEASE = {
    "image": "a release: built without nonos-release, so the kernel does not refuse to start when its loader "
             "checked no STARK proof of it, and without the boot aggregate, so no proof covers "
             "every program at once (each is still checked when it starts); About says "
             "Development image, and Not checked beside Programs proved at boot",
    "full": "a release: a development twin, whose programs may start on their signed path with "
            "no STARK proof, under a boot aggregate with a development root; About says "
            "Development image",
    "dev": "a release: a development twin, whose programs may start on their signed path with "
           "no STARK proof, under a boot aggregate with a development root; About says "
           "Development image",
    "release": "",
}
# The make target that boots each kind, and the command that builds it.
BOOTS = {"image": "boot-image", "full": "boot-full", "dev": "dev-boot", "release": "boot"}
BUILDS = {"image": "make image", "full": "make image FOR=everything", "dev": "make dev-image",
          "release": "make release"}


@dataclass
class Image:
    kind: str           # image, full, dev or release
    path: str           # what boots: the ESP folder or the disk image
    built: float        # seconds since the epoch
    size: int           # bytes
    profile: str = ""   # the profile of a dev or release image
    commit: str = ""    # the commit it was made from, when a record says
    dirty: bool = False
    made_for: str = ""  # what it was made for, in words
    config: str = ""    # the choice file an image of your own was built from

    @property
    def name(self):
        return {"image": "the image of your own", "full": "the full image",
                "dev": f"the development image of {self.profile}", "release": f"the release image of {self.profile}"}[self.kind]


def git(root, *args):
    try:
        return subprocess.run(["git", *args], cwd=root, capture_output=True, text=True, check=False).stdout.strip()
    except OSError:
        return ""


def head(root):
    """(the commit checked out, whether a tracked file is changed)."""
    return git(root, "rev-parse", "--short=10", "HEAD"), bool(git(root, "status", "--porcelain", "--untracked-files=no"))


def size_of(path):
    if os.path.isdir(path):
        return sum(os.path.getsize(os.path.join(d, f)) for d, _, fs in os.walk(path) for f in fs)
    return os.path.getsize(path)


def key(kind, profile=""):
    return f"{kind}-{profile}" if profile else kind


def record(root, kind, profile="", made_for="", config="", git_root=None):
    """Write the record of a build that just ended, beside the image."""
    commit, dirty = head(git_root or root)
    os.makedirs(os.path.join(root, RECORDS), exist_ok=True)
    data = {"kind": kind, "profile": profile, "commit": commit, "dirty": dirty, "built": time.time(),
            "for": made_for, "config": config}
    with open(os.path.join(root, RECORDS, key(kind, profile) + ".json"), "w", encoding="utf-8") as f:
        json.dump(data, f, indent=1)
        f.write("\n")


def made_for(kind, config):
    """What an image was built for, in words, by the kind and the choice file."""
    if kind == "full":
        return "every app and service a person can use"
    if kind != "image" or not config:
        return ""
    base = os.path.basename(config)
    if config.startswith("target/choices/"):
        return f"FOR={base[:-len('.config')]}"
    if config.startswith(".nonos-configs/"):
        return f"the choice saved as {base[:-len('.config')]}"
    return f"the choice in {config}"


def found(root):
    """Every image here, the newest first."""
    out = []
    there = lambda p: os.path.exists(os.path.join(root, p))
    if there(OWN_KERNEL):
        out.append(Image("image", OWN_ESP, os.path.getmtime(os.path.join(root, OWN_KERNEL)), size_of(os.path.join(root, OWN_ESP))))
    for p in sorted(glob.glob(os.path.join(root, DEV, "*-dev", "nonos.img"))):
        profile = os.path.basename(os.path.dirname(p))[:-len("-dev")]
        kind = "full" if os.path.relpath(p, root) == FULL else "dev"
        out.append(Image(kind, os.path.relpath(p, root), os.path.getmtime(p), os.path.getsize(p), profile))
    for p in sorted(glob.glob(os.path.join(root, SEALED, "*", "nonos.img"))):
        out.append(Image("release", os.path.relpath(p, root), os.path.getmtime(p), os.path.getsize(p),
                         os.path.basename(os.path.dirname(p))))
    for img in out:
        if img.kind == "release":
            # The seal writes its own receipt beside the image, with the commit.
            try:
                with open(os.path.join(root, os.path.dirname(img.path), "build-receipt.json"), encoding="utf-8") as f:
                    source = json.load(f).get("source", {})
                img.commit, img.dirty = str(source.get("commit") or "")[:10], bool(source.get("dirty"))
            except (OSError, ValueError, AttributeError):
                pass
            continue
        path = os.path.join(root, RECORDS, key(img.kind, "" if img.kind in ("image", "full") else img.profile) + ".json")
        try:
            with open(path, encoding="utf-8") as f:
                rec = json.load(f)
        except (OSError, ValueError):
            continue
        img.commit, img.dirty, img.made_for, img.config = rec.get("commit", ""), rec.get("dirty", False), rec.get("for", ""), rec.get("config", "")
    return sorted(out, key=lambda i: i.built, reverse=True)


def age(seconds):
    """How long ago, as a person says it."""
    s = max(0, int(seconds))
    for unit, n in (("day", 86400), ("hour", 3600), ("minute", 60)):
        if s >= n:
            k = s // n
            return f"{k} {unit}{'s' * (k != 1)} ago"
    return "just now"


def size_words(n):
    return f"{n / 1e9:.1f} GB" if n >= 1e9 else f"{n / 1e6:.0f} MB" if n >= 1e6 else f"{max(1, n // 1000)} KB"


def freshness(root, img):
    """Whether the image is the source checked out now, in words."""
    if not img.commit:
        return "made before builds kept a record, so its commit is not known"
    now, dirty = head(root)
    if img.commit == now and not img.dirty and not dirty:
        return "up to date with the source"
    if img.commit == now:
        return "made from this commit, with local changes that are not in it or not committed"
    behind = git(root, "rev-list", "--count", f"{img.commit}..HEAD")
    return f"the source has moved on: {behind or 'some'} commit{'s' * (behind != '1')} since"


def line(root, img, now=None):
    """One sentence on an image: which, where, how old, from what, signed how."""
    when = age((now or time.time()) - img.built)
    commit = f" from commit {img.commit}{' with local changes' if img.dirty else ''}" if img.commit else ", its commit not recorded"
    return f"{img.name}, {img.path}, built {when}{commit}, signed with {SIGNER[img.kind]}"
