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

"""A dry run of the release seal: every step `nix run .#seal -- --release`
needs, in the order it runs them, each judged before release day and with
throwaway keys made outside the tree, never a key of the release.

A step is ready or it is missing, and a missing step says in one sentence
what the holder of the release keys does about it. The run stops at the first
missing step; with --keep-going it judges every step and lists them all. It
builds no image and writes nothing in the tree: the keys, the policies and the
signatures it makes go to a scratch directory it removes.

docs/release/release-day.md lists the same steps for the holder."""

import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
import tomllib

from . import ceiling, keys

# The host tools the seal runs (preflight.Tools), by file name.
TOOLS = ("capsule-sign", "nonos-stark-enroll", "sign-kernel", "embed-trailer", "marketplace-index",
         "nonos_toolchain")
POLICY = "nonos-data/trust/policy"
PROFILES = "tools/nix/profiles.json"
CATALOGUE = "tools/nix/capsules.json"
UNSEALED = "scripts/baselines/unsealed.txt"
LOADERS = "tools/nix/config.nix"


class Run:
    """What the steps read: the checkout, the profile and version sealed, the
    host tools and the scratch directory of the throwaway keys."""

    def __init__(self, root, profile=None, version=None, tools=None, scratch=None, sh=None):
        self.root = os.path.abspath(root)
        self.profile = profile or self.toml().get("profile", "standard")
        self.version = version or self.read("VERSION").strip()
        self.tools = tools or os.environ.get("NONOS_HOST_TOOLS", "")
        self.scratch = scratch
        self.sh = sh or (lambda *cmd: subprocess.run(cmd, cwd=self.root, capture_output=True, text=True))
        self.keys = {}
        self.notes = []

    def path(self, rel):
        return os.path.join(self.root, rel)

    def read(self, rel):
        with open(self.path(rel)) as f:
            return f.read()

    def toml(self):
        try:
            return tomllib.loads(self.read("nonos.toml"))
        except FileNotFoundError:
            return {}

    def image(self):
        """The image entry of the profile sealed, from the evaluated profiles."""
        return json.loads(self.read(PROFILES)).get(self.profile, {}).get("image", {})

    def tool(self, name):
        for d in (os.path.join(self.tools, "bin"), self.tools):
            p = os.path.join(d, name)
            if self.tools and os.access(p, os.X_OK):
                return p
        return None


def committed(run):
    """A release seals a committed tree (preflight.preflight)."""
    out = run.sh("git", "status", "--porcelain", "--untracked-files=no").stdout.splitlines()
    outside = [l[3:] for l in out if not l[3:].startswith(("nonos-data/trust/", "nonos-data/market/",
                                                            "nonos-data/models/"))]
    if outside:
        return f"commit or set aside what differs from HEAD before sealing: {', '.join(outside)}"


def version(run):
    """The version a release names has its notes."""
    v = run.read("VERSION").strip()
    if run.version != v:
        return f"VERSION says {v}; set it to {run.version} in the commit that is sealed"
    if not (os.path.isfile(run.path(f"docs/release/{v}.md")) or os.path.isdir(run.path(f"docs/release/{v}"))):
        return f"write the release notes of {v} under docs/release/ before sealing it"


def release_profile(run):
    """The profile sealed uses a release loader (config.nix: release = loader != dev-qemu)."""
    img = run.image()
    if not img:
        return f"{run.profile} is not a profile tools/nix/profiles.json names"
    if not img.get("release"):
        return f"{run.profile} uses the development loader; seal a release profile (standard, hardened, airgapped, core)"


def image_ceiling(run):
    """The image ceiling the trust set carries is the one the catalogue regenerates (ceiling.require)."""
    found = ceiling.differences(*ceiling.load(run.root))
    if found:
        return (f"write the regenerated ceiling into {ceiling.FILE} before sealing "
                f"(python3 scripts/check_image_ceiling.py --regen shows what differs): {found[0]}")


