# A shared object NONOS does not link is refused as dlopen refuses it
# (dynload.c), and a package linked into the program is found and runs.
r <- tryCatch(dyn.load("/nonexistent/unknown.so"), error = function(e) "refused")
stopifnot(identical(r, "refused"))
library(splines)
stopifnot("spline_basis" %in% names(getDLLRegisteredRoutines("splines")$.Call))
stopifnot(dim(bs(1:10, df = 4)) == c(10, 4))
