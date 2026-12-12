--TEST--
expectregex
--FILE--
<?php
echo "aaab";
--EXPECTREGEX--
a+b
