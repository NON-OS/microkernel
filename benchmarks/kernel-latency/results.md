# CMP-KRN results

The figures of the CMP-KRN row, each with the machine, the commit, the
command and the date it was measured at. The method is in
[README.md](README.md); seL4 is measured by [`../sel4`](../sel4/README.md).

## 2026-12-22, ed57453ec

AMD Ryzen 9 7900 under KVM, guests of 4 CPUs and 4 GB, the Linux guest
kernel 6.18.54 of the locked nixpkgs, NONOS image sha256 edfea0a4…6e640,
`python3 benchmarks/kernel-latency/run.py --reps 5`. All three systems ran
5 of 5, no latency case was missing and no line of any run said FAIL. The
TSC ran at 3.693 GHz on the host and in the guests.

Median of the five p50 figures, in ns:

| Case | NONOS guest | Linux guest | Linux host |
|---|---|---|---|
| system call (`MkGetPid`, `getpid`) | 170 | 240 | 240 |
| call and reply (IPC endpoint, futex) | 16900 | 10519 (6973-10620) | 5840 |
| futex call and reply, one CPU | | 2805 | 4778 |
| futex call and reply, two CPUs | | 6822 | 6151 |
| pipe call and reply | | 7544 | 6051 |
| kernel entry to first user process, ms | 543 (532-569) | 271 (267-276) | |

The unpinned futex call and reply of the Linux guest is the one figure
that moves between runs: its five p50 figures spread from 6973 to 10620
ns, and the median of the run before, 7173 ns, lies inside that spread.
Where the scheduler places the two threads decides it, one CPU or two;
pinned, the two cases hold at 2805 and 6822 ns, and those are the
figures to read it by.

The O-K probes, p50 cycles (p99): system call 962 (1517) on the host and
962 (1480) in the guest; pipe 24383 (34299) and 38258 (62382); switch
6863 (10674) and 5198 (8658).

## Boot

NONOS takes about twice as long as the Linux guest from kernel entry to
its first user process: 543 ms against 271 ms. The Linux guest boots in
the same time run after run, 279 ms in the run before and 267 to 276 ms
here, and its kernel log shows where the time goes, the same in all five
boots: 81 to 84 ms between `PCI: Using ACPI for IRQ routing` and the next
message, the ACPI routing of the PCI interrupts; 32 to 33 ms checking the
kernel mappings for pages both writable and executable; 23 ms between
enabling the FPU state features and freeing the SMP alternatives; the
rest, about 130 ms, spread over many short steps. A run on 2026-12-21
measured 893 ms with the same kernel and settings but printed no kernel
log, so its cause cannot be read; every run since has held near 270 ms.

## The run before, a565350dc

The same machine and settings on 2026-12-22, before the spawn-proof
checks were fixed: NONOS `MkGetPid` 170 ns (p90 210), call and reply
16823 ns (p90 22680), boot 546 ms (533-617); Linux guest `getpid` 250,
futex 7173, one CPU 2865, two CPUs 7414, pipe 7644, boot 279 ms (275-288);
Linux host 350, 5720, 3737, 6121, 6692. It ended non-zero on 25 FAIL
lines, the five spawn-proof checks the image ran before its figures,
none of them a latency case.

## Against seL4

seL4 17.0.0 on the same machine, `KernelSupportPCID` off, at 2abaf42b6
([`../sel4`](../sel4/README.md)), converted at the 3.693 GHz measured above:

| Case | NONOS | Linux guest | seL4 |
|---|---|---|---|
| system call | 170 ns | 240 ns | 276 ns (1018 cycles) |
| call and reply | 16900 ns (62412 cycles) | 2805 ns pinned to one CPU, 6822 ns to two | 541 ns (1998 cycles) |

The NONOS call and reply takes 31 times as long as seL4 and 2.5 times as
long as the Linux futex across two CPUs; the NONOS system call is the
fastest of the three. sel4bench times each direction in its own harness and its round
trip is the sum of two medians, while NONOS and Linux time the round trip
whole from user space; the gap is far wider than that difference.