def no_private_key(run):
    """No private key in what git tracks or would pick up (keys.guard)."""
    out = run.sh("git", "status", "--short", "--untracked-files=all").stdout.splitlines()
    bad = [l[3:] for l in out if keys.private(l[3:])]
    if bad:
        return f"take these private files out of the checkout before sealing: {', '.join(bad)}"


def configuration(run):
    """Every image's configuration passes (tools/nonos-preflight)."""
    done = run.sh(sys.executable, "tools/nonos-preflight", "--profile", run.profile, "--skip-inputs")
    for line in (done.stdout + done.stderr).splitlines():
        if "awaits the next seal" in line:
            run.notes.append(line.removeprefix("preflight: note: "))
    if done.returncode:
        last = (done.stderr or done.stdout).strip().splitlines()[-1:] or ["no output"]
        return f"tools/nonos-preflight --profile {run.profile} fails: {last[0]}"


def host_tools(run):
    """The host tools the seal runs, as nix builds them (NONOS_HOST_TOOLS)."""
    missing = [t for t in TOOLS if not run.tool(t)]
    if missing:
        return (f"run the seal as nix run .#seal, which builds the host tools; {', '.join(missing)} "
                f"{'is' if len(missing) == 1 else 'are'} not in {run.tools or 'NONOS_HOST_TOOLS (unset)'}")


def throwaway_keys(run):
    """A throwaway key for every key the seal reads, in the scratch directory,
    and the seal's key paths pointed at them (keys.py)."""
    if not run.scratch:
        return "the dry run needs a scratch directory outside the tree for its throwaway keys"
    from cryptography.hazmat.primitives import serialization
    from cryptography.hazmat.primitives.asymmetric import ec
    k = run.keys
    d = os.path.join(run.scratch, "keys")
    os.makedirs(d, exist_ok=True)
    for name in ("kernel_ed25519.seed", "ta_ed25519.seed", "operator_ed25519.seed", "enroll_key.bin"):
        k[name] = os.path.join(d, name)
        with open(k[name], "wb") as f:
            f.write(os.urandom(32))
    pem = ec.generate_private_key(ec.SECP256R1()).private_bytes(
        serialization.Encoding.PEM, serialization.PrivateFormat.PKCS8, serialization.NoEncryption())
    k["device_policy.pem"] = os.path.join(d, "device_policy.pem")
    with open(k["device_policy.pem"], "wb") as f:
        f.write(pem)
    sign = run.tool("capsule-sign")
    if not sign:
        return "an ML-DSA-65 key is made with capsule-sign, which is not among the host tools"
    for prefix in ("kernel_mldsa65", "ta_mldsa65", "publisher_ed25519", "publisher_mldsa65", "ta_ed25519_pair"):
        alg = "mldsa65" if "mldsa65" in prefix else "ed25519"
        done = run.sh(sign, "keygen", "--alg", alg, "--out", os.path.join(d, prefix))
        if done.returncode:
            return f"capsule-sign keygen --alg {alg} fails: {done.stderr.strip()}"
        k[prefix] = os.path.join(d, prefix)
    keys.SIGNING_KEY, keys.MLDSA_PREFIX = k["kernel_ed25519.seed"], k["kernel_mldsa65"]
    keys.TA_SEEDS = {"ed25519": k["ta_ed25519_pair"] + ".seed", "mldsa65": k["ta_mldsa65"] + ".seed"}
    keys.DEVICE_POLICY, keys.OPERATOR_SEED, keys.ENROLL_KEY = (
        k["device_policy.pem"], k["operator_ed25519.seed"], k["enroll_key.bin"])
    if shutil.which("openssl"):
        keys.DB_KEY, keys.DB_CERT = os.path.join(d, "db.key"), os.path.join(d, "db.crt")
        run.sh("openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "1", "-subj", "/CN=dry run",
               "-keyout", keys.DB_KEY, "-out", keys.DB_CERT)


