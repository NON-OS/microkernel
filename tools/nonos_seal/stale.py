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

"""Every enrolled program the committed trust set no longer proves: each
capsule and each sealed Linux program of the release set
(tools/nix/capsules.json) whose built bytes do not measure to the payload its
committed manifest binds, whose capabilities differ from what that manifest
binds, or whose manifest is missing or no longer verifies. All of them, not
the first, so the owner sees the whole list before signing a release. It
builds and reads; it writes nothing in the tree.

    python3 -m tools.nonos_seal.stale [--enrolled] --capsules DIR --sign CAPSULE_SIGN

DIR is the built release set, `nix build .#capsules`, and CAPSULE_SIGN the
bin/capsule-sign of `nix build .#host-tools`.
    python3 -m tools.nonos_seal.stale --self-test

--enrolled leaves out, as notes, the programs the set never enrolled (the
unsealed ones, scripts/baselines/unsealed.txt, among them): a reuse build
checks only what was enrolled.

A release seal refuses while the list is not empty (refuse_unacknowledged),
until the owner names this exact list by its digest in NONOS_SEAL_RESIGN."""

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys

POLICY = "nonos-data/trust/policy/nonos_trust_anchor.policy.bin"
CATALOGUE = "tools/nix/capsules.json"
ACK = "NONOS_SEAL_RESIGN"
NEVER = "no committed "
DRIFT = re.compile(r"does not measure to the enrolled payload\s+enrolled ([0-9a-f]{64})\s+rebuilt\s+([0-9a-f]{64})")
CAPS = re.compile(r"^\s*(required_caps|optional_caps)\s+0x([0-9a-f]+)\s*$", re.MULTILINE)


def release_entries(path=CATALOGUE):
    """The capsules and Linux programs a release enrolls: none dev_only."""
    with open(path) as f:
        return [e for e in json.load(f) if not e["dev_only"]]


def why(sign, capsules_out, e, policy=POLICY, run=subprocess.run):
    """Why the committed trust set no longer proves the built `e`, or None."""
    missing = [p for p in (e["manifest"], e["cert"]) if not os.path.isfile(p)]
    if missing:
        return f"{NEVER}{' or '.join(os.path.basename(p) for p in missing)}"
    elf = os.path.join(capsules_out, e["slug"], e["bin"])
    if not os.path.isfile(elf):
        return f"no built {e['bin']} in {capsules_out}"
    r = run([sign, "verify-manifest", "--manifest", e["manifest"], "--cert", e["cert"],
             "--policy", policy, "--elf", elf], capture_output=True, text=True)
    if r.returncode != 0:
        drift = DRIFT.search(r.stderr + r.stdout)
        if drift:
            return f"built bytes differ: enrolled {drift.group(1)[:16]}, built {drift.group(2)[:16]}"
        first = (r.stderr.strip() or r.stdout.strip() or f"exit {r.returncode}").splitlines()[0]
        return f"its manifest no longer verifies: {first}"
    bound = {k: int(v, 16) for k, v in CAPS.findall(r.stdout)}
    for k in ("required_caps", "optional_caps"):
        if k not in bound:
            return f"its manifest names no {k}"
        if bound[k] != int(e[k], 16):
            return f"{k} differ: enrolled {hex(bound[k])}, declared {e[k]}"
    return None


def enrolled_only(lines):
    """The lines of programs the committed set enrolled, then those it never did."""
    never = [s for s in lines if s.split(": ", 1)[1].startswith(NEVER)]
    return [s for s in lines if s not in never], never


def stale(sign, capsules_out, entries, policy=POLICY, run=subprocess.run):
    """Each `slug: reason` the committed trust set no longer proves, in catalogue order."""
    return [f"{e['slug']}: {w}" for e in entries if (w := why(sign, capsules_out, e, policy, run))]


def digest(lines):
    """The name of this exact list, which the owner gives to sign it anew."""
    return hashlib.sha256("\n".join(lines).encode()).hexdigest()


def refuse_unacknowledged(lines, environ=os.environ):
    """A release seal stops on a non-empty list unless the owner named it by
    its digest; the message carries the whole list."""
    if not lines:
        return
    if environ.get(ACK) == digest(lines):
        print(f"  {len(lines)} enrolled programs signed anew, as {ACK} acknowledges:")
        print("\n".join(f"    {s}" for s in lines))
        return
    sys.exit("  the committed trust set no longer proves these programs; a release does not sign them anew unseen:\n"
             + "\n".join(f"    {s}" for s in lines)
             + f"\n  To sign exactly these anew, seal again with {ACK}={digest(lines)}")


