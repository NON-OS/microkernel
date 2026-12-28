#!/usr/bin/env bash
# fetch.sh, against places made here as file: URLs: the mirror is asked
# first, an unreachable host is passed over for the next, a host with other
# bytes than the pinned release is refused with nothing left behind and no
# later host asked, the cache gives the release when no host does, and no
# place at all fails. Needs no network.
set -euo pipefail

HERE="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/good" "$WORK/bad" "$WORK/cache/by-sha256" "$WORK/mirror"
echo "the pinned release" > "$WORK/good/musl-9.9.tar.gz"
echo "something else" > "$WORK/bad/musl-9.9.tar.gz"
SHA="$(sha256sum "$WORK/good/musl-9.9.tar.gz" | cut -d' ' -f1)"
export NONOS_FETCH_DELAY=0
fetch() { # MIRROR HOSTS
	NONOS_SOURCE_MIRROR="$1" NONOS_SRC_CACHE="$WORK/cache" MUSL_MIRRORS="$2" \
		bash "$HERE/fetch.sh" "$WORK/out.tar.gz" 9.9 "$SHA" 2> "$WORK/err"
}
fail() { echo "check-fetch: $*" >&2; cat "$WORK/err" >&2; exit 1; }

fetch "" "file://$WORK/none file://$WORK/good" || fail "an unreachable first host stopped the fetch"
cmp -s "$WORK/out.tar.gz" "$WORK/good/musl-9.9.tar.gz" || fail "the second host did not give the release"
grep -q "file://$WORK/none/musl-9.9.tar.gz: .*; trying the next place" "$WORK/err" ||
	fail "the passed-over host was not named"
cmp -s "$WORK/cache/by-sha256/$SHA" "$WORK/good/musl-9.9.tar.gz" || fail "the fetched release was not kept in the cache"
rm -f "$WORK/out.tar.gz"

if fetch "" "file://$WORK/bad file://$WORK/good"; then fail "a host with other bytes was taken"; fi
[ ! -e "$WORK/out.tar.gz" ] && [ ! -e "$WORK/out.tar.gz.part" ] || fail "a refused file was left behind"
grep -q "not the pinned $SHA; refused" "$WORK/err" || fail "the refusal did not say why"

fetch "" "file://$WORK/none file://$WORK/also-none" || fail "the cache did not give the release no host gave"
cmp -s "$WORK/out.tar.gz" "$WORK/good/musl-9.9.tar.gz" || fail "the cache gave other bytes"
grep -q "from the cache" "$WORK/err" || fail "a release from the cache was not said"
rm -f "$WORK/out.tar.gz" "$WORK/cache/by-sha256/$SHA"

mkdir -p "$WORK/mirror/files-${SHA:0:1}"
cp "$WORK/good/musl-9.9.tar.gz" "$WORK/mirror/files-${SHA:0:1}/$SHA"
fetch "file://$WORK/mirror" "file://$WORK/bad" || fail "the mirror was not asked before the hosts"
cmp -s "$WORK/out.tar.gz" "$WORK/good/musl-9.9.tar.gz" || fail "the mirror did not give the release"
rm -f "$WORK/out.tar.gz" "$WORK/cache/by-sha256/$SHA"

if fetch "file://$WORK/no-mirror" "file://$WORK/none file://$WORK/also-none"; then fail "no place at all succeeded"; fi
grep -q "no place gave" "$WORK/err" || fail "no place was not said"
echo "check-fetch: mirror, hosts, cache in order, and sha256 refusal hold"
