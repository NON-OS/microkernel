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
"""The attest lane extra-cap fixture is one capsule-sign accepts, so the
kernel is the one that refuses it.

mk/25-attest-refusal.mk signs proof_io again with one cap more than its
enrollment attests, under a certificate of its own. capsule-sign
verify-manifest refuses a manifest whose required or optional caps leave its
the ceiling of the certificate. The ceiling of the fixture once left out proof_io optional
Debug cap (0x100), so the build stopped at "caps exceed cert ceiling" and the
trailer-extra-cap row was never tried. This reads the values make itself
uses and holds both sides: the signer accepts the fixture, and the fixture
still asks for a cap the honest enrollment does not have. The fixture also
signs the IPC peer list of proof_io: a manifest without one is schema v3, which
the peer gate of the kernel refuses before the attestation gate sees it, and the
lane then failed with the extra cap never put to that gate.

Run inside the shell of the flake (NONOS_IN_FLAKE set), where make reads mk/.
"""
import os
import subprocess
import sys

NAMES = ("ATTEST_REFUSAL_CAPS", "ATTEST_REFUSAL_CEILING",
         "proof-io_REQUIRED_CAPS", "proof-io_OPTIONAL_CAPS")
MARK = "attest-refusal-fixture-values:"


def read_make(root):
    """name -> int, as make evaluates mk/ in the shell of the flake."""
    rule = "fixture-probe: ; @echo %s " % MARK + " ".join("$(%s)" % n for n in NAMES)
    out = subprocess.run(
        ["make", "--no-print-directory", "-C", root, "--eval", rule, "fixture-probe"],
        capture_output=True, text=True, check=False)
    if out.returncode != 0:
        raise ValueError("make failed: " + out.stderr.strip()[-400:])
    # The top-level make prints a banner first; the probe tags its own line.
    lines = [l for l in out.stdout.splitlines() if l.startswith(MARK + " ")]
    words = lines[-1].split()[1:] if lines else []
    if len(words) != len(NAMES):
        raise ValueError("make printed no values for %s" % ", ".join(NAMES))
    try:
        return {n: int(w, 0) for n, w in zip(NAMES, words)}
    except ValueError as e:
        raise ValueError("a value is not a number: %s" % e) from e


def problems(v):
    """Why the fixture cannot do its job, from the four values."""
    used = v["ATTEST_REFUSAL_CAPS"] | v["proof-io_OPTIONAL_CAPS"]
    ceiling = v["ATTEST_REFUSAL_CEILING"]
    if used & ~ceiling:
        yield ("the fixture asks for 0x%x, past its certificate's ceiling 0x%x: "
               "capsule-sign refuses it before the kernel sees it" % (used, ceiling))
    if not v["ATTEST_REFUSAL_CAPS"] & ~v["proof-io_REQUIRED_CAPS"]:
        yield ("the fixture's caps 0x%x add nothing to proof_io's 0x%x: "
               "the kernel has no extra cap to refuse"
               % (v["ATTEST_REFUSAL_CAPS"], v["proof-io_REQUIRED_CAPS"]))


MK = "mk/25-attest-refusal.mk"
PEER_FLAGS = "$(proof-io_IPC_PEER_FLAGS)"


def peer_problems(mk_text):
    """Why the manifest of the fixture would carry no peer list, from the text of mk."""
    start = mk_text.find("$(ATTEST_REFUSAL_MANIFEST):")
    if start < 0:
        yield "%s has no rule for the fixture's manifest" % MK
        return
    end = mk_text.find("\n\n", start)
    recipe = mk_text[start:end if end >= 0 else len(mk_text)]
    if PEER_FLAGS not in recipe:
        yield ("the fixture's sign-manifest passes no %s: its manifest is schema v3, "
               "refused by the peer gate before the attestation gate" % PEER_FLAGS)


def main():
    if not os.environ.get("NONOS_IN_FLAKE"):
        print("attest-refusal-fixture: run inside nix develop", file=sys.stderr)
        return 2
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    try:
        values = read_make(root)
    except ValueError as e:
        print("attest-refusal-fixture: %s" % e, file=sys.stderr)
        return 1
    with open(os.path.join(root, MK), encoding="utf-8") as f:
        found = list(peer_problems(f.read()))
    found += list(problems(values))
    for p in found:
        print("attest-refusal-fixture: " + p, file=sys.stderr)
    if found:
        return 1
    print("attest-refusal-fixture: caps 0x%x within ceiling 0x%x, one more than 0x%x, "
          "peer list signed"
          % (values["ATTEST_REFUSAL_CAPS"] | values["proof-io_OPTIONAL_CAPS"],
             values["ATTEST_REFUSAL_CEILING"], values["proof-io_REQUIRED_CAPS"]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
