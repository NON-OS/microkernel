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

"""The command line of tools/nonos-dev-image."""

import argparse


def parser(description):
    ap = argparse.ArgumentParser(description=description)
    ap.add_argument("--profile", default="qemu", help="the profile whose development twin to build")
    ap.add_argument("--with-feature", action="append", default=[], metavar="FEATURE",
                    help="a kernel feature added to the image, in the copy only (repeatable)")
    ap.add_argument("--keys-only", action="store_true",
                    help="bring the copy and its throwaway keys up to date, and seal nothing: for a make "
                         "lane run inside target/dev/tree, as tools/nonos-selftest does")
    ap.add_argument("--stage", action="store_true",
                    help="with --profile selftest, the stage lane of ADR 0004: the stage features in the "
                         "kernel, the installer built with its own, sealed into target/stage")
    ap.add_argument("--bringup-trace", action="store_true",
                    help="the bring-up trace: [BRINGUP] and the ACPI capsule's trace lines on serial")
    ap.add_argument("--scene", action="store_true",
                    help="scene lines from the Terminal place an app window exactly, for composed shots")
    ap.add_argument("--nsh", action="store_true",
                    help="nsh.front and nsh.attest in the kernel, and the devkit's throwaway records "
                         "and client files beside the copy")
    ap.add_argument("--nsh-request", metavar="DIR",
                    help="with --nsh, enrol the machine whose host.public and enrol.doc are in DIR")
    ap.add_argument("--nsh-loader", metavar="HEX", help="with --nsh-request, the loader's PCR 4 digest")
    ap.add_argument("--offline", action="store_true",
                    help="no package mirror and no source recipes (DarkFi, SimpleX): for a machine "
                         "that cannot reach either; the Marketplace lists no Linux tool")
    ap.add_argument("--rust-drive", action="store_true",
                    help="pack the musl-hosted Rust toolchain (tools/nonos_rust_musl) and pip's wheel as a "
                         "packages drive, signed with the copy's throwaway anchor, for /pkg "
                         "(target/dev/pkg-rust.img)")
    ap.add_argument("--tide", action="store_true",
                    help="engine.tide, the Tide engine capsule, in the kernel: a development capsule "
                         "until its release artifacts are signed")
    ap.add_argument("--toolchain", action="append", default=[], metavar="NAME=TREE[,PART...]",
                    help="pack TREE as the toolchain NAME into the NONOS-TOOLS region of the image "
                         "(repeatable; adr/0024); the copy's nonos-data/toolchains/records.bin is written from the "
                         "trees given, the checkout's never (toolchain_records.py)")
    ap.add_argument("--agentproof-job", metavar="DIR",
                    help="a Gauntlet image: the Terminal built headless, running the job in DIR")
    return ap
