# The process ends another way, with no end record: CRASH on resume.
tools::pskill(Sys.getpid(), tools::SIGKILL)
Sys.sleep(5)
