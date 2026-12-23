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
    ("FOREIGN_EXEC", "run unsigned programs, shut in with no rights"),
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
# The same in a word or two, for a narrow place; those that reach past the
# program itself come first, and WARY marks what can do harm at once.
SHORT = (
    ("ADMIN", "Administer the system"), ("FOREIGN_EXEC", "Run unsigned code"), ("INPUT_CONSUMER", "Read every key press"),
    ("SCREEN_CAPTURE", "Read the screen"), ("CAMERA_CAPTURE", "Use the camera"), ("MICROPHONE_CAPTURE", "Use the microphone"),
    ("KEYRING", "Use your keys"), ("DEVICE_SECRET", "Read machine secrets"), ("ENROL", "Read TPM identity"),
    ("STORE_WRITE", "Write to disks"), ("USER_FILES", "Keep your files"), ("POLICY_PUSH", "Change permissions"),
    ("ENROL_DEV_ROOT", "Admit local programs"), ("WORKBENCH", "Admit built programs"), ("LOCAL_SIGN", "Sign local programs"),
    ("APP_INSTALL", "Install programs"), ("ACPI_OWNER", "Run firmware code"), ("RAW_NET_CAPTURE", "Read lab packets"),
    ("RAW_NET_INJECT", "Send lab packets"), ("NETWORK", "Use the network"), ("PROCESS_CONTROL", "Stop other programs"),
    ("POWER_CONTROL", "Turn the machine off"), ("SPAWN_BROKER", "Start programs"), ("SPAWN_WINDOW", "Start programs"),
    ("TIME_SET", "Set the clock"), ("FILE_SYSTEM", "Open files"), ("DRIVE_PACKAGES", "Read the app drive"),
    ("DRIVE_MODELS", "Read the model drive"), ("GRAPHICS_SURFACE_CREATE", "Open windows"), ("DMA", "Share device memory"),
    ("DRIVER", "Drive its device"), ("INPUT_SOURCE", "Report keys it reads"), ("DEBUG", "Write to the console"),
    ("CRYPTO", "Encrypt and sign"),
)
WARY = ("ADMIN", "FOREIGN_EXEC", "INPUT_CONSUMER", "SCREEN_CAPTURE", "KEYRING", "DEVICE_SECRET", "STORE_WRITE", "POLICY_PUSH",
        "ACPI_OWNER", "RAW_NET_CAPTURE", "RAW_NET_INJECT")
# What the kernel refuses a caller without the bit, and where it does: the
# network (syscall/caps/checks/system.rs), the queue of all key presses
# (capabilities/token/types/authority_broker.rs), writing to a disk below the
# files (syscall/microkernel/store_write.rs), stopping another program
# (syscall/microkernel/kill.rs), power off (syscall/caps/checks/system.rs).
REFUSED = (("INPUT_CONSUMER", "Read every key press"), ("NETWORK", "Use the network"), ("PROCESS_CONTROL", "Stop other programs"),
           ("STORE_WRITE", "Write to disks itself"), ("POWER_CONTROL", "Turn the machine off"))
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


def brief(mask, table, optional=0):
    """([(what it may do, whether that can do harm)], [what the kernel refuses it]), in a word or two each."""
    mask, optional = (int(m or "0", 16) if isinstance(m, str) else m for m in (mask, optional))
    may, seen = [], set()
    for name, words in SHORT:
        if mask & table.get(name, 0) and words not in seen:
            seen.add(words)
            may.append((words, name in WARY))
    admin = mask & table.get("ADMIN", 0)
    cannot = [words for name, words in REFUSED if name in table and not (mask | optional) & table[name]]
    return may, [] if admin else cannot
