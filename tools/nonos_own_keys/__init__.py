# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The development key set of a checkout. make image signs with it, so that a
person needs no key of a maintainer and no image of theirs passes for a
release: the loader compares its kernel key with the published release key and
tells the kernel which class it is (nonos-bootloader/build_trust/key_class.rs).

The set lies in .nonos-keys, which git ignores, and is made once. The folder is
open to its owner alone, as is every private half; a key is written beside its
place and linked into it, so none is ever half written or replaced. Nothing
here reads .keys/, and nothing prints a key. The public halves are copied to a
trust set under target/, where make puts the certificates it signs."""

import contextlib
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

FOLDER = ".nonos-keys"
RELEASE = "nonos-data/trust"
NOTE = "README"
SAYS = """The development keys of this checkout, made by make image.

Every image of your own is signed with them. They are not the release keys, and
the seal of a release refuses them. Keep a copy of this folder if a machine
trusts your images: without it, you cannot sign an update for that machine.
Show it to nobody.
"""
ANCHORS = ("nonos_trust_anchor_ed25519", "nonos_trust_anchor_mldsa65")
KERNEL = "kernel_mldsa65"
RAW = ("signing_key_v1.bin", "enroll_key.bin")          # 32 random bytes each
POLICY = "device_policy_p256"
# What make image left here when it signed with other keys: its record, and the
# kernel key of that lane, which is looked for and not read.
EARLIER = ("target/own-image.json", "nonos-bootloader/keys/signing_key_v1.bin")
# Of the release's policy files, those that hold no key and no signature.
KEYLESS = ("floor_paths.toml",)
# That of the sealed set, which an earlier make image copied. The capsules of an
# image of your own are others, and make computes theirs (nonos_own_image/ceiling.py).
SEALED_CEILING = "image_capability_ceiling.bin"


class KeySetError(Exception):
    """What went wrong, in one line for a person."""


def algorithm(name):
    for alg in ("ed25519", "mldsa65"):
        if name.endswith("_" + alg):
            return alg
    raise KeySetError(f"{name}: not a key of ed25519 or mldsa65")


@contextlib.contextmanager
def held(folder):
    """The folder, its owner's alone, and no second maker in it."""
    folder.mkdir(mode=0o700, exist_ok=True)
    if folder.is_symlink() or not folder.is_dir():
        raise KeySetError(f"{folder.name} is no folder of its own")
    folder.chmod(0o700)
    lock = os.open(folder / ".lock", os.O_CREAT | os.O_RDWR, 0o600)
    try:
        with contextlib.suppress(ImportError, OSError):
            import fcntl
            fcntl.flock(lock, fcntl.LOCK_EX)
        for old in folder.glob(".new-*"):               # of a maker that was stopped
            shutil.rmtree(old, ignore_errors=True)
        yield
    finally:
        os.close(lock)


def place(new, to, mode):
    """Put a finished file at its place; one that is there is never replaced."""
    os.chmod(new, mode)
    with open(new, "rb") as f:
        os.fsync(f.fileno())
    try:
        os.link(new, to)
    except FileExistsError:
        raise KeySetError(f"{to.name} is there already and stays as it is") from None
    except OSError as e:
        raise KeySetError(f"{to.name} cannot be put in place: {e.strerror}. The keys need a filesystem with hard links; exFAT and "
                          "some network drives have none, so keep the checkout elsewhere") from None


def run(words, what):
    """Run a key maker; its output may say where a key is, so it is not shown."""
    try:
        r = subprocess.run([str(w) for w in words], stdin=subprocess.DEVNULL, capture_output=True, check=False)
    except OSError as e:
        raise KeySetError(f"{what}: {words[0]}: {e.strerror}") from None
    if r.returncode:
        raise KeySetError(f"{what}: {Path(str(words[0])).name} ended with status {r.returncode}")
    return r.stdout


