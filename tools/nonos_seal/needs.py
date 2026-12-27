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

"""What the seal fetches or reads from outside the tree, judged before its
first long step: the tools the market phase runs, the market operator key,
Alpine's indexes the catalogue reads, Kali's when it lists Kali packages,
and every source recipe's content (nonos_linux_sources.ensure, which tries
them all), and the files of the Qwen tier the stick carries. Every one
missing is named in one list, so a release does not stop hours in at the
first, then at the next."""

import os
import shutil
import sys
import urllib.request
from pathlib import Path

from . import keys
from .run import say

TOOLS = ("b3sum", "gpg", "gpgv")
ALPINE = "https://dl-cdn.alpinelinux.org/alpine/v3.20/{}/x86_64/APKINDEX.tar.gz"
BRANCHES = ("main", "community")
KALI = "https://kali.download/kali/dists/kali-rolling/Release"
PACKAGES = "userland/capsule_market/linux-packages.txt"


def head(url: str):
    """None when `url` answers, else why not."""
    try:
        with urllib.request.urlopen(urllib.request.Request(url, method="HEAD"), timeout=60):
            return None
    except OSError as why:
        return str(why)


def listed(path=PACKAGES) -> list:
    with open(path) as f:
        return [l.strip() for l in f if l.strip() and not l.startswith("#")]


def missing(market: bool, sources: str = "", package_mirror: str = "", absent_ok: bool = False,
            which=shutil.which, reach=head, ensure=None, names=None, keeps=None, stick=None) -> list:
    """Every input of the seal's market phase not to be had now, one line
    each, all of them. `market`: the phase signs a catalogue (an operator
    key is wanted, and for a release required). A seal that keeps the committed
    one (market.keeps) signs and fetches nothing of it."""
    out = [f"{t}: not on PATH; the market phase hashes and checks signatures with it" for t in TOOLS if not which(t)]
    # The Qwen tier the stick carries, read from the checkout when the image is packed.
    if stick is None:
        from nonos_qwen_tier import stick as tier
        stick = lambda: [tier.line(*w) for w in tier.wanting(".")]
    out += stick()
    if not market:
        return out
    if not os.path.isfile(keys.OPERATOR_SEED):
        if keeps is None:
            from .market import keeps
        if keeps():
            return out
        out.append(f"the market operator seed {keys.OPERATOR_SEED}: the index and model catalogue are signed with it")
    for branch in BRANCHES:
        why = reach(ALPINE.format(branch))
        if why:
            out.append(f"Alpine v3.20 {branch} index: {why}")
    if any(n.startswith("kali.") for n in (listed() if names is None else names)):
        why = reach(KALI)
        if why:
            out.append(f"Kali's index: {why}")
    if package_mirror and sources:
        if ensure is None:
            from nonos_linux_sources.ensure import ensure
        try:
            ensure(Path(sources).resolve(), absent_ok=absent_ok)
        except ValueError as why:
            out += [f"source content {w}" for w in getattr(why, "lines", [str(why)])]
    return out


def require(problems: list, release: bool) -> None:
    """Name each, then stop a release; a development seal goes on."""
    if not problems:
        say("  every input the seal fetches is to be had")
        return
    lines = "\n".join(f"    {p}" for p in problems)
    if release:
        sys.exit(f"  {len(problems)} input{'s' if len(problems) > 1 else ''} of this release not to be had, "
                 f"before any long step:\n{lines}")
    say(f"  inputs not to be had (a development seal goes on without them):\n{lines}")
