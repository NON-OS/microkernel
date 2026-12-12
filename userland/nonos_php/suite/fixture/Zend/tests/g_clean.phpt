--TEST--
clean
--SKIPIF--
<?php echo "ready";
--FILE--
<?php
file_put_contents(__DIR__ . "/g_clean.tmp", "x");
echo "written";
--CLEAN--
<?php
unlink(__DIR__ . "/g_clean.tmp");
echo "cleaned";
--EXPECT--
written
