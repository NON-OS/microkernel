# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Prepare the x86_64 machine and start the sealed image."""

import os
import secrets
import shutil
import sys
from tempfile import TemporaryDirectory

from . import dev_chain, disk, extra, fetch_host, install_target, iommu, lanes, machine, nic_port, pkg_drive, siblings, smp_host, tpm
from .capture import Capture
from .watch import launch


def sealed_image(profile):
    """Find the single sealed image matching the profile, or refuse."""
    root = "target/release"
    names = sorted(n for n in os.listdir(root) if os.path.isfile(os.path.join(root, n, "nonos.img"))) \
        if os.path.isdir(root) else []
    # "default" is the profile in nonos.toml, sealed under its own name: the one
    # image there is, as with no profile.
    if profile and profile != "default":
        names = [n for n in names if n == profile or n.startswith(profile + "-")]
    if len(names) != 1:
        sys.exit(f"no single sealed image under {root} ({', '.join(names) or 'none'}): make seal (the release keys), "
                 "or make dev-image then make dev-boot, or pass --image")
    return os.path.join(root, names[0], "nonos.img")


def lay_stick(source, stick):
    """The stick a --stick boot starts: a copy of the sealed image, or, given
    the stick an earlier boot of this state folder left, that stick as it
    stands, with what that boot kept on it (tools/nonos-boot-walk)."""
    if os.path.exists(stick) and os.path.samefile(source, stick):
        return
    shutil.copyfile(source, stick)


def run(a, target_dir, size):
    """Prepare and run an x86_64 guest, or return its boot-gate verdict."""
    if a.capture_seconds is None:
        return _run(a, target_dir, size, os.path.join(target_dir, "qmp.sock"))
    with TemporaryDirectory(prefix="nc-") as path:
        qmp = os.path.join(path, "qmp.sock")
        return _run(a, target_dir, size, qmp, Capture(qmp, a.capture, a.capture_seconds, a.link_events))


