#!/usr/bin/env bash
# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# Places the two 32-byte keys a CI lane signs and enrolls with under .keys/.
#
# In production trust mode both come from the lane secrets
# (SIGNING_KEY_BASE64, ENROLL_KEY_BASE64) and the script refuses to run
# without them. In scratch mode, the default, a lane without those secrets
# uses public scratch values that carry no trust:
#
# - the signing key is the public build placeholder, 32 zero bytes, the same
#   value tools/nix/image.nix and tools/nix/checks.nix pass to the kernel
#   build;
# - the enroll key is SHA-256 of the label "NONOS scratch enroll key"
#   (nonos-stark-enroll refuses an all-zero key), kept when .keys already
#   holds one.
#
# Neither is a secret: an image signed or enrolled with them verifies only
# against itself, and nothing the trust ledger accepts chains to them. The
# same values on every machine keep scratch builds reproducible.
#
# In throwaway mode both keys are fresh random bytes made for this run and
# never kept: the production lane builds with them as a development build
# when the lane secrets are absent, and says so.
#
#   nonos-ci/setup-signing-key.sh      (NONOS_CI_TRUST_MODE: scratch | production | throwaway)
set -euo pipefail

mode="${NONOS_CI_TRUST_MODE:-scratch}"
case "$mode" in
scratch | production | throwaway) ;;
*)
    echo "::error::unknown trust mode '$mode'"
    exit 1
    ;;
esac
mkdir -p .keys

scratch_value() {
    case "$1" in
    signing) head -c 32 /dev/zero ;;
    enroll) printf '%b' "$(printf '%s' "NONOS scratch enroll key" | sha256sum | cut -c1-64 | sed 's/../\\x&/g')" ;;
    esac
}

place() {
    local var="$1" out="$2" what="$3" kind="$4"
    if [ "$mode" = "throwaway" ]; then
        (umask 077 && head -c 32 /dev/urandom > "$out")
        echo "::notice::$what is a throwaway key made for this run: a development build"
    elif [ -n "${!var:-}" ]; then
        printf '%s' "${!var}" | base64 -d > "$out"
    elif [ "$mode" = "production" ]; then
        echo "::error::$var is required in production trust mode"
        exit 1
    elif [ "$kind" = enroll ] && [ -s "$out" ]; then
        echo "::notice::$var is not set; $what keeps the scratch key in $out"
    else
        echo "::notice::$var is not set; $what uses the public scratch value"
        scratch_value "$kind" > "$out"
    fi
    chmod 600 "$out"
    if [ "$(wc -c < "$out")" -ne 32 ]; then
        echo "::error::$what must be 32 bytes"
        exit 1
    fi
}

place SIGNING_KEY_BASE64 .keys/signing_key_v1.bin "the signing key" signing
place ENROLL_KEY_BASE64 .keys/enroll_key.bin "the enroll key" enroll

if [ -n "${GITHUB_ENV:-}" ]; then
    printf 'SIGNING_KEY=%s/.keys/signing_key_v1.bin\n' "$(pwd)" >> "$GITHUB_ENV"
fi
