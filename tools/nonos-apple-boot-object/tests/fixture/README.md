# nonos-apple-boot-object test fixture

A real kernel enrolment, made by `nonos-stark-enroll` 0.2.0 with the STARK
project at the revision `flake.lock` pins. The root is a development root,
used for nothing but these tests.

| File | What |
|---|---|
| `kernel.elf` | the test kernel: `python3 scripts/apple_stage1_test_kernel.py --entered kernel.elf` |
| `kernel_root.bin`, `kernel_root.bin.transcript`, `kernel.trailer` | its enrolment: `nonos-stark-enroll kernel kernel.elf kernel_root.bin kernel.trailer` |

The tests sign `kernel.elf` under throwaway keys at run time and append
`kernel.trailer` with `embed-trailer` code, so the boot object they
build carries a proof that holds under `kernel_root.bin`.

Regenerating draws a new pad seed, so the root and the trailer change
together; the tests read the files and hold no root of their own. They
take the root from the transcript `root` line, since `*.bin` is ignored
and `kernel_root.bin` is not committed. A proof
takes about a minute on eight cores.
