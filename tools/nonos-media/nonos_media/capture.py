# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""A master take: one scene of steps on a booted image, filmed lossless at
a fixed rate, with the frame each step began on.

The path, and why: QEMU shows the guest full screen in a GTK window on an
Xvfb display of exactly the master raster (1920x1080 or 3840x2160), the
guest given the same raster (nonos-qemu --size), so a guest pixel is a
screen pixel with no scaling. The guest GPU is virtio-gpu, which pushes
each frame it draws to QEMU (no polled framebuffer, so no 30 Hz refresh
cap). ffmpeg grabs the display with x11grab on a 60 Hz clock and encodes
lossless (presets.capture), then the take is transcoded to the FFV1 master
and both are compared frame by frame (framemd5), so the master is the
grab, bit for bit. The 60 Hz grid starts a period before the first grabbed
frame (presets.CLOCK), since x11grab is only ever late against it. The
grab runs SETTLE seconds before the guest starts, and the take begins on
a marked frame after that (settled): what ffmpeg counted by then is the
start of the grab, not the take, and is cut from the master. A take passes only when ffmpeg reports no frame dropped
and none duplicated: a host that fell behind its clock fails the take, it
is not papered over. QMP screendump stepping cannot hold 60 frames a
second at 4K (a 33 MB dump each), and a VNC recording is lossy and paced
by its client, so neither is used for motion; screendump stays the source
of stills (shot: steps) and of poster frames.

Nothing but the guest is on that display: no window manager, no host
desktop, no pointer (draw_mouse 0; the guest draws its own). The serial
log goes to a file, never to the screen.

With a companion (companion.py), a second display with a browser is
filmed beside the guest on the same clock, for a check made from outside.

