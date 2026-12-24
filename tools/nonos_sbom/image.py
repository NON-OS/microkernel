# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The bill of materials of one image: the image by its digest, every file
of its artifact tree by sha256, and every input the build is pinned to.

The tree bill (tools/nix/sbom.nix) is the same for every image: it lists
what the build reads. This one names the image it describes. Its subject is
the image file, by sha256; it lists each file of the artifact tree that
image was built from, by the sha256 the tree's manifest gives, each file
of the firmware package by its linux-firmware path, pinned commit and
source (tools/nix/firmware.json), and it carries every component of the
tree bill. The tree is first checked: built at the commit given, against
its manifest, with no link in it; so a bill is never written for files that
are not the ones the build recorded.

    python3 -m nonos_sbom.image --artifacts DIR --image IMG [--image IMG] --out FILE
                                --commit SHA --firmware tools/nix/firmware.json [--release]
    DIR    the artifact tree of the image (nix build .#PROFILE): it holds
           nonos-build.json and nonos.cdx.json
    IMG    an image built from that tree; the first is the subject
"""

import argparse
import hashlib
import json
import os
import re
import sys

MANIFEST = "nonos-build.json"
TREE_BOM = "nonos.cdx.json"
FORMAT = "nonos-build/1"
HEX = re.compile(r"[0-9a-f]{64}\Z")
SHORT = re.compile(r"[0-9a-f]{7,40}\Z")
COMMIT = re.compile(r"[0-9a-f]{40}\Z")
# Where tools/nix/firmware.nix fetches each file of firmware.json from.
UPSTREAM = "https://git.kernel.org/pub/scm/linux/kernel/git/firmware/linux-firmware.git/plain"
FIRMWARE_DIR = "firmware/mediatek"
NAME = re.compile(r"[A-Za-z0-9._+-]{1,64}\Z")
SUBJECT = "nonos-image"


class ImageBomError(ValueError):
    pass


def sha256(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def check_manifest(m):
    """The manifest as nonos-build.json holds it, or ImageBomError."""
    if not isinstance(m, dict) or m.get("format") != FORMAT:
        raise ImageBomError(f"{MANIFEST}: not of format {FORMAT}")
    arts = m.get("artifacts")
    if not isinstance(arts, dict) or not arts:
        raise ImageBomError(f"{MANIFEST}: no artifacts")
    for rel, digest in arts.items():
        if not isinstance(rel, str) or not rel or rel.startswith("/") or ".." in rel.split("/"):
            raise ImageBomError(f"{MANIFEST}: artifact path {rel!r} leaves the tree")
        if not isinstance(digest, str) or not HEX.match(digest):
            raise ImageBomError(f"{MANIFEST}: {rel}: not a sha256")
    if TREE_BOM not in arts:
        raise ImageBomError(f"{MANIFEST}: the tree holds no {TREE_BOM}")
    cfg = m.get("config")
    if not isinstance(cfg, dict):
        raise ImageBomError(f"{MANIFEST}: no config")
    for k in ("name", "profile"):
        if not isinstance(cfg.get(k), str) or not NAME.match(cfg[k]):
            raise ImageBomError(f"{MANIFEST}: config.{k} is not a name")
    if not isinstance(cfg.get("commit"), str) or not cfg["commit"]:
        raise ImageBomError(f"{MANIFEST}: config.commit is missing")
    if not isinstance(cfg.get("enabled", []), list) or not all(isinstance(f, str) for f in cfg.get("enabled", [])):
        raise ImageBomError(f"{MANIFEST}: config.enabled is not a list of features")
    return m


def check_tree_bom(b):
    """The tree bill as tools/nix/sbom.nix writes it, or ImageBomError."""
    if not isinstance(b, dict) or b.get("bomFormat") != "CycloneDX" or b.get("specVersion") != "1.5":
        raise ImageBomError(f"{TREE_BOM}: not a CycloneDX 1.5 bill")
    comps = b.get("components")
    if not isinstance(comps, list) or not comps or not all(isinstance(c, dict) and isinstance(c.get("name"), str) for c in comps):
        raise ImageBomError(f"{TREE_BOM}: no components")
    meta = b.get("metadata")
    if not isinstance(meta, dict) or not isinstance(meta.get("component"), dict) \
            or not isinstance(meta["component"].get("version"), str):
        raise ImageBomError(f"{TREE_BOM}: no version of the system")
    return b


def of_commit(manifest, commit):
    """The tree was built at COMMIT, the full sha of HEAD: the commit of its
    manifest is a clean short form of it."""
    rev = manifest["config"].get("commit")
    return isinstance(rev, str) and SHORT.match(rev) is not None and commit.startswith(rev)


KERNEL = "kernel/nonos-kernel"


def check_kernel(manifest):
    """Every bill is of a tree with its kernel built: a tree that holds a
    note where the kernel would be is no image's tree, dry run or not."""
    built = manifest["config"].get("kernel")
    if built != "built" or KERNEL not in manifest["artifacts"]:
        raise ImageBomError(f"{MANIFEST}: the tree holds no kernel (config.kernel {built!r}, {KERNEL} "
                            f"{'listed' if KERNEL in manifest['artifacts'] else 'absent'})")


def check_release(manifest):
    """The tree of a release: the kernel and the loader built, release true."""
    cfg = manifest["config"]
    for part in ("kernel", "bootloader"):
        if cfg.get(part) != "built":
            raise ImageBomError(f"{MANIFEST}: config.{part} is not built: {cfg.get(part)!r}")
    if cfg.get("release") is not True:
        raise ImageBomError(f"{MANIFEST}: config.release is not true")


def check_tree(root, manifest):
    """Each file of the tree holds the sha256 its manifest gives, and the
    tree holds no file the manifest leaves out and no link: a link to a
    directory would be walked past, and one to a file read from elsewhere."""
    arts = manifest["artifacts"]
    found = set()
    for base, dirs, names in os.walk(root):
        for n in dirs + names:
            if os.path.islink(os.path.join(base, n)):
                rel = os.path.relpath(os.path.join(base, n), root).replace(os.sep, "/")
                raise ImageBomError(f"{rel}: a link in the tree, not a file of it")
        for n in names:
            rel = os.path.relpath(os.path.join(base, n), root).replace(os.sep, "/")
            if rel != MANIFEST:
                found.add(rel)
    extra = sorted(found - set(arts))
    if extra:
        raise ImageBomError(f"{extra[0]}: in the tree, not in {MANIFEST}")
    for rel in sorted(arts):
        path = os.path.join(root, rel)
        if not os.path.isfile(path):
            raise ImageBomError(f"{rel}: in {MANIFEST}, not in the tree")
        if sha256(path) != arts[rel]:
            raise ImageBomError(f"{rel}: differs from the sha256 {MANIFEST} gives")


def firmware(pin, manifest):
    """The components of the firmware package (tools/nix/firmware.json):
    each file by its path in linux-firmware, the pinned commit for version,
    where it is fetched from, and its sha256, which must be that of the file
    the tree holds under firmware/mediatek."""
    if not isinstance(pin, dict) or not isinstance(pin.get("commit"), str) or not COMMIT.match(pin["commit"]) \
            or not isinstance(pin.get("files"), list) or not pin["files"]:
        raise ImageBomError("firmware.json: no commit and files")
    arts, out = manifest["artifacts"], []
    for f in pin["files"]:
        if not isinstance(f, dict) or not isinstance(f.get("path"), str) or not isinstance(f.get("sha256"), str) \
                or not HEX.match(f["sha256"]):
            raise ImageBomError(f"firmware.json: {f!r} is not a path and sha256")
        held = f"{FIRMWARE_DIR}/{os.path.basename(f['path'])}"
        if arts.get(held) != f["sha256"]:
            raise ImageBomError(f"{held}: not the firmware.json file {f['path']} by its sha256")
        out.append({"type": "file" if f["path"].startswith("LICENSES/") else "firmware",
                    "bom-ref": f"firmware:{f['path']}", "name": f["path"], "version": pin["commit"],
                    "hashes": [{"alg": "SHA-256", "content": f["sha256"]}],
                    "externalReferences": [{"type": "distribution",
                                            "url": f"{UPSTREAM}/{f['path']}?id={pin['commit']}"}],
                    "licenses": [{"license": {"name": "LICENCE.mediatek",
                                              "url": f"{UPSTREAM}/LICENSES/LICENCE.mediatek?id={pin['commit']}"}}]})
    return out


def image_bom(manifest, tree_bom, images, pin):
    """The bill of the image. IMAGES is a list of (file name, sha256), the
    subject first; PIN is firmware.json; MANIFEST and TREE_BOM are checked."""
    check_manifest(manifest)
    check_tree_bom(tree_bom)
    # The tree bill lists the firmware by firmware.json too; here each file
    # is checked against the tree, so its own entry stands for it.
    tree_bom = {**tree_bom, "components": [c for c in tree_bom["components"]
                                           if not c.get("name", "").startswith("linux-firmware/")]}
    if not images:
        raise ImageBomError("no image")
    names = [n for n, _ in images]
    if len(set(names)) != len(names):
        raise ImageBomError(f"{names[0]}: an image named twice")
    for n, d in images:
        if not NAME.match(n) or not HEX.match(d):
            raise ImageBomError(f"{n!r}: not an image name and sha256")
    cfg = manifest["config"]
    props = [{"name": "nonos:profile", "value": cfg["profile"]},
             {"name": "nonos:commit", "value": cfg["commit"]},
             {"name": "nonos:release", "value": "true" if cfg.get("release") else "false"}]
    props += [{"name": "nonos:feature", "value": f} for f in sorted(set(cfg.get("enabled", [])))]
    (subject, digest), others = images[0], images[1:]
    files = [{"type": "file", "bom-ref": f"file:{rel}", "name": rel,
              "hashes": [{"alg": "SHA-256", "content": d}]}
             for rel, d in sorted(manifest["artifacts"].items())]
    media = [{"type": "file", "bom-ref": f"image:{n}", "name": n,
              "hashes": [{"alg": "SHA-256", "content": d}]} for n, d in others]
    return {
        "bomFormat": "CycloneDX",
        "specVersion": "1.5",
        "version": 1,
        "metadata": {
            "component": {
                "type": "operating-system", "bom-ref": SUBJECT,
                "name": f"nonos-{cfg['name']}", "version": tree_bom["metadata"]["component"]["version"],
                "hashes": [{"alg": "SHA-256", "content": digest}],
                "properties": [{"name": "nonos:file", "value": subject}] + props,
            },
            "properties": [{"name": "nonos:tree-bom", "value": manifest["artifacts"][TREE_BOM]}],
        },
        "components": media + files + firmware(pin, manifest) + tree_bom["components"],
        "dependencies": [{"ref": SUBJECT, "dependsOn": [c["bom-ref"] for c in media + files]}],
    }


def load(path):
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError) as e:
        raise ImageBomError(f"{path}: {e}")


