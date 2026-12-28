#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The wheelhouse the packages drive carries at /pkg/python/wheels:
#   userland/nonos_cpython/wheels.sh SRC WHEELS
# the wheel of pip this CPython release bundles for ensurepip (SRC is its
# source tree), and setuptools, the build backend pip asks for when it
# builds an sdist with no pyproject backend of its own named, or names
# setuptools, so a pure-Python sdist installs with no index. The setuptools
# wheel is fetched from PyPI unless SETUPTOOLS_WHEEL names it, and held to
# the sha256 PyPI lists for it.
set -euo pipefail
SRC="${1:?SRC}" WHEELS="${2:?WHEELS}"
SETUPTOOLS=setuptools-84.2.1-py3-none-any.whl
SETUPTOOLS_URL=https://files.pythonhosted.org/packages/ef/55/6dc6d6bb953bdfc52519a0059592c52b6e3b8ad51cf8256dffceb55b0610/$SETUPTOOLS
SETUPTOOLS_SHA=ca140b45d5325a9478f880e351484f62fef15f336462e449ca0c03c873d589c2

mkdir -p "$WHEELS"
pip=("$SRC"/Lib/ensurepip/_bundled/pip-*-py3-none-any.whl)
[ "${#pip[@]}" = 1 ] && [ -f "${pip[0]}" ] || { echo "wheels.sh: not one bundled pip wheel in $SRC" >&2; exit 1; }
cp "${pip[0]}" "$WHEELS/"
if [ -n "${SETUPTOOLS_WHEEL:-}" ]; then
	cp "$SETUPTOOLS_WHEEL" "$WHEELS/$SETUPTOOLS.part"
else
	rm -f "$WHEELS/$SETUPTOOLS.part"
	bash "$(dirname "$0")/../../tools/nonos-source-fetch" "$WHEELS/$SETUPTOOLS.part" "$SETUPTOOLS_SHA" "$SETUPTOOLS_URL"
fi
echo "$SETUPTOOLS_SHA  $WHEELS/$SETUPTOOLS.part" | sha256sum -c --quiet -
mv "$WHEELS/$SETUPTOOLS.part" "$WHEELS/$SETUPTOOLS"
