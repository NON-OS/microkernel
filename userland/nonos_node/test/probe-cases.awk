# How the NONOS C library answers each Linux-numbered call, read from the
# switch cases of its sources (userland/nonos_musl/overlay/src/nonos/*.c):
#   awk -f probe-cases.awk overlay/src/nonos/*.c
# One line per case label: the call and "forward" (the library does work
# for it), an errno name (the case is only `return -ERRNO;`, a fixed
# refusal) or "=N" (the case is only `return N;`, a fixed answer). Labels
# that share one statement share its answer. A call no file has a case for
# is not listed: the library answers it ENOSYS.
function flush(kind,   i) {
	for (i = 1; i <= n; i++) print pending[i], kind
	n = 0
}
function decide(code) {
	if (code ~ /^return -E[A-Z0-9]+;$/) flush(substr(code, 9, length(code) - 9))
	else if (code ~ /^return [0-9]+;$/) flush("=" substr(code, 8, length(code) - 8))
	else flush("forward")
}
/^[ \t]*(#|\/\*|\*[ \/]|\*$)/ { next }
{
	line = $0
	gsub(/\/\*.*\*\//, "", line)
	while (match(line, /case SYS_[a-z0-9_]+:/)) {
		pending[++n] = substr(line, RSTART + 5, RLENGTH - 6)
		line = substr(line, RSTART + RLENGTH)
	}
	gsub(/^[ \t]+|[ \t]+$/, "", line)
	if (n && line != "") decide(line)
}
