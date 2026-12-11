#!/bin/sh
# Sum the integers on standard input, one per line.
awk '{
    gsub(/^[ \t]+|[ \t]+$/, "")
    if ($0 == "") next
    if ($0 !~ /^-?[0-9]+$/) { bad = 1; exit }
    total += $0
} END {
    if (bad) { print "invalid line" > "/dev/stderr"; exit 1 }
    printf "%d\n", total
}'
