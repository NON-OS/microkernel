#!/bin/sh
# Print a text N times on one line.
usage() {
    echo "usage: sh src/repeat.sh N TEXT" >&2
    exit 2
}
[ "$#" -eq 2 ] || usage
case $1 in
    '' | *[!0-9]*) usage ;;
esac
i=0
while [ "$i" -lt "$1" ]; do
    printf '%s' "$2"
    i=$((i + 1))
done
printf '\n'
