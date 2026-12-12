# Changes what a perl of its own process would take with it, after its tests.
print "1..1\nok 1\n";
$main::left = 1;
$ENV{PERL_TEST_LEFT} = 1;
umask 0;
chdir "/" or die;
close STDOUT;
close STDERR;
close STDIN;
