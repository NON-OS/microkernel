# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""A menu on the sample catalogue, a made-up machine and a file of its own,
for the tests and the golden screens."""

import os

import nonos_need as need
from nonos_config.choice import Choice
from nonos_config.file import render, write
from nonos_config.sample import catalogue
from nonos_doctor import judge, machine_lines

from .app import App
from .machine import Machine

CAT = catalogue()
START = Choice(CAT.seed("qemu"), smp="4")
FACTS = dict(nix=True, git=True, kvm=True, free_gb=212, clean=True, config=True, full_image=False, test_image=False,
             host="Linux-x86_64", store_gb=212, windows_gb=1 << 20, mem_gb=32, cores=16, checkout=True, built=False,
             own_image=False, dev_image=True, sealed_image=False, wsl=False, container=False, windows_files=False,
             space_in_path=False)


def machine(built="", **facts):
    f = need.Facts(**dict(FACTS, **facts))
    return Machine(machine_lines(f, True, {}), {t: judge(t, f) for t in need.TARGETS}, True, "", built, True)


def refused(choice, _cat):
    """The kernel of the sample refuses raw sockets."""
    return ["raw sockets are for lab images (src/sample.rs:1)"] if "net-raw" in choice.on else []


def app(folder, saved=START, now=None, names=()):
    """An App whose file, .nonos-config in `folder`, holds `saved`."""
    path = os.path.join(folder, ".nonos-config")
    if saved is not None:
        write(path, render(saved, CAT))
    now = now or machine()
    return App(CAT, folder, "0.0.0", path, refused, lambda: now, lambda: list(names))
