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
"""(5): the capsules each boot lane expects are in the image it builds.
A lane is its command, the image it builds, the kernel features it adds
and what its run needs from the catalogue, the store and the kernel."""

from . import store_groups

# What spawn_proof reads of itself before it starts a suite: its image, which
# it waits for (userland/capsule_spawn_proof/src/parent/run.rs BASE), and the
# three files beside it for each copy of itself it starts.
LAUNCHER = tuple(f"/capsules/spawn_proof.{ext}"
                 for ext in ("elf", "nonos_id_cert.bin", "manifest.bin", "zk_trailer.bin"))

# (lane, command, image label, features it adds, store groups it asks for,
#  capsule slugs it needs in the catalogue, store paths it needs)
LANES = (
    ("std", "userland/capsule_std_tests/run.sh", "dev", ("nonos-capsule-spawn-proof",),
     ("std_tests",), ("spawn-proof", "std-tests"), ("/capsules/std_tests.elf",) + LAUNCHER),
    ("selftest", "tools/nonos-selftest", "selftest-dev", (), (), ("attack",), ("/capsules/attack.elf",)),
    ("attest", "tools/nonos-selftest --only attest", None, ("nonos-attest-refusal-smoketest",), (),
     ("proof-io",), ()),
    ("go-tests", "userland/nonos_go/test-std.sh", "dev", ("nonos-capsule-go-tests",), (), ("go-tests",), ()),
    ("wasm", "nonos-dev-image --with-feature nonos-capsule-wasm", "dev", ("nonos-capsule-wasm",), (), ("wasm",), ()),
    ("stage", "tools/nonos-selftest --only stage", "selftest-dev",
     ("nonos-staged-load", "nonos-capsule-stage-reaper", "nonos-capsule-spawn-proof"), ("stage",),
     ("attack", "spawn-proof", "stage-pad", "stage-page", "stage-reaper"),
     ("/capsules/stage_pad.elf", "/capsules/stage_page.elf") + LAUNCHER),
    ("wasm-spec", "userland/capsule_wasm_spec/run.sh", "dev",
     ("nonos-capsule-spawn-proof", "nonos-capsule-wasm"), ("wasm_spec",), ("spawn-proof", "wasm", "wasm-spec"),
     ("/capsules/wasm_spec.elf", "/capsules/wasm.elf", "/usr/share/wasm-spec/core.bundle") + LAUNCHER),
)


def lanes(images, cargo_features, catalogue, store_json, lanes=LANES):
    by_slug = {e["slug"]: e for e in catalogue}
    out = []
    for name, cmd, label, adds, groups, slugs, paths in lanes:
        where = f"lane {name} ({cmd})"
        for f in adds:
            if f not in cargo_features:
                out.append(f"{where}: Cargo.toml has no feature {f}")
        if label and label not in images:
            out.append(f"{where}: no image {label}")
            continue
        enabled = (set(images[label]["enabled"]) if label else set()) | set(adds)
        for slug in slugs:
            e = by_slug.get(slug)
            if e is None:
                out.append(f"{where}: no capsule {slug} in tools/nix/capsules.json")
            elif label and e["feature"] not in enabled and e["feature"] in cargo_features:
                out.append(f"{where}: {slug} needs {e['feature']}, which image {label} does not enable")
        # The groups the seal packs for the lane: those it asks for, the
        # development tests, and the launcher where the kernel starts it.
        packed = list(groups) + ["dev"] + store_groups.launcher(enabled)
        held = {x["path"] for g in packed for x in store_json.get(g, [])}
        for p in paths:
            if p not in held:
                out.append(f"{where}: the store carries no {p}")
    return out
