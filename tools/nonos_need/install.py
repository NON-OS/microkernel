# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""The command of nixos.org/download that installs Nix on this machine. It is
shown, never run: it is two lines that are one command when both are copied."""

ADDRESS = "https://nixos.org/download"
FETCH = "curl --proto '=https' --tlsv1.2 -L \\"
RUN = "  https://nixos.org/nix/install | sh"


def install_nix(f):
    """(the two lines of the command, why this one) by the facts `f`; no
    command for a system Nix has no installer for."""
    if f.host.startswith("Darwin-"):
        return (FETCH, RUN), "It needs macOS 14.0 or newer."
    if not f.host.startswith("Linux-"):
        return (), ""
    where = "This WSL2 distribution" if f.wsl else "This container" if f.container else "This Linux"
    if not f.systemd:
        return (FETCH, RUN + " -s -- --no-daemon"), f"{where} runs without systemd, so Nix is installed for you alone, with no service."
    if f.selinux:
        return (FETCH, RUN + " -s -- --no-daemon"), "SELinux is enforcing here, and nixos.org advises the service of Nix only with it off, so Nix is installed for you alone."
    return (FETCH, RUN + " -s -- --daemon"), f"{where} runs systemd, so Nix is installed for every user, with its service."
