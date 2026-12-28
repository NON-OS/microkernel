# Linux programs: what is installed

The Linux programs that come with NONOS, and where they come from.

## What is installed

Standard images carry these programs: BusyBox inside the personality, the rest in the store under `/linux` ([`tools/nix/userland.nix:225`](../../tools/nix/userland.nix#L225 "store")). The store programs are built from sources pinned by SHA-256, or for mruby by the commit its 3.4.0 tag names ([`mruby.sh:6`](../../tools/linux-userland/mruby.sh#L6 "commit")). Each is built as a static, non-PIE x86-64 musl program ([`crate.sh:11`](../../tools/linux-userland/lib/crate.sh#L11 "static")).

| Command | Program | Version |
|---|---|---|
| `sh` and the other BusyBox programs | BusyBox | 1.36.1 ([`tools/nix/userland.nix:187`](../../tools/nix/userland.nix#L187 "busybox")) |
| `python3`, also `python` and `python3.12` | CPython | 3.12.16, standard library in `/usr/lib/python312.zip` ([`sources.txt:13`](../../tools/nix/sources.txt#L13 "python")) |
| `sqlite3` | SQLite shell, with readline | 3.53.4 ([`sources.txt:19`](../../tools/nix/sources.txt#L19 "sqlite")) |
| `lua` | Lua | 5.4.9 ([`sources.txt:10`](../../tools/nix/sources.txt#L10 "lua")) |
| `zstd` | Zstandard | 1.5.7 ([`sources.txt:11`](../../tools/nix/sources.txt#L11 "zstd")) |
| `john` | John the Ripper | 1.9.0, word list in `/usr/share/john/password.lst` ([`sources.txt:12`](../../tools/nix/sources.txt#L12 "john")) |
| `perl` | Perl | 5.44.0, with a trimmed library ([`sources.txt:45`](../../tools/nix/sources.txt#L45 "perl")) |
| `tclsh`, also `tclsh8.6` | Tcl | 8.6.18 ([`sources.txt:31`](../../tools/nix/sources.txt#L31 "tcl")) |
| `mruby` | mruby | 3.4.0 ([`sources.txt:32`](../../tools/nix/sources.txt#L32 "mruby")) |
| `qjs` | QuickJS | 2026-06-04 ([`sources.txt:29`](../../tools/nix/sources.txt#L29 "quickjs")) |
| `jq` | jq | 1.8.2 ([`sources.txt:30`](../../tools/nix/sources.txt#L30 "jq")) |
| `gojq` | gojq | 0.12.19 ([`sources.txt:35`](../../tools/nix/sources.txt#L35 "gojq")) |
| `rg` | ripgrep | 15.2.0 ([`sources.txt:33`](../../tools/nix/sources.txt#L33 "ripgrep")) |
| `fd` | fd | 10.5.0 ([`sources.txt:34`](../../tools/nix/sources.txt#L34 "fd")) |
| `nano` | GNU nano | 9.2 ([`sources.txt:47`](../../tools/nix/sources.txt#L47 "nano")) |
| `make` | GNU make | 4.4.1 ([`sources.txt:48`](../../tools/nix/sources.txt#L48 "make")) |
| `openssl` | OpenSSL command line | 3.5.10 ([`sources.txt:15`](../../tools/nix/sources.txt#L15 "openssl")) |

Once the Python app image is installed from the Marketplace, `linux python3` starts its Python 3.14; the 3.12.15 above stays as `linux python3.12` and `linux python` ([Programming languages](languages.md)).

The other names (`python`, `python3.12`, `tclsh8.6`) are links in `/etc/nonos-links` ([`nonos-links:1`](../../userland/linux_userland/nonos-links#L1 "python")). The `/bin/qwenchat` programs are there too; they run the local model, see [Local AI](local-ai.md) ([`tools/nix/userland.nix:120`](../../tools/nix/userland.nix#L120 "qwenchat")).

BusyBox is built into the personality itself, so a machine with nothing in its store still runs a real Linux program. A name the Linux tree does not hold runs as a BusyBox program when BusyBox has one by that name ([`applets.rs:17`](../../userland/capsule_linux/src/linux/applets.rs#L17 "BusyBox")). Its table in the shipped binary lists 305 names, `[` and `[[` among them: `ash`, `awk`, `sed`, `grep`, `vi`, `tar`, `less`, `xxd` and the rest ([`applets_tests.rs:28`](../../userland/capsule_linux_proofs/src/tests/calls/applets_tests.rs#L28 "305")). To see what is in the tree:

```
linux sh -c 'ls /usr/bin'
```

Not tested in this release.

The incremental-mode charset files of John the Ripper are not shipped, so `john --incremental` has nothing to run with; word list and single modes have their files ([`john.sh:16-18`](../../tools/linux-userland/john.sh#L16-L18 "cp")).
