# The bench: Apple cores under macOS

`make nonos-mk-apple-bench` boots the first stage and the kernel on the cores
of an Apple silicon Mac while macOS runs, and reads the panel back as text.
QEMU runs the guest over Hypervisor.framework at EL2 and plays iBoot
([`guest.py:42`](../../tools/nonos_apple_bench/guest.py#L42 "command")). Nothing is installed, no disk is touched and no restart is needed.

**A result of the bench is not a run on the bare M5.** The cores are those of
the Mac, the rest of the machine is not: no register of a device answers, and
the Apple system registers are patched out of both images. A pass says the
stage admits the kernel, the kernel admits the stage, and init ends its
spawns on Apple cores. A CPU feature hidden from the guest is
not exercised. What the M5 itself does is shown only by the
runs in [m5-runs.md](m5-runs.md).

## Run it

On a Mac with Apple silicon, from the shell of the tree, with QEMU 11 or
later:

```
nix develop --command make nonos-mk-apple-bench BENCH_SECONDS=45
```

| Variable | Default | Meaning |
|---|---|---|
| `BENCH_SECONDS` | 45 | how long the guest runs before the panel is read |
| `BENCH_OUT` | a new temporary folder | where the results go; a folder in the repository is refused |
| `BENCH_ACCEL` | `hvf` | `tcg` boots the same object on emulated cores, on Linux too, which shows nothing about Apple cores |
| `BENCH_DESKTOP` | unset | `1` builds the kernel with the desktop, which takes the panel from the log: the run is held to a picture lit as the desktop is, not to the line from init ([`judge.py:39`](../../tools/nonos_apple_bench/judge.py#L39 "dim")) |

It ends with 0 only when the panel says `[INIT] Capsules spawned`, no line
tells of a refusal, a stop or a trap, and the core is still in the kernel: one
found at EL2 took a trap no one handles, which the panel cannot show
([`judge.py:50`](../../tools/nonos_apple_bench/judge.py#L50 "judge")). A run held to
its log has a panel twice as tall as that of the M5, which keeps the lines of init on it
([`machine.py:59`](../../tools/nonos_apple_bench/machine.py#L59 "LOG_HEIGHT")). `panel.txt` holds each line of text on the panel; a
character no glyph of the boot log font matches is written as U+FFFD, never
guessed ([`panel.py:26`](../../tools/nonos_apple_bench/panel.py#L26 "UNREADABLE")). `panel.png`, `registers.txt`, `build.log` and `qemu.log` lie
beside it.

A program counter of the run becomes a function of the kernel with the
address the panel gives after `kernel placed at`:

```
tools/nonos-apple-bench symbol --pc <pc> --load <address> --elf <folder>/kernel.elf
```

## How the object is made

1. Keys are made for this run in a temporary folder and deleted once the
   object is built ([`keys.py:41`](../../tools/nonos_apple_bench/keys.py#L41 "make")). No other key is read.
2. The kernel is built with its log on the panel and the policy key of the
   run, checked by `tools/nonos-apple-premmu`, patched, enrolled and signed
   ([`build.py:74`](../../tools/nonos_apple_bench/build.py#L74 "kernel")).
3. The stage is built to trust that kernel. Its ELF and its raw image are
   patched, by the same count above zero, and only then enrolled
   ([`build.py:98`](../../tools/nonos_apple_bench/build.py#L98 "stage")): a stage patched later measures otherwise than its
   record says, and the kernel refuses it.
4. `tools/nonos-apple-boot-object` checks the kernel with the code of the
   stage and joins the parts, as it does for a release.

A guest takes an undefined instruction exception on a register of op0 3 with
CRn 11 or 15. A read becomes `mov xN, #0`, a write `nop`
([`sysreg.py:35`](../../tools/nonos_apple_bench/sysreg.py#L35 "replacement")). An object made this way never goes on a disk.

The build replaces `target/aarch64-nonos/release/nonos-kernel` with a kernel
that trusts the keys of the run. The stage has a target folder of its own.

## What the guest lacks

| On the M5 | In the guest |
|---|---|
| RAM from address 2^40 | RAM at 4 GiB, since a guest address has 40 bits |
| ten cores | one; the second stays in the tree as a core that never checks in |
| the AIC3, with interrupts | memory holding its two info words; on emulated cores the timers come as FIQs through the GIC of `virt` ([`tick.py`](../../tools/nonos_apple_bench/tick.py)); on the cores of a Mac none is set up, and the desktop was not run there ([`machine.py:115`](../../tools/nonos_apple_bench/machine.py#L115 "seeds")) |
| the DARTs, their size and state as firmware left them | two of memory, their size chosen for the bench |
| fast IPIs, SPRR, the CTRR locks, every other Apple register | reads of zero and dropped writes |
| the watchdog, the power manager, the coprocessors, every device | none |

## Tests

```
python3 -m unittest discover -s tools/nonos_apple_bench -t tools -p 'test_*.py'
```

The suites run on Linux, in the static checks and the flake: the patch, the
order of the build with every command recorded, the reading of a drawn panel,
and one run against a stand-in for QEMU. Each rule is broken in turn by
[`mutants.json`](../../tools/nonos_apple_bench/mutants.json), and a suite must fail for each. That Apple
cores run the object is shown only by the command above on a Mac.

## See also

- [Apple silicon](README.md)
- [Runs on the M5](m5-runs.md)
- [The pre-MMU check](../../tools/nonos-apple-premmu/README.md)
