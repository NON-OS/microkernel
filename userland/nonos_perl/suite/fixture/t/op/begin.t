# An END block runs when the compilation dies, as perlmain.c of Perl has it.
END { print "ok 1\n" }
BEGIN { print "1..1\n"; $! = 0; $? = 0; die "early\n" }
