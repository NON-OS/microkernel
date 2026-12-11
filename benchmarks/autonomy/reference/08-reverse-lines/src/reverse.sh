#!/bin/sh
# Print each input line reversed.
awk '{
    s = ""
    for (i = length($0); i > 0; i--) s = s substr($0, i, 1)
    print s
}'
