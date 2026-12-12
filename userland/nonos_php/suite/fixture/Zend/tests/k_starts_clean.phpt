--TEST--
starts clean
--FILE--
<?php
echo basename(getcwd()), "\n";
var_dump(getenv("PHP_TEST_FIXTURE"), umask(), fread(STDIN, 10), function_exists("left_over"));
--EXPECT--
php-test
bool(false)
int(18)
string(0) ""
bool(false)
