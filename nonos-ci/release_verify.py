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
"""Verify a downloaded release: every check of the "Verify it" table of
.github/RELEASE_NOTES.md that needs no rebuild, in one run.

  release_verify.py DIR [--tag TAG] [--attest]

DIR holds the assets of one release. The two sums files cover exactly the
eight assets ci-release-artifacts.yml publishes. The bundle is read member by
member and hashed as it streams, never unpacked, and a member that is not a
plain file or directory under bundle/ is refused. Every file in it is in both
bundle sums, and every line of them is a file in it. When DIR holds the image or
the image sums the seal writes beside it, both image sums are there, name the
same files, every file they name is in DIR with the digests they give, and
IMAGE-SHA256SUMS.sig is a signature over IMAGE-SHA256SUMS in the nonos-image
namespace by a key of the release signers file (nonos-ci/release-allowed-signers
of this checkout, or --signers), checked by the ssh-keygen command the install
page gives. provenance.json names
the same digests and, with --tag, the commit of the tag. --attest also runs
gh attestation verify on each asset. Exit 0 when the release holds, 1 with
every reason, 2 when a tool or file is missing."""

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tarfile

ASSETS = ("nonos-release-bundle.tar.gz", "BUNDLE-SHA256SUMS", "BUNDLE-BLAKE3SUMS", "provenance.json",
          "nonos.cdx.json", "nonos-build.json", "verifier.wasm", "proof-verify-web.tar.gz")
# The seal's image and its sums (tools/nonos_seal/sums.py), uploaded beside
# the workflow's assets by the owner.
IMAGES = ("nonos.img", "nonos.iso")
IMAGE_SUMS = ("IMAGE-SHA256SUMS", "IMAGE-BLAKE3SUMS")
# The release key holder signs IMAGE-SHA256SUMS, which names both media by
# sha256, with `ssh-keygen -Y sign -f <release key> -n nonos-image`; the
# signers file is the one the receipts are signed against.
IMAGE_SIG = IMAGE_SUMS[0] + ".sig"
NAMESPACE = "nonos-image"
SIGNERS = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                       "nonos-ci", "release-allowed-signers")
SCHEMA = "nonos.release.provenance.v2"
REPO = "NON-OS/microkernel"


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def listing(path):
    """{name: digest} of a sums file, in the layout sha256sum and b3sum write."""
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            digest, _, name = line.rstrip("\n").partition("  ")
            out[name] = digest
    return out


def top(d):
    bad = []
    for name in ("SHA256SUMS", "BLAKE3SUMS"):
        if set(listing(os.path.join(d, name))) != set(ASSETS):
            bad.append(f"{name} does not name exactly the {len(ASSETS)} assets")
    for name, digest in listing(os.path.join(d, "SHA256SUMS")).items():
        if name in ASSETS and sha256(os.path.join(d, name)) != digest:
            bad.append(f"{name}: sha256 differs from SHA256SUMS")
    done = subprocess.run(["b3sum", "-c", "--quiet", "BLAKE3SUMS"], cwd=d, capture_output=True, text=True)
    if done.returncode:
        # The files that failed are on stdout; stderr then only counts them,
        # and says why itself when no file was checked.
        said = done.stdout.strip() or done.stderr.strip() or f"b3sum -c: exit {done.returncode}"
        bad += [f"BLAKE3SUMS: {l}" for l in said.splitlines() if l.strip()]
    return bad


def image(d, signers=SIGNERS):
    """The image the seal made, its sums and their signature, when the release
    carries any of them."""
    names = IMAGE_SUMS + (IMAGE_SIG,) + IMAGES
    if not any(os.path.isfile(os.path.join(d, n)) for n in names):
        return []
    lost = [n for n in IMAGE_SUMS if not os.path.isfile(os.path.join(d, n))]
    if lost:
        return [f"{n}: missing beside the image" for n in lost]
    sha, b3 = (listing(os.path.join(d, n)) for n in IMAGE_SUMS)
    bad = [] if set(sha) == set(b3) else [f"{IMAGE_SUMS[0]} and {IMAGE_SUMS[1]} name other files"]
    bad += [f"{n}: in DIR, not in {IMAGE_SUMS[0]}" for n in IMAGES
            if os.path.isfile(os.path.join(d, n)) and n not in sha]
    for name in sorted(set(sha) | set(b3)):
        path = os.path.join(d, name)
        if os.path.basename(name) != name or not os.path.isfile(path):
            bad.append(f"{name}: named by the image sums, not a file in DIR")
            continue
        if sha.get(name) != sha256(path):
            bad.append(f"{name}: sha256 differs from {IMAGE_SUMS[0]}")
        got = subprocess.run(["b3sum", "--no-names", "--", name], cwd=d, capture_output=True, text=True)
        if got.returncode or b3.get(name) != got.stdout.strip():
            bad.append(f"{name}: blake3 differs from {IMAGE_SUMS[1]}")
    return bad + signed(d, signers)


