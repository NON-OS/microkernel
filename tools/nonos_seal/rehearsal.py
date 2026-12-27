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

"""A rehearsal of the release seal, end to end, by the documented commands:
everything the owner does on release day, in that order, in a clone of the
checkout made for the run and with throwaway keys made in it, never a key of
the release. Each step prints its result; at the end the clone is removed and
the checkout must show the `git status` it showed at the start.

    tools/nonos-release-rehearsal [--version V] [--profile P] [--no-image]
                                  [--pcr4 FAMILY:BOOT:HEX ...] [--keep]

The steps that need no image (the clone, the version commit, the keys, the
ceiling, preflight, the dry run, the copyleft plan) run in minutes. The image
steps run `nix run .#seal -- --release` in the clone and act on each stop the
seal makes as the owner would: they acknowledge the list of programs signed
anew, sign the boot aggregate root, and sign the rollback floor approvals.
Then they check the sums, the floor, the bill of materials, the copyleft
sources and the release bundle as a user checks a download. --no-image stops
before them.

Throwaway keys make this a seal under a new trust anchor: every trust set is
signed again, which is what a seal does after any change to the capsules.
The rollback floor needs PCR 4 as each platform family measures the release
loader; without --pcr4 the run signs a stand-in value and says so, since
that value comes only from booting the loader on the hardware.

docs/release/release-day.md lists the steps for the owner, and
docs/release/0.9.4/release-rehearsal.md what this run found."""

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

TRUST = "nonos-data/trust"
POLICY = f"{TRUST}/policy"
KEY_MANIFEST = f"{TRUST}/keys/key-manifest.json"
FLOOR_PATHS = f"{POLICY}/floor_paths.toml"
FLOOR = f"{POLICY}/floor.approval"
# The family whose two boot paths a stand-in floor approval declares.
STAND_IN_FAMILY = "pc-uefi-x86_64"
BOOTS = ("stick", "installed")
# The commits the run makes in its clone carry this name; none leaves it.
WHO = ["-c", "user.name=release rehearsal", "-c", "user.email=rehearsal"]
SEAL_ROUNDS = 6

RESIGN = re.compile(r"seal again with NONOS_SEAL_RESIGN=([0-9a-f]{64})")
AGGREGATE = re.compile(r"nonos-stark-enroll aggregate-root sign (\S+) (\S+) (\S+) (\S+)\)")
FLOOR_REFUSED = "release media refused, floor.approval is not fit to ship"
SEALED = re.compile(r"^sealed (\S+) in (\S+)$", re.MULTILINE)


class Result:
    def __init__(self, kind, text=""):
        self.kind, self.text = kind, text

    def __str__(self):
        return self.kind + (f": {self.text}" if self.text else "")


def ok(text=""):
    return Result("ok", text)


def failed(text):
    return Result("failed", text)


def owner(text):
    """A step only the owner does, on the hardware: the run stood in for it."""
    return Result("stand-in", text)


def skipped(text):
    return Result("skipped", text)


def tail(text, n=3):
    lines = [l for l in (text or "").splitlines() if l.strip()]
    return " / ".join(l.strip() for l in lines[-n:]) or "no output"


class Run:
    """The checkout, the clone the run works in, and how commands run."""

    def __init__(self, root, scratch, version, profile, pcr4=(), sh=None, say=print):
        self.root = os.path.abspath(root)
        self.scratch = scratch
        self.tree = os.path.join(scratch, "tree")
        self.version = version
        self.profile = profile
        self.pcr4 = list(pcr4)
        self.say = say
        self.sh = sh or self.shell
        self.count = 0
        self.env = {}
        self.tools = ""
        self.before = None
        self.out = os.path.join(scratch, "release")
        self.sealed = None

    def shell(self, cmd, cwd, env):
        """Runs `cmd`, its output in a numbered log of the run's own."""
        self.count += 1
        logs = os.path.join(self.scratch, "logs")
        os.makedirs(logs, exist_ok=True)
        log = os.path.join(logs, f"{self.count:03d}-{os.path.basename(cmd[0])}.log")
        with open(log, "w+") as f:
            f.write(" ".join(cmd) + "\n\n")
            f.flush()
            start = f.tell()
            done = subprocess.run(cmd, cwd=cwd, env=dict(os.environ, **env), stdout=f, stderr=subprocess.STDOUT,
                                  text=True)
            f.seek(start)
            text = f.read()
        return subprocess.CompletedProcess(cmd, done.returncode, text, "")

    def run(self, *cmd, cwd=None, env=None):
        return self.sh([str(c) for c in cmd], cwd or self.tree, dict(self.env, **(env or {})))

    def git(self, *args, cwd=None):
        return self.run("git", *args, cwd=cwd)

    def at(self, rel):
        return os.path.join(self.tree, rel)

    def tool(self, name):
        return os.path.join(self.tools, "bin", name)

    def gcroot(self, name):
        """The link that holds a build until the run ends: nix may collect a
        path no root holds while a later step still reads it."""
        return os.path.join(self.scratch, "gcroots", name)


