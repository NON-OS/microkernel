#!/usr/bin/env bash
# fetch.sh, against hosts made here as file: URLs: an unreachable host is
# passed over for the next, a host with other bytes than the pinned release is
# refused with nothing left behind and no later host asked, and no host at all
# fails. Needs no network.
set -euo pipefail

HERE="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
mkdir -p "$WORK/good" "$WORK/bad"
echo "the pinned release" > "$WORK/good/musl-9.9.tar.gz"
echo "something else" > "$WORK/bad/musl-9.9.tar.gz"
SHA="$(sha256sum "$WORK/good/musl-9.9.tar.gz" | cut -d' ' -f1)"
fetch() { MUSL_MIRRORS="$1" bash "$HERE/fetch.sh" "$WORK/out.tar.gz" 9.9 "$SHA" 2> "$WORK/err"; }
fail() { echo "check-fetch: $*" >&2; cat "$WORK/err" >&2; exit 1; }

fetch "file://$WORK/none file://$WORK/good" || fail "an unreachable first host stopped the fetch"
cmp -s "$WORK/out.tar.gz" "$WORK/good/musl-9.9.tar.gz" || fail "the second host did not give the release"
grep -q "trying the next host" "$WORK/err" || fail "the passed-over host was not named"
rm -f "$WORK/out.tar.gz"

if fetch "file://$WORK/bad file://$WORK/good"; then fail "a host with other bytes was taken"; fi
[ ! -e "$WORK/out.tar.gz" ] && [ ! -e "$WORK/out.tar.gz.part" ] || fail "a refused file was left behind"
grep -q "sha256 differs); refused" "$WORK/err" || fail "the refusal did not say why"

if fetch "file://$WORK/none file://$WORK/also-none"; then fail "no host at all succeeded"; fi
grep -q "no host gave" "$WORK/err" || fail "no host was not said"
echo "check-fetch: fallback order and sha256 refusal hold"
