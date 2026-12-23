# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""make image, run behind the menu: its output goes line by line into a file
and into the Steps the page shows. Stopping it, or leaving the menu, ends the
whole process group, and the next build takes up what is there."""

import os
import signal
import subprocess
import threading
import time

LOG = "target/make-image.log"
# What a make above this one says of itself; the targets start afresh.
MAKE_ENV = ("MAKEFLAGS", "MFLAGS", "MAKELEVEL", "MAKEOVERRIDES", "GNUMAKEFLAGS")
GRACE = 2               # seconds between asking a build to end and ending it


def environment():
    return {k: v for k, v in os.environ.items() if k not in MAKE_ENV}


class Builder:
    def __init__(self, words, root, steps, wake, path=LOG):
        self.steps, self.wake = steps, wake
        self.path = os.path.join(root, path)
        self.log = self.process = self.thread = None
        try:
            os.makedirs(os.path.dirname(self.path), exist_ok=True)
            self.log = open(self.path, "w", encoding="utf-8")
        except OSError:                 # a full disk: the build says so itself
            pass
        try:
            self.process = subprocess.Popen(words, cwd=root, env=environment(), stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                                            stderr=subprocess.STDOUT, start_new_session=True)
        except OSError as e:
            steps.feed(f"{words[0]}: {e.strerror}")
            steps.end(127)
            self._close()
            return
        self.thread = threading.Thread(target=self._read, daemon=True)
        self.thread.start()

    def _read(self):
        for raw in self.process.stdout:
            line = raw.decode("utf-8", "replace")
            self._write(line)
            self.steps.feed(line)
            self.wake()
        status = self.process.wait()
        self._close()
        self.steps.end(status if status >= 0 else 128 - status)
        self.wake()

    def _write(self, line):
        if self.log:
            try:
                self.log.write(line)
                self.log.flush()
            except OSError:
                self._close()

    def _close(self):
        log, self.log = self.log, None
        if log:
            try:
                log.close()
            except OSError:
                pass

    def stop(self):
        """Ask the build to end, and end it when it does not."""
        if self.process is None or self.process.poll() is not None:
            return
        self.steps.stopped = True
        for number in (signal.SIGINT, signal.SIGTERM, signal.SIGKILL):
            if self._gone(number):
                break
        self.thread.join(GRACE)

    def _gone(self, number):
        """Send a signal to the group; whether all of it ended in GRACE. A
        process in the background of a shell does not hear SIGINT."""
        limit = time.monotonic() + GRACE
        while True:
            try:
                os.killpg(self.process.pid, number)
            except OSError:
                return True
            number = 0
            self.process.poll()
            if time.monotonic() > limit:
                return False
            time.sleep(0.02)