def checkout_state(run):
    """What `git status` of the checkout says before anything runs."""
    done = run.git("status", "--porcelain", cwd=run.root)
    if done.returncode:
        return failed(f"git status fails in {run.root}: {tail(done.stdout)}")
    run.before = done.stdout
    return ok("clean" if not done.stdout.strip() else f"{len(done.stdout.splitlines())} paths differ from HEAD, "
              "and must still differ the same way at the end")


def clone(run):
    """A clone of HEAD of the checkout, in the run's scratch directory."""
    head = run.git("rev-parse", "HEAD", cwd=run.root)
    if head.returncode:
        return failed(tail(head.stdout))
    sha = head.stdout.strip()
    for cmd in (("clone", "--quiet", "--shared", "--no-checkout", run.root, run.tree),
                ("-C", run.tree, "checkout", "--quiet", "--detach", sha)):
        done = run.git(*cmd, cwd=run.scratch)
        if done.returncode:
            return failed(f"git {cmd[0] if cmd[0] != '-C' else cmd[2]}: {tail(done.stdout)}")
    return ok(f"{sha[:12]} in {run.tree}")


def version_commit(run):
    """VERSION names the release, in a commit of its own, and its notes exist
    (release-day.md, step 2). Every capsule reads VERSION, so this commit
    comes before any enrollment."""
    v = run.version
    if not (os.path.isfile(run.at(f"docs/release/{v}.md")) or os.path.isdir(run.at(f"docs/release/{v}"))):
        return failed(f"no release notes of {v} under docs/release/")
    with open(run.at("VERSION")) as f:
        if f.read().strip() == v:
            return ok(f"VERSION already says {v}")
    with open(run.at("VERSION"), "w") as f:
        f.write(v + "\n")
    done = run.run("git", *WHO, "commit", "--quiet", "-m", f"Release {v}", "--", "VERSION")
    if done.returncode:
        return failed(f"the version commit: {tail(done.stdout)}")
    return ok(f"VERSION {v}, committed in the clone")


def host_tools(run):
    """The host tools the seal runs, as the flake builds them (release-day.md, step 7)."""
    done = run.run("nix", "build", ".#host-tools", "--out-link", run.gcroot("host-tools"), "--print-out-paths")
    if done.returncode:
        return failed(f"nix build .#host-tools: {tail(done.stdout)}")
    run.tools = done.stdout.strip().splitlines()[-1]
    run.env["NONOS_HOST_TOOLS"] = run.tools
    return ok(run.tools)


def throwaway_keys(run):
    """Every key the seal reads, made in the clone by the scripts CI makes its
    keys with (setup-signing-key.sh, scratch-trust-bootstrap.sh), at the paths
    keys.py names, and the Secure Boot db key with openssl."""
    steps = [
        (["bash", "nonos-ci/setup-signing-key.sh"], {"NONOS_CI_TRUST_MODE": "throwaway"}),
        (["bash", "nonos-ci/scratch-trust-bootstrap.sh"], {"NONOS_SCRATCH_KEYS_ONLY": "1"}),
        (["openssl", "req", "-x509", "-newkey", "rsa:2048", "-nodes", "-days", "2", "-subj",
          "/CN=NONOS release rehearsal db", "-keyout", ".keys/secureboot/db.key", "-out", ".keys/secureboot/db.crt"], {}),
    ]
    os.makedirs(run.at(".keys/secureboot"), exist_ok=True)
    for cmd, env in steps:
        done = run.run(*cmd, env=env)
        if done.returncode:
            return failed(f"{' '.join(cmd[:2])}: {tail(done.stdout)}")
    # The kernel seed at the path setup-signing-key.sh writes it.
    run.env["SIGNING_KEY"] = run.at(".keys/signing_key_v1.bin")
    return ok("in the clone's .keys and nonos-bootloader/keys, which git ignores")