class Done:
    def __init__(self, returncode, stdout="", stderr=""):
        self.returncode, self.stdout, self.stderr = returncode, stdout, stderr


def self_test():
    import tempfile
    with tempfile.TemporaryDirectory() as d:
        def entry(slug, caps="0x4"):
            for f in ("m", "c"):
                open(os.path.join(d, f"{slug}.{f}"), "w").close()
            os.makedirs(os.path.join(d, "out", slug))
            open(os.path.join(d, "out", slug, slug), "w").close()
            return {"slug": slug, "bin": slug, "manifest": os.path.join(d, f"{slug}.m"),
                    "cert": os.path.join(d, f"{slug}.c"), "required_caps": caps, "optional_caps": "0x0"}
        ok = "manifest verifies\n  required_caps          0x{:016x}\n  optional_caps          0x{:016x}\n"
        answers = {
            "good": Done(0, ok.format(4, 0)),
            "drift": Done(1, "", "verify-manifest: x does not measure to the enrolled payload\n  enrolled "
                          + "a" * 64 + "\n  rebuilt  " + "b" * 64 + "\n"),
            "widened": Done(0, ok.format(4, 0)),
            "unsigned": Done(1, "", "error: signature does not verify\n"),
        }

        def run(argv, **_):
            return answers[os.path.basename(argv[argv.index("--elf") + 1])]
        entries = [entry("good"), entry("drift"), entry("widened", "0x6"), entry("unsigned")]
        gone = entry("gone")
        os.remove(gone["manifest"])
        got = stale("sign", os.path.join(d, "out"), entries + [gone], "p", run)
        want = ["drift: built bytes differ: enrolled aaaaaaaaaaaaaaaa, built bbbbbbbbbbbbbbbb",
                "widened: required_caps differ: enrolled 0x4, declared 0x6",
                "unsigned: its manifest no longer verifies: error: signature does not verify",
                "gone: no committed gone.m"]
        assert got == want, got
        assert stale("sign", os.path.join(d, "out"), entries[:1], "p", run) == []
        assert enrolled_only(got) == (got[:3], got[3:]), enrolled_only(got)
    refuse_unacknowledged([], {})
    for env in ({}, {ACK: digest(want[:1])}, {ACK: ""}):
        try:
            refuse_unacknowledged(want, env)
        except SystemExit as stop:
            assert all(s in str(stop) for s in want) and digest(want) in str(stop), stop
        else:
            raise AssertionError(f"an unacknowledged list passed under {env}")
    refuse_unacknowledged(want, {ACK: digest(want)})
    said = main_said(want)
    assert f"stale: {len(want)} enrolled programs" in said and f"release seal enrolls them anew" in said, said
    assert f"by its digest in {ACK};" in said, said
    assert "release seal" not in main_said([]), main_said([])
    print("stale self-test: ok")


def main_said(lines):
    """What main prints for a build whose stale list is `lines`."""
    import contextlib
    import io
    held = globals()["stale"], globals()["release_entries"]
    globals()["stale"], globals()["release_entries"] = (lambda *_: list(lines)), (lambda: [])
    try:
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = main(["--capsules", "c", "--sign", "s"])
        assert code == (1 if lines else 0), code
        return out.getvalue()
    finally:
        globals()["stale"], globals()["release_entries"] = held


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--self-test", action="store_true")
    ap.add_argument("--capsules", help="the built release set (nix build .#capsules)")
    ap.add_argument("--sign", help="bin/capsule-sign of nix build .#host-tools")
    ap.add_argument("--enrolled", action="store_true", help="note, and do not fail on, programs never enrolled")
    a = ap.parse_args(argv)
    if a.self_test:
        self_test()
        return 0
    if not (a.capsules and a.sign):
        ap.error("--capsules and --sign name the built release set and capsule-sign")
    lines = stale(a.sign, a.capsules, release_entries())
    if a.enrolled:
        lines, never = enrolled_only(lines)
        for s in never:
            print(f"stale: note, never enrolled: {s}")
    for s in lines:
        print(f"stale: {s}")
    print(f"stale: {len(lines)} enrolled programs the committed trust set no longer proves"
          if lines else "stale: the committed trust set proves every built capsule and Linux program")
    if lines:
        print(f"stale: only the release seal enrolls them anew: it lists them again, and the owner signs that"
              f" list by its digest in {ACK}; until then a build of this tree holds them to the trust set the"
              " last seal committed")
    return 1 if lines else 0


if __name__ == "__main__":
    sys.exit(main())
