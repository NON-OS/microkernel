--TEST--
fatal
--FILE--
<?php
nope();
--EXPECTF--
Fatal error: Uncaught Error: Call to undefined function nope() in %s:%d
%A