Each step is logged with the frame it began on (marks.tsv), so an edit
names its in and out points by step (edl.py: `@city+30`) and a take of the
same scene on the same image lines up with the last one."""

import contextlib
import hashlib
import json
import math
import re
import subprocess
import sys
import time
from pathlib import Path

from . import companion, presets, typist

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "tools"))
sys.path.insert(0, str(ROOT / "userland/capsule_install/e2e"))

RASTERS = {"1080p60": (1920, 1080), "2160p60": (3840, 2160)}
FPS = 60
SETTLE = 2


def grab_cmd(display, size, out, progress):
    w, h = size
    return ["ffmpeg", "-hide_banner", "-nostats", "-y", "-progress", str(progress),
            "-f", "x11grab", "-framerate", str(FPS), "-video_size", f"{w}x{h}", "-draw_mouse", "0",
            "-thread_queue_size", "4096", "-i", f":{display}",
            *presets.capture(FPS), *presets.CLOCK, *presets.STRIP, str(out)]


def counters(progress_text):
    """The last frame, dup_frames and drop_frames ffmpeg reported."""
    last = {}
    for k, v in re.findall(r"^(frame|dup_frames|drop_frames)=(\d+)$", progress_text, re.M):
        last[k] = int(v)
    return last.get("frame", 0), last.get("dup_frames", 0), last.get("drop_frames", 0)


def done_blocks(progress_text):
    """The progress text up to its last whole block: ffmpeg writes a block
    a line at a time, and a block cut short would give a frame count with
    the counters of the block before."""
    head, sep, _ = progress_text.rpartition("\nprogress=")
    return head + sep if sep else ""


def settled(progress, seconds=SETTLE, timeout=60):
    """Wait until the grab writing `progress` has run `seconds`, then mark
    the take's start: (first, dup, drop), the frame the take begins on and
    the counters it is judged from. ffmpeg counts a repeat when it decides
    it, a few frames before the encoder writes that frame, so the counters
    read at frame F can hold a repeat of a frame just after F, never one a
    second on; the take begins a second after F, and any repeat ffmpeg
    counts after F fails the take, even one before its first frame."""
    end = time.time() + timeout
    while time.time() < end:
        text = done_blocks(progress.read_text() if progress.exists() else "")
        frames, dup, drop = counters(text)
        if frames >= seconds * FPS:
            return frames + FPS, dup, drop
        time.sleep(0.1)
    raise RuntimeError(f"capture: the grab did not run {seconds} s in {timeout} s ({progress})")


def whole(progress_text, mark=(0, 0, 0)):
    """Whether a take kept its clock: frames written from the marked one
    on, none dropped or duplicated after the mark. (passed, why)."""
    frames, dup, drop = counters(progress_text)
    first, dup0, drop0 = mark
    frames, dup, drop = frames - first, dup - dup0, drop - drop0
    if frames <= 0:
        return False, "no frames"
    if dup or drop:
        return False, f"{dup} frames duplicated, {drop} dropped of {frames}: the host fell behind"
    return True, f"{frames} frames, none dropped or duplicated"


# What the build host keeps free whatever is filmed, in GB: its store starts
# to collect below that.
KEEP_GB = 150
# The most a take writes, its lossless grab and its master side by side: a
# megabyte a frame at 1080p60 for a quarter of an hour, four times the
# pixels at 2160p60.
TAKE_GB = {"1080p60": 60, "2160p60": 240}


def free_gb(raster, minutes=15):
    """The free space a take of `minutes` at `raster` needs before it
    starts, in GB."""
    return KEEP_GB + math.ceil(TAKE_GB[raster] * minutes / 15)


def qemu_args(size, extra=()):
    """The guest at the master raster, with an absolute pointer for abs:
    steps."""
    w, h = size
    return ["--size", f"{w}x{h}", "--lane", "usb-tablet", *extra]


class Marks:
    """marks.tsv: each step, the frame it began on, and its text."""

    def __init__(self, path, started, first=0):
        self.path, self.started, self.first = Path(path), started, first
        self.path.write_text("frame\tstep\n", encoding="utf-8")

    def note(self, step):
        frame = round((time.time() - self.started) * FPS) - self.first
        with open(self.path, "a", encoding="utf-8") as f:
            f.write(f"{frame}\t{step}\n")
        return frame


def read_marks(path):
    """marks.tsv as a list of (frame, step)."""
    rows = Path(path).read_text(encoding="utf-8").splitlines()[1:]
    return [(int(a), b) for a, b in (r.split("\t", 1) for r in rows if r)]


def sha256(path, block=1 << 22):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for b in iter(lambda: f.read(block), b""):
            h.update(b)
    return h.hexdigest()


def framemd5(path):
    out = subprocess.run(["ffmpeg", "-v", "error", "-i", str(path), "-map", "0:v", "-f", "framemd5",
                          "-pix_fmt", "bgr24", "-"], capture_output=True, text=True, check=True).stdout
    return [l.rsplit(",", 1)[-1].strip() for l in out.splitlines() if l and not l.startswith("#")]


def to_master(grab, master, first=0):
    """The grab from frame `first` on, transcoded to the FFV1 master, then
    checked frame for frame."""
    trim = ["-vf", f"trim=start_frame={first},setpts=PTS-STARTPTS"] if first else []
    subprocess.run(["ffmpeg", "-v", "error", "-y", "-i", str(grab), "-map", "0:v", *trim, *presets.master(),
                    *presets.STRIP, str(master)], check=True)
    a, b = framemd5(grab)[first:], framemd5(master)
    if a != b:
        raise RuntimeError(f"capture: the master differs from the grab ({len(a)} against {len(b)} frames)")
    return len(b)


def serial_step(s, serial):
    """`line:TEXT[:SECS]` waits for a serial line that is TEXT exactly, not
    a line that merely starts with it (an install says "installing" first,
    and "installed but unvouched" when it is refused); `absent:TEXT` fails
    when any serial line holds TEXT. None for any other step."""
    kind, _, arg = s.partition(":")
    if kind == "absent":
        with open(serial, errors="replace") as f:
            hit = arg in f.read()
        print(f"  absent {arg!r}: {'PRESENT' if hit else 'absent'}", flush=True)
        return not hit
    if kind != "line":
        return None
    timed = arg.rsplit(":", 1)[-1].isdigit()
    text, _, secs = arg.rpartition(":") if timed else (arg, "", "600")
    end = time.time() + float(secs)
    while time.time() < end:
        with open(serial, errors="replace") as f:
            if any(l.strip() == text for l in f.read().splitlines()):
                print(f"  line {text!r}: seen", flush=True)
                return True
        time.sleep(0.5)
    print(f"  line {text!r}: NOT SEEN", flush=True)
    return False


def aarch64_serial(kernel, serial, qmp):
    """The aarch64 kernel under QEMU (virt, TCG), its serial console shown
    in the QEMU window as text and logged to `serial`: the real serial
    boot, for a machine with no aarch64 display image yet. Emulated, and
    filmed as such."""
    return ["qemu-system-aarch64", "-M", "virt,gic-version=3", "-cpu", "max", "-m", "2048",
            "-device", "virtio-rng-pci", "-kernel", str(kernel),
            "-display", "gtk,zoom-to-fit=on,full-screen=on,show-menubar=off",
            "-chardev", f"vc,id=con,logfile={serial}", "-serial", "chardev:con",
            "-qmp", f"unix:{qmp},server=on,wait=off"]


def vm(disk, serial, qmp, size, smp=4, mem="8G"):
    """A prepared VM disk (a Kali qcow2, say) under KVM, its display a
    virtio GPU at the master raster, shown full screen; run as a snapshot,
    so every take starts from the same disk and writes nothing back."""
    w, h = size
    return ["qemu-system-x86_64", "-enable-kvm", "-cpu", "host", "-smp", str(smp), "-m", mem,
            "-drive", f"file={disk},if=virtio,snapshot=on", "-device", f"virtio-vga,xres={w},yres={h}",
            "-display", "gtk,zoom-to-fit=on,full-screen=on,show-menubar=off",
            "-serial", f"file:{serial}", "-device", "virtio-rng-pci",
            "-nic", "user,model=virtio-net-pci,restrict=on",
            "-qmp", f"unix:{qmp},server=on,wait=off"]


MACHINES = ("x86_64", "aarch64-serial", "vm")


def take(image, steps, out, raster="1080p60", extra=(), scene="", command="", machine_kind="x86_64",
         with_companion=False):
    """Boot `image`, film `steps`, write the master and take.json to `out`.
    True when every step happened and the take kept its clock."""
    from nonos_drive import fill, machine, record
    from nonos_drive.step import run
    from qmp import Qmp

    size = RASTERS[raster]
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    serial = out / "serial.log"
    serial.write_text("")
    qmp_path = ROOT / "target/qemu/qmp.sock"
    qmp_path.unlink(missing_ok=True)
    record.WIDTH, record.HEIGHT = size
    record.SIZE = f"{size[0]}x{size[1]}"
    display, xvfb = record.xvfb(open(out / "xvfb.log", "w"))
    filler = fill.Filler(display, *size).start()
    grab, progress = out / "grab.mkv", out / "grab.progress"
    ff = subprocess.Popen(grab_cmd(display, size, grab, progress), stdin=subprocess.PIPE,
                          stdout=open(out / "ffmpeg.log", "w"), stderr=subprocess.STDOUT)
    started = time.time()
    comp = companion.Companion(out, size, FPS).start() if with_companion else None
    try:
        mark = settled(progress)
        cmark = settled(out / "companion.progress") if comp is not None else None
    except BaseException:
        record.stop(ff)
        if comp is not None:
            comp.stop()
        filler.stop()
        record.stop(xvfb)
        raise
    marks = Marks(out / "marks.tsv", started, mark[0])
    # The typing of a scene is seeded by its steps: the same scene types the
    # same way on every take.
    steps_seed = int(hashlib.sha256("\n".join(steps).encode()).hexdigest()[:12], 16)
    if machine_kind in ("aarch64-serial", "vm"):
        qmp_path.parent.mkdir(parents=True, exist_ok=True)
        cmd = aarch64_serial(image, serial, qmp_path) if machine_kind != "vm" else vm(image, serial, qmp_path, size)
        qemu = subprocess.Popen(cmd, cwd=ROOT, stdout=open(out / "qemu.log", "w"), stderr=subprocess.STDOUT,
                                env=record.display_env(display))
    else:
        qemu = machine.start(ROOT, image, out, serial, qemu_args(size, extra), display)
    ok = False
    try:
        q = Qmp(str(qmp_path), wait=600)
        ok = True
        for s in steps:
            marks.note(s)
            done = companion.step(s, comp, q, out)
            if done is None:
                done = typist.step(s, q, out, seed=steps_seed)
            if done is None:
                done = serial_step(s, serial)
            if done is None:
                done = run(q, s, out, str(serial))
            if not done:
                ok = False
                break
        marks.note("end")
        with contextlib.suppress(OSError):
            ff.stdin.write(b"q")
            ff.stdin.close()
        ff.wait(timeout=600)
        q.quit()
    finally:
        record.stop(ff)
        if comp is not None:
            comp.stop()
        machine.stop(qemu)
        filler.stop()
        record.stop(xvfb)
    kept, why = whole(progress.read_text() if progress.exists() else "", mark)
    side = {}
    if comp is not None:
        cprog = out / "companion.progress"
        ckept, cwhy = whole(cprog.read_text() if cprog.exists() else "", cmark)
        kept, why = kept and ckept, f"{why}; companion: {cwhy}"
        if kept and ok:
            side = {"companion_frames": to_master(out / "companion-grab.mkv", out / "companion.mkv", cmark[0]),
                    "companion_sha256": sha256(out / "companion.mkv"),
                    "companion_offset": round((comp.started - started) * FPS) + cmark[0] - mark[0]}
            (out / "companion-grab.mkv").unlink()
    frames = to_master(grab, out / "master.mkv", mark[0]) if kept and ok else 0
    commit = subprocess.run(["git", "-C", str(ROOT), "rev-parse", "HEAD"], capture_output=True,
                            text=True).stdout.strip()
    dirty = bool(subprocess.run(["git", "-C", str(ROOT), "status", "--porcelain", "--untracked-files=no"],
                                capture_output=True, text=True).stdout.strip())
    steps_hash = hashlib.sha256("\n".join(steps).encode()).hexdigest()
    info = {"commit": commit, "tree_dirty": dirty, "scene": scene, "steps_sha256": steps_hash,
            "command": command, "measure_command": command, "raster": raster, "machine": machine_kind,
            "fps": FPS, "steps_done": ok, "clock": why, "frames": frames, "settle_frames": mark[0],
            "image_sha256": sha256(image), "master_sha256": sha256(out / "master.mkv") if frames else None,
            "serial_sha256": sha256(serial), **side}
    (out / "take.json").write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")
    if frames:
        grab.unlink()
    return ok and kept
