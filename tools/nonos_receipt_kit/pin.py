# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""What a receipt says of its source, and what it must not say (NKA-2026-147).

It names the commit it was built from by the full sha, says dirty=false, and
carries SOURCE_DATE_EPOCH as the commit time (git log -1 --format=%ct), so
two builds of one commit write the same receipt bytes. A tree with a tracked
file changed gets no receipt at all. The receipt carries no path of the host
that built it: a store path is cut to its name, which is what pins it, and a
home, a temporary directory or the name of the account that built it is refused.
"""

import getpass
import os
import re
import subprocess

# The receipts the writer rewrites: a change there is the output of a build,
# not its source, so it never makes the tree dirty.
OWN = ":(exclude)receipts"
SHA = re.compile(r"[0-9a-f]{40}(?:[0-9a-f]{24})?")
STORE = "/nix/store/"
HOST = re.compile(r"(?<![\w.~-])(?:/home|/Users|/root|/tmp|/var/tmp|/var/folders|/private|/run/user|/build)(?![\w.-])")


def run(root, *args):
    """git in `root`; a failure stops the receipt, since an unknown answer is
    never read as a clean tree."""
    r = subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True)
    if r.returncode != 0:
        raise SystemExit(f"nonos-receipt: git {' '.join(args)} failed in {root}: {r.stderr.strip()}")
    return r.stdout.strip()


def git(root, *args):
    """git in `root`, or "" when it cannot answer."""
    r = subprocess.run(["git", "-C", str(root), *args], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else ""


def source(root, dirty_ok=False):
    """{commit, dirty, source_date_epoch} of the tree at `root`."""
    commit = git(root, "rev-parse", "--verify", "HEAD^{commit}")
    if not SHA.fullmatch(commit):
        raise SystemExit(f"nonos-receipt: {root} has no commit at HEAD; a receipt names the commit it was built from")
    changed = run(root, "status", "--porcelain", "--untracked-files=no", "--", ".", OWN)
    if changed and not dirty_ok:
        raise SystemExit(
            "nonos-receipt: refusing to write a receipt from a dirty tree: these tracked files differ from "
            f"{commit}:\n  " + "\n  ".join(changed.splitlines())
            + "\nA receipt names the commit it was built from; commit them first, or pass --show-only.")
    epoch = int(run(root, "log", "-1", "--format=%ct", commit))
    return {"commit": commit, "dirty": bool(changed), "source_date_epoch": epoch}


def users():
    """The names of the account running the build, as a path could carry them."""
    names = {os.environ.get(k, "") for k in ("USER", "LOGNAME")}
    try:
        names.add(getpass.getuser())
    except (KeyError, OSError):
        pass
    # Too short to tell from a word; root is caught as /root.
    return sorted(n for n in names if len(n) >= 3 and n != "root")


def leaks(text, names):
    """Whether `text` names a host path or an account of the host."""
    if HOST.search(text):
        return True
    return any(re.search(rf"(?:/|~){re.escape(n)}(?:/|$)|(?<![\w.-]){re.escape(n)}@", text) for n in names)


def scrub(obj, names=None, where="", found=None):
    """(obj with every store path cut to its name, the places a host path or
    an account name stays)."""
    names = users() if names is None else names
    found = [] if found is None else found
    if isinstance(obj, dict):
        out = {}
        for k, v in obj.items():
            key, _ = scrub(k, names, f"{where}/{k} (key)", found)
            out[key] = scrub(v, names, f"{where}/{k}", found)[0]
        return out, found
    if isinstance(obj, list):
        return [scrub(v, names, f"{where}[{i}]", found)[0] for i, v in enumerate(obj)], found
    if isinstance(obj, str):
        obj = obj.replace(STORE, "")
        if leaks(obj, names):
            found.append(f"{where or '/'}: {obj[:120]}")
    return obj, found


def clean(receipt, names=None):
    """The receipt with store paths cut, or a refusal naming every host path
    or account name left in it."""
    out, found = scrub(receipt, names)
    if found:
        raise SystemExit("nonos-receipt: refusing to write a receipt that names the build host:\n  "
                         + "\n  ".join(found))
    return out
