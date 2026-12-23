# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""What a capability lets a component do, in words. The names and the bits
are those of abi/caps.toml, which is made from the kernel; the words are here,
what can hurt a person most first."""

import re
from pathlib import Path

# (name, what it may do): with these a component could harm the person or the machine.
STRONG = (
    ("ADMIN", "act as the administrator of the system"),
    ("FOREIGN_EXEC", "run programs nobody signed, with no rights of their own"),
    ("ENROL_DEV_ROOT", "admit programs built on this machine"),
    ("WORKBENCH", "admit what the workbench on this machine built"),
    ("LOCAL_SIGN", "let this machine sign programs it installed itself"),
    ("POLICY_PUSH", "change what every program may do"),
    ("ACPI_OWNER", "run the code of the firmware"),
    ("INPUT_CONSUMER", "read every key press"),
    ("SCREEN_CAPTURE", "read the whole screen"),
    ("CAMERA_CAPTURE", "use the camera"),
    ("MICROPHONE_CAPTURE", "use the microphone"),
    ("RAW_NET_CAPTURE", "read every packet a lab card hears"),
    ("RAW_NET_INJECT", "send any packet on a lab card"),
    ("NETWORK", "use the network"),
    ("STORE_WRITE", "write to disks, below the file system"),
    ("USER_FILES", "keep the files of the person"),
    ("APP_INSTALL", "install programs"),
    ("KEYRING", "use the keys kept in memory"),
    ("DEVICE_SECRET", "read the secret of this machine"),
    ("ENROL", "read the identity keys of the TPM"),
    ("POWER_CONTROL", "turn the machine off or restart it"),
    ("PROCESS_CONTROL", "stop the programs of others"),
    ("SPAWN_BROKER", "start programs in the name of another"),
    ("SPAWN_WINDOW", "start programs for the person"),
    ("THREAD_REDIRECT", "redirect its own threads"),
    ("DMA", "let its device read and write shared memory"),
    ("PIO", "use the ports of its device"),
    ("HARDWARE", "use hardware directly"),
    ("DEBUG", "write to the serial console"),
    ("TIME_SET", "set the clock"),
)
PLAIN = (
    ("FILE_SYSTEM", "open files"),
    ("PROCESS_SPAWN", "start signed programs inside its own rights"),
    ("STREAM_IMPORT", "save a download whose checksum is right"),
    ("DRIVE_PACKAGES", "read the packages drive"),
    ("DRIVE_MODELS", "read the models drive"),
    ("ATTEST_READ", "read which programs run and their measurements"),
    ("INPUT_SOURCE", "report key presses and movement of its device"),
    ("GRAPHICS_PRESENT", "show the picture on the screen"),
    ("GRAPHICS_SURFACE_MAP", "reach the pictures of windows"),
    ("GRAPHICS_SURFACE_CREATE", "open windows"),
    ("GRAPHICS_DISPLAY_QUERY", "ask for the size of the screen"),
    ("DRIVER", "drive the device it was given"),
    ("DEVICE_ENUM", "list the devices of the machine"),
    ("MMIO", "use the registers of its device"),
    ("IRQ", "get the interrupts of its device"),
    ("REGISTER_SERVICE", "register further services"),
    ("CRYPTO", "encrypt and check signatures"),
    ("ENTROPY", "get random numbers"),
    ("IO", "read and write its streams"),
    ("IPC", "talk to the components it names"),
    ("MEMORY", "use memory"),
    ("CORE_EXEC", "run"),
)
# Every program has these; a list that names them hides the others.
COMMON = ("CORE_EXEC", "IPC", "MEMORY")
ROW = re.compile(r"^([A-Z_]+)\s*=\s*0x([0-9A-Fa-f_]+)\s*$", re.M)


def bits(root):
    """{name: mask} of abi/caps.toml, or {} where the tree has none."""
    try:
        text = (Path(root) / "abi/caps.toml").read_text(encoding="utf-8")
    except OSError:
        return {}
    part = text[text.index("\n[bits]\n") + 1:]
    return {name: int(value, 16) for name, value in ROW.findall(part.split("\n[", 1)[0])}


def held(mask, table):
    """([what the mask lets it do that could harm], [the rest]), and as the
    last of the rest a bit no name stands for."""
    mask = int(mask or "0", 16) if isinstance(mask, str) else mask
    has = lambda rows: [words for name, words in rows if mask & table.get(name, 0) and name not in COMMON]
    known = 0
    for bit in table.values():
        known |= bit
    more = [f"bits no name stands for: 0x{mask & ~known:x}"] if mask & ~known and table else []
    return has(STRONG), has(PLAIN) + more
