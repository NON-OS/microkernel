--TEST--
pass, after a SKIPIF that is the first script of the process
--SKIPIF--
<?php
--FILE--
<?php
function left_over() {}
echo "hello\n";
var_dump(fstat(STDIN)["size"]);
--EXPECT--
hello
int(0)
