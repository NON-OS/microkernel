# capsule_ruby_test

The tests of CRuby on a booted NONOS, on CRuby built for the NONOS C
library: `ruby-test`, the NONOS ruby of the pinned release with the
bootstrap tests, a list of `test/ruby` files, the `test/unit` of the CRuby
tree and the Ruby library carried inside, built by
`userland/nonos_ruby/suite/build.sh` and run by
`userland/nonos_ruby/suite/driver.rb`. This directory holds the capsule
declaration; the build, the runner and their checks are
`userland/nonos_ruby`. It is for someone who wants to see what the upstream
Ruby tests do on a booted NONOS.

## Role

A development tool capsule, on a development image alone. `CAPSULE_DEV_ONLY
:= 1` in `Capsule.mk` keeps it out of every release signing: only the seal
of a development image (`tools/nonos-dev-image`) signs it, with the
throwaway keys of that image, and the kernel names it only with
`nonos-dev-attest` and `nonos-capsule-ruby-test` (`tools/nix/config.nix`
refuses the feature outside a development image).

The program writes what it carries under `/tmp/ruby-test` and starts the
interpreter on the runner there, with RubyGems off and the carried library
on the load path. The runner takes the cases of
`userland/nonos_ruby/suite/cases.txt` in order, one at a time, in that one
interpreter: each assertion of the listed `bootstraptest` files, then each
listed `test/ruby` file under `test/unit`. It prints records in the shape of
the libc-test runner: `RUN N NAME`, then `PASS NAME`, `FAIL NAME (WHY)` or
`TIMEOUT NAME (WHY)` for an assertion or a file past its limit of 180 s,
or still running 30 s past it, stuck where the limit cannot reach it; the
runner then ends and the next resume goes on after it (`suite/watch.rb`),
`SKIP NAME: WHY` for a case it does not run, a `CRASH
NAME` for a case that ended the process or was stopped, `BATCH` where a
batch of about 120 s stops, or where a case left a Ractor running, which
nothing ends from inside the interpreter (the resume starts a fresh one),
and a final `SUMMARY total ... pass ... fail ... crash ... timeout ... skip
...`. What the tests print goes to the
Terminal between the records.

## Capabilities

`CAPSULE_REQUIRED_CAPS := 0x59`, `CAPSULE_OPTIONAL_CAPS := 0x100`,
`CAPSULE_CAPS_CEILING := 0x159`:

- `0x01` CoreExec, `0x10` Memory: run and the heap.
- `0x08` IPC, `0x40` FileSystem: the vfs service, for the carried files and
  the place of the runner under `/tmp` and the files the tests make.
- `0x100` Debug, optional: lets the records reach the serial console, where
  a boot lane reads them. Nothing fails without it.

No network and no process spawn: the listed tests need neither, and a test
that would start a process is skipped by the runner.

Endpoints: service `service:5248:tool.ruby-test`, reply
`reply:5249:endpoint.tool.ruby-test.reply`.

## Interface

No IPC protocol of its own. The Terminal runs it as `ruby-test` (from the
first case), `ruby-test N` (from case N) or `ruby-test resume` (from
`/tmp/ruby-test.at`), with its output on the Terminal and, with Debug, on
serial.

## State and privacy

`/tmp/ruby-test` holds the carried files, `/tmp/ruby-test.at` the place and
counts of the run, and `/tmp/ruby-test.done` marks a finished run in this
boot; all live in `/tmp` and go with the boot. The files the tests make are
their own. It holds no device, graphics or key authority.

## Build and test

- `make target/upstream-ruby-test/bin/ruby-test`, or the Nix build of a
  development image with `nonos-capsule-ruby-test` (`upstream.ruby-test` in
  `tools/nix/capsules.nix`).
- On the build machine: `userland/nonos_ruby/suite/check.sh` checks the
  runner and the carried pack on Linux; `userland/nonos_ruby/suite/host.sh`
  writes the Linux reference, the same runner and files run by a ruby of
  the pinned release built for Linux.
- On NONOS, `tools/nonos-drive --steps userland/nonos_ruby/test/ruby-test.steps`:
  setup, then 16 rounds of `ruby-test resume`. `python3 -m
  nonos_libc_compare LINUX_LOG SERIAL_LOG --suite ruby` holds the NONOS
  verdicts against the Linux ones by name.

## Not done yet

- The run booted on 2026-12-15 stopped at case 149 with no `SUMMARY`:
  pass 97, fail 26, crash 20, skip 6
  ([runtime suites booted](../../docs/release/0.9.4/runtimes-booted.md#results)).
- The Linux reference, written by `host.sh` with ruby 4.0.9 built for
  Linux on 2026-12-20, gives total 1716, pass 1532, fail 46, skip 138
  ([`ruby-test.expected`](../nonos_ruby/test/ruby-test.expected)). No
  booted run has reached the end to compare with it.
- The aarch64 program is built, 15 263 336 bytes, and checked as a file;
  it was not run.
