#!/usr/bin/env bash
# config.sh of the NONOS perl, written from the one Configure wrote on the
# build machine over the stock musl of the release the NONOS C library is
# made from (host.sh):
#   userland/nonos_perl/nonos-config.sh HOST MUSL ARCH > config.sh
# HOST is the host build, MUSL the NONOS C library of ARCH. The compiler
# and the sysroot of the stock musl are replaced by nonos-cc and the NONOS
# sysroot wherever config.sh names them; each line of config.nonos, and for
# aarch64 of config.aarch64, then takes the place of the line of the same
# name (the first line of a name is the one Config reads, so none is
# added twice). The arguments of the Configure run on the build machine
# are dropped and the header names the values of config.nonos. For
# aarch64 the symbols the compiler predefines are those of nonos-cc for
# that machine, and every path that ends in the archname of the build
# machine ends in that of config.aarch64. Configure itself is not run for
# NONOS: its probes run the programs they build, and a NONOS program does
# not run on the build machine.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
HOST="$1" MUSL="$2" ARCH="$3"
HMUSL="$(sed -n "s/^cc='\(.*\)\/host-cc'$/\1/p" "$HOST/config.sh")"
[ -n "$HMUSL" ] || { echo "nonos_perl: $HOST/config.sh names no host-cc" >&2; exit 1; }
over=("$HERE/config.nonos")
extra=()
harch="" narch=""
case "$ARCH" in
	x86_64) ;;
	aarch64)
		over+=("$HERE/config.aarch64")
		harch="/$(sed -n "s/^archname='\(.*\)'$/\1/p" "$HOST/config.sh")"
		narch="/$(sed -n "s/^archname='\(.*\)'$/\1/p" "$HERE/config.aarch64")"
		[ "$harch" != / ] && [ "$narch" != / ] || { echo "nonos_perl: no archname to replace" >&2; exit 1; }
		syms="$("$MUSL/nonos-cc" -D_GNU_SOURCE -D_LARGEFILE_SOURCE -D_FILE_OFFSET_BITS=64 -dM -E -x c /dev/null |
			awk '$1 == "#define" && NF == 3 && $2 !~ /\(/ {print $2 "=" $3}' | LC_ALL=C sort | paste -sd' ')"
		extra=("cppsymbols='$syms'" "ccsymbols=''" "cppccsymbols=''") ;;
	*) echo "nonos_perl: no port for $ARCH (x86_64, aarch64)" >&2; exit 2 ;;
esac
{
	grep -hv '^#' "${over[@]}" | sed -e "s|@MUSL@|$MUSL|g" -e "s|@HOST@|$HOST|g"
	printf '%s\n' "${extra[@]}"
} | awk -v hcc="$HMUSL/host-cc" -v ncc="$MUSL/nonos-cc" -v hs="$HMUSL/sysroot" -v ns="$MUSL/sysroot" \
	-v ha="$harch" -v na="$narch" '
	function swap(s, from, to,    i, out) {
		if (from == "") return s
		out = ""
		while ((i = index(s, from)) > 0) { out = out substr(s, 1, i - 1) to; s = substr(s, i + length(from)) }
		return out s
	}
	function value(k,    v) { v = line[k]; sub(/^[^=]*=\047/, "", v); sub(/\047$/, "", v); return v }
	FNR == NR { k = $0; sub(/=.*/, "", k); line[k] = $0; order[++n] = k; next }
	/^# Configuration time:/ { print "# Configuration time: " value("cf_time"); next }
	/^# Configured by *:/ { print "# Configured by     : " value("cf_by"); next }
	/^# Target system *:/ { print "# Target system     : " value("myuname"); next }
	{
		k = $0; sub(/=.*/, "", k)
		if (k in line && !(k in done)) { print line[k]; done[k] = 1; next }
		if (k in done || k ~ /^config_arg[0-9]+$/) next
		print swap(swap(swap($0, hcc, ncc), hs, ns), ha "\047", na "\047")
	}
	END { for (i = 1; i <= n; i++) if (!(order[i] in done)) print line[order[i]] }
' - "$HOST/config.sh"
