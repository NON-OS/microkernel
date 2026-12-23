# seL4 beside NONOS and Linux

The formally verified microkernel of the CMP-KRN row and of rows O-K3 and
O-K4 of the 0.9.4 release table: seL4 and its benchmark suite, sel4bench,
built for x86_64 and booted under KVM with the same QEMU settings as the
NONOS and Linux guests of [`../kernel-latency`](../kernel-latency/README.md).

## How it works

`fetch_pins.sh` fetches sel4bench-manifest at the commit of release 17.0.0,
the newest on 2026-12-21
([`benchmarks/sel4/fetch_pins.sh:29`](fetch_pins.sh#L29 "manifest")). The
manifest pins each of its 11 projects, the seL4 kernel included, by commit.
Each one is fetched at that commit and refused if it is anything else
([`benchmarks/sel4/fetch_pins.sh:31`](fetch_pins.sh#L31 "at")).

The build runs in `shell.nix`: the compilers, `xmllint`, `protoc`, `cpio`,
QEMU and the Python modules the seL4 build scripts import, all from the
nixpkgs the repository flake.lock pins, fetched by the revision and hash
the lock records, so the checkout is never copied and the top-level flake
gains nothing ([`benchmarks/sel4/shell.nix:8`](shell.nix#L8 "let")). `run.py`
names any build tool or Python module the machine still lacks
([`benchmarks/sel4/image.py:29`](image.py#L29 "TOOLS")), then builds, 8
jobs at once unless `--jobs` says otherwise, release mode with the fast
path on and only the two apps the rows read: `hardware`
and `ipc`
([`benchmarks/sel4/image.py:54`](image.py#L54 "build")). It boots the kernel
and the app image with the q35 machine, accelerator, CPU model, 4 GB and 4
CPUs of the other guests, 5 times by default, each until sel4bench prints
its last line
([`benchmarks/sel4/run.py:48`](run.py#L48 "boot")), or until the kernel prints that it
stopped, a processor feature it needs missing or a failed boot, which
ends that boot at once with the line it printed
([`benchmarks/sel4/parse.py:33`](parse.py#L33 "STOPS")).

sel4bench prints its results as JSON on the serial line. The parser takes
the median of each row, a row being named by its fields that are not
statistics
([`benchmarks/sel4/parse.py:45`](parse.py#L45 "results")). The table gives,
per row, the median of the per-boot medians in cycles with their range
([`benchmarks/sel4/parse.py:70`](parse.py#L70 "table")). A boot whose JSON
block is cut or missing gives no rows, and the table counts it
([`benchmarks/sel4/test_sel4.py:88`](test_sel4.py#L88 "cut")).

| Row | sel4bench benchmark and row |
|---|---|
| O-K3, the null call | `Hardware null_syscall thread` |
| O-K4, the call and reply | `One way IPC microbenchmarks`, `Function seL4_Call` plus `Function seL4_ReplyRecv` |

Measured on 2026-12-22 at 2abaf42b6 on an AMD Ryzen 9 7900 under KVM,
the guest of 4 CPUs and 4 GB, `KernelSupportPCID` off, with
`run.py --pins <pins> --reps 5 --jobs 8`: 5 of 5 boots ran to the last
line. Median cycles, median of the 5 boots, range in brackets:

| sel4bench row | Cycles |
|---|---|
| null system call | 1018 (962-1036) |
| `seL4_Call` client to server, length 0, other address space | 1036 |
| the same, same address space | 1036 |
| the same, length 10 | 1221 |
| the same, with the FPU | 1332 |
| `seL4_ReplyRecv` server to client, length 0 | 962 |
| `seL4_Send` | 1147 |

The call and the reply together, length 0, are 1998 cycles: 0.54 us at
3.693 GHz, the TSC rate the CMP-KRN run measured on this machine on
2026-12-22 at 66badfb63, on the host and in the guest alike. On the same machine the NONOS call and
reply of [`../kernel-latency`](../kernel-latency/README.md) took 16.6 us
at p50, about 61,000 cycles, near 31 times seL4, and the Linux futex
round trip 7.7 us, near 14 times. The null calls are closer: seL4 1018
cycles, about 276 ns; NONOS `MkGetPid` 170 ns; Linux `getpid` 250 ns.
The methods differ: sel4bench times each direction inside its own
harness and the round trip here is the sum of two medians, while NONOS
and Linux time the round trip whole from user space; the IPC gap is far
larger than that difference. With PCID off, the call to another address
space cost no more than the call within one.

## Limits

- sel4bench times IPC one way. The O-K4 round trip is the sum of the call
  and the reply-receive medians, not a round trip timed whole.
- Figures are cycles of the TSC, as sel4bench reports them. The kernel
  latency tables give nanoseconds, so a reading needs the TSC rate of the
  machine, which `os-latency` also records.
- seL4 on x86_64 uses PCIDs by default and halts at boot without them,
  printing `PCIDs not supported by the processor`. The AMD Ryzen 9 7900
  has INVPCID but no PCID, so on it, and wherever `/proc/cpuinfo` lists no
  `pcid`, `run.py` builds with `KernelSupportPCID` off, the option seL4
  offers for such processors, and the summary says so
  ([`benchmarks/sel4/image.py:54`](image.py#L54 "build")). That kernel
  flushes the TLB on each change of address space: rows with `Same
  vspace? False` carry the flush, rows with `Same vspace? True` do not, and
  a row read beside seL4 with PCIDs must name the setting. On 2026-12-22,
  under emulation with a processor model without PCID, the default build
  halted on that line and the build with the option off ran sel4bench to
  its last line; such runs give no figures.
- Only the `hardware` and `ipc` apps are built.

## Check it yourself

Each rule of the reader (`mutants.json`) is broken in turn in a copy of the
directory, and the tests must fail every time.

```sh
python3 -m unittest discover -s benchmarks/sel4 -p 'test_*.py'
bash benchmarks/sel4/fetch_pins.sh <pins>
nix-shell benchmarks/sel4/shell.nix --run 'python3 benchmarks/sel4/run.py --pins <pins> --reps 5'
cat target/sel4/summary.md
```
