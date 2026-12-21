# nonos_go

The Go port: Go 1.27.4 with patches that add `GOOS=nonos` for
`amd64` and `arm64`. The result is an ordinary Go installation for the build
machine that also targets NONOS:

```
GOOS=nonos GOARCH=amd64 $OUT/go/bin/go build -o prog .
```

gives a static PIE that runs as a NONOS capsule. The runtime and the
`syscall` package call the kernel through the Mk syscalls (nonos-sys-v1);
files, time and randomness go to the NONOS services, sockets and names to
`net.sockets` and `net.dns`, and child processes start with `MkProcSpawn`.

## Parts

- [The patches, the build, and native builds checked](docs/build.md)
- [The Go tools as NONOS programs, and what go build asks of the system](docs/tools.md)
- [Tests, known gaps and figures](docs/tests.md)

## Installed size

The GOROOT of the Go toolchain for one machine, as
`build-tools.sh` lays it out from `build.sh` at patch 0025: 102 435 748
bytes for amd64 and 99 179 428 for arm64, in 3981 files. Of that, the
four images (`go`, `compile`, `asm`, `link`, linked with `-s -w`, no
symbol table and no DWARF, the go tool without module download over
HTTP) are 51 754 128 and 48 497 808 bytes, and the
standard library sources `go build` reads, without tests and `cmd`, are
50 674 310 bytes, the same for both machines. The tree holds no links, and its
longest path, `go/src/vendor/golang.org/x/crypto/chacha20poly1305/chacha20poly1305_generic.go`,
is 78 bytes. Each image per machine is
in [the tools page](docs/tools.md).

## License

AGPL-3.0, like the rest of NONOS. The Go source the patches change keeps
The license of Go.
