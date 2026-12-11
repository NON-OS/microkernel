# capsule_spawn_proof

A development test of `std::process` and the std surface under it, booted on
NONOS. Init starts it holding ProcessSpawn; it runs itself as a child through
std `Command` (MkProcSpawn) and prints one `NONOS spawn proof PASS` or
`FAIL` line per check on the serial console, then `NONOS SPAWN PROOF DONE`.

It waits for the file store, then checks:

- a round trip to a child: argv, cwd, environment, piped stdin to end of
  input, piped stdout and the exit code; a fourth copy refused while three
  endpoint pairs are live; a grandchild reading through an inherited stdin;
- the refusals: a child asked for caps past its parent (Crypto, which the
  boot spawn never grants), a tampered image, and a child without
  ProcessSpawn at both spawn calls;
- files and threads: a handle opened on one thread and used on another, and
  after its opener ends; a thread reading a large store file; relative
  `mkdir`, a large copy, `read_dir` and `remove_dir_all`, permissions, times,
  locks, rename;
- memory: remapping part of a mapping, mmap flags, write-and-execute refused,
  detached threads, the stack guard page;
- stdout under a slow reader;
- a UDP socket timeouts and options, and two TCP streams from a peer on
  The host of QEMU (`10.0.2.2:4590`), each a SKIP when no peer answers.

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

`CAPSULE_DEV_ONLY := 1`: only a development seal enrolls it, and its files
reach the store of only a development image (`NONOS_STORE_DEV_ENTRIES`). No
release image carries it. The kernel copy of its grant is
`src/userspace/capsule_spawn_proof`.
