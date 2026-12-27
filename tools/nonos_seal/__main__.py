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

"""nix run .#seal [-- --profile P] [--release]: seal the build into a
bootable image with the release keys. See __init__.py for the phases."""

import argparse
import json
import os
import sys

from nonos_build_budget.line import Steps

from . import (capsules, chain, dev_scope, floor_gate, go_std, go_tests, linux_proved, market, market_inputs,
               media, needs, release_set, signed_root, store_fit, sums, test_region, toolchains, verify)
from .enrolled import current_capsules
from .preflight import Tools, preflight
from .run import Step, nix_build, nix_json, say


def main():
    # A [STEP] line as each phase ends, and as the seal stops if it fails:
    # its wall time and how far the disk grew in it (nonos_build_budget/line.py).
    steps = Steps((".", "/nix/store"))
    try:
        return seal(steps)
    finally:
        steps.close()


def seal(steps):
    ap = argparse.ArgumentParser(prog="nonos-seal", description=__doc__)
    ap.add_argument("--profile", help="seal this profile instead of nonos.toml's (nix build .#<profile>)")
    ap.add_argument("--release", action="store_true",
                    help="a release: refuse a dirty tree, a development loader and a missing Secure Boot key")
    ap.add_argument("--out", default="target/release", help="where the sealed image goes")
    ap.add_argument("--mirror", default="", help="the NONOS model repository the model catalogue names")
    args = toolchains.option(ap).parse_args()

    attr = args.profile or "default"

    def phase(label):
        say(label)
        steps("seal " + label.strip("[").replace("]", ""))

    preflight(args.release)
    tools = Tools(os.environ["NONOS_HOST_TOOLS"])
    cfg = nix_json(Step(os.path.join(args.out, "logs")), f"{attr}.cfg")
    out = os.path.abspath(os.path.join(args.out, cfg["name"]))
    work = os.path.join(out, "work")
    os.makedirs(work, exist_ok=True)
    step = Step(os.path.join(out, "logs"))
    if cfg.get("blocked"):
        sys.exit("  " + cfg["blocked"])
    if args.release and not cfg["release"]:
        sys.exit(f"  profile {cfg['profile']} uses the development loader and is never sealed for release")
    signed_root.require(cfg)
    serial = market_inputs.serial()
    say(f"sealing {cfg['name']}: {cfg['about']}")
    # A development image (nonos-dev-attest): every trailer is the path alone,
    # which the gates of only that image take, so it is enrolled in seconds. Its
    # loader is the development one, which a release refuses above.
    path_only = "nonos-dev-attest" in cfg["features"]
    capsules.DEVELOPMENT = not cfg["release"]
    if path_only:
        os.environ["NONOS_ENROLL_PATHS"] = "1"
        say("  a development image: path-only attestation, no STARK proofs, never a release")
    # Every input fetched from outside the tree, named at once before the
    # first long step, so a release does not stop at one after hours.
    needs.require(needs.missing(True, cfg.get("linux_sources", ""), cfg.get("linux_packages", ""),
                                absent_ok=capsules.DEVELOPMENT), cfg["release"] and not path_only)
    bundles = toolchains.pack(step, tools, args.toolchain, work)
    phase("[1/6] inputs")
    linux_out = nix_build(step, "linux-userland")
    market.seal(step, tools, linux_out, serial, args.mirror, cfg.get("linux_packages", ""),
                os.path.join(out, "packages"), required=cfg["release"] and not path_only, sources=cfg.get("linux_sources", ""))

    phase("[2/6] capsules")
    if capsules.DEVELOPMENT:
        capsules.ATTR, capsules.SCOPE = attr, dev_scope.slugs(step, attr)
    # The Go standard library tests and go-std batches a development image
    # carries: named before the capsules are checked, as enrolled with them.
    go_entries = go_tests.prepare(step, cfg, out, nix_build) + go_std.prepare(step, cfg, out, nix_build, nix_json)
    capsules_out, kept = current_capsules(step, tools, args.release)
    release_set.refuse(capsules_out, cfg["release"])
    if capsules.DEVELOPMENT:
        dev_scope.require(capsules_out, capsules.catalogue(), cfg)
        dev_scope.prune()
    else:
        dev_scope.release_clean()
    store_fit.store_fits(cfg["store"], capsules_out, linux_out, capsules.catalogue(), cfg["enabled"], out, go_entries)
    capsules.seal(step, tools, capsules_out, args.release, kept)

    phase("[3/6] kernel")
    elf, kernel_trailer = chain.kernel(step, tools, attr, work, cfg)

    phase("[4/6] bootloader")
    efi, loader_trailer = chain.loader(step, tools, attr, work)

    phase("[5/6] image")
    kernel_bin = chain.sign_kernel(step, tools, elf, kernel_trailer, cfg["rollback_index"], work, path_only)
    boot_root, approval = chain.records(step, cfg["rollback_index"], work)
    boot_efi = chain.secure_boot(step, efi, args.release and cfg["loader"] == "production")
    firmware = os.path.join(nix_build(step, attr), "firmware", "mediatek")
    esp = media.esp(out, boot_efi, kernel_bin, loader_trailer, boot_root, approval, firmware, floor_gate.staged())
    floor_gate.require(esp, cfg["release"])
    entries = media.store_entries(cfg["store"], capsules_out, linux_out, capsules.catalogue(),
                                  cfg["enabled"], out) + go_entries
    linux_proved.require(step, tools, entries, capsules.catalogue(), capsules_out)
    # The packs of the test runners go to NONOS-TOOLS, held to the records
    # the kernel baked, and never into the store (test_region.py).
    entries, region = test_region.split(entries)
    packs = test_region.pack(step, tools, region, work)
    test_region.refuse_both(packs, bundles)
    if packs:
        img = media.usb(step, out, esp, entries, tools, packs,
                        test_region.records(nix_build(step, f"{attr}.kernel")))
    else:
        img = media.usb(step, out, esp, entries, tools, bundles)
    iso = media.iso(step, out, esp)

    phase("[6/6] verify")
    verify.ledger()
    verify.checks(step, tools, capsules_out, elf, kernel_trailer, efi, loader_trailer)
    step.run("python3", "scripts/build_receipt.py", "--policy-root", capsules.CAPSULE_ROOT,
             "--kernel-attest-root", chain.KERNEL_ROOT, "--bootloader", efi, "--enrolled-elf", elf,
             "--kernel", kernel_bin, "--artifact", iso, "--artifact", img, "--out", os.path.join(out, "build-receipt.json"))
    verify.reproduced(step, attr, signed_root.built(elf), efi, capsules_out, cfg["release"])
    with open(os.path.join(nix_build(step, attr), "nonos-build.json")) as f:
        build_manifest = json.load(f)
    verify.record(out, cfg, build_manifest, {"esp": esp, "usb": img, "iso": iso, "kernel": kernel_bin,
                                            "bootloader": boot_efi, "kernel.approval": approval})
    sums.write(out, img, iso)
    # The image is written: the outputs it was made of need their roots no more.
    import shutil
    shutil.rmtree(os.path.join(out, "gcroots"), ignore_errors=True)
    steps.close()
    say(f"\nsealed {cfg['name']} in {out}")
    say(f"  boot it:   make boot PROFILE={cfg['name']}   (nix run .#qemu -- --profile {cfg['name']} --tpm)")
    say("  commit:    the staged files under nonos-data/ (git status shows them)")


if __name__ == "__main__":
    main()
