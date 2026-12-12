--TEST--
output too large, written a part at a time, from SKIPIF and FILE
--SKIPIF--
<?php
$part = str_repeat("x", 1 << 16);
for ($i = 0; $i < 144; $i++) echo $part;
--FILE--
<?php
$part = str_repeat("x", 1 << 16);
for ($i = 0; $i < 144; $i++) echo $part;
--EXPECTF--
%s
