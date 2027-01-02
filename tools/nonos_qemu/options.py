# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

"""Command-line options for booting a sealed image."""

import argparse

from . import dev_chain, fetch_host, lanes, link_change, machine, smp_host

# The smallest disk the installer takes is 2177 MiB (MIN_DISK_SECTORS in
# userland/nonos_disk/src/layout/sizes.rs), so a smaller target only tests
# the refusal. The file is sparse, so the ceiling costs no host disk.
TARGET_GB_MIN = 3
TARGET_GB_MAX = 2048


def target_gb(text):
    """--install-target GIB: a whole number of GiB in range."""
    try:
        gb = int(text, 10)
    except ValueError:
        raise argparse.ArgumentTypeError(f"not a whole number of GiB: {text}") from None
    if not TARGET_GB_MIN <= gb <= TARGET_GB_MAX:
        raise argparse.ArgumentTypeError(
            f"{gb} GiB is outside {TARGET_GB_MIN}..{TARGET_GB_MAX}")
    return gb


def parse(description, target_dir):
    """Return the validated command-line options for one boot."""
    ap = argparse.ArgumentParser(prog="nonos-qemu", description=description,
                                 formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--profile", default="", help="the sealed profile to boot (default: the only one sealed)")
    ap.add_argument("--image", help="a USB image to boot instead of a sealed one; with --arch aarch64, an ESP directory, or an image with --lane usb")
    ap.add_argument("--esp", metavar="DIR", help="boot the files of this EFI system partition, with --data-disk, in place of an "
                    "image: what make image packs (make boot-image)")
    ap.add_argument("--data-disk", metavar="IMG", help="with --esp, the data disk that carries the store")
    ap.add_argument("--state", metavar="DIR", default=target_dir,
                    help="where the machine keeps its TPM, its firmware variables and its disks (default %(default)s)")
    ap.add_argument("--arch", choices=["x86_64", "aarch64"], default="x86_64", help="the machine (arm.py)")
    ap.add_argument("--tpm", action="store_true", help="attach a software TPM")
    ap.add_argument("--fresh", action="store_true", help="start the data disk again from the sealed image")
    ap.add_argument("--keep-machine", action="store_true",
                    help="reuse the EFI variable store and system partition from the previous boot")
    ap.add_argument("--stick", action="store_true", help="boot the sealed stick alone, with no data volume")
    ap.add_argument("--usb", action="store_true",
                    help="with --stick, plug the stick into the xHCI controller as a USB mass-storage device")
    ap.add_argument("--data-cache", choices=["none", "writeback"],
                    help="QEMU cache mode for the data disk. Use none for direct I/O.")
    ap.add_argument("--data-throttle", type=int, metavar="BYTES_PER_S",
                    help="hold the data disk to BYTES_PER_S read and written together "
                         "(QEMU throttling.bps-total): a slow disk")
    ap.add_argument("--usb-data", action="store_true",
                    help="the data disk on the xHCI controller as USB mass storage, in place of virtio-blk")
    ap.add_argument("--model", action="append", default=[], metavar="TIER",
                    help="lay a Qwen tier on a new data disk: a tier nonos-qwen-tier.py list names, "
                         "or auto for the one setup picks for --mem")
    ap.add_argument("--with", action="append", default=[], dest="extra", metavar="FILE",
                    help="with --model, lay FILE on the new data disk beside the files for the tier, "
                         "as the fitted model")
    ap.add_argument("--smp", type=int, default=0, help="CPUs (default: 8, or the available cores when fewer)")
    ap.add_argument("--mem", default="8G", help="memory: Qwen, Linux programs and a second window need more than 2G")
    ap.add_argument("--net", choices=["nat", "isolated", "off"], default="nat",
                    help="nat reaches the internet through the host; isolated has the same card and "
                         "DHCP but reaches nothing past the host; off has no card")
    lab = ap.add_mutually_exclusive_group()
    lab.add_argument("--lab", action="store_const", const="after", dest="lab",
                     help="the second card in a lab image, at 00:10.0 on a network of its own (profile lab); "
                          "the uplink at 00:0f.0, found first")
    lab.add_argument("--lab-first", action="store_const", const="first", dest="lab",
                     help="as --lab, with the lab card found first and the uplink at 00:11.0")
    ap.add_argument("--forward", action="append", default=[], metavar="HOST:GUEST",
                    help="forward a TCP port on host loopback to the guest (nsh: 2222:2222)")
    ap.add_argument("--dev-chain", nargs="?", const=dev_chain.DEFAULT_PORT, type=dev_chain.port,
                    metavar="PORT",
                    help="the local test chain lane: the RPC a development image dials for it "
                         f"reaches the node on 127.0.0.1:PORT (default {dev_chain.DEFAULT_PORT}), "
                         "the anvil node nox/vyper/tools/devnet.py fills (dev_chain.py)")
    ap.add_argument("--fetch-host", action="store_true",
                    help=f"one fixed plain page at http://{fetch_host.GUEST}/ on the user network, "
                         "for a booted fetch that needs no internet (fetch_host.py)")
    ap.add_argument("--smp-host", nargs="?", const=smp_host.DEFAULT_PORT, type=smp_host.port, metavar="PORT",
                    help=f"the SimpleX rig: the SMP server at {smp_host.GUEST}:{smp_host.GUEST_PORT} on the user "
                         "network is the one tools/nonos-smp-rig runs on 127.0.0.1:PORT "
                         f"(default {smp_host.DEFAULT_PORT}; smp_host.py)")
    ap.add_argument("--capture", metavar="PCAP",
                    help="write every frame the guest sends to this capture, and what it is sent to "
                         "PCAP-in.pcap beside it (tools/nonos-pcap-egress reads both)")
    ap.add_argument("--package-drive", metavar="IMG", help="a packages drive image, read-only (/pkg)")
    ap.add_argument("--model-drive", metavar="IMG", help="a models drive image, read-only (engine.tide)")
    ap.add_argument("--store-disk", metavar="IMG",
                    help="with --arch aarch64, a raw disk with the NONOS store at LBA 256, behind the SMMU")
    ap.add_argument("--install-target", nargs="?", const=machine.INSTALL_TARGET_GB, type=target_gb,
                    metavar="GIB",
                    help=f"attach a blank NVMe disk to install to, of GIB GiB (default "
                         f"{machine.INSTALL_TARGET_GB}); a tools partition needs at least 9")
    ap.add_argument("--installed", action="store_true", help="boot the NVMe disk the installer wrote, alone")
    ap.add_argument("--lane", action="append", default=[], metavar="LANE",
                    help="add a device lane: " + ", ".join(lanes.NAMES))
    shown = ap.add_mutually_exclusive_group()
    shown.add_argument("--headless", action="store_true", help="no window; serial to --serial")
    shown.add_argument("--shown", action="store_true",
                       help="a full-screen window with no menu bar, for a recording; serial to --serial")
    shown.add_argument("--vnc", type=int, metavar="N",
                       help="a VNC server on 127.0.0.1:(5900+N) instead of a window, for a remote "
                            "viewer over an SSH tunnel; serial to --serial. --vnc-password sets the "
                            "password, otherwise one is generated and printed")
    ap.add_argument("--vnc-password", help="the password for the VNC server (with --vnc)")
    ap.add_argument("--size", metavar="WxH", help="the screen the guest is given (default 1920x1080); smaller sends less to a remote viewer")
    ap.add_argument("--keymap", default="en-us",
                   help="the physical keyboard layout assumed by the VNC server (qemu -k names, "
                        "e.g. it, de, fr): must match the real keyboard, independent of "
                        "whatever layout the guest OS itself is set to")
    ap.add_argument("--serial", default=f"{target_dir}/serial.log")
    ap.add_argument("--timeout", type=int, default=0, help="seconds before a headless or shown boot is stopped")
    ap.add_argument("--expect", action="append", default=[], help="a pattern the serial console must show")
    ap.add_argument("--capture-seconds", type=int, help="capture for this long after the boot markers appear")
    ap.add_argument("--link-down", action="append", default=[], metavar="AT:DOWN",
                    help="with --capture-seconds, take the guest link down AT seconds into the capture "
                         "for DOWN seconds (repeatable; link_change.py), recorded in PCAP-links.json")
    a = ap.parse_args()
    if a.capture_seconds is not None and (a.capture_seconds <= 0 or a.arch != "x86_64" or not a.capture
                                         or not a.expect or a.timeout <= 0
                                         or not (a.headless or a.shown or a.vnc is not None)):
        ap.error("--capture-seconds needs a positive duration, x86_64, --capture, --expect, "
                 "a positive --timeout and serial output to a file")
    if bool(a.esp) != bool(a.data_disk):
        ap.error("--esp and --data-disk go together: the one starts the kernel, the other carries the store")
    if a.esp and (a.image or a.profile or a.stick or a.installed or a.fresh or a.keep_machine or a.model or a.arch != "x86_64"):
        ap.error("--esp boots what is packed there as it stands: not with --image, --profile, --stick, --installed, --fresh, "
                 "--keep-machine, --model or --arch")
    if a.link_down and a.capture_seconds is None:
        ap.error("--link-down needs --capture-seconds: the changes are timed from the start of the capture")
    try:
        a.link_events = link_change.parse(a.link_down, a.capture_seconds or 0)
    except ValueError as error:
        ap.error(str(error))
    return a