def new_anchor(run):
    """The throwaway trust anchor replaces the published one in the clone: its
    policy goes, as the seal asks before it signs under another anchor, and
    the published key manifest names the new public keys, which
    `aggregate-root install --release` holds the anchor to. No tool writes
    that manifest, so this step does, for the files it lists."""
    policy = run.at(f"{POLICY}/nonos_trust_anchor.policy.bin")
    if os.path.isfile(policy):
        os.remove(policy)
    with open(run.at(KEY_MANIFEST)) as f:
        manifest = json.load(f)
    changed = 0
    for entry in manifest["keys"]:
        path = run.at(entry["public"])
        if os.path.isfile(path):
            with open(path, "rb") as f:
                digest = hashlib.sha256(f.read()).hexdigest()
            changed += digest != entry["sha256"]
            entry["sha256"] = digest
    with open(run.at(KEY_MANIFEST), "w") as f:
        json.dump(manifest, f, indent=1)
        f.write("\n")
    # The public halves are committed, as an owner who changes a key does
    # before sealing: the trust set and the operator key, which git tracks.
    # git refuses `add -u` on a path it tracks nothing under.
    kept = run.git("ls-files", "--", ".keys").stdout.strip()
    for cmd in [("add", "--", TRUST)] + ([("add", "-u", "--", ".keys")] if kept else []):
        done = run.git(*cmd)
        if done.returncode:
            return failed(f"git {' '.join(cmd)}: {tail(done.stdout)}")
    done = run.run("git", *WHO, "commit", "--quiet", "-m", "Trust anchor of the release rehearsal")
    if done.returncode:
        return failed(f"the commit of the public keys: {tail(done.stdout)}")
    return ok(f"policy removed, {changed} keys of the published manifest replaced, committed in the clone")


def ceiling(run):
    """The image capability ceiling the catalogue regenerates, written into
    the trust set (release-day.md, step 4)."""
    check = run.run("python3", "scripts/check_image_ceiling.py", "--regen")
    if check.returncode == 0:
        return ok("the committed ceiling is the regenerated one")
    write = run.run("python3", "scripts/check_image_ceiling.py", "--write")
    again = run.run("python3", "scripts/check_image_ceiling.py", "--regen")
    if write.returncode or again.returncode:
        return failed(f"--write: {tail(write.stdout + again.stdout)}")
    run.git("add", "--", f"{POLICY}/image_capability_ceiling.bin")
    return ok(tail(write.stdout, 1))


def preflight(run):
    """Every image's configuration passes (release-day.md, step 6)."""
    done = run.run("python3", "tools/nonos-preflight", "--profile", run.profile, "--skip-inputs")
    pending = [l for l in done.stdout.splitlines() if "PENDING" in l or "awaits the next seal" in l]
    if done.returncode:
        return failed(tail(done.stdout))
    return ok(f"{len(pending)} capsules awaiting this seal" if pending else "")


def dry_run(run):
    """The dry run judges every step with keys of its own (release-day.md).
    The floor approval is the step it cannot judge ready before release day."""
    done = run.run("python3", "tools/nonos-release-dry-run", "--keep-going", "--profile", run.profile,
                   "--version", run.version, "--tools", run.tools)
    missing = [l for l in done.stdout.splitlines() if ": missing: " in l]
    other = [l for l in missing if "rollback floor approval" not in l]
    if other:
        return failed("; ".join(other))
    if done.returncode and not missing:
        return failed(tail(done.stdout))
    return ok("every step ready" + (" but the floor approval, signed below" if missing else ""))


def copyleft_plan(run):
    """Every copyleft part the image ships reaches a recipe that pins its source."""
    done = run.run("python3", "tools/nonos-copyleft-sources", "--plan")
    return ok(tail(done.stdout, 1)) if done.returncode == 0 else failed(tail(done.stdout))


def floor_paths(run):
    """The paths floor_paths.toml declares, from --pcr4, or a stand-in."""
    if run.pcr4:
        rows = [p.split(":", 2) for p in run.pcr4]
        return rows, False
    stand_in = hashlib.sha256(f"release rehearsal {run.version}, no boot".encode()).hexdigest()
    return [[STAND_IN_FAMILY, boot, stand_in] for boot in BOOTS], True


