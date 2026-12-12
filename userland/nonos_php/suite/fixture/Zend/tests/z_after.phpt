--TEST--
after the crash
--FILE--
<?php
@unlink(__DIR__ . "/y_crash.big.php");
echo "after";
--EXPECT--
after
