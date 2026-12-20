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

## License

AGPL-3.0, like the rest of NONOS. The Go source the patches change keeps
The license of Go.
