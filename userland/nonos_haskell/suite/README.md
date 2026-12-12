# nonos_haskell suite: haskell-test

`haskell-test` is the program of the development capsule
`userland/capsule_haskell_test`: chosen tests of `testsuite/tests` of the
pinned GHC release, compiled ahead by the cross compiler of
[`../build.sh`](../build.sh) into one NONOS program of the threaded
runtime, run one test a case on a booted NONOS. This page is for someone
building it, changing what it carries or reading its records.

## What it carries

- `cases.txt`: the case list, 210 run lines and 143 skip lines, each skip
  with its reason, as `tools/nonos_haskell/select.py` makes it of the
  `all.T` files of four directories of the release:
  `numeric/should_run`, `array/should_run`, `concurrent/should_run` and
  `codeGen/should_run`. A test it runs is a `compile_and_run` entry of one
  line whose setup only speaks of another platform, another way or the
  speed of the run (`setup.py`; a test of two capabilities is a skip, as
  the runtime here has one), with flags it knows, one `.hs` file with a
  `.stdout` file and no `.stdin` or output on its standard error, and
  nothing in its source that one case of one program cannot give it: its
  arguments, another process, a signal, the standard input, a C callback
  made at run time, a setting or counter of the whole program, a library
  `build.sh` does not build (`text.py`).
- the code of each run line, wrapped by `tools/nonos_haskell/wrap.py` as
  the module `Case_DIR_NAME`, its flags as its `OPTIONS_GHC`; `Cases.hs`
  lists their `main` actions in the order of the list.
- the expected output of each run line, the `.stdout-ws-64` file of the
  test where it has one and its `.stdout` file otherwise, in one pack made
  by `tools/nonos_haskell/pack.py` in the format of `ruby-test`
  (`tools/nonos_ruby/pack.py`); `pack.py` refuses a `cases.txt` that is
  not the list `select.py` makes.

## How it runs

- `runner.c` writes the pack under `/tmp/haskell-test` with `unpack.h` of
  `userland/nonos_ruby/suite`, reads `cases.txt` (`cases.h`), starts the
  runtime once with `hs_init` (`haskell.h`) and keeps its place in
  `/tmp/haskell-test.at` (`place.h` of `userland/nonos_perl/suite`), so
  `haskell-test resume` goes on after a batch or after a case that ended
  the process, which it records as a `CRASH`. Records go to a descriptor
  of their own (`records.h`).
- `case.h` runs a case as the testsuite runs a test program: the standard
  input an empty file, the standard output and error both in
  `/tmp/haskell-test/haskell-test.out`, read back after it. It passes when
  it ends with 0 and that output is its expected output byte for byte,
  both read as lines as the testsuite reads them (`lines.h`: the line
  break at the end of either is not held against it).
- `HaskellTest.hs` runs the `main` of the case through `foreign export`:
  UTF-8 handles, the standard output block buffered and the standard
  error not, as GHC sets them for a file; `exitWith` ends the case with its
  code, and any other exception left prints as the top handler of GHC
  prints it and ends the case with 1. Every thread the case started and
  left is killed after it. Then, with the output going to another file, a
  major collection runs the finalizers the case left: a program that ends
  runs none, so their output belongs to no case (`haskell.h`).

There is no time limit of a case. The Ctrl-C of each round of the steps
file stops a case that hangs, and the next resume records it as a
`CRASH`. A batch stops at a case boundary after 240 s.

## Build and checks

- `build.sh [out [arch]]` wraps and packs, then compiles every module with
  the cross compiler and links them, `HaskellTest.hs`, `runner.c` and
  `pack.c` with the threaded runtime, `-fPIC -pie`; the program is held to
  `tools/nonos-native-check program` and to the 16 MiB the kernel loads.
- `host.sh [out]` writes the Linux reference, the same objects linked with
  the stock musl (`../test/host-cc.sh`) and run round after round:
  [`../test/haskell-test.expected`](../test/haskell-test.expected).
