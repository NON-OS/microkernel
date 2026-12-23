# Display: the boot screen engine

The boot screens of the loader are models of the menu, the checks and a refusal, filled from loader state. They hold no look of their own, and are written as plain lines to the serial console.

## The models

Every value in a model comes from the loader, and a value with no source is absent, never filled in:

- `Machine` holds the platform facts, each optional: Secure Boot, PK, db, TPM, the rollback counter, the hardware RNG, release keys, the crypto self-test, UMIP, the build floor, the boot device and the display mode ([`nonos-bootloader/src/display/tui/model.rs:31`](../../nonos-bootloader/src/display/tui/model.rs#L31 "Machine")).
- `Menu` holds the entries, what each needs from this machine and whether it is met, the selection, the default and the timer ([`nonos-bootloader/src/display/tui/model.rs:96`](../../nonos-bootloader/src/display/tui/model.rs#L96 "Menu")). The needs come from `needs`, the same list the refusal of a strict entry names ([`nonos-bootloader/src/bootmenu/ready.rs:57`](../../nonos-bootloader/src/bootmenu/ready.rs#L57 "needs")).
- `Verify` holds the checks with their measured times and the time to the verdict ([`nonos-bootloader/src/display/tui/model.rs:152`](../../nonos-bootloader/src/display/tui/model.rs#L152 "Verify")).
- `Refusal` holds the title, what happened, what to do and the reason from the refusal advice ([`nonos-bootloader/src/display/tui/model.rs:174`](../../nonos-bootloader/src/display/tui/model.rs#L174 "Refusal")).

## Kernel setup

`Source` is how a setup model plugs in: sections of rows, each with a value, its help, a lock reason and whether it differs from the kept value ([`nonos-bootloader/src/display/tui/setup.rs:37`](../../nonos-bootloader/src/display/tui/setup.rs#L37 "Source")). `Cursor::apply` moves through rows and sections and asks the source to step a value only for a row with no lock ([`nonos-bootloader/src/display/tui/setup.rs:80`](../../nonos-bootloader/src/display/tui/setup.rs#L80 "apply")). The kernel setup model, its sealed storage and its defaults are not part of this engine; only a test stub implements `Source` so far.

## The serial mirror

The menu, the checks and a refusal are written to COM1 as UTF-8 lines of at most 96 columns ([`nonos-bootloader/src/display/tui/text.rs:31`](../../nonos-bootloader/src/display/tui/text.rs#L31 "WIDTH"), [`nonos-bootloader/src/display/term/serial.rs:27`](../../nonos-bootloader/src/display/term/serial.rs#L27 "line")). Bytes wait for the transmit register. A missing UART costs nothing, and a stuck one a bounded wait once ([`nonos-bootloader/src/arch/x86_64/cpu/ports.rs:41`](../../nonos-bootloader/src/arch/x86_64/cpu/ports.rs#L41 "console_byte")). Arm has no fixed port, and the lines go nowhere there.

- The menu is written when it opens and on each key that changes it, not on each tick of the timer ([`nonos-bootloader/src/bootmenu/run.rs:85`](../../nonos-bootloader/src/bootmenu/run.rs#L85 "mirror"), [`nonos-bootloader/src/bootmenu/mirror.rs:35`](../../nonos-bootloader/src/bootmenu/mirror.rs#L35 "mirror")). Tab opens the detail of the selected entry: its checks, its policy and each requirement as met or missing.
- With no GOP, the menu still runs on x86 over the serial console, with the same countdown and keys ([`nonos-bootloader/src/bootmenu/run.rs:51`](../../nonos-bootloader/src/bootmenu/run.rs#L51 "run")).
- Each check is written when it settles, with the time since the loader clock started and its own time; the verdict follows ([`nonos-bootloader/src/display/boot/ledger/mirror.rs:50`](../../nonos-bootloader/src/display/boot/ledger/mirror.rs#L50 "settled")). On a quiet boot, or with no display, `track` follows the checks for the mirror alone ([`nonos-bootloader/src/display/boot/ledger/live.rs:54`](../../nonos-bootloader/src/display/boot/ledger/live.rs#L54 "track")).
- A refusal is written once, in the words of the screen, whether or not there is one ([`nonos-bootloader/src/display/boot/error.rs:55`](../../nonos-bootloader/src/display/boot/error.rs#L55 "mirror")).

## Tests

The engine is pure and the host proofs mount it from its source (`nonos-bootloader/boot_proofs/src/tui_tests`). They hold the cursor never stepping a locked row, and the serial lines against golden files, including a machine with no facts writing none. These are host tests; the serial mirror has not been seen on a booted machine yet.

## See also

- [Display: the three paths](display-paths.md)
- [Display](display.md)
