# The suite of QuickJS-ng booted on NONOS, 2026-12-22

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

## Check it yourself

```
cd tools && python3 -m nonos_test262 compare ../userland/nonos_js/test262/qjs.expected SERIAL_LOG
```

## See also

- [Runtime suites booted on NONOS](runtimes-booted.md)
- [Runtimes](../../11-runtimes.md)
