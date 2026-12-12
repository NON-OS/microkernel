#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Refuse every object or archive among FILE... that holds a section symbol
# on no section (STT_SECTION with st_shndx SHN_UNDEF):
#   bash userland/nonos_haskell/sections.sh FILE...
# GHC merges the object of a module with its foreign stubs by the merge
# command of its settings (prepare.sh). ld.lld 21 -r writes some section
# symbols of such a merge on SHN_UNDEF, a different set from one run to the
# next; a relocation through one of them is an undefined symbol with an
# empty name when a program links. NONOS_READELF names the readelf (LLVM
# or GNU binutils, the columns read here are the same in both).
set -euo pipefail
READELF="${NONOS_READELF:-llvm-readelf}"
[ $# -gt 0 ] || { echo "usage: sections.sh FILE..." >&2; exit 2; }
syms="$(mktemp)"
trap 'rm -f "$syms"' EXIT
for f in "$@"; do
	[ -f "$f" ] || { echo "nonos_haskell: no $f" >&2; exit 1; }
	"$READELF" -sW "$f" > "$syms" 2>/dev/null || { echo "nonos_haskell: $READELF cannot read $f" >&2; exit 1; }
	bad="$(awk '$4 == "SECTION" && $7 == "UND"' "$syms" | wc -l)"
	[ "$bad" -eq 0 ] ||
		{ echo "nonos_haskell: $f holds $bad section symbols on no section" >&2; exit 1; }
done
echo "nonos_haskell: $# files, every section symbol on its section"