def trust_anchor_signs(run):
    """The trust anchor signs with both keys, and its signature verifies: a
    policy of the throwaway anchor, an identity certificate it signs, and the
    certificate checked against the policy."""
    sign, k = run.tool("capsule-sign"), run.keys
    if not sign or "ta_mldsa65" not in k:
        return "the trust anchor signs with capsule-sign and the throwaway keys, made in the steps before"
    d = run.scratch
    now = int(time.time() * 1000)
    steps = [
        [sign, "mk-trust-policy", "--epoch", "1", "--ta-pub", f"ed25519={k['ta_ed25519_pair']}.pub",
         "--ta-pub", f"mldsa65={k['ta_mldsa65']}.pub", "--valid-from-ms", "1",
         "--out", os.path.join(d, "policy.bin")],
        [sign, "sign-id-cert", "--serial", "1", "--nonos-id", "11" * 32, "--ns-glob", "dry.run.*",
         "--caps-ceiling", "0x1", "--epoch", "1", "--valid-from-ms", str(now),
         "--valid-until-ms", str(now + 86_400_000),
         "--pub-key", f"ed25519={k['publisher_ed25519']}.pub", "--pub-key", f"mldsa65={k['publisher_mldsa65']}.pub",
         "--ta-seed", f"ed25519={k['ta_ed25519_pair']}.seed", "--ta-seed", f"mldsa65={k['ta_mldsa65']}.seed",
         "--out", os.path.join(d, "dry.cert")],
        [sign, "verify-cert", "--cert", os.path.join(d, "dry.cert"), "--policy", os.path.join(d, "policy.bin")],
    ]
    for cmd in steps:
        done = run.sh(*cmd)
        if done.returncode:
            return f"capsule-sign {cmd[1]} fails with throwaway keys: {(done.stderr or done.stdout).strip()[:200]}"


def capsule_trust_sets(run):
    """Each capsule the profile ships (its feature enabled, image.nix shipped)
    has its publisher's public keys in the trust set; the ones whose first
    trust set this seal writes are named."""
    enabled = set(run.image().get("enabled", []))
    shipped = [e for e in json.loads(run.read(CATALOGUE)) if e["feature"] in enabled and not e.get("dev_only")]
    missing = sorted(e["slug"] for e in shipped
                     if not all(os.path.isfile(run.path(e[p])) for p in ("pub_ed25519", "pub_mldsa65")))
    if missing:
        return f"make and commit the publisher keys of {', '.join(missing)} before sealing"
    waiting = {l.strip() for l in run.read(UNSEALED).splitlines() if l.strip() and not l.startswith("#")}
    first = sorted(e["slug"] for e in shipped if e["slug"] in waiting)
    if first:
        run.notes.append(f"this seal writes the first trust sets of {', '.join(first)}")


# The slot a release kernel carries as built (src/security/boot_aggregate/signed.rs).
UNSIGNED_MARK = b"NONOS-AGG-UNSIGN"
SLOT_LEN = 16 + 136 + 64 + 3309


