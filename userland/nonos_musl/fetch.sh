#!/usr/bin/env bash
# Fetch the musl release tarball, held to its pinned sha256.
#
#   userland/nonos_musl/fetch.sh OUT VERSION SHA256
#
# The places are tried in order (tools/nonos_source_fetch): the NONOS mirror,
# the musl release host, then the Alpine distfiles, which keep the same
# release file under the same name, then the source cache. A place that
# cannot be reached is passed over; a place that answers with other bytes
# than the pinned release is refused, and no later place is tried, as a wrong
# file is a reason to stop and not to look elsewhere. MUSL_MIRRORS replaces the
# list of base URLs (test/check-fetch.sh gives file: URLs).
set -euo pipefail

[ "$#" -eq 3 ] || { echo "usage: fetch.sh OUT VERSION SHA256" >&2; exit 2; }
OUT="$1"
VER="$2"
SHA="$3"
HERE="$(cd "$(dirname "$0")" && pwd)"
MIRRORS="${MUSL_MIRRORS:-https://musl.libc.org/releases https://distfiles.alpinelinux.org/distfiles/edge}"

urls=()
for base in $MIRRORS; do
	urls+=("$base/musl-$VER.tar.gz")
done
exec bash "$HERE/../../tools/nonos-source-fetch" "$OUT" "$SHA" "${urls[@]}"
