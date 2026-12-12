# Starts as a perl of its own would, whatever changes.t changed.
print "1..5\n";
print -f "op/after.t" ? "ok 1\n" : "not ok 1 - not run from t/\n";
print exists $ENV{PERL_TEST_LEFT} ? "not ok 2 - the environment kept\n" : "ok 2\n";
print defined $main::left ? "not ok 3 - the variable kept\n" : "ok 3\n";
print umask == 022 ? "ok 4\n" : "not ok 4 - the mask kept\n";
print defined(<STDIN>) ? "not ok 5 - read from the standard input\n" : "ok 5\n";
