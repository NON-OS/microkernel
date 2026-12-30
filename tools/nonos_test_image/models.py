# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The models drive of the test image: the files of each Qwen tier a row
names on a `# Models:` line of its steps file (rows.py), packed by
tools/nonos-drive-pack as a drive of role 2 with the SHA-256 of each file
recorded, and signed with the throwaway anchor of the copy, as the packages
drive of --rust-drive is (nonos_dev_drive.py). engine.tide finds each part
on it by the digest its catalogue pins (userland/capsule_tide/src/drive/
model.rs), so the names of the files on the drive do not matter. The test
image job fetches the files before the build, each held to its pin, and the
boots of the rows that name a tier are given the drive (nonos-drive-rows)."""

from pathlib import Path

from nonos_qwen_tier import stick

DRIVE = "target/dev/tree/target/dev/models-test.img"
# The empty folder the packer is given: every file goes in by --add.
EMPTY = "target/dev/tree/target/dev/models-test.d"
PACKER = "tools/nonos-drive-pack"


def tiers(rows):
    """The tiers the rows name, sorted, each once."""
    return sorted(set().union(*(r.models for r in rows)))


def files(tier_names):
    """[(path under the checkout, bytes, sha256)] of every file of the tiers."""
    return [f for t in tier_names for f in stick.files(t)]


def wanting(root, tier_names):
    """Each tier with a file not where the drive is packed from, with what
    fetches it: [(tier, command)]."""
    return [(t, stick.fetch_command(t)) for t in tier_names if stick.wanting(root, t)]


def label(tier_names):
    return ("models " + " ".join(tier_names))[:32]


def commands(root, tier_names):
    """The commands that build the packer and pack the drive in the copy,
    signed with its throwaway anchor; refused for keys outside it."""
    root = Path(root).resolve()
    tree = root / "target/dev/tree"
    ed = tree / ".keys/nonos_trust_anchor_ed25519.seed"
    ml = tree / ".keys/nonos_trust_anchor_mldsa65.seed"
    for key in (ed, ml):
        if tree.resolve() not in key.resolve().parents:
            raise SystemExit(f"{key}: a key outside the copy; only the keys of the copy sign the drive")
    packer = tree / PACKER
    adds = [w for rel, _, _ in files(tier_names) for w in ("--add", f"{Path(rel).name}={root / rel}")]
    return [
        ["nix", "develop", "--command", "cargo", "build", "--release",
         "--manifest-path", str(packer / "Cargo.toml"), "--target-dir", str(packer / "target")],
        [str(packer / "target/release/nonos-drive-pack"), str(root / EMPTY), str(root / DRIVE),
         "--role", "models", "--sha256", "--label", label(tier_names), "--serial", "1",
         "--sign-ed25519", str(ed), "--sign-mldsa65", str(ml), *adds],
    ]