def boot_aggregate_root(run):
    """A release kernel checks a boot aggregate root its trust anchor signed:
    the profile builds it with nonos-boot-aggregate, the seal installs the
    signed root before signing the kernel (signed_root.py), and the bytes,
    the signatures and the install work with a throwaway anchor on a stand-in
    kernel that carries the slot."""
    if "nonos-boot-aggregate" not in run.image().get("enabled", []):
        return (f"{run.profile} builds its kernel without nonos-boot-aggregate, so the release kernel checks "
                "no signed aggregate root; tools/nix/config.nix turns it on for every release profile")
    if "signed_root.install(" not in run.read("tools/nonos_seal/chain.py"):
        return "the seal installs no signed aggregate root between building the kernel and signing it"
    enroll, sign, k = run.tool("nonos-stark-enroll"), run.tool("capsule-sign"), run.keys
    if not enroll or not sign or "ta_mldsa65" not in k:
        return "the signed root is made with nonos-stark-enroll and the throwaway keys, made in the steps before"
    d = os.path.join(run.scratch, "aggregate")
    for sub in ("trust/policy", "trust/capsules", "root"):
        os.makedirs(os.path.join(d, sub), exist_ok=True)
    with open(os.path.join(d, "trust/capsules/stand-in.manifest.bin"), "wb") as f:
        f.write(b"a stand-in manifest")
    with open(os.path.join(d, "root/aggregate.root"), "wb") as f:
        f.write(bytes(32))
    elf = os.path.join(d, "kernel.elf")
    with open(elf, "wb") as f:
        f.write(b"\x7fELF" + os.urandom(64).replace(b"\0", b"\1") + UNSIGNED_MARK + bytes(SLOT_LEN - 16) + b"\1" * 64)
    trust, record, prefix = os.path.join(d, "trust"), os.path.join(d, "bytes"), os.path.join(d, "root/sig")
    steps = [
        [sign, "mk-trust-policy", "--epoch", "1", "--ta-pub", f"ed25519={k['ta_ed25519_pair']}.pub",
         "--ta-pub", f"mldsa65={k['ta_mldsa65']}.pub", "--valid-from-ms", "1",
         "--out", os.path.join(trust, "policy/nonos_trust_anchor.policy.bin")],
        [enroll, "aggregate-root", "bytes", os.path.join(d, "root"), trust, elf, record],
        [enroll, "aggregate-root", "sign", record, k["ta_ed25519_pair"] + ".seed", k["ta_mldsa65"] + ".seed", prefix],
        [enroll, "aggregate-root", "install", os.path.join(d, "root"), trust, elf, record,
         prefix + ".ed25519.sig", prefix + ".mldsa65.sig"],
    ]
    for cmd in steps:
        done = run.sh(*cmd)
        if done.returncode:
            word = " ".join(cmd[1:3]) if cmd[1] == "aggregate-root" else cmd[1]
            return f"{word} fails with throwaway keys: {(done.stderr or done.stdout).strip()[:200]}"


def kernel_signature(run):
    """sign-kernel signs a kernel with both throwaway keys and verifies what it wrote."""
    tool, k = run.tool("sign-kernel"), run.keys
    if not tool or "kernel_mldsa65" not in k:
        return "the kernel is signed with sign-kernel and the throwaway keys, made in the steps before"
    stand_in = os.path.join(run.scratch, "kernel.elf")
    shutil.copyfile(sys.executable if os.path.isfile(sys.executable) else "/bin/sh", stand_in)
    done = run.sh(tool, "--key", k["kernel_ed25519.seed"], "--input", stand_in, "--output",
                  os.path.join(run.scratch, "kernel_signed.bin"), "--mldsa65-key", k["kernel_mldsa65"] + ".seed",
                  "--mldsa65-pub", k["kernel_mldsa65"] + ".pub", "--rollback-index", "1", "--verify")
    if done.returncode:
        return f"sign-kernel fails with throwaway keys: {(done.stderr or done.stdout).strip()[:200]}"


def boot_root_record(run):
    """The committed boot-root record names the committed loader root, or the
    device policy key can sign a new one (chain.records)."""
    def head(rel):
        p = run.path(f"{POLICY}/{rel}")
        return open(p, "rb").read(32) if os.path.isfile(p) else None
    if head("boot_root.approval") is not None and head("boot_root.approval") == head("bootloader_attest_root.bin"):
        return
    out = os.path.join(run.scratch, "boot_root.approval")
    done = run.sh(sys.executable, "tools/nonos-policy-approve", "boot-root", "--root",
                  run.path(f"{POLICY}/bootloader_attest_root.bin"), "--epoch", "1", "--key",
                  run.keys.get("device_policy.pem", ""), "--out", out)
    if done.returncode:
        return f"nonos-policy-approve boot-root fails with a throwaway key: {(done.stderr or done.stdout).strip()[:200]}"
    run.notes.append("the boot-root record is stale: the seal signs it again with the device policy key")


