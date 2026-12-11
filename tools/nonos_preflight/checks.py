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
"""The checks the configuration of one image must pass, each a list of one-line
failures. Pure over what the caller reads, so test_preflight runs them on
small tables."""

import re

# tools/nonos-store-pack bounds and what it streams instead of loading.
MAX_ENTRIES = 512
MAX_PAYLOAD = 96 * 1024 * 1024
STREAMED = ("/Wallpapers/", "/capsules/shield_vectors.elf")
REGISTRY_TOOL = re.compile(r"target/upstream-[^/]+/bin/.*")


def hexint(v):
    return int(v or "0", 16)


def shipped(catalogue, enabled):
    """The capsules an image ships, as tools/nix/image.nix chooses them."""
    tools = "nonos-tool-capsules" in enabled
    return [e for e in catalogue
            if e["feature"] in enabled or (tools and REGISTRY_TOOL.fullmatch(e.get("prebuilt") or ""))]


def store_groups(img, enabled):
    """The store.json groups the seal packs for this image (nonos_seal/media.py)."""
    store, dev = img.get("store", {}), not img["release"]
    groups = [g for g in ("demo", "media", "linux") if store.get(g, True)]
    groups += ["dev"] if dev else []
    groups += ["cpython_tests"] if store.get("cpython_tests") else []
    groups += ["std_tests"] if store.get("std_tests") and dev else []
    groups += ["wasm_spec"] if store.get("wasm_spec") and dev else []
    groups += ["wallpapers"] if "nonos-capsule-wallpaper-catalog" in enabled else []
    return groups


def streamed(path):
    return any(path.startswith(s) if s.endswith("/") else path == s for s in STREAMED)


def store(label, groups, store_json, size_of):
    """(1): entries and the loaded payload, where the size of every file is known."""
    entries = [e for g in groups for e in store_json.get(g, [])]
    out = []
    if len(entries) > MAX_ENTRIES:
        out.append(f"{label}: the store has {len(entries)} entries; vfs reads at most {MAX_ENTRIES}")
    loaded = [e for e in entries if not streamed(e["path"])]
    sizes = [size_of(e["file"]) for e in loaded]
    if all(s is not None for s in sizes):
        total = sum(sizes)
        if total > MAX_PAYLOAD:
            big = max(zip(sizes, (e["path"] for e in loaded)))
            out.append(f"{label}: the store loads {total} bytes, {total - MAX_PAYLOAD} over {MAX_PAYLOAD}; "
                       f"the largest is {big[1]} ({big[0]})")
    return out


def grants(label, caps, dev_rows, dev):
    """(4): the grant of each capsule, with its development caps on a twin, inside its ceiling."""
    out = []
    for e in caps:
        grant = hexint(e["required_caps"]) | hexint(e["optional_caps"])
        extra = hexint(dev_rows.get(e["slug"])) if dev else 0
        ceiling = hexint(e["caps_ceiling"]) | extra
        if grant & ~ceiling:
            out.append(f"{label}: {e['slug']} grants {grant:#x}, outside its ceiling {ceiling:#x}")
    return out


def image_ceiling(label, caps, dev_rows, dev, extra_requests=()):
    """(3): the ceiling image.nix bakes holds every grant the capsules of the image,
    and its fixtures, ask for."""
    ceiling = 0
    for e in caps:
        ceiling |= hexint(e["caps_ceiling"]) | (hexint(dev_rows.get(e["slug"])) if dev else 0)
    asks = [(e["slug"], hexint(e["required_caps"]) | hexint(e["optional_caps"])
             | (hexint(dev_rows.get(e["slug"])) if dev else 0)) for e in caps]
    return [f"{label}: {slug} asks {want:#x}, outside the image ceiling {ceiling:#x} (lacks {want & ~ceiling:#x})"
            for slug, want in list(asks) + list(extra_requests) if want & ~ceiling]


DIRECT = "direct-route"


def no_direct(label, caps, dev):
    """(5): a release image ships no capsule built with Direct, the route that
    leaves in the clear: the cargo features of only the development set may name
    direct-route (scripts/devnet_feature_scan.py), and a release build has
    no Choice::Direct to map the stored byte to (nonos_route_choice)."""
    if dev:
        return []
    return [f"{label}: {e['slug']} is built with {DIRECT}, which no release carries"
            for e in caps if DIRECT in (e.get("cargo_features") or "").split(",")]


def sealed(label, caps, dev_rows, dev, read_manifest, decode, pending=None):
    """(2): the committed sealed manifests of a release image, as check_sealed_caps
    holds them (a dev seal signs again). `pending` maps a slug to the exact
    (sealed, wanted) pair it excuses; any other drift of it fails."""
    out, pending = [], pending or {}
    for e in caps:
        if dev:
            continue
        blob = read_manifest(e["manifest"])
        if blob is None:
            continue
        try:
            got = decode(blob)
        except Exception as err:  # noqa: BLE001 - any undecodable manifest is the failure
            out.append(f"{label}: {e['slug']}'s sealed manifest cannot be read: {err}")
            continue
        want = (hexint(e["required_caps"]), hexint(e["optional_caps"]))
        excused = pending.get(e["slug"])
        if excused is not None and (got, want) == tuple(excused[:2]):
            continue
        if excused is not None:
            out.append(f"{label}: {e['slug']} is pending for sealed {excused[0][0]:#x}/{excused[0][1]:#x} and "
                       f"wanted {excused[1][0]:#x}/{excused[1][1]:#x}, but the manifest grants "
                       f"{got[0]:#x}/{got[1]:#x} and Capsule.mk says {want[0]:#x}/{want[1]:#x}: "
                       "update or remove its PENDING entry")
        elif got != want:
            out.append(f"{label}: {e['slug']}'s sealed manifest grants {got[0]:#x}/{got[1]:#x}, "
                       f"Capsule.mk says {want[0]:#x}/{want[1]:#x}: reseal it")
    return out
