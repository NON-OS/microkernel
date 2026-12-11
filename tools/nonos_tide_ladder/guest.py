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
"""llama.cpp side of R4 in a Linux KVM guest, like for like with the NONOS
guest: the same QEMU, accelerator and CPU model (nonos_qemu.machine), the
the memory of the class as the RAM of the guest, as many vCPUs as the NONOS boot and as
many threads, and the GGUF parts of the model on raw virtio disks read with
O_DIRECT (cache=none), as the NONOS data disk of R4 is, so neither side model
bytes sit in the page cache of the host beyond the 16 GB of the guest. A host process cannot be held to 16 GB with a 42.5
GB model mapped (RLIMIT_AS refuses the mapping); a guest can, and both
sides then pay the same virtualisation cost.

The guest is tools/nix/llama-guest.nix: its init runs the job written here
to the first virtio disk, which prints the JSON of llama-bench and
the JSONL of llama-batched-bench between markers on the serial console."""

import os
import shlex
import subprocess

from nonos_qemu import machine

from . import batched, llama

BEGIN, END = "=== llama-guest {} begin ===", "=== llama-guest {} end ==="
MODELS = "/m"


def disk(i):
    """The name of the guest for virtio disk i: the job is vda, part i is vd(b+i)."""
    return "/dev/vd" + chr(ord("b") + i)


def job(parts, bench, many):
    """The shell script of the guest: each part linked under its own name, so a
    split model finds its next part, then each command between markers,
    its standard error after them."""
    lines = ["set -u", f"mkdir -p {MODELS}"]
    lines += [f"ln -s {disk(i)} {MODELS}/{shlex.quote(p)}" for i, p in enumerate(parts)]
    for tag, argv in (("bench", bench), ("batched", many)):
        lines += [f"echo '{BEGIN.format(tag)}'",
                  f"{shlex.join(argv)} 2>/tmp/{tag}.err; rc=$?",
                  f"echo '{END.format(tag)}'",
                  f"echo \"{tag} rc=$rc\"",
                  f"tail -n 40 /tmp/{tag}.err | sed 's/^/{tag} stderr: /'"]
    return "\n".join(lines) + "\n"


def image(text, path):
    """The job as a raw disk: its bytes, NUL-padded to whole sectors."""
    data = text.encode()
    with open(path, "wb") as f:
        f.write(data + b"\0" * (-len(data) % 512 or 512))


def section(serial, tag):
    """What the guest printed between `tag` markers, or None."""
    begin, end = BEGIN.format(tag), END.format(tag)
    if begin not in serial or end not in serial:
        return None
    return serial.split(begin, 1)[1].split(end, 1)[0].strip("\r\n")


def argv(guest, mem, smp, job_img, parts, serial):
    """The arguments of QEMU: the guest kernel and initrd, the job, the parts."""
    drives = []
    for i, path in enumerate([job_img, *parts]):
        drives += ["-drive", f"file={path},if=none,id=vd{i},format=raw,readonly=on,cache=none",
                   "-device", f"virtio-blk-pci,drive=vd{i}"]
    return [os.path.join(guest, "bin", "qemu-system-x86_64"), "-machine", "q35", "-m", mem,
            "-smp", str(smp), *machine.accel(),
            "-kernel", os.path.join(guest, "bzImage"), "-initrd", os.path.join(guest, "initrd"),
            "-append", "console=ttyS0 loglevel=1 panic=-1", *drives,
            "-display", "none", "-serial", f"file:{serial}", "-no-reboot"]


def run(cls, mem, parts, guest, smp, reps, out, timeout):
    """Boots the guest once on `cls` one member: ([llama-bench row],
    [llama-batched-bench row]) as llama.run and batched.run give them."""
    name, _, agents, members = cls
    tier = members[0][0]
    path = os.path.join(MODELS, os.path.basename(parts[0]))
    bench = llama.command("llama-bench", path, smp, reps)
    many = batched.command("llama-batched-bench", path, smp, agents)
    where = os.path.join(out, name)
    os.makedirs(where, exist_ok=True)
    job_img, serial = (os.path.join(where, f) for f in ("llama-guest-job.img", "llama-guest.log"))
    image(job([os.path.basename(p) for p in parts], bench, many), job_img)
    args = argv(guest, mem, smp, job_img, parts, serial)
    print(f"nonos_tide_ladder: llama.cpp guest {name} {tier}: {shlex.join(args)}", flush=True)
    try:
        rc = subprocess.run(args, timeout=timeout).returncode
    except subprocess.TimeoutExpired:
        rc = "timed out"
    text = open(serial, errors="replace").read() if os.path.exists(serial) else ""
    cap = f"KVM guest, {mem} RAM, {smp} vCPUs, model disks cache=none (O_DIRECT)"
    found = []
    for tag, parse, bad in (("bench", llama.parse, (ValueError, KeyError, StopIteration)),
                            ("batched", batched.parse, (ValueError, KeyError, ZeroDivisionError))):
        got = section(text, tag)
        try:
            result = parse(got) if got is not None else f"no {tag} output (rc {rc})"
        except bad:
            result = f"{tag} failed, see {serial}"
        found.append((name, tier, result, cap) + ((None,) if tag == "bench" else ()))
    return [found[0]], [found[1]]
