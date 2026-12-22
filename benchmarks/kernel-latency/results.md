# CMP-KRN results

The figures of the CMP-KRN row, each with the machine, the commit, the
command and the date it was measured at. The method is in
[README.md](README.md); seL4 is measured by [`../sel4`](../sel4/README.md).

## 2026-12-22, a565350dc

AMD Ryzen 9 7900 under KVM, guests of 4 CPUs and 4 GB, the Linux guest
kernel 6.18.54 of the locked nixpkgs, NONOS image sha256 897afb32…55012,
`python3 benchmarks/kernel-latency/run.py --reps 5`. All three systems ran
5 of 5 and no latency case was missing. The TSC ran at 3.693 GHz on the
host and in the guests.

Median of the five p50 figures, in ns:

| Case | NONOS guest | Linux guest | Linux host |
|---|---|---|---|
| system call (`MkGetPid`, `getpid`) | 170 | 250 | 350 |
| call and reply (IPC endpoint, futex) | 16823 | 7173 | 5720 |
| futex call and reply, one CPU | | 2865 | 3737 |
| futex call and reply, two CPUs | | 7414 | 6121 |
| pipe call and reply | | 7644 | 6692 |
| kernel entry to first user process, ms | 546 (533-617) | 279 (275-288) | |

The NONOS p90 figures were 210 ns for the system call and 22680 ns for
the call and reply. The run ended non-zero on 25 FAIL lines, the five
spawn-proof checks the image runs before its figures, failed on each of
the five boots; none is a latency case, and later commits fix them.

## Against seL4

seL4 17.0.0 on the same machine, `KernelSupportPCID` off, at 2abaf42b6
([`../sel4`](../sel4/README.md)), converted at the 3.693 GHz measured above:

| Case | NONOS | Linux guest | seL4 |
|---|---|---|---|
| system call | 170 ns | 250 ns | 276 ns (1018 cycles) |
| call and reply | 16823 ns (62128 cycles) | 7173 ns | 541 ns (1998 cycles) |

The NONOS call and reply takes 31 times as long as seL4 and 2.3 times as
long as the Linux futex; the NONOS system call is the fastest of the
three. sel4bench times each direction in its own harness and its round
trip is the sum of two medians, while NONOS and Linux time the round trip
whole from user space; the gap is far wider than that difference.

## Not yet cited

The Linux guest boot was 893 ms in a run on 2026-12-21 and 279 ms here,
with the same kernel, command line and QEMU settings; under emulation,
static and dynamic guest programs booted alike, so the initramfs does not
explain it. The boot comparison waits for a run that prints the longest
gaps of each guest kernel log.
