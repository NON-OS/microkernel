# q() in the middle of the file ends this case alone, with its verdict.
cat("before\n")
q(status = 0)
cat("never\n")
