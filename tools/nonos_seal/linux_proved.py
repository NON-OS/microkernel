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

"""Every Linux program the store lays, proved before the image is written, as
the Linux personality proves it before it runs one (capsule_linux attest.rs):
its proof trailer against the bytes laid beside it, under the policy root the
kernel embeds, and its signed manifest against the same bytes. Phase 6 proves
each capsule the seal built; this proves the files the store actually packs,
so a program packed from other bytes than those its proofs name, which the
kernel would refuse at its first run, stops the seal with its path instead."""

import sys

from . import capsules

TRAILER, CERT, MANIFEST = ".zk_trailer.bin", ".nonos_id_cert.bin", ".manifest.bin"


def laid(entries):
    """Each store path the image packer is given, to the file it packs there."""
    return dict(e.split("=", 1) for e in entries[1::2])


def programs(entries):
    """(path, program, trailer, cert, manifest) of every program the store
    lays, by path: one with a proof trailer beside it, as the personality
    looks for it. A certificate or manifest not laid is None."""
    files = laid(entries)
    return sorted((p, f, files[p + TRAILER], files.get(p + CERT), files.get(p + MANIFEST))
                  for p, f in files.items() if p + TRAILER in files)


def caps(program, catalogue, capsules_out):
    """The capability word the trailer of `program` was enrolled with: that of
    the capsule the seal built these bytes as, or None when no capsule was."""
    return next((e["required_caps"] for e in catalogue if capsules.elf(capsules_out, e) == program), None)


def refusals(step, tools, entries, catalogue, capsules_out):
    """Why each Linux program the store lays would be refused at its first
    run, by path; empty when every one is proved."""
    why = []
    for path, program, trailer, cert, manifest in programs(entries):
        word = caps(program, catalogue, capsules_out)
        if word is None:
            why.append(f"{path}: packed from {program}, which no capsule of this seal was built as")
            continue
        if step.run(tools.enroll, "verify", capsules.CAPSULE_ROOT, f"{word}:{program}:{trailer}",
                    may_fail=True) is None:
            why.append(f"{path}: its proof trailer does not prove the bytes packed ({program})")
        if cert is None or manifest is None:
            why.append(f"{path}: its certificate and manifest are not both laid beside it")
        elif step.run(tools.sign, "verify-manifest", "--manifest", manifest, "--cert", cert,
                      "--policy", capsules.POLICY, "--elf", program, may_fail=True) is None:
            why.append(f"{path}: its signed manifest does not name the bytes packed ({program})")
    return why


def require(step, tools, entries, catalogue, capsules_out):
    """Stop the seal, naming each Linux program the kernel would refuse."""
    why = refusals(step, tools, entries, catalogue, capsules_out)
    if why:
        sys.exit("  the image is not written: the kernel would refuse these Linux programs at their "
                 "first run\n" + "".join(f"    {w}\n" for w in why))
    print(f"  every Linux program the store lays is proved for its bytes ({len(programs(entries))})",
          flush=True)
