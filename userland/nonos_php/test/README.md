# nonos_php tests: the .phpt files php-test runs

`../suite/cases.txt` names the tests of the PHP source tree that
`php-test` runs, `run NAME` a line, and those it leaves out, `skip NAME
REASON`; NAME is the path of the `.phpt` without its suffix. `python3 -m
nonos_php.pack OUT --tree TREE --suite ../suite --cases` writes it from the
pinned release (`tools/nonos_php/select.py`), and the pack is refused when
the committed list is not that one. This page is for someone changing what
`php-test` runs or reading why a test is left out.

The directories: `Zend/tests` (the language and the engine) and, of
`ext/standard/tests`, `array`, `assert`, `class_object`, `math`,
`serialize`, `strings`, `url` and `versioning`. Of their 7120 `.phpt`
files, 6936 run and 184 are left out:

| Directory | Run | Left out |
|---|---|---|
| `Zend/tests` | 4929 | 145 |
| `ext/standard/tests/array` | 846 | 5 |
| `ext/standard/tests/assert` | 21 | 0 |
| `ext/standard/tests/class_object` | 46 | 0 |
| `ext/standard/tests/math` | 170 | 3 |
| `ext/standard/tests/serialize` | 165 | 4 |
| `ext/standard/tests/strings` | 728 | 20 |
| `ext/standard/tests/url` | 26 | 6 |
| `ext/standard/tests/versioning` | 5 | 1 |

A test is left out for the first of these it meets, in this order:

- a section the runner does not run (14: `ENV`, `STDIN`, `POST`,
  `POST_RAW`, `EXPECTHEADERS`, `FILE_EXTERNAL`, `PHPDBG`, `XFAIL`,
  `FLAKY`);
- an extension the build leaves out (115: `zend_test`, the test extension
  of PHP, for 83 of them; then session, gmp, opcache, simplexml, pcntl,
  curl, xml, posix, pdo, pdo_sqlite, intl, ffi);
- an expectation of the process ending with a signal (1: the hard memory
  limit kills the process, which would end `php-test` with it);
- in `FILE`, `SKIPIF` or `CLEAN`, a start of another process (28:
  `exec`, `proc_open`, backticks, `PHP_BINARY` and the like), the network
  (12), a timer or a wait (10: `set_time_limit`, `sleep` and the like), or
  a file outside the directory of the test (none at this release);
- `Zend/tests/arginfo_zpp_mismatch.inc`, which calls every function,
  `chroot` and `proc_nice` among them (2);
- an INI value with a placeholder run-tests.php fills in (2: `{PWD}`,
  `{TMP}`), or errors sent to the standard error (none).

No test is left out for failing: every one of the 6936 passes or skips
itself on the build machine (`../suite/host.sh`: 6840 pass and 96 skip by
their `SKIPIF`, such as the tests for 32-bit machines).

`php-test.expected` is the Linux reference of the whole list:
`SUMMARY total 7120 pass 6840 fail 0 crash 0 timeout 0 skip 280`.
`refused.expected` holds the refusals the call probe meets on the way.
