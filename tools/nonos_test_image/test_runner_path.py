# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Everything after the seal, as a runner runs it, end to end on a made-up
copy: target/dev/tree a link to the folder where the files of the copy
live (nonos_dev_image/paths.py), an app image the rows install held back,
and fake nix, cargo, zstd, QEMU and anvil on PATH. The test image job packs
the models drive and stamps the image (tools/nonos-test-image, after_seal),
and its pack step of ci-test-rows.yml lists and packs the files. A fresh
checkout unpacks them as the row jobs do; a share of the rows starts its
boots on them (tools/nonos-drive-rows), the wallet walk forks the fake
anvil and starts its install (tools/wallet_e2e/row.py), and each pair
starts its walk on them (tools/nonos-drive-pairs) and reaches the fetch of
the SimpleX rig, which a runner does over the network."""

import json
import os
import re
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path

import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
WORKFLOW = ROOT / ".github/workflows/ci-test-rows.yml"
ROW_STEPS = ROOT / "tools/wallet_e2e/row_steps.py"
sys.path.insert(0, str(HERE.parent))

from nonos_kernel_replay import fixture  # noqa: E402
from nonos_qemu import install_target  # noqa: E402

# What a checkout of its own copies: the scripts, which take their folder's
# parent as the root of the tree, and the workflow; the rest it reads in place.
COPIED = ("tools", ".github")
LEFT_OUT = {".git", "target", *COPIED}
TREE = "target/dev/tree"
# The app image the test leaves unmade, the row that needs it, and how many
# machines the rows are dealt over, as the matrix of ci-test-rows.yml has it.
HELD = "telegram-desktop"
HELD_ROW = "telegram-start"
# The row that names a Qwen tier, which the models drive is packed for.
MODELS_ROW = "agent-live"
OF = 7
# A proxy that refuses: the pinned SMP server and Tor are fetched by the
# step before the pairs, and a pair that reaches the rig with none says so.
NO_NET = {"https_proxy": "http://localhost:9", "HTTPS_PROXY": "http://localhost:9", "no_proxy": "", "NO_PROXY": ""}
# What the image job uploads and each walk downloads to its runner temp.
PACK = "test-image.tar.zst"

NIX = r'''#!/bin/bash
# nix develop --command ARGS runs ARGS; nix run .#qemu -- ARGS is the fake QEMU.
case "$1" in
  develop) shift; while [ "$#" -gt 0 ] && [ "$1" != "--command" ]; do shift; done; shift; exec "$@" ;;
  run) shift; shift; [ "$1" = "--" ] && shift; exec python3 "$FAKE_BIN/qemu.py" "$@" ;;
  *) echo "fake nix: $*" >&2; exit 1 ;;
esac
'''

CARGO = r'''#!/usr/bin/env python3
# cargo build --release --manifest-path M --target-dir T: a packer at
# T/release/nonos-drive-pack that writes a drive of the role it is given.
import os, sys
a = sys.argv
target = a[a.index("--target-dir") + 1]
os.makedirs(os.path.join(target, "release"), exist_ok=True)
packer = os.path.join(target, "release", "nonos-drive-pack")
with open(packer, "w") as f:
    f.write(f"#!{sys.executable}" + """
import sys
a = sys.argv
roles = {"packages": 1, "models": 2}
for key in (a[a.index("--sign-ed25519") + 1], a[a.index("--sign-mldsa65") + 1]):
    open(key, "rb").read()
with open(a[2], "wb") as f:
    f.write(b"NONOSPKD" + bytes(4) + roles[a[a.index("--role") + 1]].to_bytes(4, "little"))
