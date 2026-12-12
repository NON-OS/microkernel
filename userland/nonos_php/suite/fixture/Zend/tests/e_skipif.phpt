--TEST--
skipif
--SKIPIF--
<?php die("skip not on this machine"); ?>
--FILE--
<?php
echo "ran";
--EXPECT--
ran
