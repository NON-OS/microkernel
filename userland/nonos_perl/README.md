# nonos_perl: Perl 5 for NONOS

Perl 5.42.3 (`tools/nonos_perl/source.py`) built as native NONOS programs on
the NONOS C library (`userland/nonos_musl`): `perl`, with the XS extensions
of `ext.list` linked in, and `miniperl`. The Perl source is compiled as
released, with no patch. Nothing here runs under the Linux personality. It
builds for x86_64 and aarch64. This page is for someone building Perl for
NONOS or checking what was built and run.

## Building

For x86_64, then aarch64, each output in a directory of its own:

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_perl/build.sh target/nonos_perl
userland/nonos_musl/build.sh target/nonos_musl-aarch64 aarch64
NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_perl/build.sh target/nonos_perl-aarch64 aarch64
```

`build.sh` takes the source from `python3 -m nonos_perl` (run in `tools/`),
which fetches `perl-5.42.3.tar.xz` from www.cpan.org into
`target/src-cache` (`NONOS_SRC_CACHE`), refuses it unless its sha256 is the
pinned one, and unpacks it under `target/perl`, refusing links and paths
that leave the tree. The output is `OUT/perl`, `OUT/miniperl`, the build
tree `OUT/build` with the library under `lib/`, and `OUT/native`, what the
native check printed. `JOBS` (default 2) is the make parallelism.
Installed by `make install.perl` (x86_64): `perl`, stripped, 5 691 016 bytes
(5 704 664 on aarch64), and 1358 library files of 18 327 013 bytes, without
the `.pod` pages, headers and archives; longest path (68 bytes)
`lib/perl5/5.42.3/x86_64-linux/auto/Math/BigInt/FastCalc/extralibs.ld`; `perl5.42.3`, a second link to `perl`, is left out.

## How it is configured

A cross build, from a written `config.sh`. Configure is not run for NONOS:
its probes run the programs they build, and a NONOS program does not run on
the build machine.

1. `host.sh` builds the same release for the build machine, over the stock
   musl of the version `userland/nonos_musl/build.sh` pins
   (`userland/nonos_lua/test/host-musl.sh` makes that compiler). Configure
   runs there, on the build machine, with `-Uusedl -Uuseithreads` and
   `-Donlyextensions` from `ext.list`
   ([`userland/nonos_perl/host.sh:34`](host.sh#L34 "Configure")).
2. `nonos-config.sh` writes the `config.sh` of NONOS from that one: the
   compiler and sysroot of the stock musl become `nonos-cc` and the NONOS
   sysroot, and each line of `config.nonos` (and for aarch64 of
   `config.aarch64`) takes the place of the line of the same name. Each
   line there says why.
3. `Configure -S` writes `config.h` and the makefiles from that `config.sh`
   alone ([`userland/nonos_perl/build.sh:60`](build.sh#L60 "Configure -S")).
   The makefile is in the cross mode of Perl (`usecrosscompile`,
   `hostperl`, `hostgenerate`): the host `miniperl` runs the build steps
   that need a perl, and the host `generate_uudmap` writes the tables of
   the core.
4. `make` builds the targets of `nonos.mk`: `perl`, `miniperl` linked from
   its own objects, the Unicode tables and the extensions in pure Perl
   ([`userland/nonos_perl/build.sh:62`](build.sh#L62 "nonos.mk")).
   No target runs a program of the NONOS build.

Every object and archive of the build is then held to
`tools/nonos-native-check objects`: one that traps by itself, `syscall` on
x86_64 or `svc` on aarch64, stops the build
([`userland/nonos_perl/build.sh:68`](build.sh#L68 "objects")). `perl` and
`miniperl` are each kept only as a static PIE with no loader named,
relative relocations alone, and every function that traps the function of
that name in the NONOS C library (`tools/nonos-native-check program`).

The x86_64 values are those Configure found on an x86_64 build machine over
musl 1.2.6. `config.nonos` replaces the Configure arguments, the time, the
user, the host and system names and the library and header directories of
the build machine. What stays of it: the build tree paths of `nonos-cc`,
the NONOS sysroot and the host `miniperl`, which the build runs; the
version of the clang that `nonos-cc` runs, in `gccversion`; and the paths
of common tools as Configure found them (`full_ar`, `sh`). The aarch64
values are the same,
with the machine name and the format of `long double` written in
`config.aarch64`, and every path of the architecture library ending in that
machine name
([`userland/nonos_perl/nonos-config.sh:30`](nonos-config.sh#L30 "archname"));
no aarch64 Configure was run.

How Perl meets the calls of NONOS, and which calls it makes, is in
[`calls.md`](calls.md).

## Tests

`test/run.sh [out [arch]]` checks, on the build machine:

- for either machine, `config.sh` of the build is the one
  `nonos-config.sh` writes, with no dynamic loading, the static extensions
  of `ext.list` and every path of the architecture library ending in the
  archname of that machine; `perl` and `miniperl` pass
  `tools/nonos-native-check program`; neither names `dlopen` or `dlsym`;
  `test/trap.c`, which traps by itself, is refused as an object and as a
  program;
- on x86_64, `test/host.sh`: each file of `t/` named in `test/records/`
  (one list for each of `op/`, `re/` and `uni/`) runs from `t/` under the
  host `perl`, plain and under the call probe, and gives the record kept
  there; no call is left without a case, the refusals are those of
  `test/refused.expected`, and `fork`, `system`, `qx`, `open` with `-|` and
  `exec` fail with ENOSYS under the probe.

Which files of `t/` the lists hold, and which are left out and why, is in
[`test/README.md`](test/README.md).

The results stay in `OUT/test`. At this release both runs give 187 PASS
records, 629318 tests, and the probe refuses `fork` and `mremap` on the
way. The probe predicts a booted run and is no evidence of one.

`tools/nonos_perl/test_perl.py` and `test_unpack.py` check the pin, the
fetch, the unpack and the command. `suite/` makes `perl-test`, the program
of the development capsule `userland/capsule_perl_test`, which runs these
files on a booted NONOS ([`suite/README.md`](suite/README.md)).

## Not done yet

- No row gates a booted run. Run 033 (commit `07937d836f`, image sha256 `afb6abe7c2a8748ef82e16e7c8873b45749eea4c7c499ba512195501eea1834d`, KVM with 8 CPUs and 8 GB, serial log sha256 `eb7647a4a5a9a236a9b139ce3f07b32f00f6a01a2194cfcf809c1edbbcac5fe9`)
  gives total 202, pass 177, fail 0, crash 0, timeout 0, skip 25, every case reached: the same 177 pass as on Linux, so the same 25 are skipped, each for the reason `suite/cases.txt` gives.
  `alarm` rings at the next C library call now, but `op/alarm.t` stays skipped: it starts a second perl while its alarm runs; no booted run shows `alarm` yet.
  The run of 2026-12-15 is in [runtime suites booted](../../docs/release/0.9.4/runtimes-booted.md#results).
- Starting a program from Perl is not possible: there is no fork on NONOS,
  and Perl on Unix starts every program through one.
- The aarch64 programs are built and checked as files; no aarch64 program
  was run, on a host or on NONOS, and `config.aarch64` was not measured.
- The Nix build builds this directory only for `perl-test`
  (`upstream.perl-test` in `tools/nix/capsules.nix`).
