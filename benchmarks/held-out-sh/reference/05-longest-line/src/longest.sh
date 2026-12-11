#!/bin/sh
# Print the longest input line, the first of several.
awk 'NR == 1 || length($0) > length(best) { best = $0 } END { if (NR > 0) print best }'
