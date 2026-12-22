# capsule_go_proof

The Go port bring-up proof: a native Go program built for `GOOS=nonos` by
the toolchain of the port (`userland/nonos_go`, the go1.27.4 patch series) from
`src/`. It prints one `GO-PROOF PASS` or `GO-PROOF FAIL` line per check on
its standard output: the layer of the runtime (threads, futexes, memory,
clocks, nil checks) and the syscall layer over NONOS services: standard
output, arguments, the environment, time, files on vfs with their locks,
times and a rename onto a file that exists, sockets and names on
net.sockets and net.dns, and a child process started with `os/exec`.

- `CAPSULE_REQUIRED_CAPS = 0x10000000005D`: CoreExec, Network, IPC, Memory
  and FileSystem, and ProcessSpawn (`1 << 44`) for the `os/exec` check. All
  are required because a child is started with the required set of its manifest.
  Debug (`0x100`) is optional: with it the output is copied to the serial
  line as well as the `proc.<pid>` inbox. It requests no hardware or raw
  storage authority.
- Service `service:4552:go_proof`, reply `reply:4553:endpoint.go_proof.reply`;
  the child started by the `os/exec` check runs in the instance pair
  `service:4554:go_proof.1`, `reply:4555:endpoint.go_proof.1.reply`.
- Development only (`CAPSULE_DEV_ONLY`). The `nonos-capsule-go-proof`
  feature spawns it at boot; it also reaches a running development system
  through the store disk (`mk/40-boot-disk.mk`), where the `os/exec` check finds
  its own binary.
- The network checks talk to `host_echo.py`, run on the host beside a QEMU
  boot with user-mode networking (TCP 4590 echo, UDP 4591 echo, TCP 4592
  closed for the refused-connection check). Without it those checks fail
  and say so; the rest are unaffected.
- Built by `mk/20-build.mk` (`GO_PROOF_BIN`) and by the flake `go-proof`
  output; the binary is linked by the Go toolchain, not by the capsule
  build Rust path, and calls the kernel through the Mk syscalls
  (nonos-sys-v1) from the Go runtime and `syscall` package.