""")
os.chmod(packer, 0o755)
'''

ZSTD = r'''#!/bin/bash
# zstd -o OUT packs stdin into OUT; zstd -d -c FILE gives FILE back, as is.
if [[ " $* " == *" -d "* ]]; then cat "${@: -1}"; else out=""; while [ "$#" -gt 0 ]; do
  [ "$1" = "-o" ] && out="$2"; shift; done; cat > "$out"; fi
'''

QEMU = r'''#!/usr/bin/env python3
# The machine: says what it was given, answers QMP once, and is gone.
import json, os, socket, sys
a = sys.argv[1:]
def arg(name):
    return a[a.index(name) + 1] if name in a else None
seen = {"argv": a, "cwd": os.getcwd()}
for name in ("--image", "--package-drive", "--model-drive"):
    if arg(name):
        seen[name] = os.path.isfile(arg(name))
with open(os.path.join(os.environ["FAKE_LOG"], "boots.jsonl"), "a") as f:
    f.write(json.dumps(seen) + "\n")
state = arg("--state")
if state:
    path = os.path.join(state, "qmp.sock")
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.bind(path)
    s.listen(1)
    s.settimeout(30)
    conn, _ = s.accept()
    conn.sendall(json.dumps({"QMP": {}}).encode() + b"\n")
    conn.recv(65536)
    conn.sendall(json.dumps({"return": {}}).encode() + b"\n")
    conn.close()
sys.exit(1)
'''

PAIR = r'''#!/usr/bin/env python3
# The pair walk: says what it was given and ends, as one with no rig would.
import json, os, sys
a = sys.argv[1:]
image = a[a.index("--image") + 1]
seen = {"argv": a, "image": os.path.isfile(image), "steps": os.path.isfile(a[a.index("--steps") + 1])}
with open(os.path.join(os.environ["FAKE_LOG"], "pairs.jsonl"), "a") as f:
    f.write(json.dumps(seen) + "\n")
print("nonos-drive-pair: a made-up walk")
sys.exit(1)
'''


ANVIL = r'''#!/usr/bin/env python3
# anvil on --port: chain 31337, code at every address but the payees of the
# pool, every holder rich, every transaction run, no logs, and nothing else.
# Each answer ends its connection at once, so no closed one holds the port
# from the next run of the test.
import json, os, socket, struct, sys
from http.server import BaseHTTPRequestHandler, HTTPServer
a = sys.argv[1:]
with open(os.path.join(os.environ["FAKE_LOG"], "anvil.jsonl"), "a") as f:
    f.write(json.dumps(a) + "\n")
said = {"eth_chainId": "0x7a69", "eth_getCode": "0x6000", "eth_blockNumber": "0x1",
        "eth_call": hex(10**30), "eth_getTransactionReceipt": {"status": "0x1"},
        "eth_getLogs": []}
class Node(BaseHTTPRequestHandler):
    def do_POST(self):
        ask = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        result = said.get(ask["method"], "0x0")
        if ask["method"] == "eth_getCode" and ask["params"][0] in PAYEES:
            result = "0x"
        body = json.dumps({"jsonrpc": "2.0", "id": ask.get("id"), "result": result}).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)
        self.wfile.flush()
        self.connection.setsockopt(socket.SOL_SOCKET, socket.SO_LINGER, struct.pack("ii", 1, 0))
    def log_message(self, *_):
        pass
HTTPServer(("localhost", int(a[a.index("--port") + 1])), Node).serve_forever()
'''.replace("PAYEES", repr(re.findall(r'^(?:THIRD|FOURTH) = "(0x[0-9a-f]{40})"', ROW_STEPS.read_text(), re.M)))


def runnable(text):
    """`text` with its interpreter named by the path this machine has it at:
    a build sandbox has no /bin/bash and no /usr/bin/env."""
    first, rest = text.split("\n", 1)
    at = {"#!/bin/bash": shutil.which("bash"), "#!/usr/bin/env python3": sys.executable}[first]
    return f"#!{at}\n{rest}"


def kernel_elf():
    """A kernel the loader would load: one PT_LOAD of 1 MiB at 2 MiB, in a
    file of more than a MiB, as a kernel is: the stamp counts it in MiB."""
    head = b"\x7fELF" + bytes([2, 1, 1]) + bytes(9)
    head += struct.pack("<HHIQQQIHHHHHH", 2, 0x3E, 1, 0x200000, 64, 0, 0, 64, 56, 1, 0, 0, 0)
    load = struct.pack("<IIQQQQQQ", 1, 5, 0, 0x200000, 0x200000, 0x1000, 0x100000, 0x1000)
    return (head + load).ljust(0x110000, b"\0")


def sealed_image(path):
    """A sealed stick as the seal leaves it: the system partition with the
    loader and kernel, and a partition table naming NONOS-TOOLS."""
    path.parent.mkdir(parents=True, exist_ok=True)
    fixture.image(path, fixture.kernel(body=kernel_elf()))
    head = bytearray(92)
    head[:8] = b"EFI PART"
    head[72:80] = (2).to_bytes(8, "little")
    head[80:84] = (1).to_bytes(4, "little")
    head[84:88] = (128).to_bytes(4, "little")
    with open(path, "r+b") as f:
        f.seek(512)
        f.write(bytes(head).ljust(512, b"\0") + install_target.TOOLS_TYPE.ljust(128, b"\0"))


def temp(at):
    at.mkdir()
    return at


def checkout(at):
    """A checkout of its own at `at`, its target/ empty."""
    at.mkdir(parents=True)
    for name in COPIED:
        shutil.copytree(ROOT / name, at / name, ignore=shutil.ignore_patterns("__pycache__", "target"))
    for entry in ROOT.iterdir():
        if entry.name not in LEFT_OUT:
            (at / entry.name).symlink_to(entry, target_is_directory=entry.is_dir())
    return at


def share_holding(checkout_at, row):
    """The share of the `all` rows, dealt over OF machines, that holds `row`."""
    sys.path.insert(0, str(checkout_at / "tools"))
    import nonos_test_image as ti
    from nonos_test_image import seen, share
    from nonos_test_image.rows import load
    rows = ti.pick(checkout_at, load(checkout_at, (checkout_at / ti.REGISTRY).read_text())[0], "all")
    took = seen.read(checkout_at)
    return next(k for k in range(1, OF + 1) if row in {r.id for r in share.share_of(rows, k, OF, took)[0]})


def step(job, name):
    """The `run:` of the step of `job` named `name` in ci-test-rows.yml, its
    ${{ }} expressions left to the environment the test gives."""
    lines = WORKFLOW.read_text().splitlines()
    start = next(i for i, l in enumerate(lines) if l == f"  {job}:")
    at = next(i for i in range(start, len(lines)) if lines[i].strip() == f"- name: {name}")
    body = next(i for i in range(at, len(lines)) if lines[i].strip().startswith("run:"))
    if lines[body].strip() != "run: |":
        return lines[body].strip()[len("run:"):].strip() + "\n"
    indent = len(lines[body + 1]) - len(lines[body + 1].lstrip())
    out = []
    for line in lines[body + 1:]:
        if line.strip() and len(line) - len(line.lstrip()) < indent:
            break
        out.append(line[indent:])
    return "\n".join(out) + "\n"


class AfterTheSeal(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.tmp = Path(tempfile.mkdtemp(prefix="runner-path-"))
        cls.bin = cls.tmp / "bin"
        cls.log = cls.tmp / "log"
        cls.bin.mkdir()
        cls.log.mkdir()
        for name, text in (("nix", NIX), ("cargo", CARGO), ("zstd", ZSTD), ("qemu.py", QEMU), ("anvil", ANVIL)):
            (cls.bin / name).write_text(runnable(text))
            (cls.bin / name).chmod(0o755)
        cls.env = dict(os.environ, PATH=f"{cls.bin}:{os.environ['PATH']}", FAKE_BIN=str(cls.bin),
                       FAKE_LOG=str(cls.log), GITHUB_STEP_SUMMARY=str(cls.tmp / "summary.md"),
                       TMPDIR=str(temp(cls.tmp / "tmp")))
        cls.image_job()
        cls.rows_job()

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.tmp, ignore_errors=True)

    @classmethod
    def run_in(cls, where, *argv, script=None, **env):
        cmd = ["bash", "-c", script] if script else list(argv)
        return subprocess.run(cmd, cwd=where, env=dict(cls.env, **env), capture_output=True, text=True,
                              timeout=900, check=False)

    @classmethod
    def image_job(cls):
        """The seal is done: its files are in the copy behind the link."""
        cls.built = checkout(cls.tmp / "image-job")
        lives = cls.tmp / "cache/nonos-dev-tree/0123456789abcdef" / TREE
        (lives / "target/dev").mkdir(parents=True)
        (cls.built / TREE).parent.mkdir(parents=True)
        (cls.built / TREE).symlink_to(lives, target_is_directory=True)
        sealed_image(lives / "target/release/standard-dev/nonos.img")
        (lives / "target/dev/pkg-rust.img").write_bytes(b"NONOSPKD" + bytes(4) + (1).to_bytes(4, "little"))
        (lives / ".keys").mkdir()
        for seed in ("nonos_trust_anchor_ed25519.seed", "nonos_trust_anchor_mldsa65.seed"):
            (lives / ".keys" / seed).write_bytes(bytes(32))
        cls.after = cls.run_in(cls.built, sys.executable, "-c", (
            "import importlib.machinery as m, importlib.util as u, sys\n"
            "l = m.SourceFileLoader('t', 'tools/nonos-test-image')\n"
            "t = u.module_from_spec(u.spec_from_loader('t', l)); l.exec_module(t)\n"
            "rows, _ = t.load(t.ROOT, (t.ROOT / t.ti.REGISTRY).read_text())\n"
            f"held = {{'{HELD}': 'app image {HELD} not had at its pin'}}\n"
            "sys.exit(t.after_seal(rows, 'all', held))\n"))
        # A row that takes less memory than the kernel file needs reads its size
        # from the stamp: the made-up kernel is given the size of a real one.
        stamp = cls.built / "target/dev/test-image.json"
        if stamp.is_file():
            stamp.write_text(json.dumps(dict(json.loads(stamp.read_text()), kernel_mib=300)))
        packs = step("image", "Pack the image, its stamp, its packages drive and its models drive")
        cls.pack = cls.run_in(cls.built, RUNNER_TEMP=str(temp(cls.tmp / "image-temp")), script=packs)

    @classmethod
    def rows_job(cls):
        """A fresh checkout, the pack downloaded to the temp folder of its runner."""
        cls.fresh = checkout(cls.tmp / "rows-job")
        cls.env["RUNNER_TEMP"] = str(temp(cls.tmp / "rows-temp"))
        shutil.copy(cls.tmp / "image-temp" / PACK, cls.tmp / "rows-temp" / PACK)
        cls.unpack = cls.run_in(cls.fresh, script=step("rows", "Unpack the test image"))
        pairs = tomllib.loads((ROOT / "tools/nonos_test_image/pairs.toml").read_text())
        cls.pair_ids = [p["id"] for p in pairs["pair"]]
        cls.share_no = share_holding(cls.fresh, HELD_ROW)
        cls.share = cls.start_share(cls.fresh, cls.share_no)
        # Its boot comes late in its share, after hours of steps waiting on a
        # machine that prints nothing: the walk takes the row alone.
        cls.models_row = cls.until_a_boot(cls.fresh, "nix develop --command python3 tools/nonos-drive-rows "
                                          f"--set all --only {MODELS_ROW} --jobs 1 --out target/rows/models")
        cls.wallet = cls.start_wallet(cls.fresh)
        cls.rig = [cls.run_in(cls.fresh, script=step("pairs", "Walk ${{ matrix.pair }}"), PAIR=pid,
                              NONOS_SMP_RIG_CACHE=str(cls.tmp / "rig-cache"), **NO_NET) for pid in cls.pair_ids]
        (cls.fresh / "tools/nonos-drive-pair").write_text(runnable(PAIR))
        cls.pairs = [cls.run_in(cls.fresh, script=step("pairs", "Walk ${{ matrix.pair }}"), PAIR=pid)
                     for pid in cls.pair_ids]

    @classmethod
    def until_a_boot(cls, where, script, **env):
        """`script` run until it starts a machine, then stopped: a made-up
        machine prints nothing, and each step would wait its whole time for
        it. (boots it started, what it said)"""
        boots = cls.log / "boots.jsonl"
        before = len(boots.read_text().splitlines()) if boots.is_file() else 0
        walk = subprocess.Popen(["bash", "-c", script], cwd=where, env=dict(cls.env, **env),
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                                start_new_session=True)
        end = time.time() + 300
        while walk.poll() is None and time.time() < end and \
                (not boots.is_file() or len(boots.read_text().splitlines()) == before):
            time.sleep(0.5)
        if walk.poll() is None:
            os.killpg(walk.pid, signal.SIGKILL)
        said = walk.communicate()[0]
        started = boots.read_text().splitlines()[before:] if boots.is_file() else []
        return [json.loads(l) for l in started], said

    @classmethod
    def start_share(cls, where, share):
        return cls.until_a_boot(where, step("rows", "Walk share ${{ matrix.share }} of ${{ matrix.of }} "
                                                    "(${{ matrix.set }} rows)"),
                                SET="all", SHARE=str(share), OF=str(OF))

    @classmethod
    def start_wallet(cls, where):
        """The wallet walk on the fork of the fake anvil, until its install
        boot starts."""
        return cls.until_a_boot(where, step("wallet-fork", "Walk the wallet on a fork of mainnet"),
                                NOX_ANVIL=str(cls.bin / "anvil"))

    def lines(self, name):
        path = self.log / name
        return [json.loads(l) for l in path.read_text().splitlines()] if path.is_file() else []

    def test_the_models_drive_is_packed_and_the_image_stamped_on_the_link(self):
        self.assertEqual(self.after.returncode, 0, self.after.stdout + self.after.stderr)
        stamp = json.loads((self.built / "target/dev/test-image.json").read_text())
        self.assertEqual(stamp["models_drive"], "target/dev/tree/target/dev/models-test.img")
        self.assertTrue((self.built / stamp["models_drive"]).is_file())
        self.assertIn(HELD, stamp["not_made"])

    def test_the_pack_holds_the_stamp_the_image_and_both_drives(self):
        self.assertEqual(self.pack.returncode, 0, self.pack.stdout + self.pack.stderr)
        packed = self.tmp / "image-temp" / PACK
        listed = subprocess.run(["tar", "-tf", str(packed)], capture_output=True, text=True, check=False).stdout.split()
        self.assertEqual(sorted(listed), sorted([
            "target/dev/test-image.json", "target/dev/tree/target/release/standard-dev/nonos.img",
            "target/dev/tree/target/dev/pkg-rust.img", "target/dev/tree/target/dev/models-test.img"]))
        self.assertIn("path: ${{ runner.temp }}/" + PACK, WORKFLOW.read_text())

    def test_a_fresh_checkout_unpacks_files_not_a_link(self):
        self.assertEqual(self.unpack.returncode, 0, self.unpack.stderr)
        self.assertFalse((self.fresh / TREE).is_symlink())
        self.assertTrue((self.fresh / "target/dev/tree/target/release/standard-dev/nonos.img").is_file())

    def test_a_share_starts_its_boots_on_the_unpacked_files(self):
        boots, said = self.share
        self.assertTrue(boots, said[-3000:])
        for boot in boots:
            self.assertTrue(boot.get("--image"), boot)
            for drive in ("--package-drive", "--model-drive"):
                self.assertNotEqual(boot.get(drive), False, boot)

    def test_the_tier_row_boots_with_the_unpacked_models_drive(self):
        boots, said = self.models_row
        self.assertEqual(len(boots), 1, said[-3000:])
        self.assertIs(boots[0].get("--model-drive"), True, boots)

    def test_the_wallet_walk_forks_holds_the_fork_to_its_pool_and_installs(self):
        boots, said = self.wallet
        self.assertEqual(len(boots), 1, said[-3000:])
        self.assertTrue(boots[0]["--image"], boots[0])
        self.assertIn("--install-target", boots[0]["argv"])
        anvil = self.lines("anvil.jsonl")
        self.assertEqual(len(anvil), 1, said[-3000:])
        self.assertIn("--fork-url", anvil[0])
        # At the block of the depth 26 pool, and no devnet set laid on it.
        self.assertEqual(anvil[0][anvil[0].index("--fork-block-number") + 1], "26627896")
        self.assertFalse((self.log / "devnet.log").exists())

    def test_each_pair_reads_its_steps_and_reaches_the_rig(self):
        for pid, walked in zip(self.pair_ids, self.rig):
            self.assertIn(f"== {pid}: fail: <urlopen error", walked.stdout, pid)

    def test_the_row_of_the_unmade_app_image_is_said_not_run(self):
        out = self.fresh / f"target/rows/all-share-{self.share_no}/results.jsonl"
        records = {r["row"]: r for r in map(json.loads, out.read_text().splitlines())}
        self.assertEqual(records[HELD_ROW]["status"], "not run", records)
        self.assertIn(HELD, records[HELD_ROW]["reason"])

    def test_each_pair_starts_its_walk_on_the_unpacked_image(self):
        walked = self.lines("pairs.jsonl")
        self.assertEqual(len(walked), len(self.pair_ids), [p.stderr[-500:] for p in self.pairs])
        for w in walked:
            self.assertTrue(w["image"] and w["steps"], w)


if __name__ == "__main__":
    unittest.main()