def signed(d, signers):
    """Whether IMAGE-SHA256SUMS carries a nonos-image signature by a key the
    signers file names for that namespace, as a list of what is wrong."""
    sig = os.path.join(d, IMAGE_SIG)
    if not os.path.isfile(sig):
        return [f"{IMAGE_SIG}: missing beside the image sums"]
    if not os.path.isfile(signers):
        return [f"{signers}: missing, so no key is named to sign the image"]
    found = subprocess.run(["ssh-keygen", "-Y", "find-principals", "-f", signers, "-s", sig],
                           capture_output=True, text=True)
    for principal in found.stdout.split() if found.returncode == 0 else []:
        with open(os.path.join(d, IMAGE_SUMS[0]), "rb") as body:
            done = subprocess.run(["ssh-keygen", "-Y", "verify", "-f", signers, "-I", principal,
                                   "-n", NAMESPACE, "-s", sig], stdin=body, capture_output=True)
        if done.returncode == 0:
            return []
    return [f"{IMAGE_SIG}: not a {NAMESPACE} signature over {IMAGE_SUMS[0]} by a key of {signers}"]


def members(path):
    """{path under bundle/: (sha256, blake3)}, or the reason a member is refused."""
    out = {}
    with tarfile.open(path) as tar:
        for m in tar:
            name = os.path.normpath(m.name)
            if name == "bundle" and m.isdir():
                continue
            if not name.startswith("bundle/") or ".." in name.split("/") or not (m.isfile() or m.isdir()):
                return f"the bundle holds {m.name!r}, not a plain file or directory under bundle/"
            if m.isfile():
                h = hashlib.sha256()
                # b3sum writes only once its input ends, so feeding it before
                # reading its answer cannot fill both pipes at once.
                with subprocess.Popen(["b3sum", "--no-names"], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as b3:
                    src = tar.extractfile(m)
                    for block in iter(lambda: src.read(1 << 20), b""):
                        h.update(block)
                        b3.stdin.write(block)
                    b3.stdin.close()
                    out[name[len("bundle/"):]] = (h.hexdigest(), b3.stdout.read().decode().strip())
    return out


def bundle(d):
    have = members(os.path.join(d, ASSETS[0]))
    if isinstance(have, str):
        return [have], {}
    want = listing(os.path.join(d, "BUNDLE-SHA256SUMS"))
    want_b3 = listing(os.path.join(d, "BUNDLE-BLAKE3SUMS"))
    bad = [f"bundle/{p}: in the bundle, not in BUNDLE-SHA256SUMS" for p in sorted(set(have) - set(want))]
    bad += [f"bundle/{p}: in BUNDLE-SHA256SUMS, not in the bundle" for p in sorted(set(want) - set(have))]
    for p in sorted(set(have) & set(want)):
        if have[p][0] != want[p]:
            bad.append(f"bundle/{p}: sha256 differs")
        if have[p][1] != want_b3.get(p):
            bad.append(f"bundle/{p}: blake3 differs")
    return bad, want


def provenance(d, want, tag):
    with open(os.path.join(d, "provenance.json"), encoding="utf-8") as f:
        prov = json.load(f)
    bad = [] if prov.get("schema") == SCHEMA else [f"provenance.json: schema is not {SCHEMA}"]
    named = {a.get("path"): a.get("sha256") for a in prov.get("artifacts", []) if a.get("status") == "present"}
    if named != want:
        bad.append("provenance.json: its artifacts and digests differ from BUNDLE-SHA256SUMS")
    if tag:
        done = subprocess.run(["git", "rev-parse", f"refs/tags/{tag}^{{commit}}"], capture_output=True, text=True)
        if done.returncode or done.stdout.strip() != prov.get("commit"):
            bad.append(f"provenance.json: commit {str(prov.get('commit'))[:12]} is not the commit of {tag}")
    return bad


def attest(d):
    return [f"{n}: gh attestation verify failed" for n in ASSETS
            if subprocess.run(["gh", "attestation", "verify", os.path.join(d, n), "--repo", REPO],
                              capture_output=True).returncode]


def verify(d, tag=None, gh=False, signers=SIGNERS):
    bad, want = bundle(d)
    return top(d) + bad + provenance(d, want, tag) + image(d, signers) + (attest(d) if gh else [])


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("dir")
    ap.add_argument("--tag", help="the tag of the release, read from the git checkout this runs in")
    ap.add_argument("--attest", action="store_true", help="also run gh attestation verify on each asset")
    ap.add_argument("--signers", default=SIGNERS, help="the release signers file the image sums are signed against")
    a = ap.parse_args(argv)
    need = [n for n in ASSETS + ("SHA256SUMS", "BLAKE3SUMS") if not os.path.isfile(os.path.join(a.dir, n))]
    imaged = any(os.path.isfile(os.path.join(a.dir, n)) for n in IMAGE_SUMS + (IMAGE_SIG,) + IMAGES)
    need += [t for t in ["b3sum"] + ["gh"] * a.attest + ["git"] * bool(a.tag) + ["ssh-keygen"] * imaged
             if not shutil.which(t)]
    if need:
        print(f"release verify: missing {', '.join(need)}", file=sys.stderr)
        return 2
    bad = verify(a.dir, a.tag, a.attest, a.signers)
    for b in bad:
        print(f"release verify: {b}")
    print(f"release verify: {a.dir}: {'fail' if bad else 'every check holds'}")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
