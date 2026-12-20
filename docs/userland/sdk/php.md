# PHP

This page is for a developer who writes PHP for NONOS. PHP 8.4.28 is built as a native NONOS program on the NONOS C library: `php`, the command line program, with its extensions linked in, and `libphp.a`, the embed library; the PHP source is compiled as released, with no patch (`userland/nonos_php`). Status: built. Booted on 2026-12-15, `php-test` does not start: `No space left on device` as it writes the suite under `/tmp/php-test`, at 8 GB and at 16 GB of memory ([runtime suites booted](../../release/0.9.4/runtimes-booted.md)).

## Build

```
userland/nonos_musl/build.sh target/nonos_musl
userland/nonos_php/build.sh target/nonos_php
```

`build.sh` fetches the pinned release and zlib 1.3.1, each refused unless its sha256 is the pinned one, builds zlib with `nonos-cc`, and runs configure with `--host` and the arguments of `configure.args` ([`userland/nonos_php/build.sh:4`](../../../userland/nonos_php/build.sh#L4 "out-dir")). For aarch64: `NONOS_MUSL=target/nonos_musl-aarch64 userland/nonos_php/build.sh target/nonos_php-aarch64 aarch64`.

## Hello world

```php
<?php
echo "hello from NONOS\n";
```

A script needs no build step; on NONOS no capsule runs a script of your own yet: see [Into an image](#into-an-image).

## How a call reaches NONOS

PHP is a C program, so every call goes through the C library and `__nonos_syscall` ([the system call layer](system-calls.md)). The extensions built are Core, ctype, date, filter, hash, json, mbstring without mbregex, pcre with the bundled PCRE2, random, Reflection, SPL, standard, tokenizer and zlib ([`userland/nonos_php/configure.args:21-29`](../../../userland/nonos_php/configure.args#L21-L29 "--enable-mbstring")).

## Not served

| What | Why | Code |
|---|---|---|
| shared extensions, `dl()` | no dynamic loader | [`userland/nonos_php/configure.args:13-14`](../../../userland/nonos_php/configure.args#L13-L14 "--disable-shared") |
| OPcache and its JIT, the PCRE JIT | they write machine code into memory and run it | [`userland/nonos_php/configure.args:16-20`](../../../userland/nonos_php/configure.args#L16-L20 "--without-pcre-jit") |
| `exec`, `shell_exec`, `system`, `popen` | PHP runs each command through `popen` of the C library, which starts `/bin/sh` through `posix_spawn`: only a development image carries `/bin/sh`, and a capsule without ProcessSpawn is refused with EPERM | [`userland/nonos_musl/overlay/src/nonos/spawn.c:296`](../../../userland/nonos_musl/overlay/src/nonos/spawn.c#L296 "CAP_PROCESS_SPAWN") |
| `proc_open` | PHP starts the program through a fork, which the C library answers ENOSYS | [`userland/nonos_musl/overlay/src/nonos/sys.c:737-742`](../../../userland/nonos_musl/overlay/src/nonos/sys.c#L737-L742 "SYS_execve") |
| curl, openssl, sockets, sqlite3, pdo, xml and the other extensions | each needs a library outside the release or the network; the build starts from `--disable-all` | [`userland/nonos_php/configure.args:6`](../../../userland/nonos_php/configure.args#L6 "--disable-all") |
| cgi, fpm, phpdbg | servers and a debugger that start or serve other processes | [`userland/nonos_php/configure.args:10-11`](../../../userland/nonos_php/configure.args#L10-L11 "--disable-cgi") |

## Into an image

The capsule built on this runtime is the development tool `php-test` ([`userland/capsule_php_test/Capsule.mk:15-16`](../../../userland/capsule_php_test/Capsule.mk#L15-L16 "php-test")): `libphp.a` linked with a runner, with the tests of `ext/standard/tests`, the files they read and the runner carried inside the program. A PHP program of its own reaches an image the same way, or as a capsule whose program is the `php` built here and whose script is in the store; [Putting a program into an image](capsules.md) has the steps.

## Checks

`userland/nonos_php/test/run.sh` holds the build to the native check and holds the refusals to `test/refused.expected`; `userland/nonos_php/test/php-test.steps` drives `php-test` on a development image.
