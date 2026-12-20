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
"""Build one profile and keep what the report reads: the dep-info, the
symbols and the DWARF of the kernel as linked.

The linker script of the tree throws `.debug*` away, and `build.rs` names it
by path, so the tree is never edited. rustc is asked to keep its objects
(`-Csave-temps`) and print the link it runs (`--print=link-args`); the link
is run again against a copy of the script, in the output directory, that
keeps the debug sections. The flags go in through `--config`, which adds to
the rustflags `.cargo/config.toml` sets, where `RUSTFLAGS` would replace
them. The copy differs from the shipped kernel only in sections nothing
loads, and `same_text` refuses a measurement whose code is not the code
cargo linked. The build is the dev profile, `[optimized + debuginfo]`,
since a release link needs the signing key."""

import os
import shlex
import subprocess
import sys
from pathlib import Path

from . import profiles

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "ratchets"))
from ring0 import newest_depinfo  # noqa: E402

STD = ["-Zbuild-std=core,alloc", "-Zbuild-std-features=compiler-builtins-mem"]
KEEP = '["-Csave-temps","--print=link-args"]'


def build(root, profile, out, jobs):
    name, target, features = profiles.resolve(root, profile)
    triple = Path(target).stem
    env = {k: v for k, v in os.environ.items() if k not in ("RUSTFLAGS", "NONOS_SIGNING_KEY")}
    env["CARGO_TARGET_DIR"] = str(out / "target")
    cmd = ["cargo", "build", "--locked", f"-j{jobs}", "--target", target, *STD,
           "--config", f"target.{triple}.rustflags={KEEP}",
           "--no-default-features", "--features", features]
    # A build with nothing to do links nothing and prints no link; without
    # the linked kernel cargo runs the final link, and only that, again.
    built = out / "target" / triple / "debug"
    for exe in [built / "nonos-kernel", *(built / "deps").glob("nonos_kernel-*")]:
        if exe.is_file() and not exe.suffix:
            exe.unlink()
    log = out / "build.log"
    with open(log, "w") as f:
        done = subprocess.run(cmd, cwd=root, env=env, stdout=f, stderr=subprocess.STDOUT)
    if done.returncode:
        raise SystemExit(f"{name}: cargo build failed, see {log}")
    return triple, log.read_text()


def link_line(log, root):
    """The kernel's own link: the one line that hands the tree's script to
    the linker."""
    script = f"--script={root}/linker"
    found = [l for l in log.splitlines() if script in l]
    if len(found) != 1:
        raise SystemExit(f"expected one kernel link in the build log, found {len(found)}")
    return shlex.split(found[0])


def relink(words, out):
    env = dict(os.environ)
    while words and "=" in words[0] and not words[0].startswith("-"):
        k, v = words.pop(0).split("=", 1)
        env[k] = v
    linked = None
    for i, w in enumerate(words):
        if w.startswith("--script="):
            shipped = Path(w.split("=", 1)[1])
            kept = out / f"{shipped.stem}-debug.ld"
            kept.write_text("".join(
                l for l in shipped.read_text().splitlines(True) if "*(.debug*)" not in l))
            words[i] = f"--script={kept}"
        elif w == "-o":
            linked = Path(words[i + 1])
            words[i + 1] = str(out / "kernel.elf")
    subprocess.run(words, env=env, check=True)
    return linked


def text_of(elf, out):
    dst = out / f"{elf.name}.text"
    subprocess.run(["llvm-objcopy", "-O", "binary", "--only-section=.text", str(elf), str(dst)],
                   check=True)
    return dst.read_bytes()


def same_text(linked, out):
    ok = text_of(linked, out) == text_of(out / "kernel.elf", out)
    for p in out.glob("*.text"):
        p.unlink()
    if not ok:
        raise SystemExit(f"the debug link's .text differs from {linked}")


def dumps(out, triple):
    elf = str(out / "kernel.elf")
    nm = os.environ.get("NM", "llvm-nm")
    run = lambda cmd, dst: (out / dst).write_text(
        subprocess.run(cmd, check=True, capture_output=True, text=True).stdout)
    run([nm, "-S", "-C", "--defined-only", elf], "nm.txt")
    run(["llvm-dwarfdump", "--debug-line", elf], "lines.txt")
    run(["llvm-dwarfdump", "--debug-info", "--recurse-depth=0", elf], "units.txt")
    run(["llvm-readelf", "-S", "-W", elf], "sections.txt")
    lib = newest_depinfo(out / "target" / triple / "debug" / "deps")
    if lib is None:
        raise SystemExit("the build left no dep-info for the kernel library")
    (out / "kernel.d").write_text(lib.read_text())


def measure(root, profile, out, jobs=2):
    root, out = root.resolve(), out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    triple, log = build(root, profile, out, jobs)
    linked = relink(link_line(log, root), out)
    same_text(linked, out)
    dumps(out, triple)
    (out / "profile").write_text(profile[0] + "\n")