def build(artifacts, image_paths, commit, pin_path, release=False):
    """The bill of the images at IMAGE_PATHS built from the tree ARTIFACTS,
    which must be of COMMIT and hold its kernel; with RELEASE, of a release
    with its kernel and loader built."""
    manifest = check_manifest(load(os.path.join(artifacts, MANIFEST)))
    if not of_commit(manifest, commit):
        raise ImageBomError(f"{MANIFEST}: of commit {manifest['config'].get('commit')!r}, not {commit[:12] or 'none'}")
    check_kernel(manifest)
    if release:
        check_release(manifest)
    tree_bom = check_tree_bom(load(os.path.join(artifacts, TREE_BOM)))
    check_tree(artifacts, manifest)
    images = []
    for p in image_paths:
        if not os.path.isfile(p):
            raise ImageBomError(f"{p}: no such image")
        images.append((os.path.basename(p), sha256(p)))
    return image_bom(manifest, tree_bom, images, load(pin_path))


def write(bom, out):
    with open(out, "w", encoding="utf-8") as f:
        json.dump(bom, f, indent=1, sort_keys=True)
        f.write("\n")


def clear(out, artifacts, inputs):
    """Take away the bill an earlier run left at OUT, so one that fails
    leaves none; never a file the bill is made from."""
    real, tree = os.path.realpath(out), os.path.realpath(artifacts)
    if real in [os.path.realpath(p) for p in inputs] or os.path.commonpath([real, tree]) == tree:
        raise ImageBomError(f"{out}: the bill would replace what it is made from")
    if os.path.islink(out) or os.path.isfile(out):
        os.remove(out)


def main(argv=None):
    ap = argparse.ArgumentParser(prog="nonos_sbom.image", description="The bill of materials of one image.")
    ap.add_argument("--artifacts", required=True, help="the artifact tree of the image")
    ap.add_argument("--image", action="append", required=True, help="an image built from it; the first is the subject")
    ap.add_argument("--out", required=True, help="the bill to write")
    ap.add_argument("--commit", required=True, help="the full sha the tree must have been built at")
    ap.add_argument("--firmware", required=True, help="tools/nix/firmware.json of that commit")
    ap.add_argument("--release", action="store_true", help="the tree must be a release's, kernel and loader built")
    a = ap.parse_args(argv)
    try:
        clear(a.out, a.artifacts, a.image + [a.firmware])
        bom = build(a.artifacts, a.image, a.commit, a.firmware, a.release)
    except ImageBomError as e:
        print(f"image bill: {e}", file=sys.stderr)
        return 1
    write(bom, a.out)
    print(f"{a.out}: {len(bom['components'])} components, subject {a.image[0]}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
