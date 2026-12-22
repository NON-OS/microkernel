# JavaScript suites booted on NONOS, 2026-12-22

The suite QuickJS-ng runs as its own `make test`, carried inside the
development tool `test262` and run as `test262 qjs`
([capsule_test262](../../../userland/capsule_test262/README.md)), on one
booted development image, held against the same runner on Linux. It runs
with the `qjs:std`, `qjs:os` and `qjs:bjson` modules that `js` gives a
script, so it holds the C library under them. This is a measurement, not
a gate: row O-R6 of [applications, runtimes, installation](os-apps.md)
stays open.

## The image

| Item | Value |
|---|---|
| Commit | `07937d836f`, on `main` |
| Built with | `tools/nonos-dev-image --profile dev --with-feature nonos-capsule-test262` |
| Image | sha256 `afb6abe7c2a8748ef82e16e7c8873b45749eea4c7c499ba512195501eea1834d` |
| Machine | QEMU with KVM, 8 cores, 8 GB |
| How | `userland/nonos_js/test262/qjs.steps`, driven by `tools/nonos-drive` |
| Serial log | sha256 `0955683e451f17a9334025b772889564c8cc13654e5cb34f9791aeeeadf034d2`, ending `[EXIT] code=1 tool.test262` |

## Results

| Suite | NONOS | Linux reference |
|---|---|---|
| QuickJS-ng v0.15.1, `test262 qjs` | 63 of 63, one test failing that Linux passes | 63 of 63, none failing ([`qjs.expected`](../../../userland/nonos_js/test262/qjs.expected)) |

The one loss is `test/test_std.js`, at its line 120:
`TypeError: cannot read property 'readAsString' of null`. There
`std.popen` starts `/bin/sh` to run `cat`, and the C library refuses the
spawn with EPERM, since the runner held no ProcessSpawn
([`spawn.c:16`](../../../userland/nonos_musl/overlay/src/nonos/spawn.c#L16 "EPERM")).
The error reaches the log from the event loop after run-test262 counted
the file, so the count says 63 of 63 while the comparison names the file.
The rest of `test_std.js` did not run in this boot: `test_os`,
`test_os_exec`, the timers and `test_stdio_close` come after `test_popen`.

## test262, run 025r

On a development image built from `d6bf730efe` with KVM, the runner over
test262 on a packages drive (`userland/nonos_js/test262/run.sh`):

| Suite | NONOS | Linux reference |
|---|---|---|
| test262, `test262 -c /pkg/test262.conf -d /pkg/test262/test` | 42286 of 42345 pass: `Result: 59/42345 errors, 4963 excluded, 5858 skipped` | 42339 of 42398 pass: `Result: 59/42398 errors, 4910 excluded, 5858 skipped` |

The comparison named one test lost on NONOS,
`language/expressions/assignment/destructuring/iterator-destructuring-property-reference-target-evaluation-order.js`,
which fails on Linux with the same error: in the Linux log the Result line
had landed inside that error line, and the reader dropped it. It now counts
such an error, so the two runs fail the same 59 tests. The 53 tests fewer and
53 more excluded on NONOS are `staging/explicit-resource-management`: the
runner reads `/pkg/test262.conf` from another directory, which lost the `!`
entry that keeps them in. The runner now carries a patch for that
(`userland/nonos_js/test262/patches/include-mark.patch`); run so on Linux,
the patched runner gives the Linux totals above. Neither fix has booted yet.

## Check it yourself

```
cd tools && python3 -m nonos_test262 compare ../userland/nonos_js/test262/qjs.expected SERIAL_LOG
```

## See also

- [Runtime suites booted on NONOS](runtimes-booted.md)
- [Runtimes](../../11-runtimes.md)
