--TEST--
descriptors, directory, environment and mask changed
--FILE--
<?php
fwrite(STDOUT, "out\n");
fwrite(STDERR, "err\n");
fclose(STDOUT);
fclose(STDERR);
chdir("/");
putenv("PHP_TEST_FIXTURE=1");
umask(0);
--EXPECT--
out
err
