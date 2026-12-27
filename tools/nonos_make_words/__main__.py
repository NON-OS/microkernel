# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""tools/nonos-make-words WHAT: the words of make, for the Makefile.

  help [all]          the short list, or every target in its group
  old NAME            the line an older name says before it runs
  unknown GOAL...     the goals make has no target for
  typo GOAL GOALS...  the refusal of one, with the nearest word (exit 2)
  choose              what make image builds (FOR=), on standard output
  record KIND [PROF]  write the record of a build that just ended
  table KIND          the table at the end of a build, and its facts beside the image
  run                 which image make run starts, as the make words of it
  usb                 the file make usb writes: USB_IMG, or the image make run starts
  status              what is built here, and the next step
  steps WORD [--key K] LABEL COMMAND TRY...
                      a long build, step by step, with one live line (steps.py)"""

import os
import shlex
import shutil
import sys
import time

from . import OLD, said_by_old, short, typo
from . import choose as choosing
from . import images
from . import steps as stepping
from . import table

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# Goals no ## note names: the start, and the word of make help all.
HIDDEN = {".nonos-start", "all"}


def known(root):
    from nonos_make_help import entries
    return {n for _, n, _ in entries(root)[0]} | HIDDEN


def unknown(root, goals):
    names = known(root)
    return [g for g in goals if g not in names and not g.startswith(("nonos-mk-", "ci-", ".")) and "/" not in g]


def help_text(root, every):
    if not every:
        return short()
    from nonos_make_help import text
    width = max(len(n) for n in OLD)
    old = ["Older names, each the same recipe as its word:"] + [f"  make {n.ljust(width)}  {w}" for n, w in OLD.items()]
    return text(root) + "\n" + "\n".join(old) + "\n"


def where(root, env):
    """Where the images are: the checkout, or NONOS_IMAGES (the tests)."""
    return env.get("NONOS_IMAGES") or root


def run_plan(root, env):
    """(the words of the make that starts the image, the line that says which),
    or raises Refused."""
    want = env.get("FOR", "")
    found = images.found(where(root, env))
    if want:
        if want not in images.BOOTS:
            raise choosing.Refused(f"make run: FOR={want} is none of image, full, dev and release; "
                                   "make status lists the images here")
        found = [i for i in found if i.kind == want]
        if not found:
            raise choosing.Refused(f"make run: no {want} image is here; {images.BUILDS[want]} builds it")
    if not found:
        raise choosing.Refused("make run: no image is here yet; make image builds the desktop")
    img = found[0]
    words = [images.BOOTS[img.kind]]
    if img.kind in ("dev", "release") and img.profile:
        words.append(f"PROFILE={img.profile}")
    if img.kind == "image" and img.config and os.path.isfile(os.path.join(where(root, env), img.config)):
        words.append(f"NONOS_CONFIG_FILE={img.config}")
    qemu = [env.get("QEMU_ARGS", "")] if env.get("QEMU_ARGS") else []
    qemu += ["--headless"] * bool(env.get("HEADLESS")) + ["--install-target"] * bool(env.get("INSTALL"))
    qemu += ["--installed"] * bool(env.get("INSTALLED"))
    if qemu:
        words.append("QEMU_ARGS=" + " ".join(qemu))
    return words, "make run: " + images.line(root, img)


def usb_file(root, env):
    """(the file make usb writes, the line that says which), or raises
    Refused. An image of your own is packed into target/nonos.img first."""
    if env.get("USB_IMG"):
        return env["USB_IMG"], f"make usb: {env['USB_IMG']}, as USB_IMG= names"
    want = dict(env)
    if env.get("PROFILE") and not env.get("FOR"):
        want["FOR"] = "release"
    try:
        words, said = run_plan(root, want)
    except choosing.Refused as e:
        raise choosing.Refused(str(e).replace("make run:", "make usb:", 1)) from None
    img = next(i for i in images.found(where(root, env)) if images.BOOTS[i.kind] == words[0]
               and (i.kind not in ("dev", "release") or f"PROFILE={i.profile}" in words or not i.profile))
    if env.get("PROFILE") and img.profile and img.profile != env["PROFILE"]:
        raise choosing.Refused(f"make usb: no release image of {env['PROFILE']} is here; "
                               f"make release PROFILE={env['PROFILE']} builds it")
    path = "target/nonos.img" if img.kind == "image" else img.path
    return path, said.replace("make run:", "make usb:", 1)


def status(root, env):
    found = images.found(where(root, env))
    if not found:
        return "Nothing is built here yet.\nNext: make image, the desktop, or make to choose in the menu.\n"
    out = []
    for img in found:
        out.append(f"{img.name}: {img.path}, {images.size_words(img.size)}")
        out.append(f"  built {images.age(time.time() - img.built)}" + (f" from commit {img.commit}" if img.commit else ""))
        if img.made_for:
            out.append(f"  for {img.made_for}")
        out.append(f"  signed with {images.SIGNER[img.kind]}")
        out.append(f"  {images.freshness(root, img)}")
    newest = found[0]
    stale = not images.freshness(root, newest).startswith("up to date")
    nxt = f"{images.BUILDS[newest.kind]}, to build it again from this source" if stale and newest.commit else \
        f"make run, to start {newest.name}"
    out.append(f"Next: {nxt}.")
    return "\n".join(out) + "\n"


def main(argv=None, root=ROOT, env=None):
    argv = list(sys.argv[1:] if argv is None else argv)
    env = os.environ if env is None else env
    what = argv[0] if argv else ""
    try:
        if what == "help":
            sys.stdout.write(help_text(root, "all" in argv[1:]))
        elif what == "old" and len(argv) == 2 and argv[1] in OLD:
            if not env.get("NONOS_WORD"):
                print(said_by_old(argv[1]), file=sys.stderr)
        elif what == "unknown":
            print(" ".join(unknown(root, argv[1:])))
        elif what == "typo" and len(argv) >= 2:
            if argv[1] not in argv[2:]:
                # A file a rule needs, not a goal of the command line.
                print(f"make: no rule makes {argv[1]}, and a target needs it", file=sys.stderr)
            else:
                print(typo(argv[1], known(root) - HIDDEN), file=sys.stderr)
            return 2
        elif what == "choose":
            path, why = choosing.plan(root, env.get("FOR", ""), env.get("NONOS_SAVED") or choosing.SAVED)
            if not env.get("NONOS_CHOSEN"):
                print(why, file=sys.stderr)
            print(path)
        elif what == "record" and len(argv) in (2, 3):
            config = env.get("NONOS_CONFIG_FILE", "") if argv[1] == "image" else ""
            images.record(where(root, env), argv[1], argv[2] if len(argv) == 3 else "", images.made_for(argv[1], config),
                          config, git_root=root)
        elif what == "table" and len(argv) == 2 and argv[1] in images.BOOTS:
            config = env.get("NONOS_CONFIG_FILE", "") if argv[1] == "image" else ""
            try:
                f = table.facts(where(root, env), argv[1], config, cat_root=root)
            except StopIteration:
                print(f"make {env.get('NONOS_WORD') or argv[1]}: no {argv[1]} image is here to describe", file=sys.stderr)
                return 0
            table.write(where(root, env), f)
            sys.stdout.write(table.text(f, width=shutil.get_terminal_size((80, 20)).columns - 2))
        elif what == "run":
            words, said = run_plan(root, env)
            print(said, file=sys.stderr)
            print(shlex.join(words))
        elif what == "usb":
            path, said = usb_file(root, env)
            print(said, file=sys.stderr)
            print(path)
        elif what == "steps" and len(argv) >= 2:
            word, rest, key = argv[1], argv[2:], ""
            if rest[:1] == ["--key"] and len(rest) >= 2:
                key, rest = rest[1], rest[2:]
            if not rest or len(rest) % 3:
                print(__doc__, file=sys.stderr)
                return 64
            return stepping.run(root, word, key, [tuple(rest[i:i + 3]) for i in range(0, len(rest), 3)])
        elif what == "status":
            sys.stdout.write(status(root, env))
        else:
            print(__doc__, file=sys.stderr)
            return 64
    except choosing.Refused as e:
        print(e, file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
