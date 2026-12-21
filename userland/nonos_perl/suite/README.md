# nonos_perl suite: perl-test

`perl-test` is the program of the development capsule
`userland/capsule_perl_test`: the NONOS perl with chosen files of its test
suite carried inside, run one file a case on a booted NONOS. This page is
for someone building it, changing what it carries or reading its records.

## What it carries

- `cases.txt`: the case list. Its run lines are the files of
  `../test/records` (op/, re/ and uni/, in that order), each of which
  passes on the build machine as a perl of its own; its skip lines name
  the files left out, each with the reason. The ten `re/uniprops*.t` files
  are skips: they read `lib/unicore/TestProp.pl`, 12 MB, and with it the
  program would pass the 16 MiB the kernel loads.
- `carry.txt`: the other files the cases open on the build machine (seen
  with strace, each case run as `../test/host.sh` runs it), by their path
  in the build tree: `t/test.pl` and the helpers of `t/`, and the modules
  and Unicode tables of `lib/` they load. `lib/Config.pm` is the one of the build, so the cases
  read the configuration of the machine `perl-test` runs on.

`tools/nonos_perl/pack.py` (`carry.py`) makes one pack of them, in the
format of `ruby-test` (`tools/nonos_ruby/pack.py`), refusing a line it does
not know or a file the build tree lacks. `tools/nonos_perl/test_pack.py`
holds the run lines to `../test/records`.

## How it runs

- `runner.c` writes the pack under `/tmp/perl-test` with `unpack.h` of
  `userland/nonos_ruby/suite`, reads `cases.txt` (`cases.h`) and keeps its
  place in `/tmp/perl-test.at` (`place.h`), so `perl-test resume` goes on
  after a batch or after a case that ended the process, which it records as
  a `CRASH`. Records go to a descriptor of their own (`records.h`).
- `case.h` runs one file from `t/`, its standard input an empty file and
  its output in `/tmp/perl-test/perl-test.out`; `interp.c` makes a perl for
  it as `perlmain.c` of Perl does (`perl_alloc`, `perl_construct`,
  `perl_parse` with `-I../lib FILE`, `perl_run`, `perl_destruct`,
  `perl_free`), with the destruction level at 1 so each perl frees what it
  made. The descriptors 0 to 2, the environment and the file mode mask are
  put back after each case (`case.h`, `env.h`).
- `tap.h` reads the output: a pass when perl ended with 0 and every test
  of the plan is ok (a test with `# todo`, its `#` not escaped as `\#`,
  counts as ok), as `../test/host.sh` gives it; a plan of `1..0` is a
  skip with its reason; anything else fails with the counts and the first
  test not ok. A case that cannot be started (`case.h`) fails with the
  reason; it is never a skip.

There is no time limit of a case: a timer signal reaches a NONOS program
only at its next C library call, so none would stop a case that loops
without one. The Ctrl-C of each
round of the steps file stops a case that hangs, and the next resume
records it as a `CRASH`.

## Build and checks

- `build.sh [out [arch]]` makes the pack from `OUT/build` of
  `../build.sh` and links `perl-test` in that tree (`perl-test.mk`: the
  link line of `perl`, with `xs_init` written by `ExtUtils::Embed`), then
  holds it to `tools/nonos-native-check program` and to the 16 MiB the
  kernel loads.
- `check.sh [host-build]` links the runner in the build of `../host.sh`
  and runs it over `fixture/`: each verdict, a case that closes its output,
  changes directory, environment and mask and the next one started clean,
  a crash resumed, the summary, the done mark, a start from a case, a batch
  stop, a refused start and refused case lists.
- `host.sh [host-build]` writes the Linux reference,
  `../test/perl-test.expected`; with `PERL_TEST_PROBE=1` it runs under the
  call probe of `userland/nonos_lua/test/probe.sh` instead, a prediction of
  a booted run.
- `../test/perl-test.steps` drives the capsule on a booted image, and
  `python3 -m nonos_libc_compare LINUX SERIAL --suite perl` compares.
