--TEST--
expectf
--FILE--
<?php
echo "n=", 42, " at ", __FILE__, "\n";
--EXPECTF--
n=%d at %sb_expectf.php
