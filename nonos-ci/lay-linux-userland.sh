#!/usr/bin/env bash
# Lay the flake's Linux userland at target/linux-userland/, where make reads
# it (userland/linux_userland/Userland.mk LINUX_USERLAND_OUT), newer than
# every recipe input so make takes it as built.
#
# capsule_linux and the Linux box bind each of its programs by BLAKE3 into
# their vendor table (userland/linux_userland/Policies.mk), and
# nonos_linux_policy refuses a shipping build without it. The programs are
# Linux ones, the same whichever NONOS user target the capsule is built
# for, so a lane that builds the capsule for any target takes these bytes
# from the binary cache rather than building every program from source.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target/linux-userland
cp -rL "$(nix build .#linux-userland --no-link --print-out-paths)"/. target/linux-userland/
chmod -R u+w target/linux-userland
find target/linux-userland -exec touch {} +
echo "lay-linux-userland: the Linux userland from the flake, $(find target/linux-userland -type f | wc -l) files"
