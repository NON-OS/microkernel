# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# R with every start refused (test/port.sh, test/refuse.c): utils and stats
# load, each way R starts a program gives status 127 with no R error, and
# no refused start leaves a descriptor open.
library(utils)
library(stats)
stopifnot(is.null(utils::osVersion))
stopifnot(identical(unname(Sys.which("uname")), ""))
x <- system("uname -a", intern = TRUE)
stopifnot(length(x) == 0L, identical(attr(x, "status"), 127L))
y <- suppressWarnings(system("uname -a", intern = TRUE, timeout = 30))
stopifnot(length(y) == 0L, identical(attr(y, "status"), 127L))
stopifnot(identical(suppressWarnings(system("uname -a")), 127L))
stopifnot(identical(suppressWarnings(system("uname -a", timeout = 30)), 127L))
p <- pipe("uname -a")
stopifnot(length(readLines(p)) == 0L)
close(p)
# A refused start leaves no descriptor open: twenty of each way to read one.
fds <- function() length(list.files("/proc/self/fd"))
n <- fds()
for (i in 1:20) {
    p <- pipe("uname -a"); readLines(p); close(p)
    suppressWarnings(system("uname -a", intern = TRUE, timeout = 30))
    suppressWarnings(system("uname -a", intern = TRUE))
}
stopifnot(identical(fds(), n))
writeLines("left for R_CleanTempDir", file.path(tempdir(), "kept"))
cat("port: utils and stats loaded, every start status 127\n")
