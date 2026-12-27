# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What make doctor says of a machine: its host, Nix, disk, memory, CPU and
ports, a line each, ok, note or no; then, for each make target, whether this
machine can run it, by the rules the targets themselves stop by
(tools/nonos_need), and what to do where it cannot.

A target is "yes" when it can start now, "first" when another make target
has to make something before it, and "no" when the machine itself is in the
way. The report is one dict, which --json prints and make menu reads."""

import os
import socket
import subprocess

from nonos_need import BUILDS, GATE_FREE_GB, HOSTS, NO_NIX, TARGETS, gather, least_free, virtualized, wants

# QEMU_HOST_SSH_PORT and QEMU_HOST_HTTP_PORT of mk/10-qemu.mk (hostfwd).
PORTS = (2222, 8080)
# The targets the text lists; --json carries them all.
SHOWN = ("build", "check", "dev-image", "dev-boot", "image", "boot-image", "boot", "usb", "gate")
FLAKE = "a Nix that reads the flake: run nix flake metadata . to see what it says"
STATES = {"yes": 0, "no": 1, "first": 3}


def nix_reads_the_flake(root, nix):
    """(whether it does, what nix said). The flags hold for a hand-typed run
    of this tool too; make sets them for every nix it starts."""
    try:
        r = subprocess.run(f"{nix} --extra-experimental-features 'nix-command flakes' flake metadata . >/dev/null",
                           shell=True, cwd=root, stderr=subprocess.PIPE, text=True, check=False)
    except OSError as e:
        return False, str(e)
    return r.returncode == 0, r.stderr.strip()


def port_free(port, host="localhost"):
    s = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
    try:
        s.bind((host, port))
        return True
    except OSError:
        return False
    finally:
        s.close()


def machine_lines(f, flake, ports):
    """[(ok, note or no; what)] of the facts `f` of nonos_need, whether nix
    reads the flake, and {port: free}."""
    where = " in WSL2" if f.wsl else " in a container" if f.container else ""
    out = [("ok" if f.host in HOSTS else "no", f"{f.host}{where}")]
    if not f.nix:
        out.append(("no", "no nix: install it (https://nixos.org/download) and open a new terminal"))
    else:
        out.append(("ok", "nix reads the flake") if flake else ("no", "nix cannot read the flake"))
    gb, place = least_free(f)
    out.append(("ok" if f.built or gb >= BUILDS["check"] else "note", f"{gb} GB free {place}"))
    out.append(("ok" if f.mem_gb >= 8 else "note", f"{f.mem_gb} GB of memory"))
    out.append(("ok", f"{f.cores} CPUs"))
    out.append(("ok", "x86_64 guests run on the CPU (KVM)") if virtualized(f) else
               ("note", "QEMU emulates the CPU of an x86_64 guest: a boot is many times slower"))
    out.append(("ok", "development keys: made, in .nonos-keys; make image signs your own images with them") if f.own_keys else
               ("ok", "development keys: none yet; make image makes them, to sign your own images"))
    taken = [str(p) for p, free in sorted(ports.items()) if not free]
    if taken:
        out.append(("note", f"port {', '.join(taken)} in use: make nonos-mk-run needs QEMU_HOST_SSH_PORT= and "
                            "QEMU_HOST_HTTP_PORT="))
    return out


def judge(target, f, flake=True, **kw):
    """{state, lacks, first, notes} of one make target."""
    said = wants(target, f, **kw)
    of = lambda kind: [line for k, line in said if k == kind]
    lacks = of("machine") + ([FLAKE] if f.nix and not flake and target not in NO_NIX else [])
    state = "no" if lacks else "first" if of("first") else "yes"
    return {"state": state, "lacks": lacks, "first": of("first"), "notes": of("note")}


def report(root, nix="nix", config=".nonos-config", kvm_dev="/dev/kvm", least_gb=None, gate_gb=GATE_FREE_GB):
    f = gather(root, os.path.join(root, config), kvm_dev, nix)
    flake, said = nix_reads_the_flake(root, nix) if f.nix else (False, "")
    ports = {p: port_free(p) for p in PORTS}
    kw = dict(config_name=config, kvm_dev=kvm_dev, min_free_gb=gate_gb, least_gb=least_gb)
    return {
        "host": f.host, "nix": f.nix, "flake": flake, "nix_said": said, "kvm": virtualized(f),
        "free_gb": least_free(f)[0], "memory_gb": f.mem_gb, "cpus": f.cores, "wsl": f.wsl, "container": f.container,
        "machine": [{"level": level, "text": text} for level, text in machine_lines(f, flake, ports)],
        "targets": {t: judge(t, f, flake, **kw) for t in TARGETS},
    }


def status(rep, asked):
    """0 when every asked target can start, 1 when this machine lacks
    something for one, 3 when only another make target is wanted first."""
    codes = {STATES[rep["targets"][t]["state"]] for t in asked}
    return 1 if 1 in codes else max(codes)


def text(rep, asked=()):
    """The report as lines; `asked` targets alone, or the usual ones."""
    out = [f"{m['level']:<6}{m['text']}" for m in rep["machine"]]
    if rep["nix_said"] and not rep["flake"]:
        out += [f"      {line}" for line in rep["nix_said"].splitlines()]
    out.append("")
    for t in asked or SHOWN:
        j = rep["targets"][t]
        why = j["lacks"] + j["first"] + (j["notes"] if asked else [])
        out.append(f"make {t:<12}{j['state']:<7}{why[0] if why else ''}".rstrip())
        out += [" " * 24 + line for line in why[1:]]
    return out
