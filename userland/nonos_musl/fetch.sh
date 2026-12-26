#!/usr/bin/env bash
# Fetch the musl release tarball, held to its pinned sha256.
#
#   userland/nonos_musl/fetch.sh OUT VERSION SHA256
#
# The hosts are tried in order: the musl release host, then the Alpine
# distfiles, which keep the same release file under the same name. A host
# that cannot be reached is passed over; a host that answers with other bytes
# than the pinned release is refused, and no later host is tried, as a wrong
# file is a reason to stop and not to look elsewhere. MUSL_MIRRORS replaces the
# list of base URLs (test/check-fetch.sh gives file: URLs).
set -euo pipefail

[ "$#" -eq 3 ] || { echo "usage: fetch.sh OUT VERSION SHA256" >&2; exit 2; }
OUT="$1"
VER="$2"
SHA="$3"
MIRRORS="${MUSL_MIRRORS:-https://musl.libc.org/releases https://distfiles.alpinelinux.org/distfiles/edge}"

for base in $MIRRORS; do
	rm -f "$OUT.part"
	if ! curl -fsSL --retry 5 --retry-delay 10 --connect-timeout 20 -o "$OUT.part" "$base/musl-$VER.tar.gz"; then
		rm -f "$OUT.part"
		echo "nonos_musl: $base did not give musl-$VER.tar.gz; trying the next host" >&2
		continue
	fi
	if echo "$SHA  $OUT.part" | sha256sum -c --quiet - > /dev/null 2>&1; then
		mv "$OUT.part" "$OUT"
		exit 0
	fi
	rm -f "$OUT.part"
	echo "nonos_musl: $base/musl-$VER.tar.gz is not the pinned release (sha256 differs); refused" >&2
	exit 1
done
echo "nonos_musl: no host gave musl-$VER.tar.gz" >&2
exit 1
