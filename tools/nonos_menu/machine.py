# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What the pages know of the machine and of the tree beside the choice: what
each target needs (nonos_need and nonos_doctor), what the kernel refuses, and
which image the last build made. The slow parts are read by a thread, so that
the menu opens at once; a test hands in a made-up Machine instead."""

import os
import shlex
import signal
import subprocess
import threading
from dataclasses import dataclass, field

import nonos_need as need
from nonos_config.verdict import refused
from nonos_doctor import FLAKE, judge, machine_lines
from nonos_need.install import install_nix
from nonos_own_image import guards

from .devices import devices
from .disks import written
from .record import proof

# Targets that need what another one needs, for which nonos_need answers.
AS = {"selftest-capsule": "selftest", "selftest-attest": "selftest", "selftest-linux": "selftest",
      "boot-install": "boot", "boot-installed": "boot"}


@dataclass
class Machine:
    lines: list = field(default_factory=list)      # [(ok, note or no; what)]
    targets: dict = field(default_factory=dict)    # {target: {state, lacks, first, notes}}
    flake: object = None                           # None while nix is still asked
    said: str = ""                                 # what nix said against it
    built: str = ""                                # the sha256 of the choice of the last own image
    read: bool = False
    install: tuple = ((), "")                      # the command that installs Nix here, and why this one
    devices: object = None                         # [Device] of this computer, None where it lists none

    def state(self, target):
        """yes, first, no, or "" while it is not known."""
        return self.targets.get(AS.get(target, target), {}).get("state", "")

    def says(self, target):
        """What stands in the way of a target, then what to know."""
        t = self.targets.get(AS.get(target, target), {})
        return t.get("lacks", []) + t.get("first", []) + t.get("notes", [])

    def lacking(self, target):
        """How many lines of says() are about this computer itself."""
        return len(self.targets.get(AS.get(target, target), {}).get("lacks", []))


def number(name):
    text = os.environ.get(name, "")
    return int(text) if text.isdigit() else None


class Reader:
    """Reads the machine again on ask(), and calls wake() at each step."""

    def __init__(self, root, config_path, wake, cat=None, nix=None, ask_flake=True):
        self.root, self.config, self.wake, self.cat = root, config_path, wake, cat
        self.nix = nix or os.environ.get("NIX") or "nix"
        self.ask_flake = ask_flake
        self.now, self.sites = Machine(), None
        self.process, self.closed, self.thread, self.again = None, False, None, False

    def ask(self):
        """Read the machine again; the flake is asked once it answered."""
        self.again = True
        if self.thread is None or not self.thread.is_alive():
            self.thread = threading.Thread(target=self._read, daemon=True)
            self.thread.start()

    def _read(self):
        while self.again and not self.closed:
            self.again = False
            flake, said = self.now.flake, self.now.said
            f = need.gather(self.root, self.config, os.environ.get("KVM_DEV") or "/dev/kvm", self.nix)
            self._tell(f, flake, said)
            if self.sites is None:
                self.sites = guards.sites(self.root)
                self.wake()
            if f.nix and self.ask_flake and not flake and not self.closed:
                flake, said = self._flake()
                self._tell(f, flake, said)

    def _tell(self, f, flake, said):
        kvm, gate = os.environ.get("KVM_DEV") or "/dev/kvm", number("NONOS_GATE_MIN_FREE_GB")
        kw = dict(config_name=os.path.basename(self.config), kvm_dev=kvm, least_gb=number("NONOS_MIN_FREE_GB"),
                  min_free_gb=need.GATE_FREE_GB if gate is None else gate)
        lines = machine_lines(f, flake is not False, {})
        if f.nix and flake is None:
            lines = [(level, "asking nix to read the flake") if what == "nix reads the flake" else (level, what)
                     for level, what in lines]
        targets = {t: judge(t, f, flake is not False, **kw) for t in need.TARGETS}
        if targets["usb"]["state"] == "first" and written(self.root):
            targets["usb"].update(state="yes", first=[])        # the menu asks which image
        self.now = Machine(lines, targets, flake, said,
                           proof(self.root).get("config_sha256", ""), True, install_nix(f), devices(self.root, self.cat) if self.cat else None)
        self.wake()

    def _flake(self):
        """Whether nix reads the flake, as tools/nonos_doctor asks it."""
        cmd = f"{self.nix} --extra-experimental-features 'nix-command flakes' flake metadata ."
        try:
            self.process = subprocess.Popen(shlex.split(cmd), cwd=self.root, stdin=subprocess.DEVNULL, text=True,
                                            stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, start_new_session=True)
            said = self.process.communicate()[1].strip()
            return self.process.returncode == 0, "" if self.process.returncode == 0 else said or FLAKE
        except OSError as e:
            return False, str(e)

    def close(self):
        """Stop asking; the menu is ending."""
        self.closed = True
        if self.process and self.process.poll() is None:
            try:
                os.killpg(self.process.pid, signal.SIGTERM)
            except OSError:
                pass

    def refused(self, choice, cat):
        """The lines the kernel refuses `choice` with; None while its rules are
        still being read."""
        return None if self.sites is None else refused(self.root, choice, cat, self.sites)