def sign_floor(run):
    """The owner's floor step: each family and path declared with its PCR 4,
    and the approvals signed with the device policy key."""
    rows, stand_in = floor_paths(run)
    with open(run.at(FLOOR_PATHS)) as f:
        head = "".join(l for l in f if l.startswith("#"))
    body = "".join(f'\n[[path]]\nfamily = "{f}"\nboot = "{b}"\npcr4 = "{p}"\n' for f, b, p in rows)
    with open(run.at(FLOOR_PATHS), "w") as f:
        f.write(head + body)
    done = run.run("python3", "tools/nonos-policy-approve", "floor", "--key", ".keys/device_policy_p256.pem",
                   *[a for p in sorted({r[2] for r in rows}) for a in ("--pcr4", p)], "--out", FLOOR)
    if done.returncode:
        return failed(f"nonos-policy-approve floor: {tail(done.stdout)}")
    run.git("add", "--", FLOOR_PATHS, FLOOR)
    return stand_in


def seal(run):
    """nix run .#seal -- --release in the clone, round after round, doing at
    each stop what the stop asks of the owner (release-day.md, steps 8 to 16)."""
    acts = []
    answered = set()
    stand_in = False
    for _ in range(SEAL_ROUNDS):
        done = run.run("nix", "run", ".#seal", "--", "--release", "--profile", run.profile, "--out", run.out)
        text = done.stdout
        sealed = SEALED.search(text)
        if done.returncode == 0 and sealed:
            run.sealed = sealed.group(2)
            what = "; ".join(acts) or "no stop"
            return (owner if stand_in else ok)(f"{run.sealed}, after: {what}"
                                               + ("; the floor PCR 4 is a stand-in, never measured" if stand_in else ""))
        resign = RESIGN.search(text)
        aggregate = AGGREGATE.search(text)
        if resign and "NONOS_SEAL_RESIGN" not in run.env:
            count = len([l for l in text.split("no longer proves these programs")[-1].splitlines()
                         if l.startswith("    ")])
            run.env["NONOS_SEAL_RESIGN"] = resign.group(1)
            acts.append(f"{count} programs acknowledged as signed anew")
        elif aggregate and "aggregate" not in answered:
            answered.add("aggregate")
            signed = run.run(run.tool("nonos-stark-enroll"), "aggregate-root", "sign", *aggregate.groups())
            if signed.returncode:
                return failed(f"aggregate-root sign: {tail(signed.stdout)}")
            acts.append("the aggregate root signed")
        elif FLOOR_REFUSED in text and "floor" not in answered:
            answered.add("floor")
            stand_in = sign_floor(run)
            if isinstance(stand_in, Result):
                return stand_in
            acts.append("the floor approvals signed")
        else:
            return failed(f"the seal stopped: {tail(text, 4)}")
    return failed(f"the seal still stops after {SEAL_ROUNDS} rounds: {'; '.join(acts)}")


def need_image(run):
    if not run.sealed:
        return skipped("no sealed image")


def sums(run):
    """The image sums, checked as the release notes tell a user to."""
    for cmd in (("sha256sum", "-c", "IMAGE-SHA256SUMS"), ("b3sum", "-c", "IMAGE-BLAKE3SUMS")):
        done = run.run(*cmd, cwd=run.sealed)
        if done.returncode:
            return failed(f"{cmd[0]}: {tail(done.stdout)}")
    return ok("IMAGE-SHA256SUMS and IMAGE-BLAKE3SUMS hold")


def none_awaiting(run):
    """No capsule awaits the seal any more: browser and nsh-attest, whose
    grants grew, are signed for what they declare (next-seal.md)."""
    done = run.run("python3", "tools/nonos-preflight", "--profile", run.profile, "--skip-inputs")
    pending = [l.strip() for l in done.stdout.splitlines() if "PENDING" in l or "awaits the next seal" in l]
    if done.returncode or pending:
        return failed("; ".join(pending) or tail(done.stdout))
    return ok()


def production_check(run):
    """What the production lane of ci-build.yml runs, on the trust set the
    seal wrote: every capsule and Linux program it enrolled proves the bytes
    the flake builds (stale.py --enrolled)."""
    built = run.run("nix", "build", ".#capsules", "--out-link", run.gcroot("capsules"), "--print-out-paths")
    if built.returncode:
        return failed(f"nix build .#capsules: {tail(built.stdout)}")
    done = run.run("python3", "-m", "tools.nonos_seal.stale", "--enrolled", "--capsules",
                   built.stdout.strip().splitlines()[-1], "--sign", run.tool("capsule-sign"))
    never = [l for l in done.stdout.splitlines() if "never enrolled" in l]
    if done.returncode:
        return failed(tail(done.stdout, 2))
    return ok(tail(done.stdout, 1) + (f"; {len(never)} never enrolled" if never else ""))


