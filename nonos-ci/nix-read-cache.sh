#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The project cache as a substituter of a single-user Nix no workflow action
# set up (the devcontainer build of ci-devcontainer.yml). NONOS_CACHIX names
# the cache; its public signing keys are asked of cachix, and the user
# nix.conf gains the cache and those keys. It only reads: no token reaches
# it, and a build with it writes nothing to the cache. Without NONOS_CACHIX
# it changes nothing, and the build reads cache.nixos.org alone.
# It runs where there is no Python: the keys are read with grep.
set -euo pipefail
if [ -z "${NONOS_CACHIX:-}" ]; then
	echo "nix-read-cache: no NONOS_CACHIX, so no project cache is read"
	exit 0
fi
case "$NONOS_CACHIX" in
	*[!a-z0-9-]*) echo "nix-read-cache: $NONOS_CACHIX is not a cache name" >&2; exit 1 ;;
esac
info="$(curl -fsSL --retry 5 "https://app.cachix.org/api/v1/cache/${NONOS_CACHIX}")"
keys="$(printf '%s' "$info" | tr -d ' \n' | grep -o '"publicSigningKeys":\[[^]]*\]' \
	| grep -oE '"[A-Za-z0-9.-]+-[0-9]+:[A-Za-z0-9+/=]+"' | tr -d '"' | tr '\n' ' ')"
[ -n "${keys// /}" ] || { echo "nix-read-cache: cachix gave no signing key for $NONOS_CACHIX" >&2; exit 1; }
mkdir -p "$HOME/.config/nix"
printf 'extra-substituters = https://%s.cachix.org\nextra-trusted-public-keys = %s\n' "$NONOS_CACHIX" "${keys% }" \
	>> "$HOME/.config/nix/nix.conf"
echo "nix-read-cache: reading https://${NONOS_CACHIX}.cachix.org"
