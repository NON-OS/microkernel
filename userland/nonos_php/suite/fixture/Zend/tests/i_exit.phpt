--TEST--
exit
--FILE--
<?php
register_shutdown_function(function () { echo "shut"; });
echo "a";
exit(3);
echo "b";
--EXPECT--
ashut
