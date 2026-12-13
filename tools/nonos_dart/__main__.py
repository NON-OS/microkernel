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
"""The Dart VM sources of tools/nix/dart-sources.json.

    python3 -m nonos_dart check [TREE]   the check over the sdk tree at the
                                         pinned commit (fetched when TREE is
                                         not given, and deleted after)
    python3 -m nonos_dart verify [--zip] fetch each pin, hold it to its hash
    python3 -m nonos_dart self-test      the check over fake_tree, as it is
                                         and with one pin left out
    python3 -m nonos_dart agree VERSION RUNTIME SNAPSHOT
                                         the runtime and a snapshot of one
                                         release (agree.py): VERSION holds
                                         what gen_snapshot --version printed
    python3 -m nonos_dart sdk OUT [--from ZIP]
                                         the pinned SDK zip (fetched, or ZIP)
                                         held to its sha256 and unpacked to
                                         OUT/dart-sdk, whose path is printed

Fetches go to --work (default target/dart-src), one new directory each."""

import argparse
import os
import shutil
import sys
import tempfile

from . import agree, check, fake_tree, fetch, pins as pinlib, sdk as sdkzip


def self_test():
    with tempfile.TemporaryDirectory() as root:
        text, pins = fake_tree.make(root)
        if check.problems(pins, text, root):
            return ["the exact pins of fake_tree are refused"]
        del pins["sources"][fake_tree.REVS["ssl"]]
        if not check.problems(pins, text, root):
            return ["fake_tree with its boringssl pin left out is taken"]
    return []


def fetched(work, url, commit):
    os.makedirs(work, exist_ok=True)
    return fetch.tree(url, commit, os.path.join(tempfile.mkdtemp(dir=work), "tree"))


def verify(pins, work, zip_):
    bad = []
    for commit, pin in sorted(pins["sources"].items()):
        tree = fetched(work, pin["url"], commit)
        got = fetch.nar_hash(tree)
        shutil.rmtree(os.path.dirname(tree))
        print(f"{pin['path']} {pin['url']} {got}")
        bad += [] if got == pin["hash"] else [f"{pin['path']}: tree hash {got}, pinned {pin['hash']}"]
    if zip_:
        os.makedirs(work, exist_ok=True)
        where = tempfile.mkdtemp(dir=work)
        got = fetch.sha256_url(pins["sdk_zip"]["url"], os.path.join(where, "sdk.zip"))
        shutil.rmtree(where)
        print(f"sdk_zip {got}")
        bad += [] if got == pins["sdk_zip"]["sha256"] else [f"sdk_zip: sha256 {got}"]
    return bad


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_dart", description=__doc__.split("\n\n")[0])
    ap.add_argument("command", choices=("check", "verify", "self-test", "agree", "sdk"))
    ap.add_argument("paths", nargs="*", help="TREE for check; VERSION RUNTIME SNAPSHOT for agree; OUT for sdk")
    ap.add_argument("--zip", action="store_true", help="verify the prebuilt SDK zip too")
    ap.add_argument("--from", dest="from_zip", help="sdk: the zip to hold to the pin, not fetched")
    ap.add_argument("--work", default="target/dart-src")
    a = ap.parse_args(argv)
    if a.command == "self-test":
        bad = self_test()
    elif a.command == "agree":
        if len(a.paths) != 3:
            ap.error("agree takes VERSION RUNTIME SNAPSHOT")
        texts, bad = agree.read(a.paths)
        bad = bad or agree.problems(*texts)
    elif a.command == "sdk":
        if len(a.paths) != 1:
            ap.error("sdk takes OUT")
        home, bad = sdkzip.held(a.paths[0], a.work, a.from_zip)
        if home:
            print(home)
            return 0
    elif a.command == "verify":
        bad = verify(pinlib.load(), a.work, a.zip)
    else:
        if len(a.paths) > 1:
            ap.error("check takes at most one TREE")
        pins = pinlib.load()
        sdk = pinlib.by_path(pins)["."]
        tree = a.paths[0] if a.paths else fetched(a.work, sdk["url"], sdk["commit"])
        bad = check.check_tree(pins, tree, fetch.nar_hash)
        if not a.paths:
            shutil.rmtree(os.path.dirname(tree))
    for line in bad:
        print(f"nonos_dart: {line}", file=sys.stderr)
    print(f"nonos_dart {a.command}: {'refused' if bad else 'ok'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
