--TEST--
ini
--INI--
precision=3
error_reporting=E_ALL & ~E_WARNING
--FILE--
<?php
echo 1/3, "\n", ini_get("precision"), "\n", error_reporting();
--EXPECT--
0.333
3
30717