def floor_check(run):
    done = run.run("python3", "tools/nonos-release-floor-check", "--image", os.path.join(run.sealed, "nonos.img"))
    return ok() if done.returncode == 0 else failed(tail(done.stdout))


def sbom(run):
    """The bill of materials of the sealed image (release checklist, sbom)."""
    built = run.run("nix", "build", f".#{run.profile}", "--out-link", run.gcroot(run.profile), "--print-out-paths")
    head = run.git("rev-parse", "HEAD")
    if built.returncode:
        return failed(f"nix build .#{run.profile}: {tail(built.stdout)}")
    done = run.run("python3", "-m", "nonos_sbom.image", "--artifacts", built.stdout.strip().splitlines()[-1],
                   "--image", os.path.join(run.sealed, "nonos.img"), "--out", os.path.join(run.sealed, "nonos.img.cdx.json"),
                   "--commit", head.stdout.strip(), "--firmware", "tools/nix/firmware.json", "--release",
                   cwd=run.at("tools"))
    return ok("nonos.img.cdx.json") if done.returncode == 0 else failed(tail(done.stdout))


def copyleft(run):
    """The copyleft sources gathered into one directory, then checked."""
    out = os.path.join(run.out, "copyleft-sources")
    for cmd in (("python3", "tools/nonos-copyleft-sources", out),
                ("python3", "tools/nonos-copyleft-sources", "--verify", out)):
        done = run.run(*cmd)
        if done.returncode:
            return failed(tail(done.stdout))
    return ok(out)


def bundle(run):
    """The release assets as ci-release-artifacts.yml publishes them, then
    checked as a user checks the download (nonos-ci/release_verify.py)."""
    done = run.run("cargo", "run", "--release", "--manifest-path", "nonos-verify/Cargo.toml", "--", "release")
    rel = run.at("release")
    if done.returncode:
        return failed(f"nonos-verify release: {tail(done.stdout)}")
    for src, dst in (("SHA256SUMS", "BUNDLE-SHA256SUMS"), ("BLAKE3SUMS", "BUNDLE-BLAKE3SUMS")):
        os.replace(os.path.join(rel, src), os.path.join(rel, dst))
    built = run.run("nix", "build", f".#{run.profile}", "--out-link", run.gcroot(run.profile), "--print-out-paths")
    tree = built.stdout.strip().splitlines()[-1] if built.returncode == 0 else ""
    for name in ("nonos.cdx.json", "nonos-build.json"):
        if not os.path.isfile(os.path.join(tree, name)):
            return failed(f"no {name} in the build of .#{run.profile}")
        shutil.copyfile(os.path.join(tree, name), os.path.join(rel, name))
    for attr, name in (("verifier-wasm", "verifier.wasm"),):
        out = run.run("nix", "build", f".#{attr}", "--out-link", run.gcroot(attr), "--print-out-paths")
        if out.returncode:
            return failed(f"nix build .#{attr}: {tail(out.stdout)}")
        shutil.copyfile(os.path.join(out.stdout.strip().splitlines()[-1], name), os.path.join(rel, name))
    web = run.run("nix", "build", ".#proof-verify-web", "--out-link", run.gcroot("proof-verify-web"), "--print-out-paths")
    if web.returncode:
        return failed(f"nix build .#proof-verify-web: {tail(web.stdout)}")
    run.run("tar", "--sort=name", "--mtime=@0", "--owner=0", "--group=0", "--numeric-owner", "-C",
            web.stdout.strip().splitlines()[-1], "-czf", os.path.join(rel, "proof-verify-web.tar.gz"), ".")
    assets = ["nonos-release-bundle.tar.gz", "BUNDLE-SHA256SUMS", "BUNDLE-BLAKE3SUMS", "provenance.json",
              "nonos.cdx.json", "nonos-build.json", "verifier.wasm", "proof-verify-web.tar.gz"]
    for tool, name in (("sha256sum", "SHA256SUMS"), ("b3sum", "BLAKE3SUMS")):
        out = run.run(tool, *assets, cwd=rel)
        with open(os.path.join(rel, name), "w") as f:
            f.write(out.stdout)
    check = run.run("python3", "nonos-ci/release_verify.py", rel)
    return ok("release_verify.py holds on the assets") if check.returncode == 0 else failed(tail(check.stdout))