def pair(folder, new, signer, name):
    """A signing pair, both halves or none. A public half is placed first, so a
    private half that is there always has its public one."""
    if (folder / f"{name}.seed").is_file() and (folder / f"{name}.pub").is_file():
        return False
    if (folder / f"{name}.seed").exists():
        raise KeySetError(f"{name}.seed has lost its {name}.pub; move it away and make image makes a new pair")
    (folder / f"{name}.pub").unlink(missing_ok=True)    # of a maker stopped between the two
    run([signer, "keygen", "--alg", algorithm(name), "--out", new / name], name)
    place(new / f"{name}.pub", folder / f"{name}.pub", 0o644)
    place(new / f"{name}.seed", folder / f"{name}.seed", 0o600)
    return True


def policy(folder, new):
    """The P-256 key that signs what this checkout says of its own loader."""
    pem = folder / f"{POLICY}.pem"
    if not pem.is_file():
        run(["openssl", "ecparam", "-name", "prime256v1", "-genkey", "-noout", "-out", new / POLICY], POLICY)
        place(new / POLICY, pem, 0o600)
    der = run(["openssl", "ec", "-in", pem, "-pubout", "-outform", "DER"], POLICY)
    if len(der) < 64:
        raise KeySetError(f"{POLICY}: openssl gave no public half")
    return der[-64:]                                    # x and y, as the loader and the kernel compile it in


def make(root, signer, names):
    """Make what the set lacks for the publishers `names`; (how many keys were
    made, the public half of the policy key)."""
    folder, made = Path(root) / FOLDER, 0
    old = os.umask(0o077)
    try:
        with held(folder):
            new = Path(tempfile.mkdtemp(prefix=".new-", dir=folder))
            try:
                if not (folder / NOTE).exists():
                    (new / NOTE).write_text(SAYS, encoding="utf-8")
                    place(new / NOTE, folder / NOTE, 0o600)
                for name in RAW:
                    if not (folder / name).is_file():
                        (new / name).write_bytes(os.urandom(32))
                        place(new / name, folder / name, 0o600)
                        made += 1
                for name in dict.fromkeys((*ANCHORS, KERNEL, *names)):
                    made += pair(folder, new, signer, name)
                made += not (folder / f"{POLICY}.pem").is_file()
                return made, policy(folder, new)
            finally:
                shutil.rmtree(new, ignore_errors=True)
    finally:
        os.umask(old)


def put(path, data):
    """Write a public file whole; one with these bytes keeps its date, or make
    would sign everything once more."""
    if path.is_file() and path.read_bytes() == data:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    new = path.with_name("." + path.name + ".new")
    new.write_bytes(data)
    os.replace(new, path)


def trust(root, to, point):
    """The trust set the image is built with: the public halves, and the
    release's policy files that hold no key."""
    root, to = Path(root), Path(root) / to
    if to.resolve() == (root / RELEASE).resolve():
        raise KeySetError(f"{RELEASE} is the trust set of the release and is not written")
    for sub in ("capsules", "keys", "policy"):
        (to / sub).mkdir(parents=True, exist_ok=True)
    for pub in sorted((root / FOLDER).glob("*.pub")):
        put(to / "keys" / pub.name, pub.read_bytes())
    for name in KEYLESS:
        source = root / RELEASE / "policy" / name
        if source.is_file():
            put(to / "policy" / name, source.read_bytes())
    (to / "policy" / SEALED_CEILING).unlink(missing_ok=True)
    put(to / "policy" / f"{POLICY}.pub", point)


def there(root):
    """Whether the checkout has its set: the two a kernel is signed with."""
    folder = Path(root) / FOLDER
    return all((folder / name).is_file() for name in (RAW[0], f"{KERNEL}.seed"))


def earlier(root):
    """Whether this checkout may have signed an image before it had its set."""
    return not there(root) and any((Path(root) / name).is_file() for name in EARLIER)
