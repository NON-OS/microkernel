# capsule_spawn_proof

A development test of `std::process` and the std surface under it, booted on
NONOS. Init starts it holding ProcessSpawn; it runs itself as a child through
std `Command` (MkProcSpawn) and prints one `NONOS spawn proof PASS` or
`FAIL` line per check on the serial console, then `NONOS SPAWN PROOF DONE`.

Its first line, before anything else the parent does, is
`NONOS spawn proof START` (`src/parent/store.rs`, `START`): a boot that
shows it and nothing after it stopped in the store wait or a check; one that
does not show it never reached main, or its stdout never reached the serial
console.

It waits up to 120 s for its own image, `/capsules/spawn_proof.elf`, in the
file store (`src/parent/store.rs`, `wait`), because each copy of itself it
starts is read from the store. A wait that ends without the image prints one
`NONOS spawn proof FAIL store` line that names what is missing: the image,
when the store answers and holds none, or the file service, when nothing
answers. No check runs then; the suites below still start when the store
answers, since each is read by its own name, from the state the checks start
from (`src/parent/store.rs`, `enter`). With the image there, it checks:

- a round trip to a child: argv, cwd, environment, piped stdin to end of
  input, piped stdout and the exit code; a fourth copy refused while three
  endpoint pairs are live; a grandchild reading through an inherited stdin;
- the refusals: a child asked for caps past its parent (Crypto, which the
  boot spawn never grants), a tampered image, and a child without
  ProcessSpawn at both spawn calls;
- the copy form (gate A1.1): a child started without LocalSign runs a copy
  of its own image with no certificate, byte for byte, and the same copy
  with one byte flipped is refused EACCES (`src/copy_form.rs`);
- files and threads: a handle opened on one thread and used on another, and
  after its opener ends; a thread reading a large store file; relative
  `mkdir`, a large copy, `read_dir` and `remove_dir_all`, permissions, times,
  locks, rename; symbolic links made by the vfs SYMLINK request, read back, seen by
  `symlink_metadata` and a directory entry, walked by `canonicalize`
  through `..`, refused outside `/tmp`, over a link, at a file and as a
  hard link, and removed by `remove_dir_all` without their target
  (`src/parent/links.rs`);
- memory: remapping part of a mapping, mmap flags, write-and-execute refused,
  detached threads, the stack guard page;
- stdout under a slow reader;
- a UDP socket timeouts and options; datagrams to the echo on the host of
  QEMU (`10.0.2.2:4591`), through std and through socket2, each a SKIP
  off Direct, where net.sockets refuses a datagram at once with ENOTCONN,
  since neither Tor nor Nym carries UDP (`src/datagram_refusal.rs`); and
  two TCP streams from a peer on the host (`10.0.2.2:4590`), each a SKIP
  when no peer answers.

When `capsule_std_tests` is in the store it then starts it with
`--test-threads=1`; the summary line of libtest is that result.

Last it times the booted kernel (`src/latency`): an endpoint call and its
reply between two of its threads (MkObjNew, then KCAL against a thread in
KRCV and KRPY), and MkGetPid through the whole syscall gate, 2,000 rounds
each after as many untimed, each round alone on the TSC (the virtual counter
on aarch64) scaled against the clock of std. It prints
`NONOS latency <what>: p50=<ns> p90=<ns> n=2000 clock=<source>`, or `FAIL`
with the result of the call, and then `NONOS LATENCY DONE`. `latency.sh` builds a
development image with this capsule, boots it under KVM and keeps those lines
in `target/latency/latency.log`; [the record](../../docs/kernel/ipc-latency.md)
carries them.

## Authority

`CAPSULE_REQUIRED_CAPS` is `0x59` (CoreExec, IPC, Memory, FileSystem).
`CAPSULE_OPTIONAL_CAPS` adds Debug for the serial lines, ProcessSpawn for the
parent, Network for the socket checks, and Crypto, which the boot spawn never
grants, so the child asking for it shows a request past the caps of the parent is
refused. Its Network row is in
[the privacy list](../../docs/security/privacy-capsules.md).

## Where it runs

`CAPSULE_DEV_ONLY := 1`: only a development seal enrolls it. Its four files
(image, certificate, manifest and trailer) are the `spawn_proof` group of the
store (`NONOS_STORE_SPAWN_PROOF_ENTRIES` in `mk/41-store-launcher.mk`), which a
development seal packs when the kernel of the image is built with
`nonos-capsule-spawn-proof`, the feature that starts this capsule
(`tools/nonos_seal/store.py`, `LAUNCHER_FEATURE`); a release seal refuses that
feature. `tools/nonos-preflight` fails a lane that starts this capsule from an
image whose store lacks one of the four (`tools/nonos_preflight/lanes.py`,
`LAUNCHER`). No release image carries it. The copy of its grant in the kernel
is `src/userspace/capsule_spawn_proof`.
