# Runtime suites booted on NONOS, 2026-12-15

The upstream test suites of seven language runtimes, run on one booted
development image and held against the Linux reference each runner keeps.
This is a measurement, not a gate: no row of
[applications, runtimes, installation](os-apps.md) changes status on it.

> [!IMPORTANT]
> Lua and Perl give the same counts as their Linux reference. OCaml reaches
> the last case over four boots, with 2 failures and 3 hung cases that Linux
> passes; Erlang runs to the end with 57 failures against 37 on Linux. Ruby,
> Zig and PHP do not finish a run yet. Go is in [O-R4](os-apps.md#runtimes-and-compilers).
> A [second image](#a-second-image-2026-12-15) on later `main` repeats the Lua and
> Perl counts and fails seven OCaml `parallel` cases. On a
> [third image](#a-third-image-2026-12-16) those seven pass, OCaml from case
> 243 has one failure Linux does not, and `libc-test` passes 317 of 345
> against 322 on Linux.

## The image

| Item | Value |
|---|---|
| Commit | `396bb3a06b2e11a00992689ff26829f01145ea8b`, on `main`, tree `7a602e57fce8606d8757dd68e3083ed4fe7af5c3` |
| Built with | `tools/nonos-dev-image --profile dev`, with `--with-feature` for `nonos-capsule-lua-test`, `-perl-test`, `-php-test`, `-ocaml-test`, `-erlang-test`, `-ruby-test`, `-zig-test`, `-zig-std` and `-go-std` |
| Image | sha256 `63af4ca1e1730ab4b6415790f98505f92c00ede04f3d4f6e32006750eb7c4bb4` |
| Machine | QEMU with KVM, 8 cores, 8 GB, 1920x1080 |
| How | each runner typed in the Terminal, and `<runner> resume` after every `BATCH` line |

## Results

| Suite | NONOS | Linux reference | Notes |
|---|---|---|---|
| Lua 5.5.1, `lua-test` | total 30, pass 27, fail 1, skip 2 | the same | `literals.lua:300` fails on Linux too, on musl ([`capsule_lua_test`](../../../userland/capsule_lua_test/README.md)) |
| Perl, `perl-test` | total 202, pass 177, fail 0, skip 25 | the same ([`perl-test.expected`](../../../userland/nonos_perl/test/perl-test.expected)) | |
| OCaml, `ocaml-test` | 411 cases: pass 280, fail 2, 3 hung, skip 126 | pass 285, skip 126 ([`ocaml-test.expected`](../../../userland/nonos_ocaml/test/ocaml-test.expected)) | fail: `parallel/domain_id.ml`, `weak-ephe-final/weaktest_par_load.ml`; hung over 7 minutes: `lib-systhreads/testpreempt.ml`, `parallel/join.ml`, `weak-ephe-final/weaklifetime.ml`; four boots, resumed with `ocaml-test 207`, `244` and `283` |
| Erlang, `erlang-test` | total 4250, pass 2178, fail 57, skip 2015 | pass 2197, fail 37, skip 2016 ([`erlang-test.expected`](../../../userland/nonos_erlang/test/erlang-test.expected)) | the first booted run; most failures in `tar_SUITE` 12, `filelib_SUITE` 11, `y2k_SUITE` 7, `nif_SUITE` 5 |
| Ruby, `ruby-test` | to case 149: pass 97, fail 26, crash 20, skip 6 | total 1716, pass 1532, fail 46, skip 138, written on 2026-12-20 ([`ruby-test.expected`](../../../userland/nonos_ruby/test/ruby-test.expected)) | no `SUMMARY`; see Limits |
| Zig, `zig-std` | cases 0 to 314: all pass but the two that hung | total 3406, pass 3374, skip 32 ([`capsule_zig_std`](../../../userland/capsule_zig_std/README.md)) | hung at `Thread.test.setName,_getName` (209) and `heap.SafeAllocator fuzz_multi_threaded` (314); the run from case 315 on is not finished |
| PHP, `php-test` | does not start | total 7120, pass 6840, skip 280 ([`php-test.expected`](../../../userland/nonos_php/test/php-test.expected)) | `could not write the suite under /tmp/php-test: No space left on device`, at 8 GB and at 16 GB of memory; a later image runs every case, the same as Linux ([`nonos_php`](../../../userland/nonos_php/README.md#not-done-yet)) |

## A second image, 2026-12-15

Built the same way from `41c85c4800665f699af5eafc665e8fb5a1f4dc99` on `main`
(tree `b9e2e2d0ef5fd0b4c720989c29f08cb59aacda67`),
image sha256 `d79f41439d8cef092604bfbe6f1d6f019b3c979a1f3e595b33c76bd07f317c8e`.

| Suite | NONOS | Against the first image |
|---|---|---|
| Lua, `lua-test` | total 30, pass 27, fail 1, skip 2 | the same |
| Perl, `perl-test` | total 202, pass 177, fail 0, skip 25 | the same |
| OCaml, `ocaml-test 207` | seven cases fail at once with exit 2: `parallel/domain_dls.ml`, `domain_dls2.ml`, `domain_id.ml`, `join.ml`, `prodcons_domains.ml`, `tak.ml`, `test_issue_11094.ml`; `weaklifetime.ml` does not hang | worse: on the first image only `domain_id.ml` failed and `join.ml` hung; the cause is not known |
| Erlang, `erlang-test` | no `SUMMARY`: the run stopped after 10 of its 11 `BATCH` lines were resumed | not comparable |

## A third image, 2026-12-16

Built from `710b71113e79a7ec819405906d309dc474ee0bb5` on `main`
(tree `29c33849693f90d82d680869a9ada8f9ca574ce1`) with the features of the
first image and `nonos-tool-capsules`, image sha256
`657ff4ecbd41d72b1cbfee05e46753a416858c85ef1bef389394e2227fe4947e`.
QEMU with KVM, 8 cores, 8 GB; one boot for each row.

| Suite | NONOS | Reference | Serial log sha256 |
|---|---|---|---|
| C library, `libc-test` | total 345, pass 317, fail 19, crash 3, timeout 1, skip 5 | stock musl on Linux: pass 322, fail 18, skip 5 (log `630a3580318d7b7aa1825f825fe95bfb1d054810c6b1324586c8ef3cce34a3c8`); both pass 316; Linux alone passes `popen`, `pthread_cancel-points`, `sem_open`, `spawn`, `vfork` and `sem_close-unmap`, NONOS alone `strptime` | `62ef9fcb46cb3f4e8ffdfc2604b3651d1ae34589f08effef9e4c6850bef15322` |
| OCaml, `ocaml-test` | every case to 242 passes or skips, `testpreempt.ml` among them; `parallel/join.ml` (243) then gives no verdict for 90 minutes | Linux passes `join.ml` | `2db411b580ae95903ce608285626bfba98ecd117c3c657885b984446f226443c` |
| OCaml, `ocaml-test 243`, at 1920x1080 | cases 243 to 411: pass 41, fail 1, skip 126; `join.ml` passes, as do the seven `parallel` cases of the second image; the fail is `weak-ephe-final/weaktest_par_load.ml`, which fails on every image | Linux passes `weaktest_par_load.ml` | `300a875a226c86eb481b3fb93ea5c926db4f77f56b20d349327773c315728173` |

`join.ml` hung only after the 242 cases before it. Alone, it and `weaktest_par_load.ml`
pass 5 of 5 on [a boot of 2026-12-22](../../../userland/capsule_ocaml_test/README.md#not-done-yet).

## Limits

- One machine, and one run of each suite per image. The OCaml figures of the
  first image add up four boots, so there is no one `SUMMARY` line for it.
- Ruby: the log has 21 `Segmentation fault` lines in `bootstraptest` cases,
  the first at `test_autoload.rb@25`; past case 149 the interpreter writes
  no more records, not even the `TIMEOUT` record its runner writes for a
  case past 180 s
  ([`capsule_ruby_test`](../../../userland/capsule_ruby_test/README.md)).
  The first fault, likely in a thread of `ruby-test`, is a user write to a present
  page without the user bit, which is how a `PROT_NONE` page is mapped
  ([`src/syscall/microkernel/memory/mmap.rs:50`](../../../src/syscall/microkernel/memory/mmap.rs#L50 "PROT_NONE")),
  one stack slot below the stack pointer. The cause is in the C library: a
  detached thread, as every Ruby thread is, unmapped its own stack and then
  made a call that pushed onto it, where the next thread stack may already
  be mapped
  ([`__unmapself.s`](../../../userland/nonos_musl/overlay/src/thread/x86_64/__unmapself.s "__unmapself")).
  The exit now finds the wake count before the unmap and uses only
  registers after it. Not yet confirmed by a booted run.
- Zig: `Thread.test.setName,_getName` hung because `prctl` refused
  `PR_SET_NAME`: the thread under test returned with the error before it
  set the event the main thread waits on. The C library now keeps the name a
  thread gives itself
  ([`thread_name.c:44`](../../../userland/nonos_musl/overlay/src/nonos/thread_name.c#L44 "PR_SET_NAME")).
  Not yet confirmed by a booted run.
- Erlang: the emulator did not exit after a `BATCH` line; Ctrl+C, then
  `erlang-test resume`, went on. The C library now ends every thread on
  an exit from any thread
  ([`sys.c:204`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L204 "exit_with")).
  A boot of 2026-12-21 at `5a0233214c` passes 2195 against 2197 on Linux
  ([`capsule_erlang_test`](../../../userland/capsule_erlang_test/README.md#not-done-yet)).
  The exit itself is not yet confirmed.
- The screen locks after 5 idle minutes by default and takes the keys typed
  after that. Set Settings, Security, `Auto-lock after idle` to 0 before a
  long run.
- Not run yet in this measurement: `go-std`, `zig-test`, and clang and
  rustc on NONOS (`cc-test`, `rustc-test`).

## Check it yourself

Build the image as above, boot it, and type a runner name in the Terminal.
Each runner README gives the steps file `tools/nonos-drive` replays and the
`nonos_libc_compare` line that holds the NONOS verdicts against the Linux
ones by name, for example
[`capsule_erlang_test`](../../../userland/capsule_erlang_test/README.md):

```
python3 -m nonos_libc_compare LINUX_LOG SERIAL_LOG --suite erlang
```

## See also

- [Applications, runtimes, installation](os-apps.md)
- [Section B screenshots](../../media/shots/apps.md)
- [JavaScript suites booted](quickjs-booted.md)
