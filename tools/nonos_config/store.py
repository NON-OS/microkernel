# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
"""Named choices beside the one make image builds: .nonos-configs/NAME.config
in the checkout, each the same file as .nonos-config. Anything with a slash
or a dot in it is a path instead, and - is standard input or output."""

import os
import re
import sys

from .file import DEFAULT, ConfigError, read_text

FOLDER = ".nonos-configs"
NAME = re.compile(r"[a-z0-9][a-z0-9_-]{0,63}\Z")


def saved(root):
    """The path of the file make reads: NONOS_CONFIG_FILE, or .nonos-config."""
    return os.environ.get("NONOS_CONFIG_FILE") or os.path.join(root, DEFAULT)


def shown(root, path):
    """The path as a person says it: from the checkout when it is inside."""
    full = os.path.abspath(path)
    return os.path.relpath(full, root) if full.startswith(os.path.join(os.path.abspath(root), "")) else path


def path_of(root, word):
    """The file a NAME or a PATH stands for."""
    if NAME.match(word):
        return os.path.join(root, FOLDER, word + ".config")
    if "/" in word or "." in word:
        return word
    raise ConfigError(f"no name for a configuration: {word} (small letters, digits, - and _; or a path)")


def names(root):
    """The named choices of the checkout."""
    base = os.path.join(root, FOLDER)
    found = os.listdir(base) if os.path.isdir(base) else []
    return sorted(n[:-len(".config")] for n in found if n.endswith(".config") and NAME.match(n[:-len(".config")]))


def text_of(root, word, stdin=None):
    """The text of a NAME, a PATH or - (standard input)."""
    return (stdin or sys.stdin).read() if word == "-" else read_text(path_of(root, word))