def secure_boot(run):
    """A production loader is signed for Secure Boot (chain.secure_boot)."""
    loader = run.image().get("loader") or production(run)
    if loader != "production":
        return
    if not (shutil.which("sbsign") or shutil.which("osslsigncode")):
        return "a production loader is signed with sbsign or osslsigncode, and neither is on this machine"
    if not (os.path.isfile(keys.DB_KEY) and os.path.isfile(keys.DB_CERT)):
        return f"a production loader needs the Secure Boot db key and certificate ({keys.DB_KEY}, {keys.DB_CERT})"


def production(run):
    """Whether config.nix gives the profile the production loader."""
    text = run.read(LOADERS)
    at = text.find(f"{run.profile} = {{")
    return "production" if at >= 0 and 'loader = "production"' in text[at:].split("};")[0] else None


def floor_approval(run):
    """Release media carry a floor.approval fit to ship (floor_gate.require)."""
    if not os.path.isfile(run.path(f"{POLICY}/floor.approval")):
        return (f"no {POLICY}/floor.approval: boot the release loader on each family in floor_paths.toml, "
                "record each path's PCR 4, and sign the approvals with nonos-policy-approve floor")


def second_build(run):
    """The seal builds the kernel and loader again from the sealed tree and compares them (verify.reproduced)."""
    if not shutil.which("nix"):
        return "the seal compares its kernel and loader with a second nix build, and nix is not on this machine"


STEPS = (
    ("a committed tree", committed),
    ("the version named", version),
    ("a release profile", release_profile),
    ("the image capability ceiling", image_ceiling),
    ("no private key in the checkout", no_private_key),
    ("the configuration of every image", configuration),
    ("the host tools", host_tools),
    ("throwaway keys for every key the seal reads", throwaway_keys),
    ("the trust anchor signs with both keys", trust_anchor_signs),
    ("a trust set for each capsule signed", capsule_trust_sets),
    ("the boot aggregate root signed for release", boot_aggregate_root),
    ("the kernel signed with both keys", kernel_signature),
    ("the boot-root record", boot_root_record),
    ("Secure Boot for a production loader", secure_boot),
    ("the rollback floor approval", floor_approval),
    ("the second build the seal compares", second_build),
)


def judge(run, keep_going=False, say=print):
    """Each step in order, said as it is judged; the missing ones, in order."""
    missing = []
    for n, (name, check) in enumerate(STEPS, 1):
        why = check(run)
        say(f"[{n}/{len(STEPS)}] {name}: " + ("ready" if why is None else f"missing: {why}"))
        if why is not None:
            missing.append((name, why))
            if not keep_going:
                break
    for note in run.notes:
        say(f"  note: {note}")
    return missing


def main(argv=None):
    import argparse
    ap = argparse.ArgumentParser(prog="nonos-release-dry-run", description=__doc__.split("\n\n")[0])
    ap.add_argument("--profile", help="the profile to seal (nonos.toml's by default)")
    ap.add_argument("--version", help="the version the release names (VERSION by default)")
    ap.add_argument("--tools", help="the host tools, as NONOS_HOST_TOOLS names them")
    ap.add_argument("--keep-going", action="store_true", help="judge every step, not only up to the first missing")
    a = ap.parse_args(argv)
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    scratch = tempfile.mkdtemp(prefix="nonos-release-dry-run-")
    try:
        run = Run(root, a.profile, a.version, a.tools, scratch)
        missing = judge(run, a.keep_going)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    print("dry run: " + ("every step a release needs is ready" if not missing
                         else f"{len(missing)} step{'s' if len(missing) > 1 else ''} missing"))
    return 1 if missing else 0
