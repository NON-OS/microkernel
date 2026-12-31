# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""The take clock: a grab goes through presets.CLOCK, a frame that comes a
little late (as x11grab's do) is not repeated, and a frame that comes too
late, or a stall, is still counted and fails the take. A take starts on a
marked frame after the grab settles: what ffmpeg counted before the mark
is cut from the master, and a repeat or a drop after it fails the take."""

import shutil
import subprocess
import tempfile
import threading
import time
import unittest
from pathlib import Path

from . import capture, presets

FPS = capture.FPS


def counted(late_periods, clock=True):
    """dup and drop for two seconds of 60 Hz frames run through the take's
    clock, every frame from frame 40 on `late_periods` late, the way
    x11grab stamps a frame it grabbed late."""
    late = round(late_periods * 6000 / FPS)
    stamp = f"settb=1/6000,setpts=PTS+if(gte(N\\,40)\\,{late}\\,0)"
    if clock:
        i = presets.CLOCK.index("-vf")
        args = [*presets.CLOCK[:i], "-vf", f"{stamp},{presets.CLOCK[i + 1]}", *presets.CLOCK[i + 2:]]
    else:
        args = ["-vf", stamp, "-fps_mode", "cfr"]
    with tempfile.TemporaryDirectory() as tmp:
        progress = Path(tmp) / "progress"
        subprocess.run(["ffmpeg", "-v", "error", "-nostats", "-y", "-progress", str(progress), "-f", "lavfi",
                        "-i", f"testsrc=size=64x36:rate={FPS}:duration=2", *args, "-f", "null", "-"],
                       check=True)
        text = progress.read_text()
    return capture.counters(text), capture.whole(text)


def block(frame, dup=0, drop=0, end="continue"):
    return (f"frame={frame}\nfps=60.00\nout_time=00:00:00.000000\ndup_frames={dup}\n"
            f"drop_frames={drop}\nspeed=1x\nprogress={end}\n")


class MarkTest(unittest.TestCase):
    def test_a_repeat_in_the_settle_does_not_fail_the_take(self):
        text = block(49, dup=1) + block(139, dup=1) + block(3600 + 139 + FPS, dup=1, end="end")
        kept, why = capture.whole(text, (139 + FPS, 1, 0))
        self.assertTrue(kept, why)
        self.assertEqual(why, "3600 frames, none dropped or duplicated")

    def test_a_repeat_after_the_mark_fails_the_take(self):
        text = block(139, dup=1) + block(3799, dup=2, end="end")
        self.assertEqual(capture.whole(text, (199, 1, 0)),
                         (False, "1 frames duplicated, 0 dropped of 3600: the host fell behind"))

    def test_a_drop_after_the_mark_fails_the_take(self):
        text = block(139) + block(3799, drop=1, end="end")
        self.assertFalse(capture.whole(text, (199, 0, 0))[0])

    def test_without_a_mark_every_repeat_counts(self):
        text = block(49, dup=1) + block(3600, dup=1, end="end")
        self.assertFalse(capture.whole(text)[0])

    def test_a_take_that_never_passed_its_mark_has_no_frames(self):
        self.assertEqual(capture.whole(block(150, end="end"), (199, 0, 0)), (False, "no frames"))

    def test_a_block_cut_short_is_not_read(self):
        # ffmpeg had written frame= of the next block but not its counters.
        text = block(139, dup=1) + "frame=169\nfps=60.00\n"
        self.assertEqual(capture.counters(capture.done_blocks(text)), (139, 1, 0))
        self.assertEqual(capture.done_blocks("frame=18\nfps=0.00\n"), "")

    def test_settled_marks_a_second_after_the_settle(self):
        with tempfile.TemporaryDirectory() as tmp:
            progress = Path(tmp) / "grab.progress"
            progress.write_text(block(49, dup=1))

            def grab_on():
                time.sleep(0.3)
                progress.write_text(block(49, dup=1) + block(139, dup=1, drop=0) + "frame=169\n")

            t = threading.Thread(target=grab_on)
            t.start()
            mark = capture.settled(progress, seconds=2, timeout=10)
            t.join()
        self.assertEqual(mark, (139 + FPS, 1, 0))

    def test_settled_gives_up_on_a_grab_that_does_not_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(RuntimeError):
                capture.settled(Path(tmp) / "grab.progress", seconds=2, timeout=0.3)

    def test_marks_count_from_the_first_frame(self):
        with tempfile.TemporaryDirectory() as tmp:
            marks = capture.Marks(Path(tmp) / "marks.tsv", time.time() - 4, first=180)
            frame = marks.note("key:ret")
            self.assertTrue(FPS - 2 <= frame <= FPS + 2, frame)
            self.assertEqual(capture.read_marks(Path(tmp) / "marks.tsv"), [(frame, "key:ret")])


@unittest.skipUnless(shutil.which("ffmpeg"), "ffmpeg")
class RoomTest(unittest.TestCase):
    def test_a_take_leaves_the_host_what_it_keeps_free(self):
        for raster, written in capture.TAKE_GB.items():
            self.assertEqual(capture.free_gb(raster) - written, capture.KEEP_GB)
        self.assertEqual(capture.free_gb("1080p60", 1) - capture.KEEP_GB, capture.TAKE_GB["1080p60"] / 15)
        self.assertEqual(capture.TAKE_GB["2160p60"], 4 * capture.TAKE_GB["1080p60"])

    def test_every_raster_has_its_room(self):
        self.assertEqual(set(capture.TAKE_GB), set(capture.RASTERS))


class MasterTest(unittest.TestCase):
    def test_master_starts_on_the_marked_frame(self):
        with tempfile.TemporaryDirectory() as tmp:
            grab, master = Path(tmp) / "grab.mkv", Path(tmp) / "master.mkv"
            subprocess.run(["ffmpeg", "-v", "error", "-y", "-f", "lavfi", "-i",
                            f"testsrc=size=64x36:rate={FPS}:duration=1", *presets.capture(FPS), str(grab)],
                           check=True)
            self.assertEqual(capture.to_master(grab, master, first=25), FPS - 25)
            self.assertEqual(capture.framemd5(master), capture.framemd5(grab)[25:])
            self.assertEqual(capture.to_master(grab, master), FPS)


class GrabCommandTest(unittest.TestCase):
    def test_grab_runs_through_the_clock(self):
        cmd = capture.grab_cmd(99, capture.RASTERS["1080p60"], "grab.mkv", "grab.progress")
        i = cmd.index("-vf")
        self.assertEqual(cmd[i:i + len(presets.CLOCK)], presets.CLOCK)
        self.assertLess(cmd.index("-i"), i)
        self.assertEqual(cmd[-1], "grab.mkv")
        self.assertEqual(cmd.count("-fps_mode"), 1)


@unittest.skipUnless(shutil.which("ffmpeg"), "ffmpeg")
class ClockTest(unittest.TestCase):
    def test_on_time_passes(self):
        (frames, dup, drop), (kept, _) = counted(0)
        self.assertEqual((frames, dup, drop, kept), (120, 0, 0, True))

    def test_stock_grid_repeats_a_frame_half_a_period_late(self):
        # The fault the clock removes: without it, ffmpeg repeats one frame.
        (_, dup, drop), (kept, _) = counted(0.6, clock=False)
        self.assertEqual((dup, drop, kept), (1, 0, False))

    def test_clock_takes_a_frame_half_a_period_late(self):
        (frames, dup, drop), (kept, _) = counted(0.6)
        self.assertEqual((frames, dup, drop, kept), (120, 0, 0, True))

    def test_clock_still_fails_a_frame_too_late(self):
        (_, dup, drop), (kept, why) = counted(1.6)
        self.assertGreater(dup + drop, 0)
        self.assertFalse(kept)
        self.assertIn("the host fell behind", why)


if __name__ == "__main__":
    unittest.main()
