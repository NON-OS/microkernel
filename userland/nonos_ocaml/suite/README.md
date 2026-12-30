# nonos_ocaml suite: ocaml-test

`ocaml-test` is the program of the development capsule
`userland/capsule_ocaml_test`: chosen tests of `testsuite/tests` of the
pinned OCaml release, compiled ahead by the cross `ocamlopt` of
[`../build.sh`](../build.sh) into one NONOS program, run one test a case
on a booted NONOS. This page is for someone building it, changing what it
carries or reading its records.

## What it carries

- `cases.txt`: the case list, 285 run lines and 126 skip lines, each skip
  with its reason, as `tools/nonos_ocaml/select.py` makes it of the pinned
  release: a test it runs is a native test of one file, of a directory of
  that module, with a test block `spec.py` reads and flags it knows; it
  leaves out a test that needs what one case of one program cannot give it
  (another process, files of its test directory, its own arguments, a
  signal from outside), and names each with its reason.
- the code of each run line, wrapped by `tools/nonos_ocaml/wrap.py` as a
  functor `F` in a module `t_NAME.ml`, so nothing of it runs before its
  case, with `exit` and `at_exit` those of `ocaml_test.ml`;
  `ocaml_test_cases.ml` lists the functors in the order of the list.
- the reference output of each run line, the `.reference` file of the
  test, or an empty one where the test has none, in one pack made by
  `tools/nonos_ocaml/pack.py` in the format of `ruby-test`
  (`tools/nonos_ruby/pack.py`); `pack.py` refuses a `cases.txt` that is
  not the list `select.py` makes.

## How it runs

- `runner.c` writes the pack under `/tmp/ocaml-test` with `unpack.h` of
  `userland/nonos_ruby/suite`, reads `cases.txt` (`cases.h`), starts the
  OCaml runtime once (`ocaml.h`) and keeps its place in
  `/tmp/ocaml-test.at` (`place.h` of `userland/nonos_perl/suite`), so
  `ocaml-test resume` goes on after a batch or after a case that ended
  the process, which it records as a `CRASH`. Records go to a descriptor
  of their own (`records.h`).
- After each case the runner waits up to a second for the domains it
  joined to count themselves out, then writes a `LEFT` record naming the
  case and the domains still running besides the main one (`ocaml.h`):
  every case shares one runtime and its 16 domains, so a domain left
  running takes a place from every case after it.
- `case.h` runs a case as ocamltest runs a test program: the standard
  input an empty file, the standard output and error both in
  `/tmp/ocaml-test/ocaml-test.out`, read back after it. It passes when it
  ends with 0 and that output is its reference byte for byte. The `FAIL`
  record of a case that ends with a code carries the last line of its
  output, where the runtime writes the exception of an exit with 2
  (`tail.h`).
- `ocaml_test.ml` applies the functor of the case. `exit` raises, so the
  case ends there with its code after the `at_exit` functions it
  registered, last first; an exception the case leaves prints as the
  runtime prints it and ends it with 2. After each case it puts back the
  settings of the collector, stops a memory profile, the state of
  `Random`, the recording of backtraces and the margin of the formatter,
  flushes every channel and compacts the heap, so the pools a case grew go
  back and the next case starts on what is still live, as a program of its
  own would (fixture cases `h_grow` and `h_heap`).
- The runtime asks for at most 16 domains (`OCAMLRUNPARAM=d=16`, unless
  set): [`../calls.md`](../calls.md) says why.

There is no time limit of a case: a timer signal reaches a NONOS program
only at its next C library call, so none would stop a case that loops
without one. The Ctrl-C of
each round of the steps file stops a case that hangs, and the next resume
records it as a `CRASH`. A batch stops at a case boundary after 240 s.

## Build and checks

- `build.sh [out [arch]]` wraps and packs, compiles every module with the
  flags of its test and links them, the `unix` and `threads` libraries,
  `runner.c` and `pack.c` (`compile.sh`), then holds the program to
  `tools/nonos-native-check program` and to the 16 MiB the kernel loads.
- `check.sh [out]` links the runner with the stock musl and runs it over
  `fixture/`, a tree in the shape of the release: the records of a run
  and a resume are `fixture/records.expected`. Each of 15 changes to the
  runner (the collector, the backtraces, the margin, a memory profile or
  `Random` not put back, `at_exit` not run or run first registered first,
  the formatter not flushed, a pass for any output, the exit code not
  read, standard error or input not redirected, the text of an exception,
  the running mark, the count of the program not held to the list) makes
  it fail.
- `host.sh [out]` writes the Linux reference, the same objects linked with
  the stock musl and run round after round:
  [`../test/ocaml-test.expected`](../test/ocaml-test.expected),
  `SUMMARY total 411 pass 285 fail 0 crash 0 timeout 0 skip 126`.