def _run(a, target_dir, size, qmp, delayed=None):
    stick = os.path.join(target_dir, "stick.img")
    boot = stick
    if a.esp:
        for path in (a.esp, a.data_disk):
            if not os.path.exists(path):
                sys.exit(f"nonos-qemu: no {path}: make image packs it")
        boot = (a.esp, a.data_disk)
    elif not a.installed:
        source = a.image or sealed_image(a.profile)
        if a.stick:
            lay_stick(source, stick)
        else:
            if a.install_target and install_target.carries_tools(source):
                sys.exit(f"{source} ships toolchains in NONOS-TOOLS, which only --stick boots: add --stick")
            boot = (os.path.join(target_dir, "esp"), os.path.join(target_dir, "data.img"))
            if a.extra and not a.model:
                sys.exit("nonos-qemu: --with lays a file beside a tier: name one with --model")
            disk.prepare(source, *boot, a.fresh, disk.resolve(a.model, a.mem), a.keep_machine,
                         a.extra)
    target = os.path.join(target_dir, "install-target.img")
    if a.install_target and (stop := install_target.attach(target, a.install_target)):
        sys.exit(stop)
    if a.installed and not os.path.exists(target):
        sys.exit("no install target yet: make boot-install (--install-target), and install from it first")
    if a.data_throttle is not None and (a.data_throttle <= 0 or a.stick or a.installed):
        sys.exit("--data-throttle holds the data disk to a rate above 0: not with --stick or --installed, which have none")
    if a.usb_data and (a.stick or a.installed):
        sys.exit("--usb-data moves the data disk: not with --stick or --installed, which have none")
    if a.usb and (not a.stick or a.installed):
        sys.exit("--usb plugs in the sealed stick: give it with --stick")
    try:
        lane = lanes.plan(a.lane, target_dir, machine.audio())
    except lanes.LaneError as e:
        sys.exit(str(e))
    if "usbdata" in lane.swaps and not a.usb_data:
        sys.exit("the usb-data-pull lane names the data disk on USB: give --usb-data")
    if "usbstick" in lane.swaps and not a.usb:
        sys.exit("the usb-stick-pull lane names the stick on USB: give --usb")
    if a.usb_data and "data" in lane.swaps:
        sys.exit("--usb-data and a data= lane both place the data disk: give one")
    if a.keep_machine and (a.fresh or a.stick or a.installed):
        sys.exit("--keep-machine reuses the previous data disk, partition and variables. Incompatible with --fresh, --stick or --installed")
    forwards = [machine.forward(f) for f in a.forward]
    if None in forwards:
        sys.exit("--forward takes HOST:GUEST, two ports from 1 to 65535")
    if forwards and a.net == "off":
        sys.exit("--forward needs the network: drop --net off")
    if a.dev_chain and a.net == "off":
        sys.exit("--dev-chain forwards over the network, and --net off has none")
    if a.fetch_host and a.net == "off":
        sys.exit("--fetch-host answers on the network, and --net off has none")
    net_extra = dev_chain.netdev_option(a.dev_chain, dev_chain.chain_pem(target_dir)) if a.dev_chain else ""
    net_extra += fetch_host.netdev_option() if a.fetch_host else ""
    if a.smp_host and a.net == "off":
        sys.exit("--smp-host forwards over the network, and --net off has none")
    net_extra += smp_host.netdev_option(a.smp_host) if a.smp_host else ""
    if a.capture and a.net == "off":
        sys.exit("--capture records the network, and --net off has none")
    if a.capture:
        machine.capture_folder(a.capture)
    capture = machine.capture(a.capture) if a.capture and delayed is None else []
    if ("nic" in lane.swaps and a.net == "off") or ("tpm" in lane.swaps and not a.tpm):
        sys.exit("a nic= lane needs the network on, and tpm-tis needs --tpm: each swaps a device in")
    lanes.make_images(lane.images)
    vars_copy = disk.vars_store(target_dir, os.environ["OVMF_VARS"], a.keep_machine)
    # One TPM for this machine, kept across boots; a new one with a new data disk.
    swtpm, sock, made = tpm.start(os.path.abspath(os.path.join(target_dir, "swtpm")), a.fresh) \
        if a.tpm else (None, None, False)
    kept = [d for d in (os.path.join(target_dir, "data.img"), target) if os.path.exists(d)]
    if made and kept and not a.fresh:
        print("note: this is a new TPM, so a data volume an earlier boot made on "
              f"{', '.join(kept)} will not open; FRESH=1 starts the data disk again, and "
              "deleting the install target lets the installer make a new one", flush=True)
    # The volume key is bound to the kernel the loader measured (PCR 9): an image
    # sealed since opens no volume an older one made, by design.
    to_file = a.headless or a.shown or a.vnc is not None
    vnc_password = None
    vnc_secret = []
    if a.vnc is not None:
        vnc_password = a.vnc_password or secrets.token_urlsafe(9)
        vnc_secret = machine.vnc_secret(vnc_password)
        print(f"VNC on 127.0.0.1:{5900 + a.vnc}, password: {vnc_password}", flush=True)
    cmd = ["qemu-system-x86_64", "-machine", "q35", "-m", a.mem, "-smp", str(machine.cpus(a.smp)), *machine.accel(),
           "-k", a.keymap,
           *machine.firmware(os.environ["OVMF"], vars_copy),
           *machine.disks(boot, target if (a.install_target or a.installed) else None, a.installed, a.usb,
                          lane.swaps.get("data", "virtio-blk-pci"), a.usb_data, a.data_cache, lane.swaps.get("target"),
                          a.data_throttle),
           *machine.devices(a.net, sock, qmp, lane.swaps, forwards, size, a.lab,
                            net_extra), *capture, *lane.args,
           *(machine.usb_stick(stick, pull=lane.swaps.get("usbstick") == "pull") if a.usb else []),
           *(machine.usb_data_disk(lane.swaps.get("usbdata") == "pull") if a.usb_data else []),
           *pkg_drive.args(a.package_drive, a.model_drive),
           *machine.serial(a.serial, to_file), *vnc_secret, *machine.display(a.headless, a.shown, a.vnc),
           "-no-reboot", *extra.words()]
    unit = pkg_drive.iommu(a.package_drive, a.model_drive, lane.swaps.get("iommu"), a.dev_chain,
                           a.install_target)
    print(" ".join(cmd := iommu.apply(nic_port.apply(siblings.apply(cmd, lane.swaps), lane.swaps), unit)), flush=True)
    try:
        return launch(cmd, a.serial, a.timeout if to_file else 0, a.expect, delayed)
    finally:
        if swtpm:
            swtpm.terminate()
