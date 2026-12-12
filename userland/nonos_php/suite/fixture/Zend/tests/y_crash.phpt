--TEST--
ends the process: the hard memory limit
--INI--
memory_limit=10M
--FILE--
<?php
$f = __DIR__ . "/y_crash.big.php";
$s = "<?php\n";
$n = str_repeat("A", 100);
for ($i = 0; $i < 10000; $i++) {
    $s .= "class $n { public \$a; public \$b; function f() {} function g() {} }\n";
    $n = str_increment($n);
}
file_put_contents($f, $s);
require $f;
--EXPECT--
never
