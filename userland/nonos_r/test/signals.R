# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# The host R, which carries the port of how R starts a program (proc.c),
# run by test/port.sh: the child of a timeout variant starts with the
# signals the fork of the release gave it, SIGCHLD (17) not blocked and
# SIGTTIN (21) and SIGTTOU (22) not ignored, as /proc/self/status shows.
s <- system("grep -E '^Sig(Blk|Ign):' /proc/self/status", intern = TRUE, timeout = 30)
low <- function(name) {
    line <- sub("^[A-Za-z]+:[[:space:]]*", "", grep(paste0("^", name, ":"), s, value = TRUE))
    stopifnot(length(line) == 1L, nchar(line) == 16L)
    strtoi(substr(line, 9L, 16L), 16L)
}
stopifnot(bitwAnd(low("SigBlk"), 0x10000L) == 0L)
stopifnot(bitwAnd(low("SigIgn"), 0x300000L) == 0L)
cat("signals: SIGCHLD not blocked, SIGTTIN and SIGTTOU not ignored\n")
