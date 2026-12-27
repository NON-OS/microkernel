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
"""Check a release receipt and its signature (NKA-2026-147).

    python3 tools/nonos_receipt_kit/verify.py receipts/<profile>.json [--commit SHA] [--signers FILE]

The receipt names a full commit sha (the --commit one, when given), says
dirty=false, carries SOURCE_DATE_EPOCH equal to the commit time where the
commit is in this clone, and names no host path. Its .sig is an SSH signature
over its bytes by a key of nonos-ci/release-allowed-signers, which names them
for git commits; here they count in the nonos-receipt namespace alone. The
release key holder commits that file; without it no receipt holds. The key
holder signs at release, from the release commit:

    ssh-keygen -Y sign -f <release key> -n nonos-receipt receipts/<profile>.json
"""

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile

if not __package__:
    sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from nonos_receipt_kit import pin  # noqa: E402

NAMESPACE = "nonos-receipt"
SIGNERS = "nonos-ci/release-allowed-signers"


def keys(text):
    """(principal, key type, key) for each line of an allowed-signers file."""
    out = []
    for line in text.splitlines():
        parts = line.split()
        if not parts or parts[0].startswith("#"):
            continue
        rest = parts[2:] if len(parts) > 1 and not parts[1].startswith(("ssh-", "ecdsa-", "sk-")) else parts[1:]
        if len(rest) >= 2:
            out.append((parts[0], rest[0], rest[1]))
    return out


def unfit(rows):
    """What is wrong with the keys of a signers file, as a list of lines: they
    are ed25519 keys of one release identity."""
    out = [] if rows else ["names no key"]
    out += [f"{p} has a key of type {t}, not ssh-ed25519" for p, t, _ in rows if t != "ssh-ed25519"]
    who = sorted({p for p, _, _ in rows})
    return out + ([f"names {len(who)} identities, {', '.join(who)}, not one"] if len(who) > 1 else [])


def content(body, commit=None, root="."):
    """What is wrong with the receipt bytes, as a list of lines."""
    try:
        r = json.loads(body)
    except ValueError:
        r = None
    if not isinstance(r, dict):
        return ["the receipt is not a JSON object"]
    out = []
    named = r.get("commit")
    if not isinstance(named, str) or not pin.SHA.fullmatch(named):
        out.append(f"commit {named!r} is not a full sha")
    elif commit and named != commit:
        out.append(f"the receipt names {named}, not {commit}")
    if r.get("dirty") is not False:
        out.append(f"dirty is {r.get('dirty')!r}, not false")
    epoch = r.get("source_date_epoch")
    if type(epoch) is not int:
        out.append(f"source_date_epoch {epoch!r} is not a commit time")
    elif isinstance(named, str) and pin.SHA.fullmatch(named):
        when = pin.git(root, "log", "-1", "--format=%ct", named)
        if when and int(when) != epoch:
            out.append(f"source_date_epoch {epoch} is not the time of {named[:12]}, {when}")
    out += [f"names the build host at {w}" for w in pin.scrub(r, [])[1]]
    out += [f"names a {pin.STORE} path of the build host"] if pin.STORE in json.dumps(r) else []
    return out


def signature(path, sig, signers):
    """What is wrong with the signature over `path`, as a list of lines."""
    if not os.path.isfile(sig):
        return [f"no signature at {sig}"]
    if not shutil.which("ssh-keygen"):
        return ["ssh-keygen is not on PATH, so the signature cannot be checked"]
    if not os.path.isfile(signers):
        return [f"no {signers}: the release key holder has named no key, so no signature counts"]
    with open(signers) as f:
        rows = keys(f.read())
    if unfit(rows):
        return [f"{signers}: {w}" for w in unfit(rows)]
    with tempfile.TemporaryDirectory() as d:
        allowed = os.path.join(d, "allowed_signers")
        with open(allowed, "w") as f:
            f.writelines(f'{p} namespaces="{NAMESPACE}" {t} {k}\n' for p, t, k in rows)
        for principal in sorted({p for p, _, _ in rows}):
            with open(path, "rb") as body:
                r = subprocess.run(["ssh-keygen", "-Y", "verify", "-f", allowed, "-I", principal,
                                    "-n", NAMESPACE, "-s", sig], stdin=body, capture_output=True)
            if r.returncode == 0:
                return []
    return [f"{sig} is not a {NAMESPACE} signature by a key of {signers}"]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("receipt")
    ap.add_argument("--sig", help="the signature (default: the receipt path with .sig added)")
    ap.add_argument("--signers", default=SIGNERS)
    ap.add_argument("--commit", help="the release commit the receipt must name")
    a = ap.parse_args(argv)
    with open(a.receipt, "rb") as f:
        body = f.read()
    wrong = content(body, a.commit) + signature(a.receipt, a.sig or a.receipt + ".sig", a.signers)
    for w in wrong or [f"holds, commit {json.loads(body)['commit']}, signed by a release key"]:
        print(f"receipt-verify: {a.receipt}: {w}")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
