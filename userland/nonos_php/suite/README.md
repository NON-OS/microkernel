# nonos_php suite: php-test

`php-test` is the program of the development capsule
`userland/capsule_php_test`: the NONOS PHP with chosen tests of its source
tree carried inside, run one `.phpt` a case on a booted NONOS, as
run-tests.php of the release runs it. This page is for someone building
it, changing what it carries or reading its records.

## What it carries

- `cases.txt`: the case list, 6936 run lines and 184 skip lines, each skip
  with its reason; [`../test/README.md`](../test/README.md) says which
  tests and why.
- `NAME.case` for each run line, made from `NAME.phpt` by
  `tools/nonos_php/carry.py`: the sections the runner runs, each as a line
  `KEY SIZE`, the bytes and a newline. `INI` holds the settings of the test
  as `php -d` takes them, one a line, as run-tests.php passes them;
  `SKIPIF`, `FILE` and `CLEAN` the scripts; `EXPECT` the trimmed text the
  output must equal, or `RE` the pattern it must match whole: that of
  `EXPECTREGEX`, or the one run-tests.php makes of `EXPECTF`
  (`tools/nonos_php/phpt.py`).
- every other file of the test directories: the `.inc` files and data the
  tests read.

`tools/nonos_php/pack.py` makes one pack of them, in the format of
`ruby-test` (`tools/nonos_ruby/pack.py`), and refuses a `cases.txt` that is
not the list `select.py` makes of the pinned release.

## How it runs

- `runner.c` writes the pack under `/tmp/php-test` with `unpack.h` of
  `userland/nonos_ruby/suite`, but for the `NAME.case` files, which stay
  in memory (`held.h`): the vfs lets one client create 2048 names, and the
  cases alone are 6936. It reads `cases.txt` (`cases.h`) and keeps its
  place in `/tmp/php-test.at` (`place.h` of `userland/nonos_perl/suite`),
  so `php-test resume` goes on after a batch or after a case that ended the
  process, which it records as a `CRASH`. Records go to a descriptor of
  their own (`records.h`).
- `case.h` runs a case as run-tests.php does: `SKIPIF`, and a case it
  skips ends there with its reason; then `FILE`; then `CLEAN`, its output
  left out. Each script is written next to the files of its test, runs
  with the standard input an empty file and the descriptors 1 and 2 on
  `/tmp/php-test/php-test.out`, which is read back after it, and is
  removed after.
- Each script runs in a PHP engine of its own, as `php -d ... -f SCRIPT`
  runs it ([`ini.h:14`](ini.h#L14 "php_test_script")): the engine started
  with the settings run-tests.php gives every test and then those of the
  test, the script opened as a file, the first line skipped when it starts
  with `#!`, the constants `STDIN`, `STDOUT` and `STDERR`, and the engine
  shut down after, so nothing of one script stays for the next. The SAPI
  is that of `embed` with the output and headers of the CLI program, and
  named `cli`, as tests and PHP itself look at that name (`sapi.c`).
- `compare.h` gives the verdict as run-tests.php does: the output trimmed,
  each `\r\n` made `\n`, equal to `EXPECT` or matching `RE` with the
  bundled PCRE2 (`match.c`, `^` and `$` around it, `.` matching newlines);
  output past 8 MiB fails. A case that cannot be written, read or started
  fails with the reason; it is never a skip.

There is no time limit of a case: a timer signal reaches a NONOS program
only at its next C library call, so none would stop a case that loops
without one. The Ctrl-C of
each round of the steps file stops a case that hangs, and the next resume
records it as a `CRASH`.

## Build and checks

- `build.sh [out [arch]]` makes the pack from the pinned release and links
  `php-test` in `OUT/build` of `../build.sh` (`php-test.mk`: the runner,
  the SAPI and `libphp.a` with the libraries of `php`), then holds it to
  `tools/nonos-native-check program` and to the 16 MiB the kernel loads.
- `check.sh [host-build]` links the runner in the build of `../host.sh`
  and runs it over `fixture/`: each verdict (`EXPECT`, `EXPECTF`,
  `EXPECTREGEX`, a pattern that matches only a part, a fatal error, `exit`,
  output past the limit), `SKIPIF`, `INI`, `CLEAN`, output on `STDOUT`
  and `STDERR`, a shebang line, a case that starts clean after one that
  changed the engine, a skip of the list, a crash resumed, the summary,
  the done mark, a start from a case, a batch stop and refused starts.
  Each of 16 changes to the runner (a pass for any output, skips not
  read, no trim, the pattern not anchored, the output limit, `CLEAN` not
  run, `INI` not passed, no shebang skip, standard input or error not
  redirected, no exit code, no done mark, no place file check, scripts
  left, a setup failure as a skip, the constants not registered) makes it
  fail.
- `host.sh [host-build]` writes the Linux reference,
  `../test/php-test.expected`; with `PHP_TEST_PROBE=1` it runs under the
  call probe of `userland/nonos_lua/test/probe.sh` instead, a prediction of
  a booted run.
- `../test/php-test.steps` drives the capsule on a booted image, and
  `python3 -m nonos_libc_compare LINUX SERIAL --suite php` compares.