def tidy(run, keep=False):
    """The clone goes, and the checkout shows the status it showed at the start."""
    if not keep:
        shutil.rmtree(run.tree, ignore_errors=True)
    done = run.git("status", "--porcelain", cwd=run.root)
    if done.returncode or done.stdout != run.before:
        return failed("the checkout's git status changed during the run:\n" + done.stdout)
    return ok("the checkout's git status is " + ("clean" if not done.stdout.strip() else "as it was at the start"))


HOST = (
    ("the checkout as it stands", checkout_state),
    ("a clone of HEAD for the run", clone),
    ("the version commit", version_commit),
    ("the host tools", host_tools),
    ("throwaway keys for every key the seal reads", throwaway_keys),
    ("the throwaway trust anchor published in the clone", new_anchor),
    ("the image capability ceiling", ceiling),
    ("the configuration of every image", preflight),
    ("the dry run of the seal", dry_run),
    ("the copyleft sources planned", copyleft_plan),
)
IMAGE = (
    ("the seal", seal),
    ("no capsule awaiting the seal", none_awaiting),
    ("the production check on the sealed trust set", production_check),
    ("the image sums a user checks", sums),
    ("the rollback floor of the image", floor_check),
    ("the bill of materials of the image", sbom),
    ("the copyleft sources gathered", copyleft),
    ("the release assets and the user's verify step", bundle),
)


def rehearse(run, image=True, keep=False):
    """Every step in order; a step after a failed one in the same part is
    skipped, since it reads what the failed one makes. Returns the results."""
    steps = list(HOST) + (list(IMAGE) if image else [])
    total = len(steps) + 1
    results = []
    stop = False
    for n, (name, step) in enumerate(steps, 1):
        if stop:
            result = skipped("an earlier step failed")
        else:
            try:
                result = (step in [s for _, s in IMAGE[1:]] and need_image(run)) or step(run)
            except (OSError, ValueError, KeyError, IndexError) as e:
                result = failed(f"{type(e).__name__}: {e}")
        results.append((name, result))
        run.say(f"[{n}/{total}] {name}: {result}")
        if result.kind == "failed" and step in [s for _, s in HOST] + [seal]:
            stop = True
    if run.before is not None:
        result = tidy(run, keep)
        results.append(("the checkout left as it was", result))
        run.say(f"[{total}/{total}] the checkout left as it was: {result}")
    return results


def main(argv=None):
    root = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
    ap = argparse.ArgumentParser(prog="nonos-release-rehearsal", description=__doc__.split("\n\n")[0])
    ap.add_argument("--version", default="0.9.4", help="the version the rehearsed release names")
    ap.add_argument("--profile", default="standard", help="the release profile sealed")
    ap.add_argument("--no-image", action="store_true", help="stop before the seal builds an image")
    ap.add_argument("--pcr4", action="append", default=[], metavar="FAMILY:BOOT:HEX",
                    help="a PCR 4 measured on a platform family's boot path; a stand-in without any")
    ap.add_argument("--keep", action="store_true", help="keep the clone and the scratch directory")
    ap.add_argument("--scratch", help="where the run works (a new directory outside the checkout by default)")
    a = ap.parse_args(argv)
    for p in a.pcr4:
        parts = p.split(":")
        if len(parts) != 3 or parts[1] not in BOOTS or not re.fullmatch(r"[0-9a-f]{64}", parts[2]):
            ap.error(f"--pcr4 {p}: FAMILY:stick|installed:<64 hex digits>")
    scratch = a.scratch or tempfile.mkdtemp(prefix="nonos-release-rehearsal-")
    if os.path.commonpath([os.path.abspath(scratch), root]) == root:
        ap.error("the run works outside the checkout")
    # The run removes this directory at its end, so it takes no one's files.
    if a.scratch and os.path.isdir(scratch) and os.listdir(scratch):
        ap.error(f"{scratch} holds files; name a new directory")
    os.makedirs(scratch, exist_ok=True)
    run = Run(root, scratch, a.version, a.profile, a.pcr4)
    results = rehearse(run, not a.no_image, a.keep)
    if not a.keep:
        shutil.rmtree(scratch, ignore_errors=True)
    kinds = [r.kind for _, r in results]
    print(f"rehearsal: {kinds.count('ok')} ok, {kinds.count('stand-in')} stood in for the owner, "
          f"{kinds.count('failed')} failed, {kinds.count('skipped')} skipped"
          + (f"; logs and clone in {scratch}" if a.keep else ""))
    return 1 if "failed" in kinds else 0


if __name__ == "__main__":
    sys.exit(main())
