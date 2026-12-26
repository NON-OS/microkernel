#!/usr/bin/env python3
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

"""Read the log of a release seal that must refuse: the boot smoke test's
qemu seal with scratch keys and no floor.approval (ci-boot-smoke.yml).

`next LOG` says what follows a seal that stopped. A seal that stopped for its
signed aggregate root prints the command that signs it with the trust anchor;
this prints that command's arguments after `nonos-stark-enroll`, so the runner
signs with its scratch anchor and seals again. A seal that stopped at the
floor gate prints `floor`. Any other stop, or a seal that refused for no
reason it names, is a failure. `anchor LOG` passes only on the refusal of a
trust anchor the release does not publish, which a scratch anchor is.
`publish MANIFEST PUB...` then lists the scratch anchor in the key manifest of
the runner's own checkout, so the seal goes on to the floor gate. `floor LOG`
passes only on the refusal of release media for want of a floor.approval."""

import hashlib
import json
import re
import sys

ROOT = re.compile(r"the signed aggregate root is missing: sign \S+ with the trust anchor "
                  r"\(nonos-stark-enroll (aggregate-root sign \S+ \S+ \S+ \S+)\) and seal again")
FLOOR = "release media refused, floor.approval is not fit to ship"
NO_FLOOR = "no floor.approval"
ANCHOR = "aggregate-root: the trust anchor of this trust set is not the one the release publishes"


def refused_for_floor(text):
    return FLOOR in text and NO_FLOOR in text.split(FLOOR, 1)[1]


def publish(manifest, pubs):
    """`manifest` with the digest of each of `pubs` ({path: bytes}) in place of
    the one it lists for that path; a path it does not list is a KeyError."""
    listed = {k["public"]: k for k in manifest["keys"]}
    for path, raw in pubs.items():
        listed[path]["sha256"] = hashlib.sha256(raw).hexdigest()
    return manifest


def after(text):
    """What follows the seal that wrote `text`: ("sign", args), ("floor", None)
    or (None, why)."""
    if refused_for_floor(text):
        return "floor", None
    m = ROOT.search(text)
    if m:
        return "sign", m.group(1)
    return None, "the seal stopped before the floor gate for another reason"


SIGN = ("  the signed aggregate root is missing: sign target/release/qemu/aggregate-root/aggregate-root.bytes "
        "with the trust anchor (nonos-stark-enroll aggregate-root sign "
        "target/release/qemu/aggregate-root/aggregate-root.bytes .keys/nonos_trust_anchor_ed25519.seed "
        ".keys/nonos_trust_anchor_mldsa65.seed target/release/qemu/aggregate-root/aggregate-root) and seal again\n")
REFUSED = ("  release media refused, floor.approval is not fit to ship:\n    no floor.approval\n"
           "  Boot the loader in target/release/qemu/esp ...\n")


DEV_ANCHOR = ("aggregate-root: the trust anchor of this trust set is not the one the release publishes: "
              "a development key never signs a release\n")


def self_test():
    cases = [
        (SIGN, ("sign", "aggregate-root sign target/release/qemu/aggregate-root/aggregate-root.bytes "
                        ".keys/nonos_trust_anchor_ed25519.seed .keys/nonos_trust_anchor_mldsa65.seed "
                        "target/release/qemu/aggregate-root/aggregate-root")),
        (REFUSED, ("floor", None)),
        ("[3/6] kernel\n" + REFUSED, ("floor", None)),
        ("  profile qemu uses the development loader and is never sealed for release\n", None),
        ("  release media refused, floor.approval is not fit to ship:\n    floor PCR 4 missing\n", None),
        (SIGN.replace("and seal again", "and stop"), None),
    ]
    for text, want in cases:
        got = after(text)
        if want is None:
            assert got[0] is None, (text, got)
        else:
            assert got == want, (text, got)
    assert ANCHOR in DEV_ANCHOR and ANCHOR not in REFUSED + SIGN
    assert after(DEV_ANCHOR)[0] is None
    got = publish({"keys": [{"public": "a.pub", "sha256": "0"}, {"public": "b.pub", "sha256": "1"}]}, {"a.pub": b""})
    assert [k["sha256"] for k in got["keys"]] == [hashlib.sha256(b"").hexdigest(), "1"], got
    try:
        publish({"keys": []}, {"a.pub": b""})
    except KeyError:
        pass
    else:
        raise AssertionError("a key the manifest does not list was published")
    print("release_seal_refusal self-test: ok")


def main(argv):
    if argv[1:] == ["--self-test"]:
        self_test()
        return 0
    if len(argv) > 3 and argv[1] == "publish":
        with open(argv[2]) as f:
            manifest = json.load(f)
        manifest = publish(manifest, {p: open(p, "rb").read() for p in argv[3:]})
        with open(argv[2], "w") as f:
            f.write(json.dumps(manifest, indent=1) + "\n")
        return 0
    if len(argv) != 3 or argv[1] not in ("next", "anchor", "floor"):
        print("usage: release_seal_refusal.py {next,anchor,floor} LOG | publish MANIFEST PUB... | --self-test",
              file=sys.stderr)
        return 2
    with open(argv[2], errors="replace") as f:
        text = f.read()
    kind, what = after(text)
    if argv[1] == "anchor":
        if ANCHOR in text:
            return 0
        print("::error::the release seal did not refuse a trust anchor the release does not publish", file=sys.stderr)
        return 1
    if argv[1] == "floor":
        if kind == "floor":
            return 0
        print("::error::the release seal did not refuse media for want of floor.approval", file=sys.stderr)
        return 1
    if kind is None:
        print(f"::error::{what}", file=sys.stderr)
        return 1
    print(kind if kind == "floor" else what)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
