# NONOS Operating System (AGPL-3.0-or-later)
"""The builds only an image reached are flake checks (tools/nix/image-checks.nix):
every capsule built again with development features, the kernel of the core
profile and its twin, the boot aggregate, the stark-enroll tool and the loader
of each kind; and the shard plan weighs each (tools/nonos_ci_shards). The names
are held without Nix; with it, the checks of the flake are asked for them and
a loader check is the loader the image builds."""

import json
import os
import shutil
import subprocess
import tempfile
import unittest

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FIXED = ("kernel-core", "kernel-core-dev", "boot-aggregate", "host-stark-enroll")
LOADERS = ("production", "standard", "standard-qemu", "dev-qemu")
SYSTEMS = ("x86_64-linux", "aarch64-darwin")


def expected():
    with open(os.path.join(ROOT, "tools/nix/capsules-dev.json")) as f:
        dev = [r["slug"] for r in json.load(f) if r.get("dev_cargo_features")]
    return set(FIXED) | {f"bootloader-{l}" for l in LOADERS} | {f"capsule-{s}-dev" for s in dev}


def give(root, into):
    """Copy to `into` what nix is given of `root`: each tracked file as it is
    now, and each one git neither knows nor ignores. `path:` on the tree itself
    copies every file in it into the store, build folders and all, and
    `git+file:` leaves out a new file."""
    names = subprocess.run(["git", "-C", root, "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
                           capture_output=True, text=True, check=True).stdout
    for name in filter(None, names.split("\0")):
        src, dst = os.path.join(root, name), os.path.join(into, name)
        if os.path.lexists(src):
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            shutil.copy2(src, dst, follow_symlinks=False)


def nix_eval(attr, apply, root=ROOT):
    with tempfile.TemporaryDirectory() as given:
        give(root, given)
        r = subprocess.run(["nix", "--extra-experimental-features", "nix-command flakes", "eval", "--json",
                            f"path:{given}#{attr}", "--apply", apply], capture_output=True, text=True, timeout=1800)
    if r.returncode:
        raise AssertionError(r.stderr[-2000:])
    return json.loads(r.stdout)


class Weights(unittest.TestCase):
    def test_the_shard_plan_weighs_each_of_them(self):
        want = expected()
        self.assertIn("capsule-city-dev", want)
        for system in SYSTEMS:
            with open(os.path.join(ROOT, f"tools/nonos_ci_shards/weights-{system}.json")) as f:
                weights = json.load(f)
            self.assertEqual(sorted(want - set(weights)), [], system)


@unittest.skipUnless(shutil.which("nix"), "the checks are asked of nix")
class Flake(unittest.TestCase):
    def test_the_checks_hold_them_and_a_loader_is_the_image_s_own(self):
        names = expected()
        got = nix_eval("checks.x86_64-linux",
                       "c: builtins.mapAttrs (_: v: v.drvPath) (builtins.intersectAttrs (builtins.listToAttrs (map (n: "
                       "{ name = n; value = null; }) [ %s ])) c)" % " ".join(json.dumps(n) for n in sorted(names)))
        self.assertEqual(sorted(names - set(got)), [])
        for name, drv in got.items():
            self.assertTrue(drv.endswith(".drv"), name)
        loader = nix_eval("packages.x86_64-linux.bootloader", "b: b.drvPath")
        self.assertEqual(got["bootloader-standard"], loader)
        built = [n for n in got if n.startswith(("capsule-", "bootloader-"))]
        self.assertTrue(all(got[n].endswith(f"-nonos-{n}.drv") for n in built), built)


@unittest.skipUnless(shutil.which("nix"), "the checks are asked of nix")
class Given(unittest.TestCase):
    """What nix is given of a tree: a flake that names the files it sees."""

    def setUp(self):
        work = tempfile.TemporaryDirectory()
        self.addCleanup(work.cleanup)
        self.root = work.name
        seen = "{ outputs = _: { seen = builtins.readDir ./.; below = builtins.readDir ./kept; }; }"
        for path, text in {"flake.nix": seen, ".gitignore": "target/\nscratch.bin\n", "kept/target/built": "",
                           "kept/old": "", "kept/scratch.bin": "", "scratch.bin": "", "target/built": "",
                           "gone": "", "two words": ""}.items():
            self.plant(path, text)
        os.symlink("two words", os.path.join(self.root, "link"))
        subprocess.run(["git", "init", "-q", self.root], check=True)
        subprocess.run(["git", "-C", self.root, "add", "-A"], check=True)

    def plant(self, path, text):
        os.makedirs(os.path.dirname(os.path.join(self.root, path)), exist_ok=True)
        with open(os.path.join(self.root, path), "w") as f:
            f.write(text)

    def test_an_ignored_file_or_folder_stays_here_and_a_new_one_goes(self):
        self.plant("kept/new", "")
        os.remove(os.path.join(self.root, "gone"))
        self.assertEqual(nix_eval("seen", "s: s", self.root), {
            ".gitignore": "regular", "flake.nix": "regular", "kept": "directory", "link": "symlink",
            "two words": "regular"})
        self.assertEqual(sorted(nix_eval("below", "s: s", self.root)), ["new", "old"])

    def test_no_file_git_ignores_goes_by_whichever_list_it_is_ignored(self):
        for path in ("listed.bin", "kept/listed.bin", "kept/below.bin"):
            self.plant(path, "")
        self.plant("kept/.gitignore", "below.bin\n")
        self.plant(".git/info/exclude", "listed.bin\n")
        with tempfile.TemporaryDirectory() as into:
            give(self.root, into)
            given = {os.path.relpath(os.path.join(d, f), into) for d, _, files in os.walk(into) for f in files}
        self.assertEqual(given, {"flake.nix", ".gitignore", "kept/.gitignore", "kept/old", "gone", "two words", "link"})

    def test_a_file_is_given_as_it_is_now_and_not_as_git_has_it(self):
        self.plant("flake.nix", '{ outputs = _: { seen = "changed"; }; }')
        self.assertEqual(nix_eval("seen", "s: s", self.root), "changed")


if __name__ == "__main__":
    unittest.main()
